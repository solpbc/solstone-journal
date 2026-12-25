// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The year's threads, its places and names, kept once worked out.
//!
//! Working them out reads every entity and every detection of the year, which
//! takes seconds on a journal of years. The last answer is shown at once and
//! worked out again behind it, but only after a look at what it rests on: one
//! that shows a place or name the owner has since hidden, or anything else
//! they took away, is never shown again, whichever process they did it in.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::owner_read::{OwnerReadRole, join_failed, spawn_blocking_work};
use solstone_core_facets::NameDaysBasis;
use solstone_core_journal_io::file_stamp::Standing;
use solstone_core_journal_io::whole_journal_restore::{
    begin_target_use, whole_journal_restore_generation,
};
use solstone_core_location::PlaceDaysBasis;
use solstone_core_location::places::PlaceStore;

use crate::kept_answer::{Answer, Found, KeptAnswers, Run, Worked};
use crate::year::{hidden_place_names, opening_year, year_view_with_threads, years_held};

/// How many answers are kept: a few megabytes each on a large journal.
const KEPT: usize = 3;
/// How old a kept answer gets before it is worked out again although nothing
/// it rests on has changed: its counts of what happened each day may have.
const FRESH_FOR: Duration = Duration::from_secs(60);
/// How long one request waits for the work before it answers that it is still
/// under way, so that no page or proxy gives up on it. The page asks again.
const WAIT: Duration = Duration::from_secs(15);

/// What an answer is kept by.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Question {
    year: String,
    today: String,
    locale: &'static str,
}

/// What a year's threads rest on. A part that couldn't be listed shows
/// nothing, so it rests on nothing.
#[derive(Debug)]
pub(crate) struct ThreadsBasis {
    pub(crate) names: Option<NameDaysBasis>,
    pub(crate) places: Option<PlaceDaysBasis>,
}

impl ThreadsBasis {
    fn standing(&self, root: &Path) -> Standing {
        let places = (self.places.as_ref()).map_or(Standing::Same, |places| places.standing(root));
        let Some(names) = &self.names else {
            return places;
        };
        if places == Standing::Withdrawn {
            return places;
        }
        let Ok(store) = PlaceStore::read_strict(root) else {
            return Standing::Withdrawn;
        };
        places.max(names.standing(root, &hidden_place_names(&store)))
    }
}

struct Threads {
    /// The view as JSON, without the brace that ends it.
    view: String,
    /// The same for two answers that list the same threads.
    version: String,
    /// Whether the places or the names couldn't be listed.
    partial: bool,
    basis: ThreadsBasis,
}

impl Threads {
    fn new((view, basis): (Value, ThreadsBasis)) -> Self {
        let partial =
            view["names_unavailable"] == json!(true) || view["places_unavailable"] == json!(true);
        let mut digest = Sha256::new();
        for part in [
            "years",
            "places",
            "names",
            "places_unavailable",
            "names_unavailable",
        ] {
            digest.update(view[part].to_string());
            digest.update([0]);
        }
        let mut version = format!("{:x}", digest.finalize());
        version.truncate(16);
        let mut view = view.to_string();
        view.pop();
        Self {
            view,
            version,
            partial,
            basis,
        }
    }

    /// The view, whether it was worked out before it was asked for, and
    /// whether a newer one is being worked out.
    fn reply(&self, kept: bool, refreshing: bool) -> Response {
        let body = format!(
            r#"{},"version":"{}","kept":{kept},"refreshing":{refreshing}}}"#,
            self.view, self.version
        );
        ([(header::CONTENT_TYPE, "application/json")], body).into_response()
    }
}

/// What a request has waited for so far.
enum Waited {
    ForNothing,
    For(Arc<Answer<Threads>>),
    InVain,
}

/// What one look at the answers comes to.
enum Next {
    Reply(Response),
    Wait(Question, Run<Threads>),
}

type WorkOut = dyn Fn(&Path, &str, &str, &str) -> (Value, ThreadsBasis) + Send + Sync;

pub(crate) struct YearThreads {
    root: PathBuf,
    kept: Arc<KeptAnswers<Question, Threads>>,
    clock: Box<dyn Fn() -> Instant + Send + Sync>,
    wait: Duration,
    work_out: Arc<WorkOut>,
}

impl YearThreads {
    pub(crate) fn new(root: PathBuf) -> Self {
        Self {
            root,
            kept: KeptAnswers::new(OwnerReadRole::YearView, KEPT),
            clock: Box::new(Instant::now),
            wait: WAIT,
            work_out: Arc::new(|root, today, year, locale| {
                year_view_with_threads(root, today, Some(year), locale)
            }),
        }
    }

    /// The threads of `year`, or of the latest year held. `after` is the
    /// version a page already shows: it is answered once there is a newer one,
    /// or that there is none, or that what it shows is withdrawn and nothing
    /// could be worked out in its place.
    pub(crate) async fn answer(
        self: Arc<Self>,
        year: Option<String>,
        locale: &'static str,
        after: Option<String>,
        today: impl Fn(&Path) -> String + Send + 'static,
    ) -> Response {
        let asked = (self.clock)();
        let until = tokio::time::Instant::now() + self.wait;
        let (threads, newer_than) = (Arc::clone(&self), after.clone());
        let mut look = spawn_blocking_work(OwnerReadRole::YearView, move || {
            let today = today(&threads.root);
            let year = year
                .unwrap_or_else(|| opening_year(&years_held(&threads.root, &today, true), &today));
            let question = Question {
                year,
                today,
                locale,
            };
            threads.look(question, newer_than.as_deref(), asked, Waited::ForNothing)
        });
        loop {
            let (question, run) = match look.await {
                Ok(Next::Reply(reply)) => return reply,
                Ok(Next::Wait(question, run)) => (question, run),
                Err(_) => return join_failed(),
            };
            // The time is looked at first: names can be hidden as fast as
            // answers are worked out, and a request waits for all the runs
            // that takes no longer than for a single long one.
            let ended = tokio::select! {
                biased;
                () = tokio::time::sleep_until(until) => return working(),
                ended = run.ended() => ended.map_or(Waited::InVain, Waited::For),
            };
            let (threads, newer_than) = (Arc::clone(&self), after.clone());
            look = spawn_blocking_work(OwnerReadRole::YearView, move || {
                threads.look(question, newer_than.as_deref(), asked, ended)
            });
        }
    }

    /// Answers from the run just waited for, or else from what is kept. Either
    /// is shown only as long as it stands at this moment: the owner can hide a
    /// name while the run that read it goes on, or while a request waits.
    fn look(
        &self,
        question: Question,
        after: Option<&str>,
        asked: Instant,
        waited: Waited,
    ) -> Next {
        let generation = whole_journal_restore_generation(&self.root);
        let first = matches!(waited, Waited::ForNothing);
        // Before what is kept: a run that ends in between has then either left
        // its answer there or is still in hand to wait for.
        let running = self.kept.running(&question, generation);
        let mut held = match waited {
            Waited::ForNothing => self.kept.kept(&question, generation),
            Waited::For(worked) => Some(worked),
            Waited::InVain => {
                return Next::Reply(match after {
                    None => join_failed(),
                    // A page keeps what it shows when the next answer fails,
                    // but not what the owner has taken away.
                    Some(version) if self.stands(&question, generation, version) => {
                        unchanged(version)
                    }
                    Some(version) => withdrawn(version),
                });
            }
        };
        let mut since = None;
        loop {
            if let Some(answer) = held {
                let threads = &answer.value;
                let standing = if answer.generation == generation {
                    threads.basis.standing(&self.root)
                } else {
                    Standing::Withdrawn
                };
                if standing == Standing::Withdrawn {
                    // Any later run will do, for it is looked at here as well.
                    since = Some(answer.began + Duration::from_nanos(1));
                } else if let Some(version) = after
                    && (version == threads.version
                        || threads.partial && self.stands(&question, generation, version))
                {
                    return match running {
                        Some(run) if first => Next::Wait(question, run),
                        _ => Next::Reply(unchanged(version)),
                    };
                } else {
                    let now = (self.clock)();
                    let old = standing == Standing::Changed
                        || now.saturating_duration_since(answer.began) >= FRESH_FOR;
                    let refresh = running.is_none() && after.is_none() && first && old;
                    if refresh {
                        self.find(&question, generation, Some(now), now);
                    }
                    let kept = answer.began < asked;
                    return Next::Reply(threads.reply(kept, refresh || running.is_some()));
                }
            }
            match self.find(&question, generation, since, (self.clock)()) {
                Found::Kept(answer) => held = Some(answer),
                Found::Run(run) => return Next::Wait(question, run),
            }
        }
    }

    /// Whether `version`, which a page shows, is what is kept and may still be
    /// shown. Of one that isn't kept any more nothing can be told.
    fn stands(&self, question: &Question, generation: u64, version: &str) -> bool {
        (self.kept.kept(question, generation)).is_some_and(|answer| {
            answer.value.version == version
                && answer.value.basis.standing(&self.root) != Standing::Withdrawn
        })
    }

    fn find(
        &self,
        question: &Question,
        generation: u64,
        since: Option<Instant>,
        now: Instant,
    ) -> Found<Threads> {
        let (root, work_out) = (self.root.clone(), Arc::clone(&self.work_out));
        let Question {
            year,
            today,
            locale,
        } = question.clone();
        self.kept.look(question, generation, since, now, move || {
            // A run can outlive every page that asked for it, so it holds off a
            // whole-journal restore itself, as each request does.
            let _use = begin_target_use(&root).ok()?;
            let threads = Threads::new(work_out(&root, &today, &year, locale));
            Some(Worked {
                // One with a part missing doesn't take the place of a whole one.
                keep: !threads.partial,
                value: threads,
            })
        })
    }
}

fn working() -> Response {
    (StatusCode::ACCEPTED, Json(json!({"working": true}))).into_response()
}

fn unchanged(version: &str) -> Response {
    Json(json!({"version": version, "unchanged": true})).into_response()
}

fn withdrawn(version: &str) -> Response {
    Json(json!({"version": version, "withdrawn": true})).into_response()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Mutex, mpsc};

    use axum::body::to_bytes;
    use solstone_core_convey_http::window_catalog::ENGLISH;
    use solstone_core_facets::{create_facet, hide_detected_name, set_facet_muted};

    use super::*;
    use crate::year::tests::{visit, visits};

    const TODAY: &str = "20251117";

    /// A journal with one name on two days, and the threads kept for it.
    struct Fixture {
        dir: tempfile::TempDir,
        threads: Arc<YearThreads>,
        runs: Arc<AtomicUsize>,
        read: Arc<AtomicUsize>,
        clock: Arc<Mutex<Instant>>,
        work: Arc<Mutex<Work>>,
    }

    /// What the next run does once it has read the journal.
    #[derive(Default)]
    enum Work {
        #[default]
        End,
        WaitFor(mpsc::Receiver<()>),
        Fail,
        LosePlaces,
    }

    impl Fixture {
        fn new() -> Self {
            Self::waiting(WAIT)
        }

        fn waiting(wait: Duration) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let runs = Arc::new(AtomicUsize::new(0));
            let read = Arc::new(AtomicUsize::new(0));
            let clock = Arc::new(Mutex::new(Instant::now()));
            let work = Arc::new(Mutex::new(Work::End));
            let mut threads = YearThreads::new(dir.path().to_path_buf());
            threads.wait = wait;
            let now = Arc::clone(&clock);
            threads.clock = Box::new(move || *now.lock().unwrap());
            let (counted, next) = (Arc::clone(&runs), Arc::clone(&work));
            let has_read = Arc::clone(&read);
            let real = Arc::clone(&threads.work_out);
            threads.work_out = Arc::new(move |root, today, year, locale| {
                counted.fetch_add(1, Ordering::SeqCst);
                let work = std::mem::take(&mut *next.lock().unwrap());
                let (mut view, mut basis) = real(root, today, year, locale);
                has_read.fetch_add(1, Ordering::SeqCst);
                match work {
                    Work::End => {}
                    Work::WaitFor(gate) => gate.recv().unwrap(),
                    Work::Fail => panic!("on purpose"),
                    Work::LosePlaces => {
                        view["places_unavailable"] = json!(true);
                        basis.places = None;
                    }
                }
                (view, basis)
            });
            let fixture = Self {
                dir,
                threads: Arc::new(threads),
                runs,
                read,
                clock,
                work,
            };
            for facet in ["work", "home"] {
                create_facet(fixture.root(), facet, facet, "", "", "", None).unwrap();
            }
            fixture.detect("20250310", &["Ada Wong"]);
            fixture.detect("20250311", &["Ada Wong"]);
            fixture
        }

        fn root(&self) -> &Path {
            self.dir.path()
        }

        fn detect(&self, day: &str, names: &[&str]) {
            let folder = self.root().join("facets/work/entities");
            fs::create_dir_all(&folder).unwrap();
            let row = |name: &&str| {
                format!(
                    "{}\n",
                    json!({"type": "Person", "name": name, "description": ""})
                )
            };
            let rows: String = names.iter().map(row).collect();
            fs::write(folder.join(format!("{day}.jsonl")), rows).unwrap();
        }

        fn next_run(&self, work: Work) {
            *self.work.lock().unwrap() = work;
        }

        fn pass(&self, seconds: u64) {
            *self.clock.lock().unwrap() += Duration::from_secs(seconds);
        }

        fn runs(&self) -> usize {
            self.runs.load(Ordering::SeqCst)
        }

        /// Waits until this many runs have read the journal.
        async fn has_read(&self, runs: usize) {
            while self.read.load(Ordering::SeqCst) < runs {
                tokio::task::yield_now().await;
            }
        }

        /// Asks a second after whatever the test did before.
        async fn status_after(&self, after: Option<&Value>) -> (StatusCode, Value) {
            self.pass(1);
            self.status_now(after).await
        }

        async fn status_now(&self, after: Option<&Value>) -> (StatusCode, Value) {
            let after = after.map(|view| view["version"].as_str().unwrap().to_owned());
            let today = |_: &Path| TODAY.to_owned();
            let reply = Arc::clone(&self.threads)
                .answer(None, ENGLISH, after, today)
                .await;
            let status = reply.status();
            let body = to_bytes(reply.into_body(), usize::MAX).await.unwrap();
            (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
        }

        async fn ask(&self) -> Value {
            let (status, view) = self.status_after(None).await;
            assert_eq!(status, StatusCode::OK);
            view
        }

        async fn newer_than(&self, view: &Value) -> Value {
            let (status, view) = self.status_after(Some(view)).await;
            assert_eq!(status, StatusCode::OK);
            view
        }
    }

    fn names(view: &Value) -> Vec<&str> {
        let rows = view["names"].as_array().unwrap();
        rows.iter()
            .map(|row| row["name"].as_str().unwrap())
            .collect()
    }

    fn is(view: &Value, kept: bool, refreshing: bool) {
        assert_eq!(
            (&view["kept"], &view["refreshing"]),
            (&json!(kept), &json!(refreshing))
        );
    }

    #[tokio::test]
    async fn a_kept_answer_is_served_at_once_and_worked_out_again_behind_it() {
        let journal = Fixture::new();
        let first = journal.ask().await;
        is(&first, false, false);
        assert_eq!(first["year"], "2025");
        assert_eq!(names(&first), ["Ada Wong"]);

        // Nothing changed: served again, and nothing worked out.
        let again = journal.ask().await;
        is(&again, true, false);
        assert_eq!(names(&again), ["Ada Wong"]);
        assert_eq!(journal.runs(), 1);

        // Something new: the kept answer first, while the next one can't even
        // end, and then the next one.
        journal.detect("20250312", &["Ben Okri", "Ada Wong"]);
        let (go, gate) = mpsc::channel();
        journal.next_run(Work::WaitFor(gate));
        let shown = journal.ask().await;
        is(&shown, true, true);
        assert_eq!(names(&shown), ["Ada Wong"]);
        // Another page asking meanwhile starts no second one.
        is(&journal.ask().await, true, true);
        go.send(()).unwrap();
        let newer = journal.newer_than(&shown).await;
        assert_eq!(names(&newer), ["Ada Wong", "Ben Okri"]);
        assert_ne!(newer["version"], shown["version"]);
        assert_eq!(journal.runs(), 2);

        // With no change at all, a minute is still long enough: what the
        // counts rest on isn't looked at.
        journal.pass(60);
        let shown = journal.ask().await;
        is(&shown, true, true);
        let same = journal.newer_than(&shown).await;
        assert_eq!(same["unchanged"], true);
        assert_eq!(journal.runs(), 3);

        // A page that follows takes what there is and starts nothing, or a
        // page left open would have the year worked out again for good.
        journal.pass(60);
        is(&journal.newer_than(&first).await, true, false);
        assert_eq!(journal.runs(), 3);
    }

    #[tokio::test]
    async fn nothing_the_owner_took_away_is_shown_from_a_kept_answer() {
        type Change = fn(&Fixture);
        let changes: [(&str, Change); 4] = [
            ("hidden", |journal| {
                hide_detected_name(journal.root(), "home", "Ada Wong").unwrap();
            }),
            ("blocked", |journal| {
                let folder = journal.root().join("entities/ada");
                fs::create_dir_all(&folder).unwrap();
                let ada = json!({"id":"ada","name":"Ada Wong","type":"Person","blocked":true});
                fs::write(folder.join("entity.json"), ada.to_string()).unwrap();
            }),
            ("muted", |journal| {
                set_facet_muted(journal.root(), "work", true).unwrap();
            }),
            ("deleted", |journal| {
                fs::remove_dir_all(journal.root().join("facets/work")).unwrap();
            }),
        ];
        for (what, change) in changes {
            let journal = Fixture::new();
            assert_eq!(names(&journal.ask().await), ["Ada Wong"], "{what}");
            change(&journal);
            let view = journal.ask().await;
            is(&view, false, false);
            assert!(!view.to_string().contains("Ada Wong"), "{what}");
        }
    }

    #[tokio::test]
    async fn a_kept_answer_lists_no_place_the_owner_has_hidden_since() {
        let journal = Fixture::new();
        let root = journal.root();
        visits(root, &["20250310", "20250311"], 39.7527);
        let first = journal.ask().await;
        assert_eq!(first["places"].as_array().unwrap().len(), 1);
        // A stay there turns out to be longer: nothing is taken away.
        visit(root, "20250310", "20250311", 39.7527);
        solstone_core_journal_io::bump_stream_marker(root, "20250311").unwrap();
        visits(root, &[], 39.7527);
        is(&journal.ask().await, true, true);
        journal.newer_than(&first).await;
        PlaceStore::update(root, |store| store.places[0].hidden = true).unwrap();
        let view = journal.ask().await;
        is(&view, false, false);
        assert_eq!(view["places"], json!([]));
        assert_eq!(names(&view), ["Ada Wong"]);
    }

    #[tokio::test]
    async fn a_run_that_read_a_name_before_it_was_hidden_is_not_shown() {
        let journal = Fixture::new();
        let shown = journal.ask().await;
        journal.pass(60);
        let (go, gate) = mpsc::channel();
        journal.next_run(Work::WaitFor(gate));
        is(&journal.ask().await, true, true);
        journal.has_read(2).await;
        hide_detected_name(journal.root(), "home", "Ada Wong").unwrap();
        go.send(()).unwrap();
        for view in [journal.newer_than(&shown).await, journal.ask().await] {
            assert!(!view.to_string().contains("Ada Wong"));
            assert_eq!(names(&view), Vec::<&str>::new());
        }
    }

    #[tokio::test]
    async fn a_name_hidden_while_a_page_waits_for_its_own_run_is_not_shown() {
        let journal = Fixture::new();
        let (go, gate) = mpsc::channel();
        journal.next_run(Work::WaitFor(gate));
        let hiding = async {
            journal.has_read(1).await;
            hide_detected_name(journal.root(), "home", "Ada Wong").unwrap();
            go.send(()).unwrap();
        };
        let (view, ()) = tokio::join!(journal.ask(), hiding);
        assert_eq!(names(&view), Vec::<&str>::new());
        assert_eq!(journal.runs(), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn names_hidden_again_and_again_hold_a_page_no_longer_than_one_wait() {
        let journal = Fixture::waiting(Duration::from_secs(5));
        let people: Vec<String> = (10..30).map(|i| format!("Person {i}")).collect();
        let found: Vec<&str> = people.iter().map(String::as_str).collect();
        journal.detect("20250310", &found);
        journal.detect("20250311", &found);
        let (mut go, gate) = mpsc::channel();
        journal.next_run(Work::WaitFor(gate));
        // Each run lasts a second, and has just read a name when it is hidden.
        let hiding = async {
            for (run, person) in people.iter().enumerate() {
                journal.has_read(run + 1).await;
                hide_detected_name(journal.root(), "home", person).unwrap();
                tokio::time::advance(Duration::from_secs(1)).await;
                let (next, gate) = mpsc::channel();
                journal.next_run(Work::WaitFor(gate));
                go.send(()).unwrap();
                go = next;
            }
            drop(go);
            std::future::pending::<()>().await;
        };
        let (status, body) = tokio::select! {
            answer = journal.status_after(None) => answer,
            () = hiding => unreachable!(),
        };
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        assert!(journal.runs() <= 6, "{} runs", journal.runs());
    }

    #[tokio::test]
    async fn a_page_is_told_when_what_it_shows_is_withdrawn_and_the_next_run_fails() {
        let journal = Fixture::new();
        let shown = journal.ask().await;
        let withdrawn = json!({"version": shown["version"], "withdrawn": true});
        hide_detected_name(journal.root(), "home", "Ada Wong").unwrap();
        journal.next_run(Work::Fail);
        assert_eq!(journal.newer_than(&shown).await, withdrawn);

        // Hidden only while the page waits: it stood when the page asked.
        let journal = Fixture::new();
        let shown = journal.ask().await;
        journal.pass(60);
        let (go, gate) = mpsc::channel();
        journal.next_run(Work::WaitFor(gate));
        is(&journal.ask().await, true, true);
        let hiding = async {
            journal.has_read(2).await;
            // On a busy machine the page may not have looked yet, and then it
            // asks for another run. That one fails as well.
            journal.next_run(Work::Fail);
            hide_detected_name(journal.root(), "home", "Ada Wong").unwrap();
            // The run fails when it is no longer told to go on.
            drop(go);
        };
        let (view, ()) = tokio::join!(journal.newer_than(&shown), hiding);
        assert_eq!(view["withdrawn"], true);

        // Nothing can be told of an answer that isn't kept any more.
        let journal = Fixture::new();
        journal.next_run(Work::Fail);
        assert_eq!(journal.newer_than(&shown).await["withdrawn"], true);
    }

    #[tokio::test]
    async fn a_page_takes_an_answer_with_a_part_missing_for_one_that_is_withdrawn() {
        let journal = Fixture::new();
        let shown = journal.ask().await;
        hide_detected_name(journal.root(), "home", "Ada Wong").unwrap();
        journal.next_run(Work::LosePlaces);
        let view = journal.newer_than(&shown).await;
        assert_eq!(view["places_unavailable"], true);
        assert_eq!(names(&view), Vec::<&str>::new());
    }

    #[tokio::test]
    async fn a_name_taken_away_stays_away_while_the_next_answer_is_made_and_if_that_fails() {
        let journal = Fixture::waiting(Duration::ZERO);
        while journal.status_now(None).await.0 != StatusCode::OK {
            tokio::task::yield_now().await;
        }
        hide_detected_name(journal.root(), "home", "Ada Wong").unwrap();
        let (go, gate) = mpsc::channel();
        journal.next_run(Work::WaitFor(gate));
        for _ in 0..3 {
            let (status, _) = journal.status_after(None).await;
            assert_eq!(status, StatusCode::ACCEPTED);
        }
        journal.has_read(2).await;
        // The run fails when it is no longer told to go on.
        drop(go);
        loop {
            let (status, view) = journal.status_after(None).await;
            assert!(!view.to_string().contains("Ada Wong"));
            if status == StatusCode::OK {
                break;
            }
            tokio::task::yield_now().await;
        }
        assert_eq!(journal.runs(), 3);
    }

    #[tokio::test]
    async fn a_run_no_page_waits_for_holds_off_a_whole_journal_restore() {
        use solstone_core_journal_io::whole_journal_restore::{
            hold_target_for_restore, release_target_for_restore, wait_for_target_use_to_end,
        };
        let journal = Fixture::waiting(Duration::ZERO);
        let (go, gate) = mpsc::channel();
        journal.next_run(Work::WaitFor(gate));
        let (status, _) = journal.status_after(None).await;
        assert_eq!(status, StatusCode::ACCEPTED);
        journal.has_read(1).await;
        hold_target_for_restore(journal.root());
        let held = journal.root().to_path_buf();
        let mut restore = tokio::task::spawn_blocking(move || wait_for_target_use_to_end(&held));
        let early = tokio::time::timeout(Duration::from_millis(100), &mut restore).await;
        assert!(early.is_err(), "the restore didn't wait for the run");
        go.send(()).unwrap();
        restore.await.unwrap();
        release_target_for_restore(journal.root());
    }

    #[tokio::test]
    async fn two_pages_asking_at_once_cause_one_run() {
        let journal = Fixture::new();
        let (one, two) = tokio::join!(journal.ask(), journal.ask());
        assert_eq!(names(&one), ["Ada Wong"]);
        assert_eq!(one["names"], two["names"]);
        assert_eq!(journal.runs(), 1);
    }

    #[tokio::test]
    async fn a_long_run_is_said_to_be_under_way_and_not_started_again() {
        let journal = Fixture::waiting(Duration::ZERO);
        let (go, gate) = mpsc::channel();
        journal.next_run(Work::WaitFor(gate));
        for _ in 0..3 {
            let (status, body) = journal.status_after(None).await;
            assert_eq!(status, StatusCode::ACCEPTED);
            assert_eq!(body, json!({"working": true}));
        }
        go.send(()).unwrap();
        let view = loop {
            // No time passes, or the asking itself would make the answer old.
            let (status, body) = journal.status_now(None).await;
            if status == StatusCode::OK {
                break body;
            }
            tokio::task::yield_now().await;
        };
        assert_eq!(names(&view), ["Ada Wong"]);
        assert_eq!(journal.runs(), 1);
    }

    #[tokio::test]
    async fn a_run_that_fails_or_loses_a_part_takes_nothing_from_a_good_answer() {
        let journal = Fixture::new();
        journal.next_run(Work::Fail);
        let (status, _) = journal.status_after(None).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);

        let shown = journal.ask().await;
        for work in [Work::Fail, Work::LosePlaces] {
            journal.pass(60);
            journal.next_run(work);
            is(&journal.ask().await, true, true);
            assert_eq!(journal.newer_than(&shown).await["unchanged"], true);
            let kept = journal.ask().await;
            assert_eq!(kept["places_unavailable"], false);
            assert_eq!(names(&kept), ["Ada Wong"]);
            journal.newer_than(&shown).await;
        }
    }

    #[tokio::test]
    async fn a_whole_journal_restore_drops_the_answer() {
        use solstone_core_journal_io::whole_journal_restore::{
            WholeJournalRestoreSource, clear_whole_journal_restore, publish_whole_journal_restore,
        };

        let journal = Fixture::new();
        journal.ask().await;
        let source = WholeJournalRestoreSource::Byo {
            repository: "test".to_owned(),
            backend: "local".to_owned(),
        };
        let snapshot = "a".repeat(64);
        let restore =
            publish_whole_journal_restore(journal.root(), &source, &snapshot, "all").unwrap();
        // While one is under way, nothing is read from the journal.
        let (status, _) = journal.status_after(None).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        clear_whole_journal_restore(journal.root(), &restore).unwrap();
        is(&journal.ask().await, false, false);
        assert_eq!(journal.runs(), 2);
    }

    #[tokio::test]
    async fn an_answer_with_a_part_missing_is_shown_once_and_not_kept() {
        let journal = Fixture::new();
        journal.next_run(Work::LosePlaces);
        assert_eq!(journal.ask().await["places_unavailable"], true);
        let next = journal.ask().await;
        is(&next, false, false);
        assert_eq!(next["places_unavailable"], false);
        assert_eq!(journal.runs(), 2);
    }

    #[tokio::test]
    async fn a_place_store_that_cannot_be_read_lists_neither_places_nor_names() {
        let journal = Fixture::new();
        assert_eq!(names(&journal.ask().await), ["Ada Wong"]);
        let store = solstone_core_location::places::store_path(journal.root());
        fs::create_dir_all(store.parent().unwrap()).unwrap();
        fs::write(&store, "{").unwrap();
        let view = journal.ask().await;
        assert_eq!(view["names_unavailable"], true);
        assert_eq!(view["places_unavailable"], true);
        assert_eq!(view["names"], json!([]));
    }

    #[tokio::test]
    async fn each_year_day_and_language_has_its_own_answer() {
        let journal = Fixture::new();
        let ask = |year: Option<&str>, locale: &'static str, today: &'static str| {
            let year = year.map(str::to_owned);
            Arc::clone(&journal.threads).answer(year, locale, None, move |_| today.to_owned())
        };
        ask(None, ENGLISH, TODAY).await;
        // The latest year held, asked for by its name, is the same question.
        ask(Some("2025"), ENGLISH, TODAY).await;
        assert_eq!(journal.runs(), 1);
        ask(Some("2024"), ENGLISH, TODAY).await;
        ask(None, "es", TODAY).await;
        ask(None, ENGLISH, "20251118").await;
        assert_eq!(journal.runs(), 4);
    }
}
