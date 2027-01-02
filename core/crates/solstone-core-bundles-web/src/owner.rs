// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner calls things, and what they say a drive is. It's a file of
//! its own, because the work in the background goes on at the same time and
//! writes the others.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use solstone_core_bundles::{DriveKind, Ended, KnownPlace, Looks, Workspace};

use crate::Archive;
use crate::answer::{Answer, No};
use crate::bundles::last;

/// Longer than anybody wants to read, and it keeps a list from being flooded.
const LONGEST: usize = 200;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct Owner {
    #[serde(default)]
    pub(crate) places: BTreeMap<String, OwnPlace>,
    #[serde(default)]
    pub(crate) bundles: BTreeMap<String, OwnBundle>,
    /// The last drive that was picked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) picked: Option<Picked>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OwnPlace {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) kind: Option<DriveKind>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct OwnBundle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    /// What it's called without one, for as long as no record says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) looked: Option<String>,
    /// What it was when it was handed over, for as long as no record says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<Looks>,
    /// When that was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) asked: Option<String>,
    /// The ones that were only on a lost drive or are damaged, when this is to
    /// take their place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) instead_of: Vec<String>,
}

/// A drive that was picked, by the number of the try.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Picked {
    pub(crate) number: u64,
    pub(crate) name: String,
    pub(crate) kind: DriveKind,
    pub(crate) folder: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) volume: Option<String>,
    /// It's a place now and has this name, or whatever the owner called it
    /// after that.
    #[serde(default)]
    pub(crate) settled: bool,
    /// It had an archive on it, and what's in that comes into the journal.
    #[serde(default)]
    pub(crate) joins: bool,
    /// The place that it was already, when that's tried again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) place: Option<String>,
}

impl Owner {
    pub(crate) fn of(workspace: &Workspace<'_>) -> Answer<Self> {
        let mut owner: Self = workspace.owners_words()?;
        owner.settle(workspace.place_ended().as_ref());
        Ok(owner)
    }

    /// The name and the kind that came with a pick are the place's once there
    /// is one, also when it had others before. The place has the kind itself.
    fn settle(&mut self, ended: Option<&Ended>) {
        let Some(picked) = self.picked.as_mut().filter(|picked| !picked.settled) else {
            return;
        };
        let ended = ended.filter(|ended| ended.number == Some(picked.number));
        if let Some(place) = ended.and_then(|ended| ended.place.as_ref()) {
            picked.settled = true;
            let own = OwnPlace {
                name: Some(picked.name.clone()),
                kind: None,
            };
            self.places.insert(place.clone(), own);
        }
    }

    pub(crate) fn kind(&self, place: &KnownPlace) -> DriveKind {
        let own = self.places.get(&place.id);
        own.and_then(|own| own.kind).unwrap_or(place.kind)
    }

    /// Without one of the owner's own, it's the drive's.
    pub(crate) fn place_name(&self, place: &KnownPlace) -> String {
        let own = self.places.get(&place.id);
        let own = own.and_then(|own| own.name.clone());
        own.unwrap_or_else(|| {
            let top = place.top.as_deref();
            top.map_or_else(String::new, last)
        })
    }

    /// The name that its owner gave it, or the one on record. Until there's a
    /// record, it's what it was called when it was handed over.
    pub(crate) fn bundle_name(&self, id: &str, recorded: &str) -> String {
        let Some(own) = self.bundles.get(id) else {
            return recorded.to_owned();
        };
        let recorded = Some(recorded).filter(|name| !name.is_empty());
        let name = own.name.as_deref().or(recorded);
        let name = name.or(own.looked.as_deref());
        name.unwrap_or_default().to_owned()
    }
}

impl Archive {
    /// Changes what the owner said, while nobody else does.
    pub(crate) fn owner_says<T>(&self, change: impl FnOnce(&mut Owner) -> T) -> Answer<T> {
        let _writing = self.writing();
        self.says(change)
    }

    /// Writes down the next try with a drive, and gives its number. For whoever
    /// is writing already.
    pub(crate) fn picks(&self, pick: impl FnOnce(u64) -> Picked) -> Answer<u64> {
        self.says(|owner| {
            let number = owner.picked.as_ref().map_or(1, |picked| picked.number + 1);
            owner.picked = Some(pick(number));
            number
        })
    }

    /// The same for whoever is writing already.
    pub(crate) fn says<T>(&self, change: impl FnOnce(&mut Owner) -> T) -> Answer<T> {
        let workspace = self.workspace();
        let mut owner = Owner::of(&workspace)?;
        let done = change(&mut owner);
        // What was removed for good takes its name along.
        owner.bundles.retain(|id, _| !workspace.is_erased(id));
        workspace.keep_owners_words(&owner)?;
        Ok(done)
    }
}

/// A name as the owner typed it, on one line and not too long.
pub(crate) fn name(said: &str) -> Answer<String> {
    let name = said.split_whitespace().collect::<Vec<_>>().join(" ");
    match name.is_empty() || name.chars().count() > LONGEST || name.chars().any(char::is_control) {
        true => Err(No::wrong()),
        false => Ok(name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A drive that's picked again is called what it was called then, and the
    /// owner can still call it something else after that.
    #[test]
    fn the_last_pick_names_it() {
        let pick = |number, name: &str| {
            Some(Picked {
                number,
                name: name.to_owned(),
                kind: DriveKind::External,
                folder: "/drives/a".into(),
                volume: None,
                settled: false,
                joins: false,
                place: None,
            })
        };
        let ended = |number| Ended {
            ask: "place".to_owned(),
            at: String::new(),
            code: None,
            number: Some(number),
            place: Some("p".to_owned()),
            file: None,
            instead: None,
            out: None,
        };
        let mut owner = Owner {
            picked: pick(1, "blue"),
            ..Owner::default()
        };
        owner.settle(Some(&ended(1)));
        assert_eq!(owner.places["p"].name.as_deref(), Some("blue"));
        owner.places.get_mut("p").unwrap().name = Some("shelf".to_owned());
        owner.settle(Some(&ended(1)));
        assert_eq!(owner.places["p"].name.as_deref(), Some("shelf"));
        owner.picked = pick(2, "red");
        owner.settle(Some(&ended(1)));
        assert_eq!(owner.places["p"].name.as_deref(), Some("shelf"));
        owner.settle(Some(&ended(2)));
        assert_eq!(owner.places["p"].name.as_deref(), Some("red"));
    }

    #[test]
    fn what_can_be_a_name() {
        assert_eq!(name("  the blue\n drive ").unwrap(), "the blue drive");
        assert!(name(" \t").is_err());
        assert!(name("a\u{7}b").is_err());
        assert!(name(&"é".repeat(LONGEST)).is_ok());
        assert!(name(&"é".repeat(LONGEST + 1)).is_err());
    }
}
