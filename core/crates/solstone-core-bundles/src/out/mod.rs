// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Takes things out of Archive again: one file, one bundle, or everything, into
//! a folder that the owner picked.
//!
//! Everything goes into one folder of ours there, and gets its name when all of
//! it is there. So nobody takes half of it for all of it. What came out is
//! written down one piece at a time, after the disk said that it's safe, and
//! whatever isn't on record is done again, to the same place.
//!
//! Nothing here changes anything in Archive.

mod log;
mod names;
mod run;
mod source;
mod target;

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub use self::log::NotOut;
use self::names::Takes;
pub(crate) use self::names::within;
pub(crate) use self::run::rename as rename_new;
pub use self::run::{Told, Words};
pub(crate) use self::source::{MOST_BAD, Open};
use crate::batch::FIRST;
use crate::disk;
use crate::entry::{Entry, What};
use crate::next::OnWayOut;
use crate::place::nearest;
use crate::saved::{Held, Piece, lines};
use crate::walk::Identity;
use crate::workspace::{
    Done, Since, StoredPath, WorkError, Workspace, create_private, is_folder, is_id, read_if_there,
    stored, write_private_json,
};

const VERSION: u32 = 1;
const FOLDER: &str = "out";
const COMING: &str = ".coming_";
/// What stays free on the journal's disk, beyond what it keeps for itself.
const SPARE: u64 = 1 << 30;

/// What's taken out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum TakeOut {
    /// By its number in the bundle's list.
    File {
        bundle: String,
        file: u64,
    },
    Bundle {
        bundle: String,
    },
    /// Everything that was only on a lost place.
    Lost {
        place: String,
    },
    Everything,
}

impl TakeOut {
    /// Whether each bundle has a folder of its own.
    fn is_many(&self) -> bool {
        matches!(self, Self::Lost { .. } | Self::Everything)
    }
}

/// Why a bundle isn't among the ones that come out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Behind {
    /// Not all of it is saved yet.
    OnItsWay,
    /// What the journal knows of it is damaged.
    Damaged,
    /// It's on a drive that came from another journal, and the list of what's in
    /// it isn't whole there.
    NoList,
    OnlyOnLost,
    InTrash,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotIn {
    pub name: String,
    pub why: Behind,
    /// The lost place's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
}

/// A folder that things go to, as it was when the owner picked it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    #[serde(with = "stored::one")]
    pub folder: PathBuf,
    /// As [`crate::Disks::volume`] has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
    /// What it's mounted on. Without its drive, an empty folder can be there.
    #[serde(with = "stored::one")]
    pub mount: PathBuf,
}

/// For [`Workspace::take_out`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutAsked {
    /// From [`crate::new_id`].
    pub id: String,
    #[serde(flatten)]
    pub what: TakeOut,
    pub to: Goal,
    /// What the folder is called that comes out. A file has its own name.
    pub name: String,
    /// The bundles that it's about, and what they're called.
    pub bundles: Vec<(String, String)>,
    #[serde(default)]
    pub not_in: Vec<NotIn>,
    pub at: String,
    /// What the owner reads. The text in the folder is in that language.
    #[serde(default)]
    pub locale: String,
}

/// How many files, and how large they are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub files: u64,
    pub bytes: u64,
}

impl Tally {
    fn add(&mut self, bytes: u64) {
        self.files += 1;
        self.bytes += bytes;
    }
}

/// What didn't come out, by what it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Missing {
    pub files: u64,
    pub folders: u64,
    pub links: u64,
}

impl Missing {
    pub fn all(&self) -> u64 {
        self.files + self.folders + self.links
    }

    fn add(&mut self, what: What) {
        match what {
            What::Folder => self.folders += 1,
            What::Link => self.links += 1,
            What::File | What::HardLink | What::Special => self.files += 1,
        }
    }
}

/// One of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingOne {
    /// What its bundle is called, when it's about more than one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle: Option<String>,
    pub path: String,
    pub what: What,
    pub why: NotOut,
}

/// Something that came out under another name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenamedOne {
    /// The same. A bundle itself has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle: Option<String>,
    pub path: String,
    /// What it's called now, without the folder it's in.
    pub now: String,
}

/// How it is with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "waits", rename_all = "snake_case")]
pub enum OutRest {
    /// It goes on by itself.
    GoesOn,
    Waits(OutWait),
    Done,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", rename_all = "snake_case")]
pub enum OutWait {
    /// None of the places that have it is there.
    PlaceGone {
        place: String,
    },
    /// The recovery key doesn't open what's there.
    PlaceLocked,
    TargetGone,
    TargetFull {
        free_up: u64,
    },
    /// The same for the journal's own disk, with what it keeps for itself.
    NoRoom {
        free_up: u64,
    },
    Failed {
        code: String,
    },
}

/// What's next. Every one of them can be begun again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Phase {
    Begin,
    Take,
    Name,
    Clear { stopped: bool },
}

/// One of the bundles it's about.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct One {
    id: String,
    name: String,
    of: Tally,
    done: Tally,
    /// Every one of its pieces was seen to.
    taken: bool,
    /// Something wasn't where it was put, and was taken out again. That's done
    /// once.
    looked: bool,
    ended: bool,
    /// It was ended before all of its pieces were seen to.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    cut: bool,
    /// Its drive had no whole list of it, so what isn't saved was lost there, or
    /// when its save was cut off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    no_list: bool,
}

impl One {
    fn came(&self) -> bool {
        self.ended && !self.cut && self.done.files > 0
    }
}

/// The one file that it's about.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Only {
    /// Which one it is in each of its pieces.
    held: u32,
    /// From the outside in. The last one is the file itself.
    chain: Vec<Entry>,
}

impl Only {
    /// Whether it's in a file, and that one has to come out first.
    fn is_in_file(&self) -> bool {
        self.chain.len() > 1
    }
}

/// `job.json`
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Job {
    version: u32,
    asked: OutAsked,
    bundles: Vec<One>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    only: Option<Only>,
    /// What our folder is called, from before it's made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    part: Option<StoredPath>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    takes: Option<Takes>,
    phase: Phase,
    #[serde(flatten)]
    rest: OutRest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    since: Option<Since>,
    /// The owner goes on with what there is, and this is why there's no more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    early: Option<NotOut>,
    /// They want it again when our folder is gone.
    #[serde(default)]
    afresh: bool,
    /// What came out is called this, from before it has that name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    called: Option<StoredPath>,
    missing: Missing,
    renamed: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ended: Option<String>,
    /// Our folder is still there, because its disk wasn't.
    #[serde(default)]
    left: bool,
    /// The disk that it goes to was there when it began to wait for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    was_there: bool,
}

impl Job {
    fn part(&self) -> Option<OsString> {
        self.part.as_ref().map(|part| part.path().into_os_string())
    }
}

/// How one of them is, for showing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Out {
    pub asked: OutAsked,
    pub rest: OutRest,
    /// Somebody works on it right now.
    pub now: bool,
    pub since: Option<Since>,
    pub of: Tally,
    pub done: Tally,
    pub missing: Missing,
    pub renamed: u64,
    /// What it's called there, once it is.
    pub called: Option<String>,
    /// What our folder is called, for as long as it's there.
    pub part: Option<String>,
    pub ended: Option<String>,
    /// The bundles that came out, as much of them as could be read. One that
    /// was ended early isn't in here.
    pub came: Vec<String>,
    /// It waits for where it goes, and that disk is there. So a folder on it
    /// was gone, and it's for the owner to put that back and try again.
    pub is_target_there: bool,
    /// The drive had no whole list of a bundle in it, so nobody knows whether
    /// what came out is all there was.
    pub no_list: bool,
    pub(crate) is_clearing: bool,
}

impl Out {
    /// Whether nothing more happens with it.
    pub fn is_over(&self) -> bool {
        matches!(self.rest, OutRest::Done | OutRest::Stopped)
    }
}

/// Why nothing can go to a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoGoal {
    NotThere,
    InJournal,
    /// It's our own folder on a drive.
    InArchive,
    CannotWrite,
}

/// How many files there are to take out of a bundle, and never were.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ToTakeOut {
    pub tally: Tally,
    /// What the file is in comes out first, and goes again. It needs this much
    /// room too.
    pub around: u64,
    pub never_saved: Missing,
}

impl Workspace<'_> {
    /// The folder as it is now, to know it again.
    pub fn goal(&self, folder: &Path) -> Goal {
        let mounts = self.disks.mounts();
        Goal {
            folder: folder.to_path_buf(),
            volume: self.disks.volume(folder),
            mount: nearest(&mounts, folder).cloned().unwrap_or_default(),
        }
    }

    /// Whether the owner can have things put there. It has to be where it really
    /// is, without any links.
    pub fn can_go_to(&self, folder: &Path) -> Result<Goal, NoGoal> {
        if !folder.is_absolute() || !is_folder(folder) {
            return Err(NoGoal::NotThere);
        }
        // A name can be written in more than one way, and a link leads elsewhere.
        let real = fs::canonicalize(folder).map_err(|_| NoGoal::NotThere)?;
        let is_in = |around: &Path| Identity::of(around).is_ok_and(|it| it.holds(&real));
        if is_in(&self.journal) {
            return Err(NoGoal::InJournal);
        }
        let places = self.places_on_record().unwrap_or_default();
        let mounts = self.disks.mounts();
        let is_in_place = |ours: &Path| {
            // No other drive is asked. One that's failing doesn't answer.
            let is_on_it = nearest(&mounts, ours) == nearest(&mounts, &real);
            real.starts_with(ours) || is_on_it && is_in(ours)
        };
        if places
            .iter()
            .any(|place| is_in_place(&place.folder.path().join(crate::place::FOLDER)))
        {
            return Err(NoGoal::InArchive);
        }
        #[cfg(unix)]
        {
            use rustix::fs::{Access, access};
            if access(folder, Access::WRITE_OK | Access::EXEC_OK).is_err() {
                return Err(NoGoal::CannotWrite);
            }
        }
        #[cfg(windows)]
        if !crate::disk::can_write(folder) {
            return Err(NoGoal::CannotWrite);
        }
        Ok(self.goal(folder))
    }

    /// How much can still go to a folder. On its own disk, the journal keeps
    /// some of that for itself.
    pub fn room_for_out(&self, folder: &Path) -> Done<u64> {
        let free = self.disks.free(folder)?;
        if !self.is_on_journals_disk(folder) {
            return Ok(free);
        }
        let spare = u64::try_from(self.room.spare()?).unwrap_or(0);
        Ok(free.min(spare.saturating_sub(SPARE)))
    }

    fn is_on_journals_disk(&self, folder: &Path) -> bool {
        let size = |folder: &Path| self.disks.size(folder).ok();
        self.disks.share(folder, &self.journal) != Some(false)
            && size(folder).is_some_and(|there| size(&self.journal) == Some(there))
    }

    fn is_goal(&self, goal: &Goal) -> bool {
        let is_it = || {
            let now = self.goal(&goal.folder);
            (now.mount == goal.mount && is_folder(&goal.folder)).then_some(now.volume)
        };
        let now = match is_it() {
            // One that was only just plugged in says it a moment later.
            Some(None) if goal.volume.is_some() => {
                self.disks.settle();
                is_it()
            }
            now => now,
        };
        now.is_some_and(|volume| goal.volume.is_none() || volume == goal.volume)
    }

    /// For one file of a bundle, or for all of it.
    pub fn to_take_out(&self, bundle: &str, file: Option<u64>) -> Done<ToTakeOut> {
        let mut to = ToTakeOut::default();
        if let Some(file) = file {
            let sought = self.seek(bundle, &[file].into())?.remove(&file);
            let chain = sought.ok_or(WorkError::NoSuchFile)?.into_chain();
            let size = |entry: &Entry| entry.size.unwrap_or(0);
            to.tally.add(chain.last().map_or(0, size));
            to.around = chain.first().filter(|_| chain.len() > 1).map_or(0, size);
            return Ok(to);
        }
        self.each(bundle, &mut |content| {
            let entry = &content.entry;
            match (entry.parent, content.not_saved, entry.what) {
                (None, true, what) => to.never_saved.add(what),
                (None, false, What::File) => to.tally.add(entry.size.unwrap_or(0)),
                _ => {}
            }
        })?;
        Ok(to)
    }

    /// Takes something out as soon as it can be done. Asked for twice with one
    /// id, it's the same.
    pub fn take_out(&self, asked: &OutAsked) -> Done<()> {
        if !is_id(&asked.id) {
            return Err(WorkError::NoSuchBundle);
        }
        let _lease = self.lease()?;
        let all = self.folder.join(FOLDER);
        let (coming, to) = (all.join([COMING, &asked.id].concat()), all.join(&asked.id));
        if is_folder(&to) {
            return Ok(());
        }
        create_private(&all)?;
        if is_folder(&coming) {
            self.remove(&coming)?;
        }
        create_private(&coming)?;
        let mut job = Job {
            version: VERSION,
            asked: asked.clone(),
            bundles: Vec::new(),
            only: None,
            part: None,
            takes: None,
            phase: Phase::Begin,
            rest: OutRest::GoesOn,
            since: None,
            early: None,
            afresh: false,
            called: None,
            missing: Missing::default(),
            renamed: 0,
            ended: None,
            left: false,
            was_there: false,
        };
        for (id, name) in &asked.bundles {
            let folder = coming.join((job.bundles.len() + 1).to_string());
            create_private(&folder)?;
            let of = match &asked.what {
                TakeOut::File { file, .. } => {
                    let (only, size) = self.only(id, *file, &folder.join("pieces"))?;
                    job.only = Some(only);
                    Ok(Tally {
                        files: 1,
                        bytes: size,
                    })
                }
                _ => self.copy_lists(id, &folder),
            };
            let behind = match &of {
                Err(_) if !self.is_finished(id) => Some(Behind::InTrash),
                Err(WorkError::Damaged) => Some(Behind::Damaged),
                _ => None,
            };
            if let Some(why) = behind.filter(|_| asked.what.is_many()) {
                job.asked.not_in.push(NotIn {
                    name: name.clone(),
                    why,
                    place: None,
                });
                continue;
            }
            let batch = self.batch(id, FIRST);
            job.bundles.push(One {
                id: id.clone(),
                name: name.clone(),
                of: of?,
                done: Tally::default(),
                taken: false,
                looked: false,
                ended: false,
                cut: false,
                no_list: batch.is_ok_and(|batch| batch.no_list.is_some()),
            });
        }
        write_private_json(&coming.join("job.json"), &job)?;
        disk::sync_folder(&coming)?;
        fs::rename(&coming, &to)?;
        Ok(disk::sync_folder(&all)?)
    }

    /// Its lists, as they are now. Nobody ever changes them, and the bundle can
    /// be removed before this is over.
    fn copy_lists(&self, bundle: &str, folder: &Path) -> Done<Tally> {
        // An empty folder would say that this was all there ever was.
        if self.batch(bundle, FIRST)?.is_only_a_name() {
            return Err(WorkError::Damaged);
        }
        // This looks at each line of it too.
        drop(self.open_pieces(bundle, FIRST)?);
        let from = self.batch_folder(bundle, FIRST);
        for name in ["pieces", "contents"] {
            let (from, to) = (from.join(name), folder.join(name));
            crate::disk::remove(&to)?;
            if fs::hard_link(&from, &to).is_err() {
                fs::copy(&from, &to)?;
                File::options().write(true).open(&to)?.sync_all()?;
            }
        }
        disk::sync_folder(folder)?;
        let (mut tally, mut parts) = (Tally::default(), HashSet::new());
        for piece in lines::<Piece>(&folder.join("pieces"))? {
            for held in piece.map_err(|_| WorkError::Damaged)?.holds {
                match &held.part {
                    Some(part) if parts.insert(part.number) => tally.add(held.size),
                    Some(_) => tally.bytes += held.size,
                    None if held.what == What::File => tally.add(held.size),
                    None => {}
                }
            }
        }
        Ok(tally)
    }

    /// Finds one file, and writes down the pieces that have it or what it's in.
    /// With that one's size.
    fn only(&self, bundle: &str, file: u64, to: &Path) -> Done<(Only, u64)> {
        let sought = self.seek(bundle, &[file].into())?.remove(&file);
        let chain = sought.ok_or(WorkError::NoSuchFile)?.into_chain();
        let outer = chain.first().ok_or(WorkError::NoSuchFile)?;
        // By its fingerprint, since two files can have had the same name. Any
        // that's the same will do, and its own name is the better one.
        let own = outer.path.rsplit('/').next().unwrap_or_default();
        let is_it = |held: &Held| held.what == What::File && held.whole() == outer.sha256.as_ref();
        let (mut found, mut is_own) = (None, false);
        for (at, piece) in (0_usize..).zip(self.pieces_of(bundle, FIRST)?) {
            let piece = piece?;
            let holds = (0_u32..).zip(&piece.holds);
            for (held_at, held) in holds.filter(|(_, held)| is_it(held)) {
                let has_name = held.path.rsplit('/').next() == Some(own);
                if found.is_none() || has_name && !is_own {
                    let number = held.part.as_ref().map(|part| part.number);
                    (found, is_own) = (Some((at, held_at, number)), has_name);
                }
            }
        }
        let (found_at, held, number) = found.ok_or(WorkError::Damaged)?;
        let mut file = File::options().write(true).create_new(true).open(to)?;
        for (at, piece) in (0..).zip(self.pieces_of(bundle, FIRST)?) {
            let piece = piece?;
            let part = piece.holds.first().and_then(|held| held.part.as_ref());
            let is_wanted = match number {
                Some(number) => part.is_some_and(|part| part.number == number),
                None => at == found_at,
            };
            if is_wanted {
                let mut line = serde_json::to_vec(&piece).map_err(io::Error::from)?;
                line.push(b'\n');
                file.write_all(&line)?;
            }
        }
        file.sync_all()?;
        let size = chain.last().and_then(|file| file.size).unwrap_or(0);
        Ok((Only { held, chain }, size))
    }

    fn out_folder(&self, id: &str) -> Done<PathBuf> {
        let folder = self.folder.join(FOLDER).join(id);
        match is_id(id) && is_folder(&folder) {
            true => Ok(folder),
            false => Err(WorkError::NoSuchBundle),
        }
    }

    fn out_job(&self, id: &str) -> Done<Job> {
        let job = read_if_there(&self.out_folder(id)?.join("job.json"))?;
        let job: Job = job.ok_or(WorkError::Damaged)?;
        match job.version == VERSION {
            true => Ok(job),
            false => Err(WorkError::Damaged),
        }
    }

    fn save_out(&self, job: &Job) -> Done<()> {
        let folder = self.out_folder(&job.asked.id)?;
        write_private_json(&folder.join("job.json"), job)
    }

    /// Everything that's being taken out, or was and nobody has seen it yet.
    /// The oldest first.
    pub fn outs(&self) -> Done<Vec<Out>> {
        let names = match fs::read_dir(self.folder.join(FOLDER)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            names => names?,
        };
        let mut outs = Vec::new();
        for name in names {
            let name = name?.file_name();
            let Some(id) = name.to_str().filter(|id| is_id(id)) else {
                continue;
            };
            match self.out(id) {
                Ok(out) => outs.push(out),
                // From another version, or it went in the meantime.
                Err(WorkError::Damaged | WorkError::NoSuchBundle) => {}
                Err(error) => return Err(error),
            }
        }
        let when = |out: &Out| (out.asked.at.clone(), out.asked.id.clone());
        outs.sort_by_cached_key(when);
        Ok(outs)
    }

    /// The ones that aren't over, for what's next.
    pub(crate) fn on_way_out(&self) -> Done<Vec<OnWayOut>> {
        let outs = self.outs()?.into_iter().filter(|out| !out.is_over());
        let outs = outs.map(|out| OnWayOut {
            is_many: out.asked.what.is_many(),
            is_clearing: out.is_clearing,
            id: out.asked.id,
            rest: out.rest,
            since: out.since,
        });
        Ok(outs.collect())
    }

    pub fn out(&self, id: &str) -> Done<Out> {
        let job = self.out_job(id)?;
        let text = |path: &StoredPath| path.path().to_string_lossy().into_owned();
        let sum = |tally: fn(&One) -> Tally| {
            let mut sum = Tally::default();
            for one in job.bundles.iter().map(tally) {
                sum.files += one.files;
                sum.bytes += one.bytes;
            }
            sum
        };
        let is_done = job.rest == OutRest::Done;
        let is_over = is_done || job.rest == OutRest::Stopped;
        let is_target_there = self.is_there_and_waits(&job)?;
        Ok(Out {
            of: sum(|one| one.of),
            done: sum(|one| one.done),
            called: job.called.as_ref().filter(|_| is_done).map(text),
            part: job.part.as_ref().filter(|_| job.left || !is_over).map(text),
            rest: job.rest,
            now: self.working_on().as_deref() == Some(id),
            since: job.since,
            missing: job.missing,
            renamed: job.renamed,
            ended: job.ended,
            is_target_there,
            no_list: job.only.is_none() && job.bundles.iter().any(|one| one.no_list),
            is_clearing: matches!(job.phase, Phase::Clear { .. }),
            came: job
                .bundles
                .into_iter()
                .filter(One::came)
                .map(|one| one.id)
                .collect(),
            asked: job.asked,
        })
    }

    /// Whether a disk is there that a folder is gone from. This asks it.
    fn is_disk_there(&self, goal: &Goal) -> bool {
        // On a Mac, its own disk isn't among the others.
        let is_own = goal.mount.as_os_str().is_empty();
        if !is_own && !self.disks.mounts().contains(&goal.mount) {
            return false;
        }
        if !is_own && goal.volume.is_some() {
            let now = self.disks.volume(&goal.mount).or_else(|| {
                // One that was only just plugged in says it a moment later.
                self.disks.settle();
                self.disks.volume(&goal.mount)
            });
            if now != goal.volume {
                return false;
            }
        }
        match fs::symlink_metadata(&goal.folder) {
            Err(error) => error.kind() == io::ErrorKind::NotFound,
            Ok(_) => true,
        }
    }

    /// The page asks this all the time, so it asks no disk. Not when one was
    /// just plugged in: then it goes on by itself.
    fn is_there_and_waits(&self, job: &Job) -> Done<bool> {
        let mount = &job.asked.to.mount;
        if !job.was_there || job.rest != OutRest::Waits(OutWait::TargetGone) {
            return Ok(false);
        }
        let is_there = mount.as_os_str().is_empty() || self.disks.mounts().contains(mount);
        let mounts = self.mounts()?;
        Ok(is_there && job.since.is_none_or(|since| since.mounts == mounts))
    }

    /// What didn't come out, or what has another name now, from the one with
    /// this number on.
    pub fn out_missing(&self, id: &str, after: usize, limit: usize) -> Done<Vec<MissingOne>> {
        self.of_out(id, "missing", after, limit)
    }

    pub fn out_renamed(&self, id: &str, after: usize, limit: usize) -> Done<Vec<RenamedOne>> {
        self.of_out(id, "renamed", after, limit)
    }

    fn of_out<T: serde::de::DeserializeOwned>(
        &self,
        id: &str,
        name: &str,
        after: usize,
        limit: usize,
    ) -> Done<Vec<T>> {
        let path = self.out_folder(id)?.join(name);
        let all = match lines(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            all => all?,
        };
        Ok(all.skip(after).take(limit).collect::<io::Result<_>>()?)
    }

    /// The owner doesn't want it any more. What came out so far goes, when its
    /// disk is there. One that has its name already is done.
    pub fn stop_out(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        let mut job = self.out_job(id)?;
        if matches!(job.rest, OutRest::Done | OutRest::Stopped) {
            return Ok(());
        }
        if !matches!(job.phase, Phase::Clear { .. }) {
            job.phase = Phase::Clear { stopped: true };
        }
        (job.rest, job.since) = (OutRest::GoesOn, None);
        self.save_out(&job)
    }

    /// They take what came out, and don't wait for the rest.
    pub fn finish_out(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        let mut job = self.out_job(id)?;
        // With a newer key on it, or in use by another journal, a drive can be
        // right there, and nothing comes from it.
        let is_closed = |id: &str| {
            let places = self.known_places().unwrap_or_default();
            let mut places = places.iter();
            places.any(|place| place.id == id && place.is_out_of_reach())
        };
        let why = match &job.rest {
            OutRest::Waits(OutWait::PlaceGone { place }) if !is_closed(place) => NotOut::PlaceGone,
            OutRest::Waits(_) => NotOut::EndedEarly,
            _ => return Ok(()),
        };
        job.early.get_or_insert(why);
        (job.rest, job.since) = (OutRest::GoesOn, None);
        self.save_out(&job)
    }

    /// Whatever it waits for, it's tried again, also when they had wanted it to
    /// end. If our folder is gone, it begins again from nothing.
    pub fn try_out_again(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        let mut job = self.out_job(id)?;
        if !matches!(job.rest, OutRest::Waits(_)) {
            return Ok(());
        }
        (job.rest, job.since, job.afresh) = (OutRest::GoesOn, None, true);
        job.early = None;
        self.save_out(&job)
    }

    /// Somebody has seen how it ended.
    pub fn forget_out(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        match self.out(id)?.is_over() {
            true => self.remove(&self.out_folder(id)?),
            false => Ok(()),
        }
    }

    /// It ended everything too often.
    pub(crate) fn give_up_out(&self, id: &str, code: String) -> Done<()> {
        let _lease = self.lease()?;
        let mut job = self.out_job(id)?;
        job.rest = OutRest::Waits(OutWait::Failed { code });
        self.save_out(&job)
    }

    /// How far it is. It's another number whenever it got further.
    pub(crate) fn how_far_out(&self, id: &str) -> Option<impl std::hash::Hash + use<>> {
        let job = self.out_job(id).ok()?;
        let folder = self.out_folder(id).ok()?;
        let logs = (0..=job.bundles.len()).map(|number| {
            let log = folder.join(number.to_string()).join("log");
            fs::metadata(log).map_or(0, |log| log.len())
        });
        let ones = job.bundles.iter();
        let ones: Vec<_> = ones.map(|one| (one.taken, one.looked, one.ended)).collect();
        let is_there = (
            job.part.is_some(),
            job.takes.is_some(),
            job.called.is_some(),
        );
        Some((job.phase, is_there, ones, logs.collect::<Vec<_>>()))
    }
}
