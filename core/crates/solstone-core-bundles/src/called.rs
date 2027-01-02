// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What bundles are called by now. What's saved with one has the name it came in
//! with, and a later one is only in the journal. So that somebody who has nothing
//! but the drive finds their way around, a drive has one small file with those.
//!
//! It's sealed like the passwords: the recovery key opens it, and it has nothing
//! but ids and names. Nothing needs it, and nothing goes wrong without it.

use std::collections::BTreeMap;
use std::io;

use age::secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

use crate::batch::About;
use crate::meter::hex;
use crate::place::{Drive, Place};
use crate::seal::Secret;
use crate::workspace::{Workspace, is_id, isnt_there, read_json};

/// The longest file that's read.
pub(crate) const LONGEST: u64 = 16 << 20;
/// As long as one can be in the journal.
const LONGEST_NAME: usize = 200;

/// By id.
type Names = BTreeMap<String, String>;

/// The part of the owner's words that this is about.
#[derive(Default, Deserialize)]
struct Words {
    #[serde(default)]
    bundles: BTreeMap<String, Word>,
}

#[derive(Deserialize)]
struct Word {
    #[serde(default)]
    name: Option<String>,
}

/// Anyone can have written it, and it ends up on a screen and in a folder's name.
fn is_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= LONGEST_NAME
        && !name.chars().any(char::is_control)
}

/// A line for each, so that it's of use to somebody who opens it by hand.
fn text_of(names: &Names) -> SecretString {
    let lines = names.iter().map(|(id, name)| format!("{id} {name}\n"));
    lines.collect::<String>().into()
}

/// Enough to tell whether one is another one by now.
fn prints_of(names: &Names) -> BTreeMap<String, String> {
    let print = |name: &String| hex(&Sha256::digest(name)[..8]);
    let names = names.iter();
    names.map(|(id, name)| (id.clone(), print(name))).collect()
}

/// None when it isn't whole, or for another recovery key. With the print of the
/// one it's for.
pub(crate) fn names_in(secret: &Secret, sealed: &[u8]) -> Option<(Names, String)> {
    let (text, print) = secret.opened(sealed)?;
    let lines = text.expose_secret().lines();
    let names = lines
        .filter_map(|line| line.split_once(' '))
        .filter(|(id, name)| is_id(id) && is_name(name))
        .map(|(id, name)| (id.to_owned(), name.to_owned()));
    Some((names.collect(), print))
}

impl Workspace<'_> {
    /// What the journal calls the bundles that a drive has, when that's not what
    /// they came in as.
    fn names_for(&self, place: &Place) -> Names {
        let has = |id: &String| {
            let is_held = place.holds.contains_key(id) || place.when_erased.contains_key(id);
            // One on its way can still be stopped, and then it was never here.
            let is_on_way = !self.is_finished(id) && !isnt_there(&self.folder.join(id));
            is_held && !is_on_way && !self.is_erased(id)
        };
        let words: Words = self.owners_words().unwrap_or_default();
        // What it came in as is the last one that it had in another journal, and
        // the list on the drive can have the one before.
        let called = place.called.iter().filter(|id| has(id));
        let called = called.filter_map(|id| Some((id.clone(), self.name_in_journal(id)?)));
        let mut names: Names = called.filter(|(_, name)| is_name(name)).collect();
        let own = words.bundles.into_iter().filter(|(id, _)| has(id));
        names.extend(own.filter_map(|(id, word)| {
            let name = word.name.filter(|name| is_name(name))?;
            Some((id, name))
        }));
        names
    }

    /// What a bundle came in as.
    fn name_in_journal(&self, id: &str) -> Option<String> {
        let about = self.journal.join("bundles").join(id).join("bundle.json");
        let about: About = read_json(&about)?;
        Some(about.name().to_owned())
    }

    /// Whether the journal calls something else by now than when it was last
    /// written there. This asks no drive.
    pub(crate) fn has_new_names(&self, place: &Place) -> bool {
        place.named != prints_of(&self.names_for(place))
    }

    /// Has a drive have the names of now. Whatever goes wrong with it is for the
    /// next time.
    pub(crate) fn keep_names(&self, drive: &Drive<'_>, place: &mut Place, secret: &Secret) {
        // Nothing new is sealed there before the new key was typed in. It can
        // have changed since this began.
        if place.is_behind(&secret.print()) || self.is_still_the_key(secret).is_err() {
            return;
        }
        // One that can't be read now may be readable then.
        let Ok(there) = drive.names() else { return };
        let before = place.named.clone();
        let _ = self.put_names(drive, place, secret, there.as_deref());
        if place.named != before {
            let _ = self.save_place(place);
        }
    }

    /// The same, when what's there has to be for the recovery key of now. After
    /// this, no other one opens it. The place is for the caller to save.
    pub(crate) fn renew_names(
        &self,
        drive: &Drive<'_>,
        place: &mut Place,
        secret: &Secret,
    ) -> io::Result<()> {
        // It can have names that only the drive knows, so once isn't enough.
        let there = match drive.names().or_else(|_| drive.names()) {
            Err(error) if !drive.still_there() => return Err(error),
            // It's as good as damaged.
            Err(_) => Some(Vec::new()),
            there => there?,
        };
        self.put_names(drive, place, secret, there.as_deref())
    }

    /// It's fine when they can't be written, as long as nothing stays there that
    /// has to go.
    fn put_names(
        &self,
        drive: &Drive<'_>,
        place: &mut Place,
        secret: &Secret,
        there: Option<&[u8]>,
    ) -> io::Result<()> {
        let opened = there.and_then(|sealed| names_in(secret, sealed));
        let (before, print) = opened.unwrap_or_default();
        // A journal that was restored can know less than the drive does, or what
        // something was called before. So only what has a new name here since the
        // last time changes, and what's gone for good goes.
        let own = self.names_for(place);
        let now = prints_of(&own);
        let mut names = before.clone();
        let is_new = |id: &String| !before.contains_key(id) || place.named.get(id) != now.get(id);
        names.extend(own.into_iter().filter(|(id, _)| is_new(id)));
        names.retain(|id, _| !self.is_erased(id));
        let is_of_now = print == secret.print();
        if there.is_none() && names.is_empty() || is_of_now && names == before {
            // Another drive can have the same there, or nothing either.
            drive.is_it()?;
        } else if names.is_empty() {
            drive.remove_names()?;
        } else {
            let has_gone = before.keys().any(|id| !names.contains_key(id));
            let has_to_go = there.is_some() && (!is_of_now || has_gone);
            let sealed = secret.lock(&text_of(&names))?;
            if drive.put_names(&sealed).is_err() {
                // What's there stays, and is still newer than what this has.
                if has_to_go || before.is_empty() {
                    place.named.clear();
                }
                // That takes no room, and the rest is for the next time.
                return match has_to_go {
                    true => drive.remove_names(),
                    false => drive.is_it(),
                };
            }
        }
        place.named = now;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lines_with_an_id_and_a_name_count() {
        let secret = Secret::new(&"0123456789ABCDEFGHJKMNPQRSTVWXYZ".repeat(2));
        let (one, two) = ("0".repeat(32), "f".repeat(32));
        let long = "x".repeat(LONGEST_NAME + 1);
        let text = format!(
            "{one} two  words \n../{one} away\n{two}\n{two}  \n{two} a\tb\n{two} {long}\nx y\n\n"
        );
        let sealed = secret.lock(&text.into()).unwrap();
        let (names, print) = names_in(&secret, &sealed).unwrap();
        assert_eq!(names, Names::from([(one, "two  words ".to_owned())]));
        assert_eq!(print, secret.print());
        let again = secret.lock(&text_of(&names)).unwrap();
        assert_eq!(names_in(&secret, &again).unwrap().0, names);
        assert!(names_in(&secret, &sealed[..sealed.len() - 1]).is_none());
        assert!(names_in(&secret, &[]).is_none());
    }
}
