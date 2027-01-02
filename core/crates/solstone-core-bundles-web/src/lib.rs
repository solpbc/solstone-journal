// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the pages for bundles ask the journal, and what they can have done.
//!
//! A read asks the journal's own records, and only four of them ask a drive,
//! for a few seconds at most. An action writes down what the owner wants and
//! answers at once. The work itself goes on in the background, in a process of
//! its own.
//!
//! Who may see any of this at all is for whoever serves these routes to say.

mod answer;
mod bring;
mod bundles;
mod doing;
mod inside;
mod key;
mod lines;
mod out;
mod owner;
mod password;
mod places;
mod setup;
mod strip;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::Router;
use axum::routing::{get, post};
use solstone_core_bundles::{
    Ask, Disks, JournalDisk, JournalKey, Recovery, Room, ThisComputer, Workspace,
};

use crate::answer::{Answer, No};
use crate::lines::Lines;
use crate::setup::Seen;

/// What the routes need of the computer they're on.
pub struct Tools {
    pub disks: Arc<dyn Disks + Send + Sync>,
    pub recovery: Arc<dyn Recovery + Send + Sync>,
    pub room: Arc<dyn Room + Send + Sync>,
    /// Has the work in the background begin, if it isn't going on.
    pub begin: Arc<dyn Fn() + Send + Sync>,
    /// Where the owner's own folders are.
    pub home: Option<PathBuf>,
}

pub(crate) struct Archive {
    journal: PathBuf,
    tools: Tools,
    lines: Arc<Lines>,
    /// Every drive that was ever listed, by its number less one.
    seen: Mutex<Vec<Seen>>,
    /// When this began, as a part of every drive's id. A page from before that
    /// can't name another drive by accident.
    run: String,
    /// Held while something is written down after looking whether it's there.
    writing: Mutex<()>,
    /// Held while an ask is written, and for nothing else.
    asking: Mutex<()>,
    /// What a lost bundle has that the one instead of it doesn't. Neither of
    /// them changes, and it takes a while with large ones.
    lacking: Mutex<Lacking>,
}

/// By that bundle, and the other one.
type Lacking = HashMap<(String, String), Arc<Vec<String>>>;

impl Archive {
    pub(crate) fn workspace(&self) -> Workspace<'_> {
        let tools = &self.tools;
        Workspace::new(&self.journal, &*tools.room, Arc::default())
            .with_places(&*tools.disks, &*tools.recovery)
    }

    /// Asks something that's on a drive, and doesn't wait for it forever. None
    /// when it took longer than that.
    pub(crate) fn of_drive<T: Send + 'static>(
        self: &Arc<Self>,
        drive: &Path,
        most: Duration,
        ask: impl FnOnce(&Workspace<'_>) -> T + Send + 'static,
    ) -> Option<T> {
        let archive = Arc::clone(self);
        self.lines.ask(drive, most, move || {
            ask(&archive.workspace().for_a_question())
        })
    }

    pub(crate) fn writing(&self) -> MutexGuard<'_, ()> {
        self.writing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes down what the owner wants.
    pub(crate) fn wants(&self, ask: &Ask) -> Answer<()> {
        let _asking = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(self.workspace().ask(ask)?)
    }

    /// Most of it isn't there until the owner has picked a drive.
    pub(crate) fn is_on(&self) -> Answer<()> {
        let places = self.workspace().known_places()?;
        match places.iter().any(|place| !place.off) {
            true => Ok(()),
            false => Err(No::missing("not_on")),
        }
    }
}

/// The routes, on this computer.
pub fn routes(journal: impl Into<PathBuf>) -> Router {
    let journal = journal.into();
    let root = journal.clone();
    routes_with(
        journal.clone(),
        Tools {
            disks: Arc::new(ThisComputer),
            recovery: Arc::new(JournalKey(journal.clone())),
            room: Arc::new(JournalDisk(journal)),
            begin: Arc::new(move || begin(&root)),
            home: std::env::home_dir(),
        },
    )
}

/// Asks the supervisor. It also looks by itself every minute, so nothing is
/// lost when it doesn't hear this.
fn begin(journal: &Path) {
    let command = solstone_core_system::partition::canonical_journal_command(["__bundles", "work"]);
    let request = serde_json::json!({
        "tract": "supervisor", "event": "request", "cmd": command, "ref": "bundles-work",
    });
    let socket = journal.join("health/callosum.sock");
    let sender = solstone_core_callosum::CallosumOneShotSender::new(socket, Duration::from_secs(2));
    let _ = sender.send_line(&format!("{request}\n"));
}

pub fn routes_with(journal: impl Into<PathBuf>, tools: Tools) -> Router {
    let archive = Arc::new(Archive {
        journal: journal.into(),
        tools,
        lines: Arc::default(),
        seen: Mutex::default(),
        run: format!("{:x}", jiff::Timestamp::now().as_nanosecond()),
        writing: Mutex::default(),
        asking: Mutex::default(),
        lacking: Mutex::default(),
    });
    let api = Router::new()
        .route("/now", get(strip::now))
        .route("/off", post(setup::off))
        .route("/drives", get(setup::drives))
        .route("/key/instructions", get(setup::instructions))
        .route("/key/test", get(key::asks).post(key::tries))
        .route("/places", get(places::all).post(setup::add))
        .route("/places/new", get(setup::newest))
        .route("/places/{place}", get(places::one))
        .route("/places/{place}/check", post(places::check))
        .route("/places/{place}/stop", post(places::stop))
        .route("/places/{place}/try_again", post(places::try_again))
        .route("/places/{place}/lost", post(places::lost))
        .route("/places/{place}/name", post(places::name))
        .route("/places/{place}/kind", post(places::kind))
        .route("/browse", get(bring::browse))
        .route("/look", post(bring::look))
        .route("/bundles", get(bundles::all).post(bring::take_on))
        .route("/bundles/{bundle}", get(bundles::one))
        .route("/bundles/{bundle}/left", get(bundles::left))
        .route("/bundles/{bundle}/unreadable", get(bundles::unreadable))
        .route("/bundles/{bundle}/not_in_it", get(bundles::not_in_it))
        .route("/bundles/{bundle}/name", post(doing::name))
        .route("/bundles/{bundle}/seen", post(doing::seen))
        .route("/bundles/{bundle}/stop", post(doing::stop))
        .route("/bundles/{bundle}/password", post(password::gives))
        .route("/bundles/{bundle}/password/show", post(password::shows))
        .route("/bundles/{bundle}/password/remove", post(password::removes))
        .route("/bundles/{bundle}/try_again", post(doing::try_again))
        .route(
            "/bundles/{bundle}/finish_without",
            post(doing::finish_without),
        )
        .route("/bundles/{bundle}/start_over", post(doing::start_over))
        .route("/bundles/{bundle}/add_part", post(doing::add_part))
        .route("/bundles/{bundle}/apart", post(doing::apart))
        .route(
            "/bundles/{bundle}/go_on_without",
            post(doing::go_on_without),
        )
        .route("/bundles/{bundle}/files", get(inside::files))
        .route("/bundles/{bundle}/files/{file}", get(inside::file))
        .route(
            "/bundles/{bundle}/files/{file}/preview",
            get(inside::preview),
        )
        .route("/bundles/{bundle}/copies", get(inside::copies))
        .route("/bundles/{bundle}/parts", get(doing::parts))
        .route("/bundles/{bundle}/import", post(doing::import))
        .route(
            "/bundles/{bundle}/remove",
            get(doing::before_removing).post(doing::remove),
        )
        .route("/out", get(out::all).post(out::take_out))
        .route("/out/look", post(out::look))
        .route("/out/{out}/missing", get(out::missing))
        .route("/out/{out}/renamed", get(out::renamed))
        .route("/out/{out}/stop", post(out::stop))
        .route("/out/{out}/finish", post(out::finish))
        .route("/out/{out}/try_again", post(out::try_again))
        .route("/out/{out}/seen", post(out::seen))
        .route("/search", get(inside::search))
        .route("/shared", get(inside::shared))
        .with_state(archive);
    Router::new().nest("/app/archive/api", api)
}
