// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `GET /api/shell/badges`: count summary for the persistent navigation chrome
//! (`home`, `curation`, and `import`), counted once for every page.
//!
//! A request says how old a count it accepts with `Cache-Control: max-age`, at
//! most a minute, and `Age` tells how old the one it got is. One that says
//! nothing gets a count that began after it asked. No request gets one that
//! began before the last change was over ([`crate::last_change`]), so a problem
//! the owner has just resolved doesn't come back with the next page.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::Extension;
use axum::http::{HeaderMap, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};
use solstone_core_backup_web::BackupWebDeps;
use solstone_core_convey_http::owner_read::{OwnerReadRole, join_failed, spawn_blocking_work};
use solstone_core_import_web::ImportRouteSlot;
use solstone_core_journal_io::whole_journal_restore::whole_journal_restore_generation;

use crate::JournalRoot;
use crate::kept_answer::{KeptAnswers, Worked};

/// The oldest count any request can accept. Much of what is counted comes to
/// pass with time, and says nothing when it does.
const OLDEST_COUNT: Duration = Duration::from_secs(60);
/// How many languages' counts are kept.
const KEPT_COUNTS: usize = 4;

// One slot per router. A restore at the same path starts with a new verdict.
#[derive(Default)]
struct SearchBadge<T> {
    generation: u64,
    verdict: Option<T>,
    checked: Option<Instant>,
    worker: Option<tokio::task::JoinHandle<()>>,
}

impl<T: Clone + Default + PartialEq + Send + 'static> SearchBadge<T> {
    fn read(
        shared: &Arc<Mutex<Self>>,
        generation: u64,
        now: Instant,
        check: impl FnOnce() -> Option<T> + Send + 'static,
        notify: impl FnOnce() + Send + 'static,
    ) -> T {
        let mut slot = shared.lock().unwrap_or_else(|error| error.into_inner());
        if slot.generation != generation {
            slot.generation = generation;
            slot.verdict = None;
            slot.checked = None;
        }
        let previous = slot.verdict.clone().unwrap_or_default();
        if slot
            .worker
            .as_ref()
            .is_some_and(|worker| !worker.is_finished())
            || slot
                .checked
                .is_some_and(|at| now.saturating_duration_since(at) < Duration::from_secs(60))
        {
            return previous;
        }
        slot.checked = Some(now);
        let weak = Arc::downgrade(shared);
        slot.worker = Some(tokio::task::spawn_blocking(move || {
            let Some(verdict) = check() else { return };
            let Some(shared) = weak.upgrade() else { return };
            let changed = {
                let mut slot = shared.lock().unwrap_or_else(|error| error.into_inner());
                if slot.generation != generation {
                    return;
                }
                slot.checked = Some(Instant::now());
                slot.verdict.replace(verdict.clone()) != Some(verdict)
            };
            if changed {
                notify();
            }
        }));
        previous
    }
}

pub(crate) fn search_problem_reader(
    deps: BackupWebDeps,
) -> solstone_core_home_web::SearchProblemReader {
    let search = Arc::new(Mutex::new(SearchBadge::default()));
    Arc::new(move |now, locale| {
        let root = deps.journal_root.clone();
        let generation =
            solstone_core_journal_io::whole_journal_restore::whole_journal_restore_generation(
                &root,
            );
        let owner = deps.target_use_owner();
        let socket = root.join("health/callosum.sock");
        let problem = SearchBadge::read(
            &search,
            generation,
            Instant::now(),
            move || {
                let _use = owner.begin().ok()?;
                Some(
                    solstone_core_system_health::dashboard_search_problem(&root, now, locale)
                        .map(|label| (locale, label)),
                )
            },
            move || {
                let sender = solstone_core_callosum::CallosumOneShotSender::new(
                    socket,
                    Duration::from_millis(500),
                );
                if let Err(error) = sender.send_line_confirmed(concat!(
                    r#"{"tract":"change","event":"changed","kind":"system","key":"search-health"}"#,
                    "\n"
                )) {
                    log::debug!("search badge notification unavailable: {error}");
                }
            },
        );
        problem.map(|(measured_locale, label)| {
            if measured_locale == locale {
                label
            } else {
                crate::window_catalog::text(locale, "journal.window.home.status.search.attention")
            }
        })
    })
}

#[allow(dead_code)]
pub(crate) fn routes(
    backup_deps: BackupWebDeps,
    import_route: Option<Arc<ImportRouteSlot>>,
    search: solstone_core_home_web::SearchProblemReader,
) -> Router {
    routes_with_speech(
        backup_deps,
        import_route,
        search,
        solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
        Arc::new(solstone_core_system::speech_routing::DarkHostSpeechReadiness),
        None,
    )
}

pub(crate) fn routes_with_speech(
    backup_deps: BackupWebDeps,
    import_route: Option<Arc<ImportRouteSlot>>,
    search: solstone_core_home_web::SearchProblemReader,
    speech_catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    speech_readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
    agent_reviews: Option<solstone_core_facets_web::AgentReviewCount>,
) -> Router {
    let counter = Arc::new(Counter {
        backup_deps,
        import_route,
        search,
        speech_catalog,
        speech_readiness,
        agent_reviews,
        kept: KeptAnswers::new(OwnerReadRole::ShellBadges, KEPT_COUNTS),
    });
    Router::new().route(
        "/api/shell/badges",
        get(
            move |locale: Option<
                Extension<solstone_core_convey_http::coalesce::ResponseLocale>,
            >,
                  Extension(journal): Extension<Arc<JournalRoot>>,
                  fixed_clock: Option<Extension<crate::FixedClock>>,
                  changes: Option<Extension<crate::last_change::LastChange>>,
                  headers: HeaderMap| {
                let asked = Instant::now();
                let oldest = asked.checked_sub(accepted_age(&headers)).unwrap_or(asked);
                let changed = changes.and_then(|Extension(changes)| changes.over());
                let since = changed.map_or(oldest, |changed| changed.max(oldest));
                let locale = crate::window_catalog::response_locale(locale);
                let fixed_now = fixed_clock.and_then(|Extension(clock)| clock.0);
                Arc::clone(&counter).answer(journal, locale, fixed_now, since)
            },
        ),
    )
}

/// How old a count a request accepts.
fn accepted_age(headers: &HeaderMap) -> Duration {
    headers
        .get(header::CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| {
            value
                .split(',')
                .find_map(|part| part.trim().strip_prefix("max-age=")?.parse().ok())
        })
        .map_or(Duration::ZERO, Duration::from_secs)
        .min(OLDEST_COUNT)
}

/// What the counts are kept by: the language, and a test's fixed clock.
type Question = (&'static str, Option<jiff::Timestamp>);

struct Counter {
    backup_deps: BackupWebDeps,
    import_route: Option<Arc<ImportRouteSlot>>,
    search: solstone_core_home_web::SearchProblemReader,
    speech_catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    speech_readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
    agent_reviews: Option<solstone_core_facets_web::AgentReviewCount>,
    kept: Arc<KeptAnswers<Question, Value>>,
}

impl Counter {
    async fn answer(
        self: Arc<Self>,
        journal: Arc<JournalRoot>,
        locale: &'static str,
        fixed_now: Option<jiff::Timestamp>,
        since: Instant,
    ) -> Response {
        let root = Arc::clone(&journal);
        let generation = spawn_blocking_work(OwnerReadRole::ShellBadges, move || {
            whole_journal_restore_generation(&root.0)
        });
        let Ok(generation) = generation.await else {
            return join_failed();
        };
        let counter = Arc::clone(&self);
        let count = move || {
            Some(Worked {
                value: counter.count(&journal.0, locale, fixed_now),
                keep: true,
            })
        };
        let answer = (self.kept)
            .since(&(locale, fixed_now), generation, since, Instant::now, count)
            .await;
        let Some(answer) = answer else {
            return join_failed();
        };
        let age = answer.began.elapsed().as_secs().to_string();
        ([(header::AGE, age)], Json(&answer.value)).into_response()
    }

    fn count(
        &self,
        root: &Path,
        locale: &'static str,
        fixed_now: Option<jiff::Timestamp>,
    ) -> Value {
        let now = fixed_now.unwrap_or_else(jiff::Timestamp::now);
        let failing = (self.search)(now, locale).is_some();
        badges_payload_at_with_speech(
            root,
            &self.backup_deps,
            self.import_route.as_deref(),
            locale,
            failing,
            now,
            &self.speech_catalog,
            self.speech_readiness.as_ref(),
            self.agent_reviews,
        )
    }
}

pub(crate) fn apply_security_to_home_badge(
    security: Option<&Value>,
    issues: &mut usize,
    severity: &mut Option<&'static str>,
    uncertain: &mut bool,
) {
    let Some(security) = security else {
        return;
    };
    let flags = security["flags"].as_array().map_or(0, Vec::len);
    if flags > 0 {
        *issues += flags;
        *severity = Some("red");
    } else if security["state"].as_str() == Some("unconfirmed") {
        *uncertain = true;
    }
}

pub(crate) fn apply_speech_packs_to_home_badge(
    speech_packs: &Value,
    issues: &mut usize,
    severity: &mut Option<&'static str>,
    uncertain: &mut bool,
) {
    if speech_packs["visible"].as_bool() != Some(true) {
        return;
    }
    let Some(items) = speech_packs["items"].as_array() else {
        return;
    };
    let mut attention_count = 0_usize;
    for item in items {
        match item["tone"].as_str() {
            Some("attention") => attention_count += 1,
            Some("unavailable") => *uncertain = true,
            _ => {}
        }
    }
    if attention_count > 0 {
        *issues += attention_count;
        if *severity != Some("red") {
            *severity = Some("amber");
        }
    }
}

#[allow(dead_code)]
pub(crate) fn badges_payload_at(
    root: &Path,
    backup_deps: &BackupWebDeps,
    import_route: Option<&ImportRouteSlot>,
    locale: &str,
    search_failing: bool,
    now: jiff::Timestamp,
) -> Value {
    badges_payload_at_with_speech(
        root,
        backup_deps,
        import_route,
        locale,
        search_failing,
        now,
        &solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
        &solstone_core_system::speech_routing::DarkHostSpeechReadiness,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn badges_payload_at_with_speech(
    root: &Path,
    backup_deps: &BackupWebDeps,
    import_route: Option<&ImportRouteSlot>,
    locale: &str,
    search_failing: bool,
    now: jiff::Timestamp,
    speech_catalog: &solstone_core_journal_config::speech_language::ReleaseCatalog,
    speech_readiness: &dyn solstone_core_system::speech_routing::HostSpeechReadiness,
    agent_reviews: Option<solstone_core_facets_web::AgentReviewCount>,
) -> Value {
    let context = solstone_core_home::HomeContext::new(root, now);
    let summary = solstone_core_home::health_glance::status_badge_summary_with_search(
        &context,
        search_failing,
    );
    let mut issues = summary.issues;
    let mut severity = summary.severity;
    let mut uncertain = summary.uncertain;

    let yesterday_issues = solstone_core_home::pulse::yesterday_processing_issue_count(&context);
    if yesterday_issues > 0 {
        issues += yesterday_issues;
        if severity != Some("red") {
            severity = Some("amber");
        }
    }

    #[cfg(feature = "host")]
    {
        let security = crate::security_advisory::status(root);
        apply_security_to_home_badge(
            security.as_ref(),
            &mut issues,
            &mut severity,
            &mut uncertain,
        );
    }

    let backup = solstone_core_backup_web::home_backup_observation(backup_deps);
    if backup["available"].as_bool() == Some(true) {
        if backup["issue"].as_bool() == Some(true) {
            issues += 1;
            if severity != Some("red") {
                severity = Some("amber");
            }
        }
    } else {
        uncertain = true;
    }

    let email_attention = usize::from(solstone_core_settings_web::email_needs_attention(root));
    let bluesky_attention =
        usize::from(solstone_core_settings_web::bluesky_catalog_summary(root).2);
    let photos_attention = usize::from(solstone_core_photos_library::photos_needs_attention(root));
    let folder_photos_attention = solstone_core_photos_library::folder_photos_needs_attention(root);
    let non_photo_folders_attention =
        crate::folders_source::non_photo_folders_needs_attention(root);
    let granola_attention = usize::from(solstone_core_settings_web::granola_needs_attention(root));
    let plaud_attention = usize::from(solstone_core_settings_web::plaud_needs_attention(root));
    let oura_attention = usize::from(solstone_core_settings_web::oura_needs_attention(root));
    let garmin_attention = usize::from(solstone_core_settings_web::garmin_needs_attention_at(
        root, now,
    ));
    let sources_attention = email_attention
        + bluesky_attention
        + usize::from(solstone_core_settings_web::home_assistant_catalog_summary(root).2)
        + usize::from(solstone_core_settings_web::lunchmoney_catalog_summary(root).2)
        + photos_attention
        + folder_photos_attention
        + non_photo_folders_attention
        + granola_attention
        + plaud_attention
        + oura_attention
        + garmin_attention;
    if sources_attention > 0 {
        issues += sources_attention;
        if severity != Some("red") {
            severity = Some("amber");
        }
    }

    let speech_config = solstone_core_journal_config::read_journal_config(root)
        .ok()
        .and_then(|read| read.config);
    let speech_packs = solstone_core_system::speech_routing::read_speech_packs_projection(
        root,
        speech_config.as_ref(),
        speech_catalog,
        speech_readiness,
        &solstone_core_system::speech_routing::HostedSpeechCapabilities::production_default(),
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    apply_speech_packs_to_home_badge(&speech_packs, &mut issues, &mut severity, &mut uncertain);

    if issues == 0 && uncertain && severity.is_none() {
        severity = Some("amber");
    }

    let today = now
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(root))
        .date();
    let curation = solstone_core_facets_web::review_total(root, today, agent_reviews);
    let (import, import_reviews) =
        solstone_core_import_web::pending_review_summaries_in(root, import_route, locale);

    let payload = json!({
        "home": {
            "issues": issues,
            "severity": severity,
        },
        "curation": curation,
        "import": import,
        "import_reviews": import_reviews,
        "sources": sources_attention,
    });
    #[cfg(feature = "tiles-dev")]
    let payload = {
        let mut payload = payload;
        payload["tiles"] = json!(tiles_waiting_count(root));
        payload
    };
    payload
}

#[cfg(feature = "tiles-dev")]
fn tiles_waiting_count(root: &Path) -> usize {
    let store = solstone_core_tiles::store::RegistryStore::new(root);
    let Ok(reg) = store.read_registry_strict() else {
        return 0;
    };
    reg.tiles
        .iter()
        .filter(|tile| tile.is_suggested() || tile.pending.is_some())
        .count()
}

#[cfg(all(test, feature = "host"))]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, mpsc};

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use serde_json::{Value, json};
    use solstone_core_convey_http::identity::AccessBasis;
    use tower::ServiceExt;

    /// Home issues the journal's own volume adds on this host. The badge route
    /// reads the real volume through the integrity receipt, and a volume under
    /// the low-disk floor (`min(20 GB, total / 4)`) adds one amber low-disk
    /// issue. That is right for an owner, but a CI host with a small temp disk
    /// would fail these tests on its free space rather than on the badges.
    fn live_low_disk_issues(journal: &std::path::Path) -> usize {
        usize::from(
            solstone_core_system_health::read_journal_disk_status(journal)
                .is_some_and(|disk| disk.low),
        )
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn search_badge_keeps_the_last_completed_verdict_until_one_refresh_finishes() {
        use super::{Duration, Instant, SearchBadge};

        let cache = Arc::new(Mutex::new(SearchBadge::default()));
        let mut now = Instant::now();
        let unused = || panic!("another check started");
        let unexpected = || panic!("unchanged verdict published");
        for (round, (result, previous)) in [
            (Some(true), false),
            (None, true), // an interrupted check has no verdict
            (Some(true), true),
            (Some(false), true),
        ]
        .into_iter()
        .enumerate()
        {
            now += Duration::from_secs(61);
            let (release, wait) = mpsc::channel();
            let (sent, events) = mpsc::channel();
            let notified = Arc::clone(&cache);
            assert_eq!(
                SearchBadge::read(
                    &cache,
                    0,
                    now,
                    move || {
                        wait.recv().unwrap();
                        result
                    },
                    move || {
                        sent.send(notified.lock().unwrap().verdict).unwrap();
                    }
                ),
                previous
            );
            assert_eq!(
                SearchBadge::read(
                    &cache,
                    0,
                    now + Duration::from_secs(120),
                    unused,
                    unexpected
                ),
                previous
            );
            release.send(()).unwrap();
            let worker = cache.lock().unwrap().worker.take().unwrap();
            worker.await.unwrap();
            if matches!(round, 0 | 3) {
                assert_eq!(events.try_recv().unwrap(), result);
            } else {
                assert!(events.try_recv().is_err());
            }
            let checked = cache.lock().unwrap().checked.unwrap();
            assert_eq!(
                SearchBadge::read(
                    &cache,
                    0,
                    checked + Duration::from_secs(59),
                    unused,
                    unexpected
                ),
                result.unwrap_or(previous)
            );
        }
    }

    #[tokio::test]
    async fn shell_badges_returns_calm_zeroes_on_fresh_established_journal_and_counts_review_work()
    {
        let parent = fs::canonicalize(std::env::temp_dir()).expect("temporary directory");
        let dir = tempfile::TempDir::new_in(parent).expect("journal root");
        fs::create_dir_all(dir.path().join("config")).expect("config dir");
        let now = jiff::Timestamp::now();
        fs::write(
            dir.path().join("config/journal.json"),
            serde_json::to_vec(&json!({"setup":{"completed_at": now.as_second()}})).unwrap(),
        )
        .expect("journal config");
        solstone_core_brain::begin_refresh(dir.path(), now, None, None, false, None)
            .expect("initial none brain record");

        let app = crate::router(dir.path().to_path_buf());
        let mut req = Request::get("/api/shell/badges")
            .body(Body::empty())
            .expect("request");
        req.extensions_mut().insert(AccessBasis::Localhost);
        let resp = app.clone().oneshot(req).await.expect("response");
        assert_eq!(resp.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &to_bytes(resp.into_body(), usize::MAX)
                .await
                .expect("body bytes"),
        )
        .expect("json");
        let low_disk = live_low_disk_issues(dir.path());
        assert_eq!(body["home"]["issues"], low_disk);
        if low_disk == 0 {
            assert!(body["home"]["severity"].is_null());
        } else {
            assert_eq!(body["home"]["severity"], "amber");
        }
        assert_eq!(body["curation"], 0);
        assert_eq!(body["import"], 0);

        // Stage one confirmation-required import and one pending curation suggestion.
        let staged_id = "20261124_120000";
        let staged = dir.path().join("imports").join(staged_id);
        fs::create_dir_all(&staged).expect("staged import dir");
        let payload_file = staged.join("export.zip");
        fs::write(&payload_file, b"PK\x03\x04test").expect("payload");
        let source_hash = "a".repeat(64);
        let file_path = payload_file.to_string_lossy().into_owned();
        fs::write(
            staged.join("import.json"),
            serde_json::to_vec(&json!({
                "import_id": staged_id,
                "file_path": file_path,
                "file_size": 8,
                "source_hash": source_hash,
                "source_timestamp": "2026-11-24T12:00:00Z",
                "source_hint": "strava",
                "confirmation_required": true,
                "saved_start": {
                    "version": 1,
                    "import_id": staged_id,
                    "source_hash": source_hash,
                    "file_path": file_path,
                    "file_size": 8,
                    "consumed": false,
                },
            }))
            .unwrap(),
        )
        .expect("import.json");

        fs::create_dir_all(dir.path().join("facets")).expect("facets dir");
        fs::write(
            dir.path().join("facets/review-candidates.jsonl"),
            format!(
                "{}\n",
                json!({
                    "name_key": "rock_climbing",
                    "name": "Rock Climbing",
                    "status": "open",
                    "count": 3
                })
            ),
        )
        .expect("review-candidates.jsonl");

        let mut req = Request::get("/api/shell/badges")
            .body(Body::empty())
            .expect("request");
        req.extensions_mut().insert(AccessBasis::Localhost);
        let resp = app.oneshot(req).await.expect("response");
        assert_eq!(resp.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &to_bytes(resp.into_body(), usize::MAX)
                .await
                .expect("body bytes"),
        )
        .expect("json");
        assert_eq!(body["curation"], 1);
        assert_eq!(body["import"], 1);
        let reviews = body["import_reviews"].as_array().expect("import_reviews");
        assert_eq!(reviews.len(), 1);
        assert_eq!(reviews[0]["id"], staged_id);
        assert_eq!(reviews[0]["swept_after_hour"], true);
    }

    /// What the next count does before it reads anything.
    enum Next {
        Count,
        WaitFor(mpsc::Receiver<()>),
        Fail,
    }

    /// The route, and a tally of the counts made.
    struct Counted {
        dir: tempfile::TempDir,
        app: axum::Router,
        counts: Arc<AtomicUsize>,
        next: Arc<Mutex<Next>>,
    }

    impl Counted {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().to_path_buf();
            let counts = Arc::<AtomicUsize>::default();
            let next = Arc::new(Mutex::new(Next::Count));
            let (tally, taken) = (Arc::clone(&counts), Arc::clone(&next));
            let search = Arc::new(move |_, _| {
                tally.fetch_add(1, Ordering::SeqCst);
                let next = std::mem::replace(&mut *taken.lock().unwrap(), Next::Count);
                match next {
                    Next::Count => {}
                    Next::WaitFor(gate) => gate.recv().unwrap(),
                    Next::Fail => panic!("on purpose"),
                }
                None
            });
            let deps = solstone_core_backup_web::BackupWebDeps::new(root.clone());
            let app = super::routes(deps, None, search)
                .route("/change", axum::routing::post(|| async {}))
                .layer(super::Extension(Arc::new(crate::JournalRoot(root))));
            Self {
                dir,
                app,
                counts,
                next,
            }
        }

        fn next_count(&self, next: Next) {
            *self.next.lock().unwrap() = next;
        }

        fn counts(&self) -> usize {
            self.counts.load(Ordering::SeqCst)
        }

        /// Asks with a language and what the page says of the count's age.
        async fn ask_in(&self, locale: &'static str, accepts: Option<&str>) -> StatusCode {
            let mut request = Request::get("/api/shell/badges");
            if let Some(accepts) = accepts {
                request = request.header("cache-control", accepts);
            }
            let locale = solstone_core_convey_http::coalesce::ResponseLocale(locale);
            let request = request.extension(locale).body(Body::empty()).unwrap();
            let response = self.app.clone().oneshot(request).await.unwrap();
            if response.status() == StatusCode::OK {
                assert!(response.headers().contains_key("age"));
            }
            response.status()
        }

        async fn ask(&self, accepts: &str) -> StatusCode {
            self.ask_in("en-US", Some(accepts)).await
        }
    }

    #[tokio::test]
    async fn one_count_does_for_every_page_that_accepts_it() {
        let journal = Counted::new();
        for _ in 0..3 {
            assert_eq!(journal.ask("max-age=59").await, StatusCode::OK);
        }
        assert_eq!(journal.counts(), 1);
        // One that began before what the page heard of doesn't do, nor does any
        // for a reader that doesn't say.
        journal.ask("max-age=0").await;
        assert_eq!(journal.counts(), 2);
        journal.ask_in("en-US", None).await;
        assert_eq!(journal.counts(), 3);
        // Each language has its own words, so its own count.
        journal.ask_in("de-DE", Some("max-age=59")).await;
        assert_eq!(journal.counts(), 4);
        journal.ask("max-age=59").await;
        assert_eq!(journal.counts(), 4);
    }

    #[tokio::test]
    async fn pages_asking_at_once_share_one_count() {
        let journal = Counted::new();
        let (release, gate) = mpsc::channel();
        journal.next_count(Next::WaitFor(gate));
        let asks = futures_util::future::join_all((0..4).map(|_| journal.ask("max-age=59")));
        let released = async {
            while journal.counts() == 0 {
                tokio::task::yield_now().await;
            }
            release.send(()).unwrap();
        };
        let (answers, ()) = tokio::join!(asks, released);
        assert_eq!(answers, [StatusCode::OK; 4]);
        assert_eq!(journal.counts(), 1);
    }

    /// The local port and the paired door as they are served: one set of
    /// routes, and what each door puts around it.
    fn doors(routes: axum::Router, root: &std::path::Path) -> [(axum::Router, AccessBasis); 2] {
        use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
        use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
        fs::create_dir_all(root.join("config")).unwrap();
        fs::create_dir_all(root.join("link")).unwrap();
        let setup = r#"{"setup":{"completed_at":1}}"#;
        fs::write(root.join("config/journal.json"), setup).unwrap();
        let cid = format!("sha256:{}", "01".repeat(32));
        let mut ledger = AuthorizationLedger::new(root);
        let paired_at = "2026-09-16T00:00:00Z";
        ledger
            .add(ClientEntry::new(
                &cid,
                "phone",
                paired_at,
                "fixture",
                ClientRole::Roleless,
            ))
            .unwrap();
        let (_, authorization) = tokio::sync::watch::channel(ledger.read_state().into());
        let phone = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid.as_str()).unwrap(),
            leaf_spki: vec![],
        };
        let routes = crate::session_gate::apply_layer(routes, root.to_path_buf());
        let door = crate::authorization_gate::authorized_router_with_router(
            routes.clone(),
            root.to_path_buf(),
            authorization,
        );
        [
            (crate::change_once::apply(routes), AccessBasis::Localhost),
            (door.into_inner(), phone),
        ]
    }

    async fn ask_at((app, who): &(axum::Router, AccessBasis)) {
        let request = Request::get("/api/shell/badges")
            .header("cache-control", "max-age=59")
            .extension(who.clone())
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    async fn post(
        (app, who): &(axum::Router, AccessBasis),
        path: &str,
        name: Option<&str>,
    ) -> StatusCode {
        let mut request = Request::post(path).extension(who.clone());
        if let Some(name) = name {
            request = request.header("x-solstone-change", name);
        }
        let request = request.body(Body::empty()).unwrap();
        app.clone().oneshot(request).await.unwrap().status()
    }

    #[tokio::test]
    async fn a_change_through_either_door_drops_the_kept_count_at_both() {
        let journal = Counted::new();
        let doors = doors(journal.app.clone(), journal.dir.path());
        ask_at(&doors[0]).await;
        // Some apps don't name their changes. Only one door asks after each, or
        // the count it gets would hide that the other's is from before.
        for named in [true, false] {
            for (changed, asked) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let before = journal.counts();
                // Each change has a name of its own.
                let name = named.then(|| format!("{before:032x}"));
                let answer = post(&doors[changed], "/change", name.as_deref()).await;
                assert_eq!(answer, StatusCode::OK);
                ask_at(&doors[asked]).await;
                ask_at(&doors[asked]).await;
                let counted = journal.counts() - before;
                assert_eq!(
                    counted, 1,
                    "named: {named}, changed at {changed}, asked at {asked}"
                );
            }
        }
    }

    #[tokio::test]
    async fn a_change_drops_the_kept_count_when_it_is_over_not_when_its_connection_goes() {
        let journal = Counted::new();
        let (started, has_started) = tokio::sync::oneshot::channel();
        let (finish, may_finish) = tokio::sync::oneshot::channel();
        let (ended, has_ended) = tokio::sync::oneshot::channel();
        let ends = Arc::new(Mutex::new(Some((started, may_finish, ended))));
        let slow = move || {
            let (started, may_finish, ended) = ends.lock().unwrap().take().unwrap();
            async move {
                started.send(()).unwrap();
                may_finish.await.unwrap();
                ended.send(()).unwrap();
            }
        };
        let routes = (journal.app.clone()).route("/slow", axum::routing::post(slow));
        let doors = doors(routes, journal.dir.path());
        tokio::select! {
            _ = post(&doors[1], "/slow", None) => panic!("answered before it was over"),
            begun = has_started => begun.unwrap(),
        }
        // Its connection is gone now. This count begins before the change lands.
        ask_at(&doors[0]).await;
        ask_at(&doors[0]).await;
        assert_eq!(journal.counts(), 1);
        finish.send(()).unwrap();
        has_ended.await.unwrap();
        ask_at(&doors[0]).await;
        ask_at(&doors[0]).await;
        assert_eq!(journal.counts(), 2);
    }

    #[tokio::test]
    async fn a_failed_count_is_said_to_have_failed() {
        let journal = Counted::new();
        journal.next_count(Next::Fail);
        let failed = StatusCode::INTERNAL_SERVER_ERROR;
        assert_eq!(journal.ask("max-age=59").await, failed);
        assert_eq!(journal.ask("max-age=59").await, StatusCode::OK);
        journal.next_count(Next::Fail);
        assert_eq!(journal.ask("max-age=0").await, failed);
        assert_eq!(journal.counts(), 3);
    }

    #[tokio::test]
    async fn a_whole_journal_restore_drops_the_kept_count() {
        use solstone_core_journal_io::whole_journal_restore::{
            WholeJournalRestoreSource, publish_whole_journal_restore,
        };
        let journal = Counted::new();
        journal.ask("max-age=59").await;
        let source = WholeJournalRestoreSource::Byo {
            repository: "test".to_owned(),
            backend: "local".to_owned(),
        };
        let snapshot = "a".repeat(64);
        publish_whole_journal_restore(journal.dir.path(), &source, &snapshot, "all").unwrap();
        journal.ask("max-age=59").await;
        assert_eq!(journal.counts(), 2);
    }

    #[test]
    fn a_request_says_how_old_a_count_it_accepts_and_never_over_a_minute() {
        for (header, seconds) in [
            (None, 0),
            (Some("no-cache"), 0),
            (Some("max-age=soon"), 0),
            (Some("max-age=0"), 0),
            (Some("no-transform, max-age=12"), 12),
            (Some("max-age=86400"), 60),
        ] {
            let mut headers = super::HeaderMap::new();
            if let Some(header) = header {
                headers.insert(super::header::CACHE_CONTROL, header.parse().unwrap());
            }
            let accepted = super::accepted_age(&headers);
            assert_eq!(accepted.as_secs(), seconds, "{header:?}");
        }
    }

    #[test]
    fn security_unconfirmed_marks_home_badge_uncertain_while_checking_stays_clean() {
        let mut issues = 0;
        let mut severity = None;
        let mut uncertain = false;
        super::apply_security_to_home_badge(
            Some(&json!({"state": "checking", "flags": []})),
            &mut issues,
            &mut severity,
            &mut uncertain,
        );
        assert_eq!(issues, 0);
        assert!(severity.is_none());
        assert!(!uncertain);

        super::apply_security_to_home_badge(
            Some(&json!({"state": "unconfirmed", "flags": []})),
            &mut issues,
            &mut severity,
            &mut uncertain,
        );
        assert_eq!(issues, 0);
        assert!(uncertain);
    }

    #[tokio::test]
    async fn shell_badges_reflects_incomplete_and_urgent_integrity_receipts() {
        let parent = fs::canonicalize(std::env::temp_dir()).expect("temporary directory");
        let dir = tempfile::TempDir::new_in(parent).expect("journal root");
        fs::create_dir_all(dir.path().join("config")).expect("config dir");
        fs::create_dir_all(dir.path().join("health")).expect("health dir");
        let now = jiff::Timestamp::now();
        fs::write(
            dir.path().join("config/journal.json"),
            serde_json::to_vec(&json!({"setup":{"completed_at": now.as_second()}})).unwrap(),
        )
        .expect("journal config");
        solstone_core_brain::begin_refresh(dir.path(), now, None, None, false, None)
            .expect("initial none brain record");

        // Incomplete integrity check -> uncertain amber badge with 0 issues.
        fs::write(
            dir.path().join("health/integrity.json"),
            serde_json::to_vec(&json!({
                "schema_version": 1,
                "state": "incomplete",
                "scope_kind": "routine",
                "checked_at_ms": now.as_millisecond(),
                "duration_ms": 10,
                "days_checked": 3,
                "days_total": 10,
                "days_unreadable": 0,
                "segments_checked": 5,
                "incomplete": true,
                "unavailable": false,
                "urgent_count": 0,
                "maintenance_count": 0,
                "full_coverage_complete": false,
                "findings": []
            }))
            .unwrap(),
        )
        .expect("write incomplete receipt");

        let app = crate::router(dir.path().to_path_buf());
        let mut req = Request::get("/api/shell/badges")
            .body(Body::empty())
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let resp = app.clone().oneshot(req).await.unwrap();
        let body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap();
        let low_disk = live_low_disk_issues(dir.path());
        assert_eq!(body["home"]["issues"], low_disk);
        assert_eq!(body["home"]["severity"], "amber");

        // Urgent integrity finding -> red issue count on home badge.
        fs::write(
            dir.path().join("health/integrity.json"),
            serde_json::to_vec(&json!({
                "schema_version": 1,
                "state": "needs_attention",
                "scope_kind": "routine",
                "checked_at_ms": now.as_millisecond(),
                "duration_ms": 10,
                "days_checked": 10,
                "days_total": 10,
                "days_unreadable": 0,
                "segments_checked": 5,
                "incomplete": false,
                "unavailable": false,
                "urgent_count": 1,
                "maintenance_count": 0,
                "full_coverage_complete": true,
                "findings": [{
                    "tier": 1,
                    "kind": "missing_original",
                    "day": "20261120"
                }]
            }))
            .unwrap(),
        )
        .expect("write urgent receipt");

        let mut req = Request::get("/api/shell/badges")
            .body(Body::empty())
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let resp = app.oneshot(req).await.unwrap();
        let body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap();
        assert_eq!(body["home"]["issues"], 1 + low_disk);
        assert_eq!(body["home"]["severity"], "red");
    }

    #[tokio::test]
    async fn shell_badges_surfaces_email_needs_attention_on_sources_and_home() {
        let parent = fs::canonicalize(std::env::temp_dir()).expect("temporary directory");
        let dir = tempfile::TempDir::new_in(parent).expect("journal root");
        fs::create_dir_all(dir.path().join("config/email")).expect("config/email dir");
        let now = jiff::Timestamp::now();
        fs::write(
            dir.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": now.as_second() },
                "email": {
                    "provider": "gmail",
                    "account": "maya@example.test",
                    "app_password": "abcdefghijklmnop"
                }
            }))
            .unwrap(),
        )
        .expect("journal config");
        fs::write(
            dir.path().join("config/email/state.json"),
            serde_json::to_vec(&json!({
                "phase": "needs_attention",
                "attention_reason": "password_rejected"
            }))
            .unwrap(),
        )
        .expect("email state");
        solstone_core_brain::begin_refresh(dir.path(), now, None, None, false, None)
            .expect("initial none brain record");

        let app = crate::router(dir.path().to_path_buf());
        let mut req = Request::get("/api/shell/badges")
            .body(Body::empty())
            .unwrap();
        req.extensions_mut().insert(AccessBasis::Localhost);
        let resp = app.oneshot(req).await.unwrap();
        let body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap();
        let low_disk = live_low_disk_issues(dir.path());
        assert_eq!(body["sources"], 1);
        assert_eq!(body["home"]["issues"], 1 + low_disk);
        assert_eq!(body["home"]["severity"], "amber");
    }

    #[tokio::test]
    async fn shell_badges_gates_photos_needs_attention_behind_feature_flag() {
        let parent = fs::canonicalize(std::env::temp_dir()).expect("temporary directory");
        let dir = tempfile::TempDir::new_in(parent).expect("journal root");
        fs::create_dir_all(dir.path().join("config")).expect("config dir");
        let now = jiff::Timestamp::now();
        fs::write(
            dir.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": now.as_second() },
                "photos_library": { "enabled": false }
            }))
            .unwrap(),
        )
        .expect("journal config off");
        solstone_core_photos_library::scan_start(
            dir.path(),
            "sha256:test-device",
            "Test Phone",
            "iphone",
            "limited",
            10,
            vec![
                solstone_core_photos_library::types::SmartAlbumCatalogEntry {
                    id: "sa-cbm".to_owned(),
                    subtype: solstone_core_photos_library::types::SMART_CAPTURED_BY_ME,
                    title: Some("Captured by Me".to_owned()),
                    count: 0,
                },
                solstone_core_photos_library::types::SmartAlbumCatalogEntry {
                    id: "sa-saved".to_owned(),
                    subtype: solstone_core_photos_library::types::SMART_RECENTLY_SAVED,
                    title: Some("Recently Saved".to_owned()),
                    count: 0,
                },
            ],
        )
        .expect("photos scan_start");
        solstone_core_brain::begin_refresh(dir.path(), now, None, None, false, None)
            .expect("initial none brain record");

        let app = crate::router(dir.path().to_path_buf());
        let mut req_off = Request::get("/api/shell/badges")
            .body(Body::empty())
            .unwrap();
        req_off.extensions_mut().insert(AccessBasis::Localhost);
        let resp_off = app.clone().oneshot(req_off).await.unwrap();
        let body_off: Value =
            serde_json::from_slice(&to_bytes(resp_off.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        let low_disk = live_low_disk_issues(dir.path());
        assert_eq!(body_off["sources"], 0);
        assert_eq!(body_off["home"]["issues"], low_disk);

        fs::write(
            dir.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": now.as_second() },
                "photos_library": { "enabled": true }
            }))
            .unwrap(),
        )
        .expect("journal config on");
        let mut req_on = Request::get("/api/shell/badges")
            .body(Body::empty())
            .unwrap();
        req_on.extensions_mut().insert(AccessBasis::Localhost);
        let resp_on = app.clone().oneshot(req_on).await.unwrap();
        let body_on: Value =
            serde_json::from_slice(&to_bytes(resp_on.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(body_on["sources"], 1);
        assert_eq!(body_on["home"]["issues"], 1 + low_disk);
        assert_eq!(body_on["home"]["severity"], "amber");

        // Badge polling must read only `state.json`, never parsing `selection/decisions.json`.
        let sel_dir = dir.path().join("config/photos-library/selection");
        fs::create_dir_all(&sel_dir).expect("selection dir");
        fs::write(sel_dir.join("decisions.json"), b"{unparseable").expect("corrupt decisions");
        let mut req_fast = Request::get("/api/shell/badges")
            .body(Body::empty())
            .unwrap();
        req_fast.extensions_mut().insert(AccessBasis::Localhost);
        let resp_fast = app.oneshot(req_fast).await.unwrap();
        assert_eq!(resp_fast.status(), StatusCode::OK);
        let body_fast: Value =
            serde_json::from_slice(&to_bytes(resp_fast.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(body_fast["sources"], 1);
    }

    #[tokio::test]
    async fn shell_badges_surfaces_granola_plaud_and_garmin_attention() {
        let parent = fs::canonicalize(std::env::temp_dir()).expect("temporary directory");
        let dir = tempfile::TempDir::new_in(parent).expect("journal root");
        fs::create_dir_all(dir.path().join("config")).expect("config dir");
        fs::create_dir_all(dir.path().join("imports")).expect("imports dir");
        let now: jiff::Timestamp = "2026-12-04T12:00:00Z".parse().unwrap();
        let low_disk = live_low_disk_issues(dir.path());
        solstone_core_brain::begin_refresh(dir.path(), now, None, None, false, None)
            .expect("initial none brain record");

        // Disconnected sources with stale/corrupt state files must contribute 0.
        fs::write(
            dir.path().join("config/journal.json"),
            serde_json::to_vec(&json!({ "setup": { "completed_at": now.as_second() } })).unwrap(),
        )
        .unwrap();
        fs::write(
            dir.path().join("imports/granola-source.json"),
            b"{corrupt granola",
        )
        .unwrap();
        fs::write(dir.path().join("imports/plaud.json"), b"{corrupt plaud").unwrap();
        fs::write(
            dir.path().join("imports/garmin-source.json"),
            b"{corrupt garmin",
        )
        .unwrap();

        let app = crate::router_with_roots_and_options(
            dir.path().to_path_buf(),
            None,
            None,
            None,
            None,
            None,
            None,
            Some(now),
            false,
            crate::SpeechShellBundle::dark(),
        );
        let read_badges = |app: axum::Router| async move {
            let mut req = Request::get("/api/shell/badges")
                .body(Body::empty())
                .unwrap();
            req.extensions_mut().insert(AccessBasis::Localhost);
            let resp = app.oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            serde_json::from_slice::<Value>(&to_bytes(resp.into_body(), usize::MAX).await.unwrap())
                .unwrap()
        };

        let disconnected = read_badges(app.clone()).await;
        assert_eq!(disconnected["sources"], 0);
        assert_eq!(disconnected["home"]["issues"], low_disk);

        // Connected Granola (corrupt state) + unreadable Plaud cred + connected Garmin (expiring key):
        // all three surface on `sources` and `home.issues`.
        fs::write(
            dir.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": now.as_second() },
                "granola": { "api_key": "grn_test_badge_key" },
                "garmin": { "api_key": "GCDC_test_badge_key", "key_expires_on": "2026-12-08" }
            }))
            .unwrap(),
        )
        .unwrap();
        // Clean Garmin state so expiry alone triggers attention; also plant a corrupt import manifest
        // and corrupt chronicle file to confirm zero directory traversal.
        fs::write(
            dir.path().join("imports/garmin-source.json"),
            r#"{"attention_code":null,"runs":[]}"#,
        )
        .unwrap();
        fs::create_dir_all(dir.path().join("imports/20261204_090000")).unwrap();
        fs::write(
            dir.path().join("imports/20261204_090000/manifest.json"),
            b"{corrupt manifest",
        )
        .unwrap();
        fs::create_dir_all(
            dir.path()
                .join("chronicle/20261204/import.garmin/000000_86400"),
        )
        .unwrap();
        fs::write(
            dir.path()
                .join("chronicle/20261204/import.garmin/000000_86400/body.jsonl"),
            b"{corrupt body",
        )
        .unwrap();
        fs::write(
            dir.path().join("config/plaud-sign-in.json"),
            b"{corrupt plaud cred",
        )
        .unwrap();

        let expected_garmin = usize::from(solstone_core_settings_web::GARMIN_AVAILABLE);
        let all_faulted = read_badges(app.clone()).await;
        assert_eq!(all_faulted["sources"], 2 + expected_garmin);
        assert_eq!(
            all_faulted["home"]["issues"],
            2 + expected_garmin + low_disk
        );
        assert_eq!(all_faulted["home"]["severity"], "amber");

        // Connected Granola with explicit error and clean Garmin with key well in the future.
        fs::write(
            dir.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": now.as_second() },
                "granola": { "api_key": "grn_test_badge_key" },
                "garmin": { "api_key": "GCDC_test_badge_key", "key_expires_on": "2027-06-01" }
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            dir.path().join("imports/granola-source.json"),
            r#"{"error":"Granola no longer accepts this key."}"#,
        )
        .unwrap();
        fs::remove_file(dir.path().join("config/plaud-sign-in.json")).unwrap();

        let granola_only = read_badges(app).await;
        assert_eq!(granola_only["sources"], 1);
        assert_eq!(granola_only["home"]["issues"], 1 + low_disk);
    }

    #[tokio::test]
    async fn shell_badges_gates_folder_photos_needs_attention_behind_feature_flag() {
        let parent = fs::canonicalize(std::env::temp_dir()).expect("temporary directory");
        let dir = tempfile::TempDir::new_in(parent).expect("journal root");
        fs::create_dir_all(dir.path().join("config")).expect("config dir");
        let now = jiff::Timestamp::now();
        fs::write(
            dir.path().join("config").join("journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": now.as_second() },
                "folder_photos": { "enabled": false }
            }))
            .unwrap(),
        )
        .expect("journal config off");
        let cid = "sha256:8888888888888888888888888888888888888888888888888888888888888888";
        let store = solstone_core_photos_library::default_photo_receipt_store(dir.path());
        solstone_core_photos_library::folder_update_status(
            dir.path(),
            cid,
            solstone_core_photos_library::FolderStatusUpdateRequest {
                folder_id: "f-badge".to_owned(),
                display_name: Some("Trips".to_owned()),
                device_name: Some("Laptop".to_owned()),
                device_kind: Some("linux".to_owned()),
                access_state: Some("denied".to_owned()),
                attention_code: Some("grant_lost".to_owned()),
                ..Default::default()
            },
            store.as_ref(),
        )
        .expect("folder_update_status");
        solstone_core_brain::begin_refresh(dir.path(), now, None, None, false, None)
            .expect("initial none brain record");

        let app = crate::router(dir.path().to_path_buf());
        let read_badges = |app: axum::Router| async move {
            let mut req = Request::get("/api/shell/badges")
                .body(Body::empty())
                .unwrap();
            req.extensions_mut().insert(AccessBasis::Localhost);
            let resp = app.oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            serde_json::from_slice::<Value>(&to_bytes(resp.into_body(), usize::MAX).await.unwrap())
                .unwrap()
        };
        let low_disk = live_low_disk_issues(dir.path());
        let off = read_badges(app.clone()).await;
        assert_eq!(off["sources"], 0);
        assert_eq!(off["home"]["issues"], low_disk);

        fs::write(
            dir.path().join("config").join("journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": now.as_second() },
                "folder_photos": { "enabled": true }
            }))
            .unwrap(),
        )
        .expect("journal config on");
        let on = read_badges(app.clone()).await;
        assert_eq!(on["sources"], 1);
        assert_eq!(on["home"]["issues"], 1 + low_disk);
        assert_eq!(on["home"]["severity"], "amber");

        // Badge check reads only state.json, ignoring corrupt decisions.json.
        let col = solstone_core_format::photo_collection::PhotoCollectionRef::Folder {
            device_cid: cid.to_owned(),
            folder_id: "f-badge".to_owned(),
        };
        let sel_dir =
            solstone_core_photos_library::collection_root(dir.path(), &col).join("selection");
        fs::create_dir_all(&sel_dir).expect("selection dir");
        fs::write(sel_dir.join("decisions.json"), b"{corrupt").expect("corrupt decisions");
        let fast = read_badges(app.clone()).await;
        assert_eq!(fast["sources"], 1);

        // Turning off clears badge cleanly.
        solstone_core_photos_library::folder_configure(
            dir.path(),
            &col,
            solstone_core_photos_library::FolderConfigureRequest {
                turn_off: true,
                ..Default::default()
            },
            store.as_ref(),
        )
        .expect("turn off");
        let after_off = read_badges(app).await;
        assert_eq!(after_off["sources"], 0);
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn shell_badges_counts_non_photo_folder_attention_without_double_counting_photo_folders()
    {
        use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
        use solstone_core_sol_link::source_declarations::{self, Source, State};

        let parent = fs::canonicalize(std::env::temp_dir()).expect("temporary directory");
        let dir = tempfile::TempDir::new_in(parent).expect("journal root");
        let root = dir.path();
        fs::create_dir_all(root.join("config")).expect("config dir");
        let now = jiff::Timestamp::now();
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": now.as_second() },
                "folder_photos": { "enabled": true }
            }))
            .unwrap(),
        )
        .expect("journal config");
        solstone_core_brain::begin_refresh(root, now, None, None, false, None)
            .expect("initial none brain record");

        let cid = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
        AuthorizationLedger::new(root)
            .add(ClientEntry::new(
                cid,
                "work laptop",
                "2026-11-20T00:00:00Z",
                "inst-1",
                ClientRole::Roleless,
            ))
            .expect("authorize device");

        let folder_dir = root.join("config/folders/f-docs");
        fs::create_dir_all(&folder_dir).expect("folder dir");
        fs::write(
            folder_dir.join("folder.json"),
            serde_json::to_vec(&json!({
                "v": 1,
                "id": "docs-1111",
                "name": "Docs",
                "facet": null,
                "kinds": ["notes", "documents"],
                "devices": { cid: "2026-11-27T17:00:00Z" },
                "last_synced_at": "2026-11-27T17:00:00Z",
                "event_count": 2
            }))
            .unwrap(),
        )
        .expect("folder.json");

        source_declarations::replace(
            root,
            cid,
            vec![
                Source {
                    source: "folder".to_owned(),
                    state: State::NeedsAttention,
                    detail: Some("docs-1111".to_owned()),
                },
                // An undeclared/unsynced folder ID must NOT create a ghost badge.
                Source {
                    source: "folder".to_owned(),
                    state: State::NeedsAttention,
                    detail: Some("never-synced-9999".to_owned()),
                },
            ],
            "2026-11-27T17:05:00Z".to_owned(),
        )
        .expect("replace declarations");

        let app = crate::router(root.to_path_buf());
        let mut req = Request::get("/api/shell/badges")
            .body(Body::empty())
            .expect("request");
        req.extensions_mut().insert(AccessBasis::Localhost);
        let resp = app.clone().oneshot(req).await.expect("response");
        assert_eq!(resp.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &to_bytes(resp.into_body(), usize::MAX)
                .await
                .expect("body bytes"),
        )
        .expect("json");
        assert_eq!(body["sources"], 1);

        // If the same folder ALSO enters folder-photos attention, it still counts once (not 2).
        let store = solstone_core_photos_library::default_photo_receipt_store(root);
        solstone_core_photos_library::folder_update_status(
            root,
            cid,
            solstone_core_photos_library::FolderStatusUpdateRequest {
                folder_id: "docs-1111".to_owned(),
                display_name: Some("Docs".to_owned()),
                device_name: Some("work laptop".to_owned()),
                device_kind: Some("linux".to_owned()),
                access_state: Some("denied".to_owned()),
                attention_code: Some("grant_lost".to_owned()),
                ..Default::default()
            },
            store.as_ref(),
        )
        .expect("folder photo status");
        let mut req2 = Request::get("/api/shell/badges")
            .body(Body::empty())
            .expect("request");
        req2.extensions_mut().insert(AccessBasis::Localhost);
        let resp2 = app.clone().oneshot(req2).await.expect("response");
        let body2: Value = serde_json::from_slice(
            &to_bytes(resp2.into_body(), usize::MAX)
                .await
                .expect("body bytes"),
        )
        .expect("json");
        assert_eq!(body2["sources"], 1);

        // An upgraded photo-only folder (event_count=0, last_added_at=None, kinds=["photos"])
        // with a calm photo collection (even with corrupt decisions.json!) must NOT inflate the badge
        // when its legacy folder declaration still reports NeedsAttention.
        let po_dir = root.join("config/folders/f-po");
        fs::create_dir_all(&po_dir).expect("photo-only folder dir");
        fs::write(
            po_dir.join("folder.json"),
            serde_json::to_vec(&json!({
                "v": 1,
                "id": "photos-only-7777",
                "name": "Camera Drive",
                "facet": null,
                "kinds": ["photos"],
                "devices": {},
                "last_synced_at": null,
                "event_count": 0
            }))
            .unwrap(),
        )
        .expect("photo-only folder.json");
        solstone_core_photos_library::folder_update_status(
            root,
            cid,
            solstone_core_photos_library::FolderStatusUpdateRequest {
                folder_id: "photos-only-7777".to_owned(),
                display_name: Some("Camera Drive".to_owned()),
                device_name: Some("work laptop".to_owned()),
                device_kind: Some("linux".to_owned()),
                access_state: Some("unavailable".to_owned()),
                attention_code: Some("volume_offline".to_owned()),
                ..Default::default()
            },
            store.as_ref(),
        )
        .expect("calm offline photo collection");
        let po_col = solstone_core_format::photo_collection::PhotoCollectionRef::Folder {
            device_cid: cid.to_owned(),
            folder_id: "photos-only-7777".to_owned(),
        };
        let po_sel_dir =
            solstone_core_photos_library::collection_root(root, &po_col).join("selection");
        fs::create_dir_all(&po_sel_dir).expect("po selection dir");
        fs::write(po_sel_dir.join("decisions.json"), b"{corrupt").expect("corrupt po decisions");
        source_declarations::replace(
            root,
            cid,
            vec![
                Source {
                    source: "folder".to_owned(),
                    state: State::NeedsAttention,
                    detail: Some("docs-1111".to_owned()),
                },
                Source {
                    source: "folder".to_owned(),
                    state: State::NeedsAttention,
                    detail: Some("photos-only-7777".to_owned()),
                },
            ],
            "2026-11-27T17:10:00Z".to_owned(),
        )
        .expect("replace declarations with photo-only");

        let mut req3 = Request::get("/api/shell/badges")
            .body(Body::empty())
            .expect("request");
        req3.extensions_mut().insert(AccessBasis::Localhost);
        let resp3 = app.oneshot(req3).await.expect("response");
        let body3: Value = serde_json::from_slice(
            &to_bytes(resp3.into_body(), usize::MAX)
                .await
                .expect("body bytes"),
        )
        .expect("json");
        assert_eq!(body3["sources"], 1);
    }

    #[test]
    fn speech_pack_badge_item_scan_handles_attention_unavailable_combined_and_calm() {
        // Dark / invisible adds zero noise.
        let mut issues = 0;
        let mut severity = None;
        let mut uncertain = false;
        super::apply_speech_packs_to_home_badge(
            &json!({"visible": false, "items": [{"tone": "attention"}]}),
            &mut issues,
            &mut severity,
            &mut uncertain,
        );
        assert_eq!((issues, severity, uncertain), (0, None, false));

        // Calm / neutral / ok add zero noise.
        super::apply_speech_packs_to_home_badge(
            &json!({
                "visible": true,
                "items": [
                    {"tone": "ok"},
                    {"tone": "neutral"},
                    {"tone": "calm"}
                ]
            }),
            &mut issues,
            &mut severity,
            &mut uncertain,
        );
        assert_eq!((issues, severity, uncertain), (0, None, false));

        // Unavailable alone sets uncertain without inflating issues, preserving red.
        let mut red = Some("red");
        super::apply_speech_packs_to_home_badge(
            &json!({"visible": true, "items": [{"tone": "unavailable"}]}),
            &mut issues,
            &mut red,
            &mut uncertain,
        );
        assert_eq!((issues, red, uncertain), (0, Some("red"), true));

        // Attention alone increments issues and sets amber (preserving red).
        let mut issues = 0;
        let mut severity = None;
        let mut uncertain = false;
        super::apply_speech_packs_to_home_badge(
            &json!({"visible": true, "items": [{"tone": "attention"}]}),
            &mut issues,
            &mut severity,
            &mut uncertain,
        );
        assert_eq!((issues, severity, uncertain), (1, Some("amber"), false));

        // Combined ["attention", "unavailable"] BOTH increments issues AND sets amber AND marks
        // uncertain (even if overall_tone were "unavailable"), while preserving "red"!
        let mut issues = 0;
        let mut severity = None;
        let mut uncertain = false;
        super::apply_speech_packs_to_home_badge(
            &json!({
                "visible": true,
                "overall_tone": "unavailable",
                "items": [{"tone": "attention"}, {"tone": "unavailable"}]
            }),
            &mut issues,
            &mut severity,
            &mut uncertain,
        );
        assert_eq!((issues, severity, uncertain), (1, Some("amber"), true));

        let mut red = Some("red");
        let mut issues = 2;
        let mut uncertain = false;
        super::apply_speech_packs_to_home_badge(
            &json!({
                "visible": true,
                "overall_tone": "unavailable",
                "items": [{"tone": "attention"}, {"tone": "unavailable"}]
            }),
            &mut issues,
            &mut red,
            &mut uncertain,
        );
        assert_eq!((issues, red, uncertain), (3, Some("red"), true));
    }
}
