// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Goes as far as it can with one of them. Every step can be done twice, and
//! ends up the same.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use sha2::{Digest, Sha256};

use super::log::{At, Line, Log, NotOut, Read as Own, Stand, State};
use super::names::{Names, Takes, from_bytes, nodes, numbered, short, shorter, within};
use super::source::{Got, Source};
use super::target::{INSIDE, Into, Target, Wrong};
use super::{
    Goal, Job, Missing, MissingOne, NotIn, One, Only, OutRest, OutWait, Phase, RenamedOne, SPARE,
    Tally,
};
use crate::disk::{self, Step, asking};
use crate::entry::{Entry, What};
use crate::meter::hex;
use crate::piece::{Member, Moment};
use crate::place::Drive;
use crate::read::Content;
use crate::recover::{dress, open_folder, private_options, safe};
use crate::saved::{Held, Piece, bytes, lines, text};
use crate::seal::Key;
use crate::take::{Here, out_of};
use crate::walk;
use crate::workspace::{Done, StoredPath, WORKING, WorkError, Workspace, isnt_there, signed};

/// What a folder of ours is called until all of it is there.
const PART: &str = ".part";
const CHUNK: usize = 1 << 20;
/// Nobody is asked to free up less than this.
const LEAST: u64 = 1 << 20;
/// Where the text goes that says what's missing. No bundle has this path, so
/// it's given a name that nothing in it has.
const TEXT: &[u8] = b"again/0/missing.txt";
/// What came out of a file in a bundle.
const FOUND: &str = "found";

/// What the text in the folder says. Somebody reads it years later.
pub trait Words {
    fn write(&self, told: &Told<'_>, to: &mut dyn Write) -> io::Result<()>;
}

/// What there is to say.
pub struct Told<'a> {
    pub name: &'a str,
    pub at: &'a str,
    pub locale: &'a str,
    /// Each bundle has a folder of its own.
    pub is_many: bool,
    /// The files that came out, and all there are.
    pub files: u64,
    pub of: u64,
    pub missing: Missing,
    /// The bundles that anything came out of, and all there are.
    pub bundles: u64,
    pub of_bundles: u64,
    pub not_in: &'a [NotIn],
    folder: &'a Path,
}

impl Told<'_> {
    pub fn missing(&self) -> io::Result<impl Iterator<Item = io::Result<MissingOne>> + use<>> {
        lines(&self.folder.join("missing"))
    }

    pub fn renamed(&self) -> io::Result<impl Iterator<Item = io::Result<RenamedOne>> + use<>> {
        lines(&self.folder.join("renamed"))
    }
}

/// A name that a disk doesn't take can be made plainer, and then shorter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NameKind {
    Any,
    Plain,
    Short,
}

impl NameKind {
    /// Goes to the next one when it was about the name, as long as there is one.
    fn is_next(&mut self, error: &io::Error) -> bool {
        let next = match self {
            Self::Any => Self::Plain,
            Self::Plain => Self::Short,
            Self::Short => return false,
        };
        let is_it = super::target::is_about_the_name(error);
        if is_it {
            *self = next;
        }
        is_it
    }
}

/// Why it doesn't go on right now.
enum Halt {
    Waits(OutWait),
    /// Somebody wants this to end. The record stays as it is.
    Ends,
    Work(WorkError),
}

type Ran<T> = Result<T, Halt>;

impl From<WorkError> for Halt {
    fn from(error: WorkError) -> Self {
        match error {
            WorkError::Workspace(error) => error.into(),
            error => Self::Work(error),
        }
    }
}

/// About the journal's own records.
impl From<io::Error> for Halt {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::Interrupted => Self::Ends,
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => {
                Self::Waits(OutWait::NoRoom { free_up: SPARE })
            }
            _ => Self::Work(error.into()),
        }
    }
}

fn failed() -> Halt {
    Halt::Waits(OutWait::Failed {
        code: "cannot_write".to_owned(),
    })
}

/// A bundle, and how far it is.
struct Opened {
    /// Where it goes.
    top: PathBuf,
    names: Names,
    log: Log,
    state: State,
    pieces: PathBuf,
    /// The parts of each file that takes more than one piece.
    splits: HashMap<u64, Vec<At>>,
    /// How much of the disk the rest of it takes.
    left: u64,
    /// The one thing in each piece that's wanted, unless it's all.
    only: Option<u32>,
}

impl Opened {
    fn into(&mut self) -> Into<'_> {
        Into {
            top: &self.top,
            names: &mut self.names,
            log: &mut self.log,
            state: &mut self.state,
        }
    }

    /// How it is with one of them. None when nobody wants it.
    fn stand(&self, at: At, held: &Held) -> Option<Stand> {
        if self.only.is_some_and(|only| only != at.1) {
            return None;
        }
        let number = held.part.as_ref().map(|part| part.number);
        let given_up = number.and_then(|number| self.state.given_up.get(&number));
        Some(given_up.map_or_else(|| self.state.of(at), |why| Stand::Not(*why)))
    }

    fn is_undone(&self, at: At, held: &Held) -> bool {
        self.stand(at, held) == Some(Stand::Undone)
    }

    fn place(&self, path: &[u8]) -> PathBuf {
        self.top.join(self.names.place(path))
    }

    fn pieces(&self) -> io::Result<impl Iterator<Item = (u32, io::Result<Piece>)> + use<>> {
        Ok((0..).zip(lines::<Piece>(&self.pieces)?))
    }

    /// What's out, by what's on record.
    fn tally(&self) -> io::Result<Tally> {
        let mut done = Tally::default();
        for (number, piece) in self.pieces()? {
            self.count(&mut done, number, &piece?);
        }
        Ok(done)
    }

    fn count(&self, done: &mut Tally, number: u32, piece: &Piece) {
        for (at, held) in (0..).zip(&piece.holds) {
            if held.what == What::File && self.stand((number, at), held) == Some(Stand::Out) {
                done.bytes += held.size;
                done.files += u64::from(held.whole().is_some());
            }
        }
    }
}

/// A drive that has the bundle.
struct Has<'a> {
    place: String,
    drive: Drive<'a>,
    keys: Vec<Key>,
}

/// What became of one thing in a piece.
#[derive(Clone)]
enum Is {
    Out(Option<Own>),
    Not(NotOut),
}

enum Tried {
    Is(Is),
    /// That drive is gone.
    Gone,
    /// There's no more room.
    Full,
}

impl Workspace<'_> {
    /// Goes on with something that's being taken out, as far as it can.
    pub fn go_on_out(&self, id: &str, words: &dyn Words) -> Done<()> {
        let _lease = self.lease()?;
        let job = self.out_job(id)?;
        if matches!(job.rest, OutRest::Done | OutRest::Stopped) {
            return Ok(());
        }
        let goal = job.asked.to.folder.clone();
        let part = job.part().unwrap_or_default();
        let mut run = Run {
            workspace: self,
            record: self.out_folder(id)?,
            target: Target::new(self.disks, &goal, &part, id),
            words,
            on_journals_disk: false,
            block: 1,
            left: 0,
            wants: 0,
            job,
        };
        fs::write(self.folder.join(WORKING), id)?;
        let ran = run.run();
        self.works_on_nothing()?;
        match ran {
            Ok(()) | Err(Halt::Ends) => Ok(()),
            Err(Halt::Work(error)) => {
                let code = error.to_string();
                run.job.rest = OutRest::Waits(OutWait::Failed { code });
                self.save_out(&run.job)?;
                Err(error)
            }
            Err(Halt::Waits(wait)) => {
                run.job.was_there = wait == OutWait::TargetGone && self.is_disk_there(run.goal());
                run.job.rest = OutRest::Waits(wait);
                run.job.since = self.since();
                self.save_out(&run.job)
            }
        }
    }

    /// What's there of it is damaged, so all of that drive is looked at. The
    /// stars go by that, and not by this.
    fn wants_check(&self, place: &str) -> Done<()> {
        let mut place = self.place(place)?;
        if !place.off && place.lost.is_none() && !place.checks.wanted {
            place.checks.wanted = true;
            self.save_place(&place)?;
        }
        Ok(())
    }
}

struct Run<'r> {
    workspace: &'r Workspace<'r>,
    job: Job,
    /// The folder with what's on record.
    record: PathBuf,
    target: Target<'r>,
    words: &'r dyn Words,
    /// It goes onto the same disk that the journal is on.
    on_journals_disk: bool,
    /// What a file takes there at least.
    block: u64,
    /// What the rest of the bundles takes, without the one that's being taken.
    left: u64,
    /// What all of it took that wasn't there yet, when that was last looked at.
    wants: u64,
}

impl<'r> Run<'r> {
    fn run(&mut self) -> Ran<()> {
        if self.job.rest != OutRest::GoesOn {
            (self.job.rest, self.job.since) = (OutRest::GoesOn, None);
            self.save()?;
        }
        if let Phase::Clear { stopped } = self.job.phase {
            return self.clear(stopped);
        }
        if self.job.phase == Phase::Begin {
            self.begin()?;
        } else if !self.target.is_ours() {
            self.is_gone()?;
        }
        if self.job.afresh {
            self.job.afresh = false;
            self.save()?;
        }
        self.know_the_disk()?;
        let mut is_again = false;
        loop {
            while self.job.phase == Phase::Take {
                self.take()?;
                self.end()?;
            }
            if self.job.phase != Phase::Name || self.name()? {
                break;
            }
            // Somebody took all of it, so it's taken out again. Once.
            if std::mem::replace(&mut is_again, true) {
                return Err(Halt::Waits(OutWait::TargetGone));
            }
            self.job.phase = Phase::Take;
            self.look_again()?;
        }
        match self.job.phase {
            Phase::Clear { stopped } => self.clear(stopped),
            _ => Ok(()),
        }
    }

    fn save(&self) -> Ran<()> {
        Ok(self.workspace.save_out(&self.job)?)
    }

    /// What came out isn't there any more, so it's taken out once more.
    fn look_again(&mut self) -> Ran<()> {
        for one in &mut self.job.bundles {
            (one.looked, one.ended) = (false, false);
        }
        self.save()
    }

    fn goal(&self) -> &Goal {
        &self.job.asked.to
    }

    /// Whether it's to end now.
    fn goes_on(&self) -> Ran<()> {
        Ok(self.workspace.goes_on()?)
    }

    /// What was done is on record, and somebody waits.
    fn may_end(&self) -> Ran<()> {
        match self.workspace.soon.load(Ordering::Relaxed) {
            true => Err(Halt::Ends),
            false => self.goes_on(),
        }
    }

    fn halt(&self, wrong: Wrong) -> Halt {
        match wrong {
            Wrong::Gone => Halt::Waits(OutWait::TargetGone),
            Wrong::Full if self.on_journals_disk => {
                let spare = self.workspace.room.spare().unwrap_or(0);
                let free_up = self.for_journal(self.wants, spare).unwrap_or(0);
                Halt::Waits(OutWait::NoRoom {
                    free_up: free_up.max(LEAST),
                })
            }
            Wrong::Full => {
                let free = self.workspace.disks.free(&self.goal().folder).unwrap_or(0);
                let free_up = self.wants.saturating_sub(free).max(LEAST);
                Halt::Waits(OutWait::TargetFull { free_up })
            }
            Wrong::Not(_) | Wrong::Failed => failed(),
            Wrong::Now(error) => for_now(error),
            Wrong::Own(error) => error.into(),
        }
    }

    /// Before our folder is there.
    fn halt_at_first(&self, error: &io::Error) -> Halt {
        use io::ErrorKind::{Interrupted, QuotaExceeded, StorageFull};
        match error.kind() {
            Interrupted => Halt::Ends,
            _ if !self.workspace.is_goal(self.goal()) => Halt::Waits(OutWait::TargetGone),
            StorageFull | QuotaExceeded => self.halt(Wrong::Full),
            _ => failed(),
        }
    }

    /// Our folder isn't where it was. If the owner wants it all the same, it
    /// begins again, but only on that same disk.
    fn is_gone(&mut self) -> Ran<()> {
        if !self.job.afresh || !self.workspace.is_goal(self.goal()) {
            return Err(Halt::Waits(OutWait::TargetGone));
        }
        (self.job.part, self.job.takes, self.job.called) = (None, None, None);
        // All of it can come out again.
        self.job.early = None;
        for one in &mut self.job.bundles {
            one.done = Tally::default();
            (one.taken, one.looked, one.ended, one.cut) = (false, false, false, false);
        }
        self.job.phase = Phase::Begin;
        self.save()?;
        self.begin()
    }

    /// Our folder there, and what that disk does with names.
    fn begin(&mut self) -> Ran<()> {
        if self.job.part.is_none() {
            // Whatever is there of these is from before it began again.
            for number in 0..=self.job.bundles.len() {
                disk::remove(&self.record.join(number.to_string()).join("log"))?;
            }
        }
        if !self.workspace.is_goal(self.goal()) {
            return Err(Halt::Waits(OutWait::TargetGone));
        }
        let (mut number, mut kind) = (1, NameKind::Any);
        loop {
            self.goes_on()?;
            let part = match self.job.part() {
                Some(part) => part,
                None => {
                    let name = self.own_name(kind);
                    let most = 255 - PART.len() - 8;
                    let name = from_bytes(shorter(name.as_encoded_bytes(), most).to_vec());
                    let mut name = match number {
                        1 => name,
                        number => numbered(&name, number, true),
                    };
                    name.push(PART);
                    match self.is_taken(&self.goal().folder.join(&name)) {
                        Ok(false) => {}
                        Ok(true) => {
                            number += 1;
                            continue;
                        }
                        Err(error) if kind.is_next(&error) => continue,
                        Err(error) => return Err(self.halt_at_first(&error)),
                    }
                    self.job.part = Some(StoredPath::from(&PathBuf::from(&name)));
                    self.save()?;
                    name
                }
            };
            let goal = self.goal().folder.clone();
            self.target = Target::new(self.workspace.disks, &goal, &part, &self.job.asked.id);
            match self.target.make() {
                Ok(true) => break,
                // Somebody took the name in the meantime.
                Ok(false) => number += 1,
                Err(error) if kind.is_next(&error) => {}
                Err(error) => return Err(self.halt_at_first(&error)),
            }
            self.job.part = None;
        }
        let takes = self.target.try_it();
        let takes = takes.map_err(|error| self.halt_at_first(&error))?;
        (self.job.takes, self.job.phase) = (Some(takes), Phase::Take);
        self.save()
    }

    fn know_the_disk(&mut self) -> Ran<()> {
        let goal = &self.job.asked.to.folder;
        self.on_journals_disk = self.workspace.is_on_journals_disk(goal);
        #[cfg(unix)]
        let block = rustix::fs::statvfs(goal).map_or(4096, |disk| disk.f_frsize);
        #[cfg(not(unix))]
        let block = 4096;
        self.block = block.max(1);
        Ok(())
    }

    fn takes(&self) -> Ran<Takes> {
        self.job.takes.ok_or(Halt::Work(WorkError::Damaged))
    }

    /// What comes out is called this, before any number.
    fn own_name(&self, kind: NameKind) -> OsString {
        let file = self.job.only.as_ref().and_then(|only| only.chain.last());
        let own = match file {
            Some(file) => {
                let raw = file.raw_path.as_deref().and_then(bytes);
                let path = raw.unwrap_or_else(|| file.path.clone().into_bytes());
                let is_in_file = self.is_in_file();
                let ends = |byte: &u8| *byte == b'/' || is_in_file && *byte == b'\\';
                let name = path.rsplit(ends).next();
                name.unwrap_or_default().to_vec()
            }
            None => of_bundle(&self.job.asked.name),
        };
        let own = safe(&own, kind == NameKind::Any);
        match kind {
            NameKind::Any | NameKind::Plain => own,
            NameKind::Short => short(&own, file.is_none()),
        }
    }

    fn is_in_file(&self) -> bool {
        self.job.only.as_ref().is_some_and(Only::is_in_file)
    }

    /// Why nothing more of this one comes out, when nothing does.
    fn early(&self, one: &One) -> Option<NotOut> {
        let is_removed = !self.workspace.is_finished(&one.id);
        is_removed.then_some(NotOut::InTrash).or(self.job.early)
    }

    /// Everything that comes out is in here.
    fn inside(&self) -> PathBuf {
        self.target.folder.join(INSIDE)
    }

    /// What's on record of a bundle, or of the folder that all of them are in,
    /// which is number 0.
    fn open(&self, number: usize, top: PathBuf) -> Ran<Opened> {
        let folder = self.record.join(number.to_string());
        fs::create_dir_all(&folder)?;
        let (log, state) = Log::open(&folder.join("log"))?;
        let mut opened = Opened {
            top,
            names: Names::new(self.takes()?),
            log,
            state,
            pieces: folder.join("pieces"),
            splits: HashMap::new(),
            left: 0,
            only: self.job.only.as_ref().map(|only| only.held),
        };
        if number == 0 {
            for (one, path) in self.folders() {
                debug_assert!(!one.id.is_empty());
                opened.names.add(&path, true);
            }
        } else {
            for (at, piece) in opened.pieces()? {
                self.goes_on()?;
                for (held_at, held) in (0..).zip(&piece?.holds) {
                    opened.names.add(&held.path(), held.what == What::Folder);
                    if let Some(part) = &held.part {
                        let parts = opened.splits.entry(part.number).or_default();
                        parts.push((at, held_at));
                    }
                    if opened.is_undone((at, held_at), held) {
                        opened.left += held.size.next_multiple_of(self.block).max(self.block);
                    }
                }
            }
        }
        opened.names.add(TEXT, false);
        for (path, name) in &opened.state.names {
            if let Some(node) = nodes(path).last() {
                opened.names.call(node, from_bytes(name.clone()));
            }
        }
        Ok(opened)
    }

    /// Each bundle's own folder, as a path that no other one has.
    fn folders(&self) -> impl Iterator<Item = (&One, Vec<u8>)> {
        let bundles = (1..).zip(&self.job.bundles);
        bundles.map(|(number, one)| {
            let start = format!("again/{number}/").into_bytes();
            (one, [start, of_bundle(&one.name)].concat())
        })
    }

    /// The folder that all the bundles are in, when there can be many.
    fn outer(&self) -> Ran<Option<Opened>> {
        let is_many = self.job.asked.what.is_many();
        is_many.then(|| self.open(0, self.inside())).transpose()
    }

    /// Where a bundle goes. Its folder is there after this.
    fn top(&mut self, at: usize, outer: Option<&mut Opened>) -> Ran<PathBuf> {
        let inside = self.inside();
        self.target
            .begin(&inside)
            .map_err(|wrong| self.halt(wrong))?;
        let Some(outer) = outer else {
            return Ok(inside);
        };
        let path = self.folders().nth(at).map(|(_, path)| path);
        let path = path.unwrap_or_default();
        let made = self.target.folder(&mut outer.into(), &path);
        made.map_err(|wrong| self.halt(wrong))?;
        Ok(outer.place(&path))
    }

    /// Everything that isn't on record yet, one piece after the other.
    fn take(&mut self) -> Ran<()> {
        let mut outer = self.outer()?;
        for at in 0..self.job.bundles.len() {
            let one = &self.job.bundles[at];
            if one.taken || self.early(one).is_some() {
                continue;
            }
            let after = self.job.bundles[at + 1..].iter().filter(|one| !one.taken);
            // Half a block for each file, as far as anybody knows.
            self.left = after
                .map(|one| one.of.bytes + one.of.files * (self.block / 2))
                .sum();
            let top = self.top(at, outer.as_mut())?;
            let mut opened = self.open(at + 1, top)?;
            self.take_one(at, &mut opened)?;
            self.job.bundles[at].taken = true;
            self.save()?;
        }
        Ok(())
    }

    fn take_one(&mut self, at: usize, opened: &mut Opened) -> Ran<()> {
        let went = self.rest_of(at, opened);
        // Some of it came out before that, or in an earlier try.
        if went.is_err()
            && let Ok(done) = opened.tally()
        {
            self.job.bundles[at].done = self.so_far(done);
        }
        went
    }

    fn rest_of(&mut self, at: usize, opened: &mut Opened) -> Ran<()> {
        let bundle = self.job.bundles[at].id.clone();
        let mut from = Vec::new();
        let mut is_first = true;
        // What an earlier try lost is done once more.
        loop {
            let mut is_done = true;
            let mut done = Tally::default();
            for (number, piece) in opened.pieces()? {
                let piece = piece?;
                let has_left = |opened: &Opened| {
                    let mut holds = (0..).zip(&piece.holds);
                    holds.any(|(held_at, held)| opened.is_undone((number, held_at), held))
                };
                if !has_left(opened) {
                    opened.count(&mut done, number, &piece);
                    continue;
                }
                is_done = false;
                self.may_end()?;
                // What a try that was cut off left of it is there already,
                // and is written over.
                self.wants = self.left + opened.left;
                if !std::mem::take(&mut is_first) || !self.is_half_there(opened, &piece) {
                    self.has_room(self.wants)?;
                }
                if from.is_empty() {
                    from = self.drives(&bundle)?;
                }
                self.piece(opened, number, &piece, &from)?;
                opened.count(&mut done, number, &piece);
                self.job.bundles[at].done = self.so_far(done);
                self.save()?;
            }
            if is_done {
                self.job.bundles[at].done = self.so_far(done);
                return Ok(());
            }
        }
    }

    /// Of a file that's in another one, as much as there is of that one.
    fn so_far(&self, done: Tally) -> Tally {
        let Some(only) = self.job.only.as_ref().filter(|only| only.is_in_file()) else {
            return done;
        };
        let size = |entry: Option<&Entry>| entry.and_then(|entry| entry.size).unwrap_or(0);
        let (all, own) = (size(only.chain.first()), size(only.chain.last()));
        let bytes = u128::from(done.bytes) * u128::from(own) / u128::from(all.max(1));
        Tally {
            files: 0,
            bytes: u64::try_from(bytes).unwrap_or(own),
        }
    }

    fn is_half_there(&self, opened: &Opened, piece: &Piece) -> bool {
        piece
            .holds
            .iter()
            .any(|held| held.what == What::File && !isnt_there(&opened.place(&held.path())))
    }

    /// What has to go from the journal's own disk, so that this fits and it
    /// keeps some.
    fn for_journal(&self, left: u64, spare: i64) -> Option<u64> {
        let more = signed(left.saturating_add(SPARE)).saturating_sub(spare);
        u64::try_from(more).ok().filter(|more| *more > 0)
    }

    /// Whether the rest of it fits.
    fn has_room(&mut self, left: u64) -> Ran<()> {
        self.wants = left;
        if self.on_journals_disk {
            let spare = self.workspace.room.spare()?;
            if let Some(free_up) = self.for_journal(left, spare) {
                return Err(Halt::Waits(OutWait::NoRoom { free_up }));
            }
        }
        let free = self.workspace.disks.free(&self.goal().folder);
        let free = free.map_err(|error| self.halt(self.target.wrong(error)))?;
        match left.checked_sub(free) {
            Some(free_up) if free_up > 0 => Err(Halt::Waits(OutWait::TargetFull { free_up })),
            _ => Ok(()),
        }
    }

    /// The drives that have it, the ones that are likely whole first.
    fn drives(&self, bundle: &str) -> Ran<Vec<Has<'r>>> {
        let secret = self.workspace.secret_if_any()?;
        let secret = secret.ok_or(Halt::Waits(OutWait::PlaceLocked))?;
        let own = match self.workspace.own_keys(&secret) {
            // The drive can still have been sealed for this key.
            Err(WorkError::KeysNeedAnotherKey) => None,
            own => own?,
        };
        let own = own.filter(|own| own.has(bundle));
        let (mut from, mut gone, mut is_locked) = (Vec::new(), None, false);
        for mut place in self.workspace.places_with(bundle)? {
            let drive = match self.workspace.find(&mut place, &secret) {
                Ok(drive) => drive,
                Err(why) if why.is_away() => {
                    gone.get_or_insert(place.id);
                    continue;
                }
                Err(error) => return Err(error.into()),
            };
            let keys = match &own {
                Some(own) => own.of(bundle),
                None => match drive.keys(&secret) {
                    Ok(keys) => keys.map(|keys| keys.of(bundle)).unwrap_or_default(),
                    Err(_) if !drive.still_there() => {
                        gone.get_or_insert(place.id);
                        continue;
                    }
                    Err(_) => Vec::new(),
                },
            };
            if keys.is_empty() {
                is_locked = true;
                continue;
            }
            from.push(Has {
                place: place.id,
                drive,
                keys,
            });
        }
        match (from.is_empty(), gone) {
            (false, _) => Ok(from),
            (true, _) if is_locked => Err(Halt::Waits(OutWait::PlaceLocked)),
            (true, Some(place)) => Err(Halt::Waits(OutWait::PlaceGone { place })),
            (true, None) => Err(Halt::Work(WorkError::NoSuchPlace)),
        }
    }

    /// Everything in a piece that isn't on record yet.
    fn piece(
        &mut self,
        opened: &mut Opened,
        number: u32,
        piece: &Piece,
        from: &[Has<'_>],
    ) -> Ran<()> {
        let top = opened.top.clone();
        self.target.begin(&top).map_err(|wrong| self.halt(wrong))?;
        if piece.holds.first().is_some_and(|held| held.part.is_some()) {
            return self.part(opened, number, piece, from);
        }
        let holds = || (0_u32..).zip(&piece.holds);
        let is_wanted: Vec<bool> = holds()
            .map(|(at, held)| opened.is_undone((number, at), held))
            .collect();
        let mut is = vec![None; piece.holds.len()];
        // How many of the drives have it damaged.
        let mut bad = vec![0; piece.holds.len()];
        let (mut halt, mut damaged) = (None, Vec::new());
        'drives: for from in from {
            let is_open = |is: &Option<Is>| !matches!(is, Some(Is::Out(_)));
            if !is
                .iter()
                .zip(&is_wanted)
                .any(|(is, wanted)| *wanted && is_open(is))
            {
                break;
            }
            let mut source = match Source::new(&from.drive, piece, &from.keys) {
                Ok(source) => source,
                Err(Got::Now(error)) => return Err(for_now(error)),
                Err(_) => {
                    halt.get_or_insert_with(|| is_gone(from));
                    continue;
                }
            };
            for (at, held) in holds() {
                let index = at as usize;
                // Another drive can have what's damaged on this one.
                let is_left = matches!(is[index], None | Some(Is::Not(NotOut::Damaged)));
                if !is_wanted[index] || !is_left {
                    continue;
                }
                match self.one(&mut source, opened, at, held)? {
                    Tried::Is(now) => {
                        if matches!(now, Is::Not(NotOut::Damaged)) {
                            bad[index] += 1;
                            if !damaged.contains(&&from.place) {
                                damaged.push(&from.place);
                            }
                        }
                        is[index] = Some(now);
                    }
                    Tried::Gone => {
                        halt.get_or_insert_with(|| is_gone(from));
                        continue 'drives;
                    }
                    Tried::Full => {
                        halt = Some(self.halt(Wrong::Full));
                        break 'drives;
                    }
                }
            }
        }
        // One that went before it was asked may have it whole.
        for (is, bad) in is.iter_mut().zip(bad) {
            if matches!(is, Some(Is::Not(NotOut::Damaged))) && bad < from.len() {
                *is = None;
            }
        }
        let mut all = is.iter().zip(&is_wanted);
        if all.all(|(is, wanted)| !*wanted || is.is_some()) {
            halt = None;
        }
        for place in damaged {
            self.workspace.wants_check(place)?;
        }
        // What's whole by now may be all there ever is of it, so it goes on
        // record with whatever is open before it.
        let (mut to, mut not, mut read, mut open) = (0, Vec::new(), Vec::new(), Vec::new());
        let mut before = Vec::new();
        for ((at, held), is) in holds().zip(is) {
            let Some(is) = is else {
                before.extend(is_wanted[at as usize].then_some(at));
                continue;
            };
            let size = held.size.next_multiple_of(self.block).max(self.block);
            opened.left = opened.left.saturating_sub(size);
            to = at + 1;
            open.append(&mut before);
            match is {
                Is::Out(own) => read.extend(own),
                Is::Not(why) => not.push((at, why)),
            }
        }
        if to > 0 {
            let line = Line::Piece {
                at: number,
                to,
                not,
                read,
                open,
            };
            self.is_safe(opened, &line)?;
        }
        halt.map_or(Ok(()), Err)
    }

    /// What came out is on the disk before it's on record.
    fn is_safe(&mut self, opened: &mut Opened, line: &Line) -> Ran<()> {
        self.target.sync().map_err(|wrong| self.halt(wrong))?;
        self.note(opened, line)
    }

    fn note(&self, opened: &mut Opened, line: &Line) -> Ran<()> {
        let noted = self.target.note(&mut opened.into(), line);
        noted.map_err(|wrong| self.halt(wrong))
    }

    /// One thing in a piece, straight to its place.
    fn one(
        &mut self,
        source: &mut Source<'_>,
        opened: &mut Opened,
        at: u32,
        held: &Held,
    ) -> Ran<Tried> {
        let path = held.path();
        if held.what == What::Folder {
            // It's there whatever the piece says of it.
            match self.target.folder(&mut opened.into(), &path) {
                Ok(()) => {}
                Err(Wrong::Not(why)) => return Ok(Tried::Is(Is::Not(why))),
                Err(Wrong::Full) => return Ok(Tried::Full),
                Err(wrong) => return Err(self.halt(wrong)),
            }
        }
        let (workspace, target) = (self.workspace, &mut self.target);
        let (mut made, mut own) = (None, None);
        let given = source.give(at as usize, &mut |member, from| {
            if held.what == What::File {
                let (path, mut file) = target.file(&mut opened.into(), &path, held.size)?;
                made = Some(path);
                if !pour(workspace, from, &mut file, held).map_err(|error| target.wrong(error))? {
                    return Ok(false);
                }
                // What the disk can't have of these, it can't have.
                let _ = dress(&file, member.modified, member.mode);
                target.wrote(&file)?;
            } else {
                own = Some(own_of(at, member));
            }
            Ok(true)
        });
        let tried = match given {
            Ok(Got::Whole) => return Ok(Tried::Is(Is::Out(own))),
            Ok(Got::Damaged) if held.what == What::Folder => {
                return Ok(Tried::Is(Is::Out(None)));
            }
            Ok(Got::Damaged) => Tried::Is(Is::Not(NotOut::Damaged)),
            Ok(Got::Gone) => Tried::Gone,
            Ok(Got::Now(error)) => return Err(for_now(error)),
            Err(Wrong::Not(why)) => Tried::Is(Is::Not(why)),
            Err(Wrong::Full) => Tried::Full,
            Err(wrong) => return Err(self.halt(wrong)),
        };
        // Half a file is of no use to anybody.
        if let Some(made) = made {
            self.target
                .remove(&made)
                .map_err(|wrong| self.halt(wrong))?;
        }
        Ok(tried)
    }

    /// A part of a file that takes more than one piece, to where it belongs in
    /// that file. There's never one with something missing in it: without one
    /// of its parts, all of it is given up.
    fn part(
        &mut self,
        opened: &mut Opened,
        number: u32,
        piece: &Piece,
        from: &[Has<'_>],
    ) -> Ran<()> {
        let held = &piece.holds[0];
        let Some(part) = &held.part else {
            return Ok(());
        };
        let path = held.path();
        let parts = opened.splits.get(&part.number).cloned().unwrap_or_default();
        let is_begun = parts.iter().any(|at| opened.state.of(*at) == Stand::Out);
        let (place, mut file) = if is_begun {
            let place = opened.place(&path);
            match open_again(&place) {
                Ok(file) => (place, file),
                Err(error) if error.kind() == io::ErrorKind::NotFound && self.target.is_ours() => {
                    // Somebody took it, so none of it is done.
                    return self.note(opened, &Line::Again(parts));
                }
                Err(error) => return Err(self.halt(self.target.wrong(error))),
            }
        } else {
            match self.target.file(&mut opened.into(), &path, part.of) {
                Ok(made) => made,
                Err(Wrong::Not(why)) => return self.give_up(opened, part.number, why, &path),
                Err(wrong) => return Err(self.halt(wrong)),
            }
        };
        let (workspace, target) = (self.workspace, &self.target);
        let (mut own, mut halt) = (None, None);
        let (mut why, mut damaged) = (None, Vec::new());
        for from in from {
            let mut source = match Source::new(&from.drive, piece, &from.keys) {
                Ok(source) => source,
                Err(Got::Now(error)) => return Err(for_now(error)),
                Err(_) => {
                    halt.get_or_insert_with(|| is_gone(from));
                    continue;
                }
            };
            let given = source.give(0, &mut |member, from| {
                let poured = file.seek(SeekFrom::Start(part.start));
                let poured = poured.and_then(|_| pour(workspace, from, &mut file, held));
                let is_whole = poured.map_err(|error| target.wrong(error))?;
                own = is_whole.then(|| own_of(0, member));
                Ok(is_whole)
            });
            match given {
                Ok(Got::Whole) => break,
                Ok(Got::Damaged) => {
                    why = Some(NotOut::Damaged);
                    damaged.push(&from.place);
                }
                Ok(Got::Gone) => drop(halt.get_or_insert_with(|| is_gone(from))),
                Ok(Got::Now(error)) => return Err(for_now(error)),
                Err(Wrong::Not(not)) => {
                    why = Some(not);
                    break;
                }
                Err(wrong) => return Err(self.halt(wrong)),
            }
        }
        for place in damaged {
            self.workspace.wants_check(place)?;
        }
        if let Some(own) = own {
            self.target.wrote(&file).map_err(|wrong| self.halt(wrong))?;
            let size = held.size.next_multiple_of(self.block);
            opened.left = opened.left.saturating_sub(size);
            let line = Line::Piece {
                at: number,
                to: 1,
                not: Vec::new(),
                read: vec![own],
                open: Vec::new(),
            };
            return self.is_safe(opened, &line);
        }
        drop(file);
        match (halt, why) {
            (None, Some(why)) => self.give_up(opened, part.number, why, &path),
            (Some(_), Some(why)) if why != NotOut::Damaged => {
                self.give_up(opened, part.number, why, &path)
            }
            (Some(halt), _) => {
                if !is_begun {
                    self.target
                        .remove(&place)
                        .map_err(|wrong| self.halt(wrong))?;
                }
                Err(halt)
            }
            (None, None) => Err(Halt::Work(WorkError::NoSuchPlace)),
        }
    }

    fn give_up(&mut self, opened: &mut Opened, number: u64, why: NotOut, path: &[u8]) -> Ran<()> {
        self.note(opened, &Line::GivenUp { number, why })?;
        let place = opened.place(path);
        let takes = opened.names.takes();
        let there = self.target.there(&place, takes);
        if there.map_err(|wrong| self.halt(wrong))?.is_some() {
            self.target
                .remove(&place)
                .map_err(|wrong| self.halt(wrong))?;
        }
        Ok(())
    }

    /// Looks whether everything is there, each bundle once, and does what has
    /// to come last. What isn't there is taken out once more.
    fn end(&mut self) -> Ran<()> {
        let mut outer = self.outer()?;
        for at in 0..self.job.bundles.len() {
            let one = &self.job.bundles[at];
            if one.ended {
                continue;
            }
            self.may_end()?;
            let early = self.early(one);
            let is_cut = early.is_some() && !one.taken;
            let top = self.top(at, outer.as_mut())?;
            let mut opened = self.open(at + 1, top.clone())?;
            self.target.begin(&top).map_err(|wrong| self.halt(wrong))?;
            if let Some(why) = early {
                self.leave_the_rest(&mut opened, why)?;
            }
            let (again, folders, links) = self.look(&opened)?;
            if !again.is_empty() {
                if early.is_none() && !self.job.bundles[at].looked {
                    self.note(&mut opened, &Line::Again(again))?;
                    let one = &mut self.job.bundles[at];
                    (one.looked, one.taken) = (true, false);
                    // Everything that isn't taken yet comes first now.
                    return self.save();
                }
                let why = early.unwrap_or(NotOut::CannotWriteThere);
                self.isnt_there(&mut opened, &again, why)?;
            }
            self.links(&mut opened, links)?;
            self.dress(&opened, folders)?;
            self.target.sync().map_err(|wrong| self.halt(wrong))?;
            let one = &mut self.job.bundles[at];
            (one.taken, one.ended, one.cut) = (true, true, one.cut || is_cut);
            self.save()?;
        }
        let came = self.lists()?;
        let bundles = came.iter().filter(|came| **came).count() as u64;
        let is_out = match self.is_in_file() {
            true if bundles > 0 && isnt_there(&self.result()?) && self.target.is_ours() => {
                return self.look_again();
            }
            true if bundles > 0 => self.out_of_file()?,
            _ => bundles > 0,
        };
        if let Some(mut outer) = outer.filter(|_| is_out) {
            self.drop_empty(&outer, &came)?;
            self.text(&mut outer, bundles)?;
        } else if is_out && self.job.only.is_none() {
            let mut opened = self.open(1, self.inside())?;
            self.text(&mut opened, bundles)?;
        }
        // Without anything that came out, there's nothing to give a name to.
        self.job.phase = match is_out || self.is_empty() {
            true => Phase::Name,
            false => Phase::Clear { stopped: false },
        };
        self.save()
    }

    /// A bundle that nothing came out of has no folder.
    fn drop_empty(&mut self, outer: &Opened, came: &[bool]) -> Ran<()> {
        let empty = self.folders().zip(came).filter(|(_, came)| !**came);
        let empty: Vec<_> = empty.map(|((_, path), _)| outer.place(&path)).collect();
        for folder in empty {
            let dropped = self.target.drop_folder(&folder);
            dropped.map_err(|wrong| self.halt(wrong))?;
        }
        Ok(())
    }

    /// There's nothing in it, and there never was.
    fn is_empty(&self) -> bool {
        self.job.missing.all() == 0 && self.job.asked.not_in.is_empty()
    }

    /// Whatever isn't done yet won't be.
    fn leave_the_rest(&mut self, opened: &mut Opened, why: NotOut) -> Ran<()> {
        for (number, piece) in opened.pieces()? {
            let mut not = Vec::new();
            for (at, held) in (0..).zip(&piece?.holds) {
                let at = (number, at);
                if !opened.is_undone(at, held) {
                    continue;
                }
                match &held.part {
                    Some(part) => {
                        let number = part.number;
                        self.note(opened, &Line::GivenUp { number, why })?;
                    }
                    None => not.push((at, why)),
                }
            }
            if !not.is_empty() {
                self.note(opened, &Line::Not(not))?;
            }
        }
        Ok(())
    }

    /// Goes through everything there is to be: what has to be taken out again,
    /// the folders, and the links with where they lead. What's on record as
    /// missing isn't there after this.
    #[expect(clippy::type_complexity, reason = "three lists that are used once")]
    fn look(&mut self, opened: &Opened) -> Ran<(Vec<At>, Vec<(Vec<u8>, At)>, Vec<(Vec<u8>, At)>)> {
        let takes = opened.names.takes();
        let (mut again, mut folders, mut links) = (Vec::new(), Vec::new(), Vec::new());
        let mut splits = HashSet::new();
        for (number, piece) in opened.pieces()? {
            self.goes_on()?;
            for (at, held) in (0..).zip(&piece?.holds) {
                let at = (number, at);
                let Some(stand) = opened.stand(at, held) else {
                    continue;
                };
                let part = held.part.as_ref();
                if part.is_some_and(|part| !splits.insert(part.number)) {
                    continue;
                }
                let path = held.path();
                if held.what == What::Link {
                    if stand == Stand::Out {
                        links.push((path, at));
                    }
                    continue;
                }
                let place = opened.place(&path);
                let there = self.target.there(&place, takes);
                let there = there.map_err(|wrong| self.halt(wrong))?;
                let size = part.map_or(held.size, |part| part.of);
                let is_right = there.as_ref().is_some_and(|there| match held.what {
                    What::Folder => there.is_dir(),
                    _ => there.is_file() && there.len() == size,
                });
                match (held.what, stand) {
                    (What::Folder, Stand::Out) if is_right => folders.push((path, at)),
                    (_, Stand::Out) if is_right => {}
                    (_, Stand::Out | Stand::Undone) => match part {
                        Some(part) => again.extend(&opened.splits[&part.number]),
                        None => again.push(at),
                    },
                    (What::File, Stand::Not(_)) if there.is_some_and(|there| !there.is_dir()) => {
                        self.target
                            .remove(&place)
                            .map_err(|wrong| self.halt(wrong))?;
                    }
                    (_, Stand::Not(_)) => {}
                }
            }
        }
        Ok((again, folders, links))
    }

    /// These were put there and still aren't.
    fn isnt_there(&mut self, opened: &mut Opened, all: &[At], why: NotOut) -> Ran<()> {
        let all: HashSet<&At> = all.iter().collect();
        for (number, piece) in opened.pieces()? {
            let mut not = Vec::new();
            for (at, held) in (0..).zip(&piece?.holds) {
                let at = (number, at);
                if !all.contains(&at) || matches!(opened.stand(at, held), Some(Stand::Not(_))) {
                    continue;
                }
                match &held.part {
                    Some(part) => self.give_up(opened, part.number, why, &held.path())?,
                    None => not.push((at, why)),
                }
            }
            if !not.is_empty() {
                self.note(opened, &Line::Not(not))?;
            }
        }
        // Whatever is there in their place is half a file at most.
        self.look(opened).map(drop)
    }

    fn links(&mut self, opened: &mut Opened, links: Vec<(Vec<u8>, At)>) -> Ran<()> {
        let mut not = Vec::new();
        let takes_any = links.is_empty() || {
            let takes = self.target.takes_links();
            takes.map_err(|wrong| self.halt(wrong))?
        };
        for (path, at) in links {
            self.goes_on()?;
            let to = opened
                .state
                .read
                .get(&at)
                .and_then(|own| own.link.as_deref());
            let to = to.and_then(bytes).unwrap_or_default();
            let made = match takes_any {
                true => self.target.link(&mut opened.into(), &path, &to),
                false => Err(Wrong::Not(NotOut::NoLinksThere)),
            };
            match made {
                Ok(()) => {}
                Err(Wrong::Not(why)) => not.push((at, why)),
                Err(wrong) => return Err(self.halt(wrong)),
            }
        }
        match not.is_empty() {
            true => Ok(()),
            false => self.note(opened, &Line::Not(not)),
        }
    }

    /// Dates and permissions of what was written more than once. The deepest
    /// first, or the date of what's around it changes again.
    fn dress(&mut self, opened: &Opened, mut folders: Vec<(Vec<u8>, At)>) -> Ran<()> {
        let mut splits = HashMap::new();
        for (number, piece) in opened.pieces()? {
            let piece = piece?;
            if let Some(held) = piece.holds.first()
                && let Some(part) = &held.part
                && opened.stand((number, 0), held) == Some(Stand::Out)
            {
                splits.insert(part.number, (held.path(), (number, 0)));
            }
        }
        for (path, at) in splits.into_values() {
            let own = opened.state.read.get(&at);
            if let Some(own) = own
                && let Ok(file) = open_again(&opened.place(&path))
            {
                let _ = dress(&file, own.modified, own.mode);
                self.target.wrote(&file).map_err(|wrong| self.halt(wrong))?;
            }
        }
        folders.sort_unstable_by(|(a, _), (b, _)| b.cmp(a));
        for (path, at) in folders {
            let place = opened.place(&path);
            let own = opened.state.read.get(&at);
            if let Some(own) = own
                && let Ok(folder) = open_folder(&place)
            {
                // Whatever it was before, its owner can use it.
                let _ = dress(&folder, own.modified, own.mode | 0o700);
                self.target.touched(&place);
            }
        }
        Ok(())
    }

    /// Why nothing of it came out. None when something did, or when there's
    /// nothing in it. Folders alone are nothing.
    fn nothing_came(&self, opened: &Opened) -> Ran<Option<NotOut>> {
        let mut first = None;
        for (number, piece) in opened.pieces()? {
            self.goes_on()?;
            for (at, held) in (0..).zip(&piece?.holds) {
                match opened.stand((number, at), held) {
                    Some(Stand::Not(why)) => drop(first.get_or_insert(why)),
                    Some(_) if held.what != What::Folder => return Ok(None),
                    _ => {}
                }
            }
        }
        Ok(first)
    }

    /// Names what didn't come out, and what has another name. With each bundle,
    /// whether it came out: anything of it, or there's nothing in it.
    fn lists(&mut self) -> Ran<Vec<bool>> {
        let is_many = self.job.asked.what.is_many();
        let outer = self.outer()?;
        let coming = |name: &str| File::create(self.record.join(name).with_extension("coming"));
        let mut missing = BufWriter::new(coming("missing")?);
        let mut renamed = BufWriter::new(coming("renamed")?);
        let (mut counted, mut renames) = (Missing::default(), 0);
        let (mut done, mut came) = (Vec::new(), Vec::new());
        for (at, (one, folder)) in self.folders().enumerate() {
            let bundle = is_many.then(|| one.name.clone());
            let mut tally = Tally::default();
            let mut rename = |renamed_one: &RenamedOne| {
                renames += 1;
                add_line(&mut renamed, renamed_one)
            };
            let mut miss = |path: String, what, why| {
                counted.add(what);
                let bundle = bundle.clone();
                add_line(
                    &mut missing,
                    &MissingOne {
                        bundle,
                        path,
                        what,
                        why,
                    },
                )
            };
            let opened = self.open(at + 1, PathBuf::new())?;
            let nothing = self.nothing_came(&opened)?;
            let mut splits = HashSet::new();
            for (number, piece) in opened.pieces()? {
                self.goes_on()?;
                for (at, held) in (0..).zip(&piece?.holds) {
                    let Some(stand) = opened.stand((number, at), held) else {
                        continue;
                    };
                    let part = held.part.as_ref();
                    if part.is_some_and(|part| !splits.insert(part.number)) {
                        continue;
                    }
                    let path = held.path();
                    let own = || text(within(&path).unwrap_or(&path)).0;
                    // Its folders go too when that's all there is of it.
                    let why = match stand {
                        Stand::Not(why) => Some(why),
                        Stand::Out | Stand::Undone => nothing,
                    };
                    if let Some(why) = why {
                        let only = self.job.only.as_ref().and_then(|only| only.chain.last());
                        miss(
                            only.map_or_else(own, |file| file.path.clone()),
                            held.what,
                            why,
                        )?;
                        continue;
                    }
                    if held.what == What::File {
                        tally.add(part.map_or(held.size, |part| part.of));
                    }
                    if let Some(now) = opened.names.now(&path)
                        && self.job.only.is_none()
                    {
                        rename(&RenamedOne {
                            bundle: bundle.clone(),
                            path: own(),
                            now: now.to_string_lossy().into_owned(),
                        })?;
                    }
                }
            }
            // An empty one is there when its folder is.
            let is_out = nothing.is_none();
            if let Some(outer) = outer.as_ref().filter(|_| is_out)
                && outer.names.place(&folder).as_os_str() != OsStr::new(&one.name)
            {
                renames += 1;
                let now = outer.names.place(&folder).to_string_lossy().into_owned();
                let path = one.name.clone();
                let bundle = None;
                add_line(&mut renamed, &RenamedOne { bundle, path, now })?;
            }
            came.push(is_out);
            // The owner went on without these when it was saved, or they were
            // lost on the drive later.
            let why = match one.no_list {
                true => NotOut::Damaged,
                false => NotOut::NotSaved,
            };
            let contents = self.record.join((at + 1).to_string()).join("contents");
            if self.job.only.is_none() {
                for content in lines::<Content>(&contents)? {
                    let Content { entry, not_saved } = content?;
                    if not_saved && entry.parent.is_none() {
                        miss(entry.path, entry.what, why)?;
                    }
                }
            }
            done.push(tally);
        }
        for (file, name) in [(missing, "missing"), (renamed, "renamed")] {
            let file = file.into_inner().map_err(io::IntoInnerError::into_error)?;
            file.sync_all()?;
            let path = self.record.join(name);
            fs::rename(path.with_extension("coming"), path)?;
        }
        disk::sync_folder(&self.record)?;
        // What a file is in isn't that file.
        let done: Vec<_> = done.into_iter().map(|done| self.so_far(done)).collect();
        for (one, done) in self.job.bundles.iter_mut().zip(done) {
            one.done = done;
        }
        (self.job.missing, self.job.renamed) = (counted, renames);
        Ok(came)
    }

    /// The text that says what's missing. It has our only name that isn't one of
    /// the owner's.
    fn text(&mut self, opened: &mut Opened, came: u64) -> Ran<()> {
        if self.is_empty() {
            return Ok(());
        }
        let top = opened.top.clone();
        self.target.begin(&top).map_err(|wrong| self.halt(wrong))?;
        let made = self.target.file(&mut opened.into(), TEXT, 0);
        let (_, file) = match made {
            Ok(made) => made,
            // It's on record all the same.
            Err(Wrong::Not(_)) => return Ok(()),
            Err(wrong) => return Err(self.halt(wrong)),
        };
        let bundles = self.job.bundles.iter();
        let told = Told {
            name: &self.job.asked.name,
            at: &self.job.asked.at,
            locale: &self.job.asked.locale,
            is_many: self.job.asked.what.is_many(),
            files: bundles.clone().map(|one| one.done.files).sum(),
            of: bundles.clone().map(|one| one.done.files).sum::<u64>() + self.job.missing.files,
            missing: self.job.missing,
            bundles: came,
            of_bundles: (bundles.count() + self.job.asked.not_in.len()) as u64,
            not_in: &self.job.asked.not_in,
            folder: &self.record,
        };
        let mut to = BufWriter::new(&file);
        let written = self.words.write(&told, &mut to).and_then(|()| to.flush());
        drop(to);
        written.map_err(|error| self.halt(self.target.wrong(error)))?;
        self.target.wrote(&file).map_err(|wrong| self.halt(wrong))?;
        self.target.sync().map_err(|wrong| self.halt(wrong))
    }

    /// Takes the one file out of what it's in, and says whether it came.
    fn out_of_file(&mut self) -> Ran<bool> {
        let only = self.job.only.as_ref();
        let Some(entry) = only.and_then(|only| only.chain.last()).cloned() else {
            return Ok(true);
        };
        let why = match (self.comes_out(&entry), self.job.early) {
            (Ok(None), _) => return Ok(true),
            (Ok(Some(why)), _) => why,
            // Its owner doesn't wait for it any more.
            (Err(Halt::Waits(_)), Some(why)) if self.target.is_ours() => why,
            (Err(halt), _) => return Err(halt),
        };
        let path = self.target.folder.join(FOUND);
        self.target
            .remove(&path)
            .map_err(|wrong| self.halt(wrong))?;
        let mut counted = Missing::default();
        counted.add(entry.what);
        let mut line = Vec::new();
        add_line(
            &mut line,
            &MissingOne {
                bundle: None,
                path: entry.path,
                what: entry.what,
                why,
            },
        )?;
        fs::write(self.record.join("missing"), line)?;
        self.job.missing = counted;
        if let Some(one) = self.job.bundles.first_mut() {
            one.done = Tally::default();
        }
        Ok(false)
    }

    /// Why it never will, if that's so. What's unpacked on the way goes into our
    /// folder too, so the journal's disk needs no room for it.
    fn comes_out(&mut self, entry: &Entry) -> Ran<Option<NotOut>> {
        let Some(only) = self.job.only.clone() else {
            return Ok(None);
        };
        let outside = self.result()?;
        let outside = walk::open(&outside);
        let (outside, _) = outside.map_err(|error| self.halt(self.target.wrong(error)))?;
        let inside = self.inside();
        self.target
            .begin(&inside)
            .map_err(|wrong| self.halt(wrong))?;
        let found = self.target.beside(FOUND);
        let (_, file) = found.map_err(|wrong| self.halt(wrong))?;
        let size = entry.size.unwrap_or(0);
        if !self.target.takes(size) {
            return Ok(Some(NotOut::TooLargeThere));
        }
        self.has_room(size)?;
        let goal = &self.goal().folder;
        let room = |bytes: u64| {
            let free = self.workspace.room_for_out(goal)?;
            match free.checked_sub(bytes) {
                Some(left) => Ok(left),
                None => Err(WorkError::NoRoom(bytes - free)),
            }
        };
        let is_locked = only.chain.iter().any(|entry| entry.behind_password);
        let bundle = self.job.bundles.first().filter(|_| is_locked);
        let password = match bundle.map(|one| self.workspace.password_of(&one.id)) {
            None | Some(Err(WorkError::NeedsPassword)) => None,
            Some(password) => password?,
        };
        let here = Here {
            folder: &self.target.folder,
            room: &room,
            stop: &self.workspace.stop,
            password: password.as_ref(),
        };
        match out_of(outside, &only.chain, &file, &here) {
            Ok(()) => {
                if let Some(at) = entry.modified.as_deref().and_then(moment) {
                    let _ = dress(&file, at, 0o600);
                }
                self.target.wrote(&file).map_err(|wrong| self.halt(wrong))?;
                self.target.sync().map_err(|wrong| self.halt(wrong))?;
                if let Some(one) = self.job.bundles.first_mut() {
                    one.done = one.of;
                }
                Ok(None)
            }
            Err(WorkError::NoRoom(free_up)) => {
                if !self.target.is_ours() {
                    return Err(Halt::Waits(OutWait::TargetGone));
                }
                let free_up = free_up.max(LEAST);
                Err(Halt::Waits(match self.on_journals_disk {
                    true => OutWait::NoRoom { free_up },
                    false => OutWait::TargetFull { free_up },
                }))
            }
            // What it's in goes when this is over, and it can be the last one
            // there is. So that disk gets another chance, whatever it said.
            Err(WorkError::Workspace(error)) => match self.target.wrong(error) {
                Wrong::Not(why @ NotOut::TooLargeThere) => Ok(Some(why)),
                wrong => Err(self.halt(wrong)),
            },
            Err(_) if !self.target.is_ours() => Err(Halt::Waits(OutWait::TargetGone)),
            // Its owner removed that in the meantime.
            Err(error @ WorkError::NeedsPassword) => Err(Halt::Work(error)),
            // It reads as something else now, or it doesn't read.
            Err(_) => Ok(Some(NotOut::Damaged)),
        }
    }

    /// Where what came out is, until it gets its name.
    fn result(&self) -> Ran<PathBuf> {
        if self.job.only.is_none() {
            return Ok(self.inside());
        }
        let opened = self.open(1, self.inside())?;
        for (number, piece) in opened.pieces()? {
            let piece = piece?;
            let mut holds = (0..).zip(&piece.holds);
            let is_it = |(at, held): &(u32, &Held)| opened.stand((number, *at), held).is_some();
            if let Some((_, held)) = holds.find(is_it) {
                return Ok(opened.place(&held.path()));
            }
        }
        Err(Halt::Work(WorkError::Damaged))
    }

    /// What gets the name. Whether it has it already, and nobody wrote that
    /// down.
    fn before_its_name(&self) -> Ran<(PathBuf, bool)> {
        let result = match self.is_in_file() {
            true => self.target.folder.join(FOUND),
            false => self.result()?,
        };
        let called = self.job.called.as_ref();
        let called = called.map(|name| self.goal().folder.join(name.path()));
        let is_named = called.is_some_and(|called| !isnt_there(&called)) && isnt_there(&result);
        Ok((result, is_named))
    }

    /// Everything is there, so it gets its own name. Nothing that has that name
    /// is ever touched. False when somebody took it.
    fn name(&mut self) -> Ran<bool> {
        let (result, is_named) = self.before_its_name()?;
        if is_named {
            return self.has_its_name().map(|()| true);
        }
        if isnt_there(&result) {
            return match self.target.is_ours() {
                true => Ok(false),
                false => Err(Halt::Waits(OutWait::TargetGone)),
            };
        }
        let goal = self.goal().folder.clone();
        let is_file = self.job.only.is_some();
        let mut kind = match self.takes()?.any_name {
            true => NameKind::Any,
            false => NameKind::Plain,
        };
        let mut number = 1;
        loop {
            self.goes_on()?;
            let own = self.own_name(kind);
            let name = numbered(&own, if number == 1 { 0 } else { number }, !is_file);
            let path = goal.join(&name);
            match self.is_taken(&path) {
                Ok(false) => {}
                Ok(true) => {
                    number += 1;
                    continue;
                }
                Err(error) if kind.is_next(&error) => continue,
                Err(error) => return Err(self.halt(self.target.wrong(error))),
            }
            self.job.called = Some(StoredPath::from(&PathBuf::from(&name)));
            self.save()?;
            // For a test, a disk can be one that doesn't know how to refuse.
            let renamed = match self.workspace.disks.step(Step::Make, &path) {
                Err(error) if error.kind() == io::ErrorKind::Unsupported => {
                    rename_after_a_look(&result, &path)
                }
                Err(error) => Err(error),
                Ok(()) => rename(&result, &path),
            };
            match renamed {
                Ok(()) => return self.has_its_name().map(|()| true),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
                Err(error) if kind.is_next(&error) => {}
                Err(error) => return Err(self.halt(self.target.wrong(error))),
            }
        }
    }

    /// Whether something has this name. That it can't be seen is neither, or a
    /// disk that's gone would seem to have every name there is.
    fn is_taken(&self, path: &Path) -> io::Result<bool> {
        self.workspace.disks.step(Step::Look, path)?;
        match fs::symlink_metadata(path) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn has_its_name(&mut self) -> Ran<()> {
        let goal = self.goal().folder.clone();
        self.target.touched(&goal);
        self.target.sync().map_err(|wrong| self.halt(wrong))?;
        self.job.phase = Phase::Clear { stopped: false };
        self.save()
    }

    /// Our folder goes.
    fn clear(&mut self, stopped: bool) -> Ran<()> {
        let is_named = || self.before_its_name().is_ok_and(|(_, is_named)| is_named);
        // It was too late to stop it.
        let is_late = stopped && self.target.is_ours() && is_named();
        let stopped = stopped && !(is_late && self.has_its_name().is_ok());
        let is_there = self.job.part.is_some() && self.workspace.is_goal(self.goal());
        let left = match self.job.part.is_some() {
            false => false,
            true if !is_there => true,
            true => match self.target.clear() {
                Ok(()) => false,
                // It isn't ours any more, or the disk went while we did it.
                Err(Wrong::Gone) => {
                    !isnt_there(&self.target.folder) || !self.workspace.is_goal(self.goal())
                }
                Err(Wrong::Now(error)) => return Err(for_now(error)),
                // What came out has its name, and this is only what's left.
                Err(_) => true,
            },
        };
        self.job.left = left;
        self.job.rest = match stopped {
            true => OutRest::Stopped,
            false => OutRest::Done,
        };
        self.job.ended = Some(jiff::Timestamp::now().to_string());
        self.save()
    }
}

/// A bundle can be called anything.
fn of_bundle(name: &str) -> Vec<u8> {
    match name {
        "" | "." | ".." => b"bundle".to_vec(),
        name => name.replace('/', "_").into_bytes(),
    }
}

/// Somebody wants it to end, or it's about the computer right now.
fn for_now(error: io::Error) -> Halt {
    match error.kind() {
        io::ErrorKind::Interrupted => Halt::Ends,
        _ => error.into(),
    }
}

fn is_gone(from: &Has<'_>) -> Halt {
    let place = from.place.clone();
    Halt::Waits(OutWait::PlaceGone { place })
}

fn own_of(held: u32, member: &Member) -> Own {
    Own {
        held,
        modified: member.modified,
        mode: member.mode,
        link: (!member.link.is_empty()).then(|| hex(&member.link)),
    }
}

/// Whether that was it, going by its fingerprint. An error is the writing's, or
/// somebody wants this to end.
fn pour(
    workspace: &Workspace<'_>,
    from: &mut dyn Read,
    to: &mut File,
    held: &Held,
) -> io::Result<bool> {
    let (mut sha256, mut left) = (Sha256::new(), held.size);
    let most = usize::try_from(held.size).unwrap_or(CHUNK).min(CHUNK);
    let mut chunk = vec![0; most];
    while left > 0 {
        if workspace.stop.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let _asking = asking();
        let most = usize::try_from(left).unwrap_or(CHUNK).min(chunk.len());
        let read = match from.read(&mut chunk[..most]) {
            Ok(0) | Err(_) => return Ok(false),
            Ok(read) => read,
        };
        to.write_all(&chunk[..read])?;
        sha256.update(&chunk[..read]);
        left -= read as u64;
    }
    let is = hex(&sha256.finalize());
    Ok(held.sha256.as_ref().is_none_or(|was| *was == is))
}

/// A file of ours that's there already. A link in its place isn't followed.
fn open_again(path: &Path) -> io::Result<File> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        let no_link = rustix::fs::OFlags::NOFOLLOW.bits().cast_signed();
        private_options().custom_flags(no_link).open(path)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        let no_link = disk::OPEN_REPARSE_POINT;
        private_options().custom_flags(no_link).open(path)
    }
    #[cfg(not(any(unix, windows)))]
    private_options().open(path)
}

/// Gives something a name that nothing else has.
pub(crate) fn rename(from: &Path, to: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use rustix::fs::{CWD, RenameFlags, renameat_with};
        use rustix::io::Errno;
        match renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE) {
            Err(Errno::INVAL | Errno::NOTSUP | Errno::NOSYS) => {}
            renamed => return Ok(renamed?),
        }
    }
    #[cfg(windows)]
    return disk::patiently(|| {
        solstone_core_journal_io::windows_rename_new(&disk::whole(from), &disk::whole(to))
    });
    #[cfg(not(windows))]
    rename_after_a_look(from, to)
}

/// Where the disk doesn't know how to refuse.
fn rename_after_a_look(from: &Path, to: &Path) -> io::Result<()> {
    match isnt_there(to) {
        true => fs::rename(from, to),
        false => Err(io::ErrorKind::AlreadyExists.into()),
    }
}

fn add_line(to: &mut impl Write, line: &impl serde::Serialize) -> io::Result<()> {
    serde_json::to_writer(&mut *to, line)?;
    to.write_all(b"\n")
}

/// When a file in a zip was last changed. Most have no zone, and then it's the
/// time on the owner's clock.
fn moment(date: &str) -> Option<Moment> {
    let at: jiff::Timestamp = match date.parse() {
        Ok(at) => at,
        Err(_) => {
            let date: jiff::civil::DateTime = date.parse().ok()?;
            let here = jiff::tz::TimeZone::system();
            date.to_zoned_datetime(here).ok()?.timestamp()
        }
    };
    let at = at.as_nanosecond();
    let seconds = i64::try_from(at.div_euclid(1_000_000_000)).ok()?;
    let over = u32::try_from(at.rem_euclid(1_000_000_000)).ok()?;
    Some((seconds, over))
}
