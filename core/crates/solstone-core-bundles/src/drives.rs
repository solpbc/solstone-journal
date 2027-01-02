// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner can pick from: the drives that are plugged in, and a first
//! look at what would be brought in.
//!
//! Both ask drives, and one that's failing doesn't answer. Whoever calls this
//! doesn't wait for it forever.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::What;
use crate::intake::{Intake, given, have, is_drive};
use crate::list::Source;
use crate::place::{DriveKind, Whose};
use crate::typed::Archive;
use crate::walk::Walk;
use crate::workspace::{Done, WorkError, Workspace};

/// A drive that's plugged in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShownDrive {
    /// Where it is. Not for showing.
    #[serde(skip)]
    pub folder: PathBuf,
    /// See [`crate::Disks::volume`]. Not for showing either.
    #[serde(skip)]
    pub volume: Option<String>,
    pub name: String,
    pub size: u64,
    pub free: u64,
    /// None when the computer can't tell, and then the owner can.
    pub kind: Option<DriveKind>,
    /// Why it can't be a place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<NoPlace>,
    /// Something can be brought in from it.
    #[serde(skip)]
    pub opens: bool,
    /// The place that's on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// What's on it is from another journal, or needs a key to be typed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive: Option<Archive>,
    /// An archive is already where a place on it would begin. Not for showing.
    #[serde(skip)]
    pub goes_on: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoPlace {
    JournalsOwn,
    /// Which disk it's on can't be told.
    CantTell,
    /// It has a folder like ours, and there's no archive in it.
    NotOurs,
    CantWrite,
    /// It has an archive that isn't this journal's, and this one saves to another
    /// drive already.
    OneDrive,
}

/// What somebody is about to bring in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Looked {
    /// Where it really is, and the volume that each is on. Not for showing.
    #[serde(skip)]
    pub paths: Vec<PathBuf>,
    #[serde(skip)]
    pub volumes: Vec<Option<String>>,
    /// What it's called when the owner gives it no name.
    pub name: String,
    pub what: Looks,
    pub files: u64,
    pub bytes: u64,
    /// The time was up, and there's more.
    pub more: bool,
    /// Each numbered export, and the parts of it that are here.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub parts: BTreeMap<String, Vec<u32>>,
    /// The parts between those that aren't.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Looks {
    Drive,
    Folder,
    #[default]
    Files,
}

enum On {
    Nothing,
    /// The one of this journal with that id, and whether it's in no other
    /// folder there.
    Place(String, bool),
    /// Another journal's, or one that this journal had. And whether another
    /// drive is in use.
    Archive(Archive, bool),
}

impl Workspace<'_> {
    /// The folders that drives are mounted on, and nothing that somebody
    /// wouldn't call a drive. No drive is asked for this.
    pub fn drives(&self) -> Vec<PathBuf> {
        let mut volumes = self.disks.volumes();
        volumes.sort();
        volumes.dedup();
        volumes.retain(|volume| self.disks.is_drive(volume));
        volumes
    }

    /// Asks a drive about itself. None when there's nothing to say about it:
    /// it's gone, it isn't a folder, or it's a part of the journal's own disk
    /// that the journal isn't on.
    pub fn drive(&self, folder: &Path) -> Option<ShownDrive> {
        let folder = fs::canonicalize(folder).ok().filter(|at| at.is_dir())?;
        let share = self.disks.share(&folder, &self.journal);
        if share == Some(true) && !is_around(&folder, &self.journal) {
            return None;
        }
        let (mut archive, mut goes_on) = (None, false);
        let (refused, place) = match share {
            Some(true) => (Some(NoPlace::JournalsOwn), None),
            None => (Some(NoPlace::CantTell), None),
            Some(false) if !keeps_what_it_says(&folder) => (Some(NoPlace::CantTell), None),
            Some(false) => match self.what_is_on(&folder) {
                Ok(On::Place(place, is_right_there)) => {
                    goes_on = is_right_there;
                    (None, Some(place))
                }
                Ok(_) if is_read_only(&folder) => (Some(NoPlace::CantWrite), None),
                Ok(On::Nothing) => (None, None),
                Ok(On::Archive(there, is_one_more)) => {
                    (archive, goes_on) = (Some(there), true);
                    (is_one_more.then_some(NoPlace::OneDrive), None)
                }
                Err(_) => (Some(NoPlace::NotOurs), None),
            },
        };
        Some(ShownDrive {
            name: self.name_of(&folder),
            size: self.disks.size(&folder).ok()?,
            free: self.disks.free(&folder).ok()?,
            kind: self.disks.kind(&folder),
            volume: self.disks.volume(&folder),
            refused,
            opens: fs::read_dir(&folder).is_ok(),
            place,
            archive,
            goes_on,
            folder,
        })
    }

    /// What something is called, and that isn't always in the path of a drive.
    pub fn name_of(&self, path: &Path) -> String {
        self.disks.name(path).unwrap_or_else(|| {
            let name = path.file_name().unwrap_or(path.as_os_str());
            name.to_string_lossy().into_owned()
        })
    }

    /// What a place on this drive would begin with. An error when something else
    /// is where it would be.
    fn what_is_on(&self, folder: &Path) -> Done<On> {
        let places = self.places_on_record()?;
        if let Some(sealed) = self.sealed_on(folder)? {
            let mut used = places.iter().filter(|place| place.is_in_use()).peekable();
            let is_one_more = used.peek().is_some() && !used.any(|place| sealed.is_of(&place.id));
            return Ok(On::Archive(self.archive(&sealed)?, is_one_more));
        }
        let Some(secret) = self.secret_if_any()? else {
            return Ok(On::Nothing);
        };
        for place in places {
            let at = folder.join(place.inside.path());
            if matches!(self.whose(&place, &at, &secret), Ok(Whose::Ours(_))) {
                return Ok(On::Place(place.id, at == folder));
            }
        }
        // From a place that was let go of.
        match self.is_free(folder, &secret)? {
            true => Ok(On::Nothing),
            false => Err(WorkError::PlaceNotOurs),
        }
    }

    /// Whether a volume is one of ours that the owner said is lost. Its drive is
    /// asked.
    pub fn has_a_lost_place(&self, volume: &Path) -> Done<bool> {
        let mut places = self.places_on_record()?;
        places.retain(|place| place.lost.is_some());
        if places.is_empty() {
            return Ok(false);
        }
        let Some(secret) = self.secret_if_any()? else {
            return Ok(false);
        };
        Ok(places.iter().any(|place| {
            let at = volume.join(place.inside.path());
            matches!(self.whose(place, &at, &secret), Ok(Whose::Ours(_)))
        }))
    }

    /// Goes through the names and sizes of what's there, for as long as this.
    /// It opens nothing.
    pub fn look(&self, paths: &[PathBuf], most: Duration) -> Done<Looked> {
        let until = Instant::now() + most;
        let intake = self.look_at(paths)?;
        let skip = match intake.leaves_out_journal {
            true => vec![self.journal.clone()],
            false => Vec::new(),
        };
        let paths = given(&intake.source).to_vec();
        let mut looked = Looked {
            volumes: self.volumes_of(&paths),
            name: self.name_of(&paths[0]),
            paths,
            what: intake.looks(),
            files: 0,
            bytes: 0,
            more: false,
            parts: have(&intake.names),
            missing: Vec::new(),
        };
        let all = Walk::new(&intake.source, &skip).map_err(|_| WorkError::SourceNotThere)?;
        for found in all {
            if found.what == Some(What::File) {
                looked.files += 1;
                looked.bytes += found.size.unwrap_or(0);
            }
            if Instant::now() >= until {
                looked.more = true;
                break;
            }
        }
        looked.missing = intake.missing;
        Ok(looked)
    }
}

impl Intake {
    pub(crate) fn looks(&self) -> Looks {
        match &self.source {
            Source::Folder(folder) if is_drive(folder) => Looks::Drive,
            Source::Folder(_) => Looks::Folder,
            Source::Files(_) => Looks::Files,
        }
    }
}

/// Whether something is on the very volume that's mounted here.
fn is_around(folder: &Path, journal: &Path) -> bool {
    let same = solstone_core_journal_io::disk_space::same_filesystem_volume;
    same(folder, journal).unwrap_or(false)
}

/// Whether it's known what makes a file safe there.
pub(crate) fn keeps_what_it_says(_folder: &Path) -> bool {
    #[cfg(windows)]
    return solstone_core_journal_io::windows_volume(_folder).is_ok_and(|on| {
        let known = ["NTFS", "exFAT", "FAT32", "FAT"];
        known.contains(&&*on.file_system)
    });
    #[cfg(not(windows))]
    true
}

fn is_read_only(folder: &Path) -> bool {
    #[cfg(unix)]
    {
        use rustix::fs::{Access, StatVfsMountFlags, access, statvfs};
        let is_mounted_so =
            statvfs(folder).is_ok_and(|on| on.f_flag.contains(StatVfsMountFlags::RDONLY));
        is_mounted_so || access(folder, Access::WRITE_OK).is_err()
    }
    // A folder can be marked so, and that means something else there.
    #[cfg(windows)]
    return !crate::disk::can_write(folder)
        || solstone_core_journal_io::windows_volume(folder).is_ok_and(|on| on.is_read_only);
    #[cfg(not(any(unix, windows)))]
    fs::metadata(folder).is_ok_and(|metadata| metadata.permissions().readonly())
}
