// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The work on the bundles that nobody waits for. It does what the owner asked
//! for, then whatever follows from the records, one thing at a time, and ends
//! when there's nothing left.
//!
//! It says nothing at all. What goes wrong can have a file's name or a piece of
//! its text in it, and whoever started this keeps what it says.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use solstone_core_bundles::{
    Ask, Asked, Disks, Facts, JournalDisk, JournalKey, KEPT_FAILING, Recovery, Room, ThisComputer,
    Todo, WorkError, Workspace, no_answer_for,
};
use solstone_core_bundles_search::Search;
use solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks;
use solstone_core_removals::Surface;

use crate::words::Catalog;
use crate::{Bundles, Done, JournalError};

/// So that a journal that changed doesn't keep an old one of these forever.
const LONGEST: Duration = Duration::from_secs(24 * 60 * 60);
const LOOK: Duration = Duration::from_millis(200);
/// A drive that says nothing for this long is spinning up, or failing.
const QUIET: Duration = Duration::from_secs(60);
/// How often that's said.
const SAY_SO: Duration = Duration::from_secs(3);
/// Somebody works by hand, or moves a bundle to the Trash.
const BUSY: Duration = Duration::from_millis(500);

/// How many files are read at the same time. There are others who want to get
/// something done.
const AT_ONCE: usize = 2;

/// What the work is done with.
pub struct Tools<'a> {
    pub room: &'a (dyn Room + Sync),
    pub disks: &'a (dyn Disks + Sync),
    pub recovery: &'a (dyn Recovery + Sync),
}

/// How the work that's being done right now can be ended.
struct Ends {
    /// Whoever started this wants it to end.
    asked: Arc<AtomicBool>,
    now: Arc<AtomicBool>,
    soon: Arc<AtomicBool>,
    /// What's worked on, by its id. Stopping that one doesn't wait.
    on: Mutex<Option<String>>,
    over: (Mutex<bool>, Condvar),
    began: Instant,
}

impl Ends {
    fn is_set(&self) -> bool {
        self.now.load(Ordering::Relaxed) || self.soon.load(Ordering::Relaxed)
    }

    /// Nothing more is begun after this.
    fn is_last(&self, journal: &Path) -> bool {
        self.asked.load(Ordering::Relaxed)
            || self.began.elapsed() >= LONGEST
            || whole_journal_restore_blocks(journal)
    }

    fn begins(&self, todo: &Todo) {
        let on = match todo {
            Todo::List(bundle) | Todo::Save { bundle, .. } | Todo::Sort(bundle) => Some(bundle),
            Todo::Import { bundle, .. } | Todo::Index(bundle) => Some(bundle),
            Todo::Out(id) => Some(id),
            Todo::Clear(_)
            | Todo::Tidy(_)
            | Todo::Check(_)
            | Todo::Renew(_)
            | Todo::TakeIn(_)
            | Todo::ReadRest(_) => None,
        };
        *self.on.lock().unwrap_or_else(PoisonError::into_inner) = on.cloned();
        self.now.store(false, Ordering::Relaxed);
        self.soon.store(false, Ordering::Relaxed);
    }

    /// Looks around until it's over.
    fn watch(&self, journal: &Path, workspace: &Workspace<'_>) {
        let mut said = false;
        let mut quiet = None;
        loop {
            let (over, told) = &self.over;
            let over = over.lock().unwrap_or_else(PoisonError::into_inner);
            let wait = told.wait_timeout_while(over, LOOK, |over| !*over);
            if *wait.unwrap_or_else(PoisonError::into_inner).0 {
                return;
            }
            let is_quiet = no_answer_for().is_some_and(|long| long >= QUIET);
            if is_quiet && quiet.is_none_or(|said: Instant| said.elapsed() >= SAY_SO) {
                // It only matters to who's looking.
                let _ = workspace.is_waiting_for_a_drive();
                quiet = Some(Instant::now());
            }
            if self.asked.load(Ordering::Relaxed) {
                self.now.store(true, Ordering::Relaxed);
                if !said {
                    // It may not get the time to end in order.
                    said = workspace.was_asked_to_end().is_ok();
                }
                continue;
            }
            let asks = workspace.asks().unwrap_or_default();
            let on = self.on.lock().unwrap_or_else(PoisonError::into_inner);
            let goes = |asked: &Asked| match &asked.ask {
                Ask::Stop { bundle: id } | Ask::StopOut { id } => on.as_ref() == Some(id),
                Ask::TakeOn(handed) => on.is_some() && handed.replaces == *on,
                // To end in order would take that drive.
                Ask::Lost { .. } => true,
                _ => false,
            };
            if asks.iter().any(goes) {
                self.now.store(true, Ordering::Relaxed);
            } else if !asks.is_empty() || workspace.is_wanted() || self.is_last(journal) {
                self.soon.store(true, Ordering::Relaxed);
            }
        }
    }
}

/// Whether there's anything to do. This goes by the journal's own records, and
/// asks no drive. Once after each start, nobody knows where the drives were.
pub fn is_work_left(journal: &Path, just_started: bool) -> bool {
    let (room, key) = (JournalDisk(journal.into()), JournalKey(journal.into()));
    let stop = Arc::new(AtomicBool::new(false));
    let workspace =
        Workspace::new(journal, &room, Arc::clone(&stop)).with_places(&ThisComputer, &key);
    if just_started {
        // Without that, a drive that came back while the journal was off is only
        // looked at when it's used, and that's all it costs when it fails.
        let _ = workspace.forget_looks();
    }
    if workspace.asks().is_ok_and(|asks| !asks.is_empty()) {
        return true;
    }
    if workspace.has_to_look_for_drives().unwrap_or(false) {
        return true;
    }
    let search = Search::new(journal, &room, &stop);
    let todo = workspace.facts().map_err(JournalError::from);
    todo.and_then(|facts| Bundles::new(journal, &workspace).todo(&facts, search))
        .is_ok_and(|todo| !todo.is_empty())
}

/// Does all there is to do. `asked` is for ending it.
pub fn work(journal: &Path, tools: &Tools<'_>, asked: Arc<AtomicBool>) -> Done<()> {
    let ends = Ends {
        asked,
        now: Arc::default(),
        soon: Arc::default(),
        on: Mutex::default(),
        over: Default::default(),
        began: Instant::now(),
    };
    let workspace = || {
        Workspace::new(journal, tools.room, Arc::clone(&ends.now))
            .with_places(tools.disks, tools.recovery)
            .ending_with(Arc::clone(&ends.soon))
            .reading_at_once(AT_ONCE)
    };
    let own = workspace();
    let Some(_only) = own.only_one_works()? else {
        return Ok(());
    };
    std::thread::scope(|scope| {
        scope.spawn(|| ends.watch(journal, &workspace()));
        let _over = Over(&ends);
        Work {
            journal,
            tools,
            ends: &ends,
            bundles: Bundles::new(journal, &own),
            workspace: &own,
            tried: HashMap::new(),
        }
        .run()
    })
}

/// Says that it's over, also when something panics.
struct Over<'a>(&'a Ends);

impl Drop for Over<'_> {
    fn drop(&mut self) {
        let (over, told) = &self.0.over;
        *over.lock().unwrap_or_else(PoisonError::into_inner) = true;
        told.notify_all();
    }
}

struct Work<'a> {
    journal: &'a Path,
    tools: &'a Tools<'a>,
    ends: &'a Ends,
    workspace: &'a Workspace<'a>,
    bundles: Bundles<'a>,
    /// What was done, and how far it was then.
    tried: HashMap<Todo, u64>,
}

impl Work<'_> {
    fn run(&mut self) -> Done<()> {
        while !self.ends.is_last(self.journal) {
            if self.workspace.is_wanted() {
                std::thread::sleep(BUSY);
                continue;
            }
            if let Some(asked) = self.workspace.asks()?.into_iter().next() {
                self.ask(&asked)?;
                continue;
            }
            match self.workspace.look_for_drives() {
                Err(WorkError::Busy) => {
                    std::thread::sleep(BUSY);
                    continue;
                }
                looked => looked?,
            }
            let facts = self.workspace.facts()?;
            let all = self.bundles.todo(&facts, self.search())?;
            let next = all.iter().find(|todo| {
                let far = self.workspace.how_far(todo);
                self.tried.get(todo) != Some(&far)
            });
            let Some(todo) = next else {
                // It was done, and it's still there. Whoever looks the next time
                // would only do it again.
                return Ok(self.workspace.were_tried(&all, &facts)?);
            };
            self.todo(todo)?;
        }
        Ok(())
    }

    fn search(&self) -> Search<'_> {
        Search::new(self.journal, self.tools.room, &self.ends.now)
    }

    /// Does this, unless it ended everything too often already.
    fn todo(&mut self, todo: &Todo) -> Done<()> {
        let (what, far) = (format!("{todo:?}"), self.workspace.how_far(todo));
        self.ends.begins(todo);
        if !self.workspace.begins(&what, far)? {
            return match self.give_up(todo) {
                Err(JournalError::Work(WorkError::Busy)) => {
                    std::thread::sleep(BUSY);
                    Ok(())
                }
                given_up => given_up.and_then(|()| Ok(self.workspace.is_over(&what)?)),
            };
        }
        self.has_begun()?;
        let done = self.does(todo);
        self.workspace.is_over(&what)?;
        match done {
            Err(JournalError::Work(WorkError::Busy)) => std::thread::sleep(BUSY),
            // What went wrong is on record, or it's tried again another time.
            _ if self.ends.is_set() => {}
            _ => drop(self.tried.insert(todo.clone(), far)),
        }
        Ok(())
    }

    /// Whoever asked for the end while this was written down asked too early to
    /// have it taken back.
    fn has_begun(&self) -> Done<()> {
        match self.ends.asked.load(Ordering::Relaxed) {
            true => Ok(self.workspace.was_asked_to_end()?),
            false => Ok(()),
        }
    }

    fn give_up(&mut self, todo: &Todo) -> Done<()> {
        if let Todo::Import { bundle, file } = todo {
            let code = Some(KEPT_FAILING.to_owned());
            return self.bundles.no_import(bundle, *file, code);
        }
        if !self.workspace.give_up(todo)? {
            // No record says it, so this does.
            let facts = self.workspace.facts()?;
            self.workspace
                .were_tried(std::slice::from_ref(todo), &facts)?;
        }
        Ok(())
    }

    fn does(&self, todo: &Todo) -> Done<()> {
        match todo {
            Todo::Clear(old) => self.workspace.clear(old)?,
            Todo::Import { bundle, file } => self.bundles.import_wanted(bundle, *file)?,
            Todo::List(bundle) => drop(self.workspace.resume(bundle)?),
            Todo::Sort(bundle) => drop(self.bundles.parts(bundle)?),
            Todo::Save { bundle, place } => self.workspace.save_to(bundle, place)?,
            Todo::Renew(place) => self.workspace.renew_place(place)?,
            Todo::Tidy(place) => self.workspace.tidy_place(place)?,
            Todo::TakeIn(place) => {
                let trashed = self.bundles.trashed()?;
                self.workspace.take_in(place, &trashed)?;
            }
            Todo::ReadRest(place) => {
                let trashed = self.bundles.trashed()?;
                self.workspace.read_rest(place, &trashed)?;
            }
            Todo::Index(bundle) => drop(self.search().prepare(bundle)),
            Todo::Check(place) => drop(self.workspace.check_place(place)?),
            Todo::Out(id) => self.workspace.go_on_out(id, &Catalog)?,
        }
        Ok(())
    }

    /// Changes what the records say, and then there's no ask any more.
    fn ask(&mut self, asked: &Asked) -> Done<()> {
        let what = asked.name();
        if !self.workspace.begins(what, 0)? {
            let code = KEPT_FAILING.to_owned();
            self.workspace.is_done(asked, Err(code))?;
            return Ok(self.workspace.is_over(what)?);
        }
        self.has_begun()?;
        let done = self.asked(&asked.ask);
        self.workspace.is_over(what)?;
        let how = match done {
            Err(JournalError::Work(WorkError::Busy)) => {
                std::thread::sleep(BUSY);
                return Ok(());
            }
            done => done.map_err(|error| error.to_string()),
        };
        // It's all tried again when somebody asks for something.
        self.tried.clear();
        self.workspace.try_again()?;
        Ok(self.workspace.is_done(asked, how)?)
    }

    /// With the place, when it was to add one.
    fn asked(&self, ask: &Ask) -> Done<Option<String>> {
        match ask {
            Ask::TakeOn(handed) => self.workspace.take_on(handed.clone())?,
            Ask::GoOn { bundle, without } => self.workspace.go_on(bundle, without.as_deref())?,
            Ask::Stop { bundle } => match self.workspace.clear(bundle) {
                // It's gone, and that's what was asked for.
                Err(WorkError::NoSuchBundle) => {}
                cleared => cleared?,
            },
            Ask::Unlock {
                bundle,
                save,
                sealed,
            } => is_there(self.workspace.unlock(bundle, *save, sealed))?,
            Ask::RemovePassword { bundle } => {
                is_there(self.workspace.remove_password(bundle))?;
            }
            Ask::Place {
                folder,
                kind,
                volume,
                number,
                typed,
                joins,
            } => {
                let (volume, typed) = (volume.as_deref(), typed.as_ref());
                let chosen = self
                    .workspace
                    .choose_place(folder, *kind, volume, *number, typed, *joins)?;
                return Ok(Some(chosen.id));
            }
            Ask::Check { place } => self.workspace.want_check(place)?,
            Ask::StopCheck { place } => self.workspace.stop_check(place)?,
            Ask::Lost { place, at } => self.workspace.lose_place(place, at)?,
            Ask::TryPlaceAgain { place } => self.workspace.try_place_again(place)?,
            Ask::Off => self.workspace.turn_off()?,
            Ask::Import { bundle, file } => self.bundles.want_import(bundle, *file)?,
            Ask::Remove { bundle, item, from } => {
                let from = serde_json::from_value(from.clone()).unwrap_or(Surface::Cli);
                self.bundles.remove_as(bundle, item, from)?;
            }
            Ask::TakeOut(asked) => self.workspace.take_out(asked)?,
            Ask::StopOut { id } => is_there(self.workspace.stop_out(id))?,
            Ask::FinishOut { id } => is_there(self.workspace.finish_out(id))?,
            Ask::TryOutAgain { id } => is_there(self.workspace.try_out_again(id))?,
            Ask::ForgetOut { id } => is_there(self.workspace.forget_out(id))?,
        }
        Ok(None)
    }
}

/// One that was seen already is gone, and nobody wants anything of it.
fn is_there(done: Result<(), WorkError>) -> Result<(), WorkError> {
    match done {
        Err(WorkError::NoSuchBundle) => Ok(()),
        done => done,
    }
}

impl Bundles<'_> {
    /// All there is to do, whoever does it.
    pub fn todo(&self, facts: &Facts, search: Search<'_>) -> Done<Vec<Todo>> {
        let mut records = self.workspace.records()?;
        records.imports = self.wanted_imports()?;
        records.unsorted = self.unsorted()?;
        records.unsearched = search.missing(facts.since.room).unwrap_or_default();
        Ok(self.workspace.untried(records.next(facts), facts))
    }
}
