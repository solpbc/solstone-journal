// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A drive that another journal used, and its recovery key, which its owner
//! types in once.
//!
//! The key itself never gets further than whoever asked for it. What's worked
//! out from it, one way, is what opens the drive's lists, and the worker needs
//! that for as long as it takes to have them open with this journal's own key.
//! It gets there sealed for that, like the password of a zip.

use std::path::Path;

use age::secrecy::ExposeSecret;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::meter::{hex, unhex_all};
use crate::next::DAY;
use crate::place::{
    Drive, Found, Label, Trouble, VERSION, Whose, are_two_closed, is_later, list_of,
};
use crate::seal::Secret;
use crate::workspace::{Done, WorkError, Workspace};

/// What opens a drive that another journal used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Typed {
    at: String,
    /// The lists that it opened. It's tried on no drive that has none of them.
    lists: Vec<String>,
    /// For the journal's own recovery key.
    sealed: String,
}

impl Typed {
    /// It's for right now, and nothing waits for it longer than that.
    fn is_old(&self) -> bool {
        let at: Option<Timestamp> = self.at.parse().ok();
        at.is_none_or(|at| Timestamp::now().duration_since(at).abs() >= DAY)
    }
}

/// What's on a drive that only a recovery key opens, as it is there. Reading it
/// takes no key.
pub struct Sealed {
    lists: Vec<Found>,
    /// How each file begins that is one of them, was one, or was to be one. None
    /// for one that can't be read.
    begin: Vec<Option<Vec<u8>>>,
    label: Option<Label>,
    /// The place of this journal's that it is or was, as far as its records say.
    known: Option<(String, Known)>,
}

#[derive(Clone, Copy)]
enum Known {
    /// It was being taken over, and that was cut off.
    Unfinished {
        /// This journal's own key doesn't open everything yet.
        needs_another: bool,
    },
    /// It has a newer recovery key than this journal had for it.
    Newer {
        /// This journal hasn't got another one since then.
        is_behind: bool,
    },
    /// Another journal uses it now.
    TakenOver {
        /// Everything there was for the key that this journal has now.
        had_own_key: bool,
    },
}

/// An archive on a drive that isn't this journal's, or not any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Archive {
    pub key: WhoseKey,
    /// What has to be done about the journal's own recovery key first.
    pub own: Option<OwnKey>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WhoseKey {
    /// The journal's own key opens it.
    Same,
    /// This journal had it with the key it has now, and then got a newer one
    /// that it doesn't know. It was restored from before that.
    Newer,
    /// Another journal's. It can have been this one's before.
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OwnKey {
    /// It was last typed in before the drive got the key it has, so it can be
    /// one that its owner doesn't have any more.
    Type,
    /// The drive had it before, and no drive goes back to an earlier one.
    Change,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotOpened {
    /// No list is for this key.
    WrongKey,
    /// One is, or may be, and isn't whole.
    Damaged,
    NewerVersion,
}

impl Sealed {
    /// Whether that's the place it is or was.
    pub(crate) fn is_of(&self, place: &str) -> bool {
        self.known.as_ref().is_some_and(|(id, _)| id == place)
    }

    fn is_open_with(&self, secret: &Secret) -> bool {
        self.lists.iter().any(|list| list.open(secret).is_some())
    }

    /// What this key opens, for [`Workspace::typed`].
    pub fn open(&self, key: &str) -> Result<(), NotOpened> {
        let secret = Secret::new(key);
        if self.is_open_with(&secret) {
            return Ok(());
        }
        let is_newer = |label: &Label| label.version > VERSION;
        if self.label.as_ref().is_some_and(is_newer) {
            return Err(NotOpened::NewerVersion);
        }
        let read = || self.lists.iter().filter_map(|list| list.bytes.as_ref());
        match read().next().is_none() || read().any(|list| secret.fits(list)) {
            true => Err(NotOpened::Damaged),
            false => Err(NotOpened::WrongKey),
        }
    }

    /// Whether nothing there is for any other key, as far as that can be told.
    /// Only then can a journal without one take this for its own. It could be one
    /// that was replaced, otherwise.
    pub fn is_all_for(&self, key: &str) -> bool {
        let secret = Secret::new(key);
        let fits = |begin: &Option<Vec<u8>>| begin.as_ref().is_some_and(|it| secret.fits(it));
        !self.lists.is_empty() && self.begin.iter().all(fits)
    }
}

impl Workspace<'_> {
    /// Reads what's sealed on a drive, and writes nothing. None when there's no
    /// archive on it, or when it's this journal's and has nothing to be typed in
    /// for.
    pub fn sealed_on(&self, folder: &Path) -> Done<Option<Sealed>> {
        let drive = Drive::new(folder, self.disks);
        let secret = self.secret_if_any()?;
        let label = drive.read_label().map(|(_, label)| label);
        let has_label = |id: &str| label.as_ref().is_some_and(|label| label.id == id);
        let lists = drive.read_lists(&[]).map_err(Trouble::Drive);
        let lists = lists.map_err(|trouble| drive.why(trouble))?;
        let begin = drive.how_lists_begin().map_err(Trouble::Drive);
        let begin = begin.map_err(|trouble| drive.why(trouble))?;
        let mut known = None;
        for place in self.places_on_record()? {
            let Some(secret) = &secret else { break };
            let needs_another = place.needs_another_key(&lists, secret);
            if place.taking.is_some() && has_label(&place.id) {
                // Its lists can still all be for the other journal's key.
                known = Some((place.id, Known::Unfinished { needs_another }));
                continue;
            }
            let had_own_key = place.opens == secret.print();
            let what = match self.whose(&place, folder, secret)? {
                Whose::Ours(_) if place.taking.is_some() => Known::Unfinished { needs_another },
                // Its label can be damaged, so that it doesn't say whose it is.
                Whose::Ours(_) if !needs_another => return Ok(None),
                Whose::Ours(_) | Whose::TakenOver => Known::TakenOver { had_own_key },
                Whose::Newer(since) => {
                    let mut changes = self.changes()?.into_iter();
                    let has_newer = changes.any(|change| is_later(&change, &since));
                    let is_behind = had_own_key || !has_newer;
                    Known::Newer { is_behind }
                }
                Whose::Another | Whose::NotThere => continue,
            };
            known = Some((place.id, what));
        }
        Ok(drive.has_an_archive(&lists)?.then_some(Sealed {
            lists,
            begin,
            label,
            known,
        }))
    }

    /// Whose key it is that opens this, going by what the journal has itself.
    pub fn archive(&self, sealed: &Sealed) -> Done<Archive> {
        let Some(own) = self.secret_if_any()? else {
            return Ok(Archive {
                key: WhoseKey::Other,
                own: None,
            });
        };
        let opened = sealed.lists.iter().filter_map(|list| list.opened(&own));
        let prints: Vec<_> = opened.map(|(_, print)| print).collect();
        let known = sealed.known.as_ref().map(|(_, known)| *known);
        let needs_another = match known {
            Some(Known::Unfinished { needs_another }) => needs_another,
            _ => are_two_closed(&sealed.lists, &own),
        };
        if !prints.is_empty() && !needs_another {
            let key = WhoseKey::Same;
            return Ok(Archive { key, own: None });
        }
        // No drive goes back to a key that it had before.
        let is_open = prints.contains(&own.print());
        let (key, was_its_key) = match known {
            // All of this was settled when it began.
            Some(Known::Unfinished { .. }) => {
                let key = WhoseKey::Other;
                return Ok(Archive { key, own: None });
            }
            Some(Known::TakenOver { had_own_key }) => (WhoseKey::Other, had_own_key),
            Some(Known::Newer { is_behind: true }) => (WhoseKey::Newer, true),
            None if is_open => (WhoseKey::Newer, true),
            Some(Known::Newer { is_behind: false }) | None => (WhoseKey::Other, false),
        };
        let since = sealed.label.as_ref().map(|label| label.key_since.as_str());
        let since: Option<Timestamp> = since.and_then(|since| since.parse().ok());
        let typed = self.recovery.typed_at()?;
        let was_since = |(typed, since): (i64, Timestamp)| typed >= since.as_second();
        let own = match was_its_key {
            true => Some(OwnKey::Change),
            false if typed.zip(since).is_some_and(was_since) => None,
            false => Some(OwnKey::Type),
        };
        Ok(Archive { key, own })
    }

    /// Seals what's worked out from a key that opened this, for
    /// [`Ask::Place`](crate::Ask::Place).
    pub fn typed(&self, sealed: &Sealed, key: &str) -> Done<Typed> {
        let theirs = Secret::new(key);
        let lists = sealed.lists.iter();
        let lists = lists.filter(|list| list.open(&theirs).is_some());
        let lists: Vec<_> = lists.map(|list| list.name.clone()).collect();
        if lists.is_empty() {
            return Err(WorkError::NeedsKey);
        }
        Ok(Typed {
            at: Timestamp::now().to_string(),
            lists,
            sealed: hex(&self.secret()?.lock(theirs.typed())?),
        })
    }

    /// The journal's own secret, and for the drive that it's for, the typed one
    /// too. Only whoever takes over that drive gets it.
    pub(crate) fn secret_for(&self, drive: &Drive<'_>, typed: Option<&Typed>) -> Done<Secret> {
        let own = self.secret()?;
        let Some(typed) = typed else {
            return Ok(own);
        };
        // What's typed isn't kept any longer than this.
        let own = own.that_tried(None);
        if typed.is_old() {
            return Err(WorkError::NeedsKey);
        }
        let there = list_of(drive.folder(&["keys"]))?;
        let mut there = there
            .iter()
            .filter_map(|name| name.to_str()?.strip_suffix(".age"));
        if !there.any(|name| typed.lists.iter().any(|list| list == name)) {
            // They go at the end, and then the journal's own opens everything.
            return Ok(own);
        }
        let sealed = unhex_all(&typed.sealed).ok_or(WorkError::NeedsKey)?;
        let theirs = own.unlock(&sealed).ok_or(WorkError::NeedsKey)?;
        debug_assert!(!theirs.expose_secret().is_empty());
        Ok(own.with_typed(theirs))
    }
}
