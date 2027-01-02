// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner asked for, from the moment they said it until the records
//! have it. Whoever writes one down doesn't wait for anything, and whoever does
//! them goes through them in order.
//!
//! None of them is a long piece of work. Each only changes what the records
//! say, so one that's done twice is the same as once, and it's removed after
//! that. What follows from the records is [`crate::Records::next`]'s to say.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use solstone_core_journal_io::is_publication_candidate_name;

use crate::disk;
use crate::out::OutAsked;
use crate::place::DriveKind;
use crate::typed::Typed;
use crate::workspace::{
    Done, Handed, WorkError, Workspace, create_private, is_for_now, is_id, new_id, read_if_there,
    read_json, stored, write_private_json,
};

const ASKS: &str = "asks";
const ENDED: &str = "ended";
/// What [`Ended`] is about when it's a new place.
const PLACE: &str = "place";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "snake_case")]
pub enum Ask {
    /// See [`Workspace::take_on`].
    TakeOn(Handed),
    /// See [`Workspace::go_on`].
    GoOn {
        bundle: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        without: Option<String>,
    },
    /// See [`Workspace::clear`].
    Stop {
        bundle: String,
    },
    /// See [`Workspace::unlock`]. What's sealed is from
    /// [`Workspace::seal_password`].
    Unlock {
        bundle: String,
        save: bool,
        sealed: String,
    },
    /// See [`Workspace::remove_password`].
    RemovePassword {
        bundle: String,
    },
    /// A drive to save to.
    Place {
        #[serde(with = "stored::one")]
        folder: PathBuf,
        kind: DriveKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        volume: Option<String>,
        /// Which try this is, for [`Ended`].
        number: u64,
        /// From [`Workspace::typed`]. It goes with this, however that ends.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        typed: Option<Typed>,
        /// There was an archive on it when the owner picked it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        joins: bool,
    },
    Check {
        place: String,
    },
    StopCheck {
        place: String,
    },
    /// See [`Workspace::lose_place`].
    Lost {
        place: String,
        at: String,
    },
    /// See [`Workspace::try_place_again`].
    TryPlaceAgain {
        place: String,
    },
    /// See [`Workspace::turn_off`].
    Off,
    /// A file to bring into the journal.
    Import {
        bundle: String,
        file: u64,
    },
    /// Moves a saved bundle to the Trash, as the item with this id. `from` is
    /// for the record of what was removed, and nobody reads it here.
    Remove {
        bundle: String,
        item: String,
        #[serde(default)]
        from: serde_json::Value,
    },
    /// See [`Workspace::take_out`].
    TakeOut(OutAsked),
    /// See [`Workspace::stop_out`].
    StopOut {
        id: String,
    },
    /// See [`Workspace::finish_out`].
    FinishOut {
        id: String,
    },
    /// See [`Workspace::try_out_again`].
    TryOutAgain {
        id: String,
    },
    /// See [`Workspace::forget_out`].
    ForgetOut {
        id: String,
    },
}

/// One that's written down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub ask: Ask,
    file: String,
}

/// How something ended that isn't in any record: an ask that couldn't be done,
/// or a try to add a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ended {
    /// What was asked for, as [`Ask`] has it.
    pub ask: String,
    pub at: String,
    /// None when it was done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u64>,
    /// The place that was added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The file that was to be brought in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<u64>,
    /// The bundle that's still there, when this was to take its place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
    /// What was to be taken out. Nothing else has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<Box<OutAsked>>,
}

impl Asked {
    /// Which one this is, and no other.
    pub fn name(&self) -> &str {
        &self.file
    }
}

impl Ask {
    fn name(&self) -> &'static str {
        match self {
            Self::TakeOn(_) => "take_on",
            Self::GoOn { .. } => "go_on",
            Self::Stop { .. } => "stop",
            Self::Unlock { .. } => "unlock",
            Self::RemovePassword { .. } => "remove_password",
            Self::Place { .. } => "place",
            Self::Check { .. } => "check",
            Self::StopCheck { .. } => "stop_check",
            Self::Lost { .. } => "lost",
            Self::TryPlaceAgain { .. } => "try_place_again",
            Self::Off => "off",
            Self::Import { .. } => "import",
            Self::Remove { .. } => "remove",
            Self::TakeOut(_) => "take_out",
            Self::StopOut { .. } => "stop_out",
            Self::FinishOut { .. } => "finish_out",
            Self::TryOutAgain { .. } => "try_out_again",
            Self::ForgetOut { .. } => "forget_out",
        }
    }

    /// What an [`Ended`] of this is found under.
    fn about(&self) -> &str {
        match self {
            Self::TakeOn(handed) => &handed.id,
            Self::GoOn { bundle, .. }
            | Self::Stop { bundle }
            | Self::Unlock { bundle, .. }
            | Self::RemovePassword { bundle }
            | Self::Import { bundle, .. }
            | Self::Remove { bundle, .. } => bundle,
            Self::TakeOut(asked) => &asked.id,
            Self::StopOut { id }
            | Self::FinishOut { id }
            | Self::TryOutAgain { id }
            | Self::ForgetOut { id } => id,
            Self::Check { place }
            | Self::StopCheck { place }
            | Self::Lost { place, .. }
            | Self::TryPlaceAgain { place } => place,
            Self::Place { .. } | Self::Off => PLACE,
        }
    }
}

impl Workspace<'_> {
    /// Writes down what the owner asked for. It's there even after a power cut.
    /// Nobody else may be writing one at that moment.
    pub fn ask(&self, ask: &Ask) -> Done<()> {
        self.not_through_a_link()?;
        let folder = self.folder.join(ASKS);
        create_private(&folder)?;
        for entry in fs::read_dir(&folder)? {
            let name = entry?.file_name();
            if is_publication_candidate_name(&name) {
                // It was cut off, and can have what somebody typed in it.
                disk::remove(&folder.join(name))?;
            }
        }
        // The clock can be set back, and only the ones that are there now are
        // before or after this one.
        let last = self.asked()?.pop();
        let last = last.and_then(|(number, _)| number.checked_add(1));
        let file = format!("{:020}-{}.json", last.unwrap_or(1), new_id()?);
        write_private_json(&folder.join(file), ask)?;
        Ok(disk::sync_folder(&folder)?)
    }

    /// Their numbers and files, in order.
    fn asked(&self) -> io::Result<Vec<(u64, String)>> {
        let entries = match fs::read_dir(self.folder.join(ASKS)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries?,
        };
        let mut all = Vec::new();
        for entry in entries {
            let name = entry?.file_name();
            let name = name.to_str().unwrap_or_default();
            let number = name.strip_suffix(".json").and_then(|name| {
                let (number, id) = name.split_once('-')?;
                is_id(id).then(|| number.parse().ok())?
            });
            all.extend(number.map(|number| (number, name.to_owned())));
        }
        all.sort();
        Ok(all)
    }

    /// Everything that wasn't done yet, in order. One that makes no sense here
    /// is from another version. It stays for that, and nothing is done about it.
    /// So does one that can't be read, and it keeps nothing else waiting.
    pub fn asks(&self) -> Done<Vec<Asked>> {
        let mut asks = Vec::new();
        for (_, file) in self.asked()? {
            let path = self.folder.join(ASKS).join(&file);
            match read_if_there(&path) {
                Ok(ask) => asks.extend(ask.map(|ask| Asked { ask, file })),
                Err(error) if is_for_now(&error) => return Err(error.into()),
                Err(_) => {}
            }
        }
        Ok(asks)
    }

    /// It's in the records now, with the place when one was added. Or it
    /// couldn't be done, and this is why.
    pub fn is_done(&self, asked: &Asked, how: Result<Option<String>, String>) -> Done<()> {
        let (place, code) = match how {
            Ok(place) => (place, None),
            Err(code) => (None, Some(code)),
        };
        if code.is_some() || matches!(asked.ask, Ask::Place { .. }) {
            let said = self.how_it_ended(&asked.ask, code, place);
            if matches!(asked.ask, Ask::Place { typed: Some(_), .. }) {
                // It goes, also when nobody can say how this ended.
                self.forget(asked)?;
            }
            said?;
        } else if is_id(asked.ask.about()) {
            // What went wrong before that is over.
            self.seen(asked.ask.about())?;
            if let Ask::TakeOn(Handed {
                replaces: Some(old),
                ..
            }) = &asked.ask
            {
                self.seen(old)?;
            }
        }
        self.forget(asked)
    }

    fn forget(&self, asked: &Asked) -> Done<()> {
        let folder = self.folder.join(ASKS);
        disk::remove(&folder.join(&asked.file))?;
        Ok(disk::sync_folder(&folder)?)
    }

    /// This is why it couldn't be done. The records don't say.
    pub fn couldnt(&self, ask: &Ask, code: String) -> Done<()> {
        self.how_it_ended(ask, Some(code), None)
    }

    fn how_it_ended(&self, ask: &Ask, code: Option<String>, place: Option<String>) -> Done<()> {
        let folder = self.folder.join(ASKS).join(ENDED);
        create_private(&folder)?;
        let mut ended = Ended {
            ask: ask.name().to_owned(),
            at: jiff::Timestamp::now().to_string(),
            code,
            number: match ask {
                Ask::Place { number, .. } => Some(*number),
                _ => None,
            },
            place,
            file: match ask {
                Ask::Import { file, .. } => Some(*file),
                _ => None,
            },
            instead: None,
            out: match ask {
                Ask::TakeOut(asked) => Some(Box::new(asked.clone())),
                _ => None,
            },
        };
        if let Ask::TakeOn(Handed {
            replaces: Some(old),
            ..
        }) = ask
            && is_id(old)
            && self.show(old).is_ok()
        {
            write_private_json(&folder.join(old).with_extension("json"), &ended)?;
            ended.instead = Some(old.clone());
        }
        write_private_json(&folder.join(ask.about()).with_extension("json"), &ended)
    }

    /// How the last thing ended that was asked about a bundle, until somebody
    /// has seen it.
    pub fn ended(&self, bundle: &str) -> Option<Ended> {
        is_id(bundle).then(|| self.read_ended(bundle))?
    }

    /// All of those, by bundle.
    pub fn all_ended(&self) -> Done<BTreeMap<String, Ended>> {
        let entries = match fs::read_dir(self.folder.join(ASKS).join(ENDED)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            entries => entries?,
        };
        let mut all = BTreeMap::new();
        for entry in entries {
            let name = entry?.file_name();
            let id = name.to_str().and_then(|name| name.strip_suffix(".json"));
            let id = id.filter(|id| is_id(id));
            all.extend(id.and_then(|id| Some((id.to_owned(), self.read_ended(id)?))));
        }
        Ok(all)
    }

    /// How the last try to add a place ended.
    pub fn place_ended(&self) -> Option<Ended> {
        self.read_ended(PLACE)
    }

    fn read_ended(&self, about: &str) -> Option<Ended> {
        let folder = self.folder.join(ASKS).join(ENDED);
        read_json(&folder.join(about).with_extension("json"))
    }

    /// Somebody has seen it.
    pub fn seen(&self, bundle: &str) -> Done<()> {
        if !is_id(bundle) {
            return Err(WorkError::NoSuchBundle);
        }
        let folder = self.folder.join(ASKS).join(ENDED);
        disk::remove(&folder.join(bundle).with_extension("json"))?;
        Ok(())
    }
}
