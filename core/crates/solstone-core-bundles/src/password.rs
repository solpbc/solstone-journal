// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The password of a locked zip. It's kept until the zip is saved, and after
//! that only when its owner wants that.
//!
//! It's in a file of its own, sealed like the list of keys: the recovery key
//! opens it, and a bundle's own keys don't. The journal and a drive have the
//! same bytes. No list, batch or piece has anything of it, so it can be removed
//! at any time.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use age::secrecy::{ExposeSecret, SecretString};

use crate::disk;
use crate::list::is_password;
use crate::locked::{Password, Way};
use crate::meter::{hex, unhex_all};
use crate::place::{Drive, Place, Trouble};
use crate::seal::Secret;
use crate::workspace::{Done, Pause, Rest, Wait, WorkError, Workspace, is_for_now, write_private};

/// What it's called next to the other files of a bundle.
pub(crate) const FILE: &str = "password.age";
/// What's sealed is this long, or twice this, and so on, so that nobody can
/// tell how long the password is.
const STEP: usize = 256;
/// The longest file that's read.
pub(crate) const LONGEST: u64 = 64 << 10;

fn seal(secret: &Secret, password: &Password) -> io::Result<Vec<u8>> {
    let (typed, way) = (password.text().expose_secret(), password.way().name());
    let length = (typed.len() + way.len() + 2).next_multiple_of(STEP);
    // Room for all of it at once, so that no copy is left behind growing.
    let mut text = String::with_capacity(length);
    text.extend([typed, "\n", way]);
    text.extend(std::iter::repeat_n('\n', length - text.len()));
    secret.lock(&text.into())
}

/// None when it isn't whole, or for another recovery key.
pub(crate) fn open(secret: &Secret, sealed: &[u8]) -> Option<Password> {
    let text = secret.unlock(sealed)?;
    let mut lines = text.expose_secret().split('\n');
    let (typed, way) = (lines.next()?, Way::named(lines.next()?)?);
    Password::written(&typed.to_owned().into(), way)
}

/// What both are to have: the first one that's for the recovery key of now, or
/// the first that opens, sealed for it. None when neither opens.
pub(crate) fn renewed(secret: &Secret, both: [&Option<Vec<u8>>; 2]) -> io::Result<Option<Vec<u8>>> {
    let now = secret.print();
    let sealed = || both.into_iter().flatten();
    let is_now = |sealed: &&Vec<u8>| secret.opened(sealed).is_some_and(|(_, print)| print == now);
    if let Some(sealed) = sealed().find(is_now) {
        return Ok(Some(sealed.clone()));
    }
    let password = sealed().find_map(|sealed| open(secret, sealed));
    password.map(|password| seal(secret, &password)).transpose()
}

fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.len() > LONGEST => Ok(Some(Vec::new())),
        Ok(_) => fs::read(path).map(Some),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

impl Workspace<'_> {
    /// Whether this is what the zip waits for, and then as
    /// [`Workspace::seal_password`] has to have it. It reads the zip, and
    /// nothing changes.
    pub fn is_its_password(&self, id: &str, password: &Password) -> Done<Option<Password>> {
        self.known(id)?;
        let job = self.job(id)?;
        let (Rest::Waiting(Wait::Locked), [zip]) = (&job.rest, &job.source[..]) else {
            return Err(WorkError::NotWaiting);
        };
        let zip = zip.path();
        if !zip.exists() || !self.on_another_volume(&job).is_empty() {
            return Err(WorkError::SourceGone);
        }
        if password.text().expose_secret().contains('\n') {
            return Ok(None);
        }
        match is_password(&zip, password, self.stop.clone()) {
            Ok(is_right) => Ok(is_right),
            Err(_) if !zip.exists() => Err(WorkError::SourceGone),
            Err(error) if is_for_now(&error) => Err(error.into()),
            Err(_) => Err(WorkError::FileChanged),
        }
    }

    /// For [`Workspace::unlock`]. Only the recovery key opens it.
    pub fn seal_password(&self, password: &Password) -> Done<String> {
        Ok(hex(&seal(&self.secret()?, password)?))
    }

    /// Goes on with a locked zip. `save` is whether its owner wants to have the
    /// password in the archive too.
    pub fn unlock(&self, id: &str, save: bool, sealed: &str) -> Done<()> {
        self.known(id)?;
        let _lease = self.lease()?;
        let mut job = self.job(id)?;
        if job.rest != Rest::Waiting(Wait::Locked) {
            return Ok(());
        }
        let sealed = unhex_all(sealed).ok_or(WorkError::Damaged)?;
        write_private(&self.folder.join(id).join(FILE), &sealed)?;
        job.saves_password = Some(save);
        job.rest = Rest::Paused(Pause::Stopped);
        self.write(id, "job.json", &job)
    }

    /// What opens a bundle's zip. None when it has no password, or nobody kept
    /// it, and an error when it can't be read any more.
    pub(crate) fn password_of(&self, id: &str) -> Done<Option<Password>> {
        let saved = self.journal.join("bundles").join(id);
        for folder in [self.folder.join(id), saved] {
            if let Some(sealed) = read(&folder.join(FILE))? {
                let opened = open(&self.secret()?, &sealed);
                return opened.map(Some).ok_or(WorkError::NeedsPassword);
            }
        }
        Ok(None)
    }

    /// Whether one was saved with a bundle. The journal's own can be gone with a
    /// bad disk, and then a check brings it back.
    pub(crate) fn has_a_password(&self, places: &[Place], id: &str) -> bool {
        let own = self.journal.join("bundles").join(id).join(FILE);
        let mut kept = places.iter().map(|place| place.passwords.get(id));
        own.exists() || kept.any(|goes| goes == Some(&false))
    }

    /// The password that was saved with a bundle, to show it to its owner.
    pub fn saved_password(&self, id: &str) -> Done<Option<SecretString>> {
        if !self.is_finished(id) {
            return Err(WorkError::NoSuchBundle);
        }
        let sealed = read(&self.journal.join("bundles").join(id).join(FILE))?;
        let Some(sealed) = sealed else {
            let places = self.places_on_record()?;
            return match self.has_a_password(&places, id) {
                true => Err(WorkError::NeedsPassword),
                false => Ok(None),
            };
        };
        let opened = open(&self.secret()?, &sealed);
        let password = opened.map(|password| password.text().clone());
        password.map(Some).ok_or(WorkError::NeedsPassword)
    }

    /// The owner doesn't want it in the archive. It goes from a drive when
    /// that's used the next time.
    pub fn remove_password(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        if !self.is_finished(id) {
            self.known(id)?;
            let mut job = self.job(id)?;
            // It may still be needed to get the zip to the drive.
            job.saves_password = job.saves_password.map(|_| false);
            self.write(id, "job.json", &job)?;
        }
        self.password_goes(id)?;
        let folder = self.journal.join("bundles").join(id);
        if disk::remove(&folder.join(FILE))? {
            disk::sync_folder(&folder)?;
        }
        Ok(())
    }

    /// Writes down that no place is to have it any more.
    pub(crate) fn password_goes(&self, id: &str) -> Done<()> {
        for mut place in self.places_on_record()? {
            if let Some(goes) = place.passwords.get_mut(id)
                && !*goes
            {
                *goes = true;
                self.save_place(&place)?;
            }
        }
        Ok(())
    }

    /// The bundles whose passwords have to go from a place.
    pub(crate) fn passwords_to_remove(&self, place: &Place) -> Vec<String> {
        let all = place.passwords.iter();
        let going = all.filter(|(id, goes)| **goes || self.is_erased(id));
        going.map(|(id, _)| id.clone()).collect()
    }

    pub(crate) fn remove_passwords(&self, drive: &Drive<'_>, place: &mut Place) -> Done<()> {
        for id in self.passwords_to_remove(place) {
            let removed = drive.remove_password(&id).map_err(Trouble::Drive);
            removed.map_err(|trouble| drive.why(trouble))?;
            place.passwords.remove(&id);
        }
        Ok(())
    }

    /// On record first, so that nothing is there that nobody knows of.
    pub(crate) fn has_password(&self, place: &mut Place, id: &str) -> Done<()> {
        match place.passwords.insert(id.to_owned(), false) {
            Some(false) => Ok(()),
            _ => self.save_place(place),
        }
    }

    /// Has a drive have these bytes, whatever was there.
    fn put_password(
        &self,
        drive: &Drive<'_>,
        place: &mut Place,
        id: &str,
        sealed: &[u8],
    ) -> Done<()> {
        self.has_password(place, id)?;
        let put = drive.put_password(id, sealed).map_err(Trouble::Drive);
        put.map_err(|trouble| drive.why(trouble))
    }

    /// The same passwords, for the recovery key of now. One that opens with
    /// nothing stays as it is.
    pub(crate) fn renew_passwords(
        &self,
        drive: &Drive<'_>,
        place: &Place,
        secret: &Secret,
    ) -> Done<()> {
        let known = place.passwords.iter();
        let mut all: BTreeSet<_> = known
            .filter(|(_, goes)| !**goes)
            .map(|(id, _)| id)
            .collect();
        let there = drive.passwords().map_err(Trouble::Drive);
        let there = there.map_err(|trouble| drive.why(trouble))?;
        all.extend(there.iter().filter(|id| !place.passwords.contains_key(*id)));
        for id in all {
            let there = drive.password(id).map_err(Trouble::Drive);
            let there = there.map_err(|trouble| drive.why(trouble))?;
            let own = self.journal.join("bundles").join(id).join(FILE);
            // The journal can be older than the drive, and then it's the drive
            // that knows.
            let in_journal = match place.passwords.contains_key(id) {
                true => read(&own).unwrap_or_default(),
                false => None,
            };
            let Some(fresh) = renewed(secret, [&in_journal, &there])? else {
                continue;
            };
            if in_journal.is_some_and(|sealed| sealed != fresh) {
                write_private(&own, &fresh)?;
            }
            if there.is_some_and(|sealed| sealed != fresh) {
                // It's as unknown as it was.
                let put = drive.put_password(id, &fresh).map_err(Trouble::Drive);
                put.map_err(|trouble| drive.why(trouble))?;
            }
        }
        Ok(())
    }

    /// Has the journal and a drive have the same, as far as one of them has one
    /// that opens. What the place has on record decides: a drive can be a copy
    /// from before its owner removed one. Nothing here is worth ending a check
    /// for, unless the drive isn't there any more.
    pub(crate) fn mend_passwords(
        &self,
        drive: &Drive<'_>,
        place: &mut Place,
        secret: &Secret,
    ) -> Done<()> {
        let held: Vec<_> = place.holds.keys().cloned().collect();
        for id in held.iter().filter(|id| self.is_finished(id)) {
            let goes = place.passwords.get(id).copied();
            if goes == Some(true) {
                continue;
            }
            let own = self.journal.join("bundles").join(id).join(FILE);
            let Ok(there) = drive.password(id) else {
                continue;
            };
            // One that can't be read is no better than one that isn't whole.
            let in_journal = read(&own).unwrap_or_else(|_| Some(Vec::new()));
            if in_journal == there || in_journal.is_none() && goes.is_none() {
                continue;
            }
            let opens = |sealed: &Vec<u8>| open(secret, sealed).is_some();
            let fresh = match place.is_behind(&secret.print()) {
                true if in_journal.as_ref().is_some_and(opens) => continue,
                // It's sealed again when its place is.
                true => there.clone().filter(opens),
                false => renewed(secret, [&in_journal, &there])?,
            };
            let Some(fresh) = fresh else { continue };
            if there.as_ref() != Some(&fresh) {
                match self.put_password(drive, place, id, &fresh) {
                    Err(WorkError::PlaceFull | WorkError::PlaceFailing) => {}
                    put => put?,
                }
            }
            if in_journal.as_ref() != Some(&fresh) {
                // Half a backup, or a bad disk.
                write_private(&own, &fresh)?;
            }
        }
        Ok(())
    }
}
