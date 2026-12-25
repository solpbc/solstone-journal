// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native transcript read and write routes.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::{get, post};
use jiff::Timestamp;
mod assemble;
mod attach;
mod audio_capture;
mod audio_speech;
mod browser;
mod calendar;
mod capture_zone;
mod counts_flight;
mod day;
mod delete;
mod glow;
mod inventory;
mod line_label;
mod location;
mod media_removal;
mod reprocess;
mod segment;
mod segment_item;
mod segment_media;
mod segment_speakers;
mod serve_file;
mod shell;
mod strava_delete;
mod stretch;

#[cfg(test)]
mod corpus;

pub use browser::{OriginalPreview, OriginalSays, original_preview};
#[cfg(feature = "test-hooks")]
pub use inventory::{
    calendar_lifecycle_hooks, install_calendar_identity_barrier, release_calendar_identity_barrier,
};
pub use inventory::{
    note_dashboard_stream, reset_calendar_while_held, retire_calendar, retire_calendar_root,
};

#[derive(Clone)]
pub struct Clock(Arc<dyn Fn() -> Timestamp + Send + Sync>);

/// Capabilities retained by Convey for native reprocessing children.
#[cfg(windows)]
#[derive(Clone)]
pub struct SenseLaunchContext {
    pub generation: solstone_core_system::process::ChildLaunchContext,
    pub hosted_parent: Option<Arc<solstone_core_system::lifecycle::HostedServiceParentRuntime>>,
}

impl Clock {
    pub fn new(now: impl Fn() -> Timestamp + Send + Sync + 'static) -> Self {
        Self(Arc::new(now))
    }

    pub fn system() -> Self {
        Self(Arc::new(Timestamp::now))
    }

    pub fn fixed(now: Timestamp) -> Self {
        Self(Arc::new(move || now))
    }

    pub fn now(&self) -> Timestamp {
        (self.0)()
    }
}

pub fn router(journal_root: PathBuf, clock: Clock, shared_shell: fn() -> Response) -> Router {
    router_with_delete_window(journal_root, clock, shared_shell, Duration::from_secs(10))
}

/// Build the transcript routes with an injected spoken-language catalog and host readiness view.
pub fn router_with_speech(
    journal_root: PathBuf,
    clock: Clock,
    shared_shell: fn() -> Response,
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
) -> Router {
    let speech = Arc::new(audio_speech::SpeechWebDeps::with_catalog_and_readiness(
        &journal_root,
        catalog,
        readiness,
    ));
    router_with_dependencies_and_speech(
        journal_root,
        clock,
        shared_shell,
        Duration::from_secs(10),
        Arc::new(reprocess::ProcessSenseSpawner),
        speech,
        true,
    )
}

/// Read-only variant of [`router`] that skips the startup trash sweep so
/// mounting performs zero disk writes and spawns no background thread.
pub fn router_read_only(
    journal_root: PathBuf,
    clock: Clock,
    shared_shell: fn() -> Response,
) -> Router {
    router_read_only_with_speech(
        journal_root,
        clock,
        shared_shell,
        solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
        Arc::new(solstone_core_system::speech_routing::DarkHostSpeechReadiness),
    )
}

/// Read-only variant of [`router_with_speech`] skipping startup trash sweep.
pub fn router_read_only_with_speech(
    journal_root: PathBuf,
    clock: Clock,
    shared_shell: fn() -> Response,
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
) -> Router {
    let speech = Arc::new(audio_speech::SpeechWebDeps::with_catalog_and_readiness(
        &journal_root,
        catalog,
        readiness,
    ));
    router_with_dependencies_and_speech(
        journal_root,
        clock,
        shared_shell,
        Duration::from_secs(10),
        Arc::new(reprocess::ProcessSenseSpawner),
        speech,
        false,
    )
}

/// Build the transcript routes. Deletes go to the trash and nothing waits on a
/// window any more; the parameter stays for the callers that pass one.
pub fn router_with_delete_window(
    journal_root: PathBuf,
    clock: Clock,
    shared_shell: fn() -> Response,
    delete_window: Duration,
) -> Router {
    router_with_dependencies(
        journal_root,
        clock,
        shared_shell,
        delete_window,
        Arc::new(reprocess::ProcessSenseSpawner),
        true,
    )
}

fn router_with_dependencies(
    journal_root: PathBuf,
    clock: Clock,
    shared_shell: fn() -> Response,
    delete_window: Duration,
    sense_spawner: Arc<dyn reprocess::SenseSpawner>,
    sweep_on_start: bool,
) -> Router {
    let speech = Arc::new(audio_speech::SpeechWebDeps::dark_production(&journal_root));
    router_with_dependencies_and_speech(
        journal_root,
        clock,
        shared_shell,
        delete_window,
        sense_spawner,
        speech,
        sweep_on_start,
    )
}

fn router_with_dependencies_and_speech(
    journal_root: PathBuf,
    clock: Clock,
    shared_shell: fn() -> Response,
    _delete_window: Duration,
    sense_spawner: Arc<dyn reprocess::SenseSpawner>,
    speech: Arc<audio_speech::SpeechWebDeps>,
    sweep_on_start: bool,
) -> Router {
    if sweep_on_start {
        delete::sweep_trash(&journal_root);
    }
    Router::new()
        .route("/app/memories/", get(shell::root))
        .route("/app/memories/workspace", get(shell::memories_workspace))
        .route("/app/memories/{day}", get(shell::day))
        .route("/app/transcripts", get(shell::transcripts_root))
        .route("/app/transcripts/", get(shell::transcripts_root))
        // Only a page open since before Memories took this address asks for it.
        // This markup's scripts are from another build, so that page loads the
        // whole address, which redirects. A redirect here would lose the day.
        .route("/app/transcripts/workspace", get(shell::memories_workspace))
        .route("/app/transcripts/static/transcripts.js", get(shell::script))
        .route(
            "/app/transcripts/static/day-browser.js",
            get(|| async {
                Response::builder()
                    .header(header::CONTENT_TYPE, SCRIPT.content_type)
                    .body(Body::from(include_str!(
                        "../assets/transcripts/day-browser.js"
                    )))
                    .expect("day browser response builds")
            }),
        )
        .route("/app/transcripts/{day}", get(shell::transcripts_day))
        .route("/app/transcripts/api/open-day", get(shell::open_day))
        .route("/app/transcripts/api/index", get(calendar::index))
        .route("/app/transcripts/api/stats/{month}", get(calendar::stats))
        .route("/app/transcripts/api/ranges/{day}", get(day::ranges))
        .route("/app/transcripts/api/segments/{day}", get(day::segments))
        .route("/app/transcripts/api/day/{day}", get(day::day))
        .route(
            "/app/transcripts/api/location/{day}",
            get(location::list_location_segments),
        )
        .route("/app/transcripts/api/browser/day/{day}", get(browser::day))
        .route(
            "/app/transcripts/api/browser/window/{day}",
            get(browser::window),
        )
        .route(
            "/app/transcripts/api/browser/compare/{day}",
            get(browser::compare),
        )
        .route(
            "/app/transcripts/api/browser/thumb/{day}/{stream}/{segment_key}",
            get(browser::thumb),
        )
        .route("/app/transcripts/api/read/{day}", get(assemble::api_read))
        .route(
            "/app/transcripts/api/line-label/{day}/{stream}/{segment_key}",
            post(line_label::set_line_label),
        )
        .route(
            "/app/transcripts/api/line-label/{day}/{stream}/{segment_key}/remove",
            post(line_label::remove_line_label),
        )
        .route(
            "/app/transcripts/api/segment/{day}/{stream}/{segment_key}/reprocess",
            post(reprocess::reprocess_segment),
        )
        .route(
            "/app/transcripts/api/segment/{day}/{stream}/{segment_key}/items/{id}/{part}",
            get(segment_item::get),
        )
        .route(
            "/app/transcripts/api/segment/{day}/{stream}/{segment_key}/transactions",
            get(segment::transactions::rows),
        )
        .route(
            "/app/transcripts/api/segment/{day}/{stream}/{segment_key}",
            get(segment::segment_content).delete(delete::delete_segment),
        )
        .route(
            "/app/transcripts/api/segments/delete",
            axum::routing::post(delete::delete_segments),
        )
        .route(
            "/app/transcripts/api/segments/imports",
            axum::routing::post(delete::preview_imports),
        )
        .route(
            "/app/transcripts/api/segments/originals",
            axum::routing::post(delete::segments_originals),
        )
        .route(
            "/app/transcripts/api/stretch/preview",
            axum::routing::post(stretch::preview_stretch),
        )
        .route(
            "/app/transcripts/api/stretch/originals",
            axum::routing::post(stretch::stretch_originals),
        )
        .route(
            "/app/transcripts/api/stretch/delete",
            axum::routing::post(stretch::delete_stretch),
        )
        .route(
            "/app/transcripts/api/strava/workout/{activity_id}",
            axum::routing::delete(strava_delete::delete_workout),
        )
        .route(
            "/app/transcripts/api/serve_file/{day}/{*rel_path}",
            get(serve_file::serve_file),
        )
        .with_state(Arc::new(AppState {
            journal_root: Arc::new(journal_root),
            clock,
            shared_shell,
            sense_spawner,
            speech,
        }))
}

#[cfg(test)]
pub(crate) fn router_with_speech_deps(
    journal_root: PathBuf,
    clock: Clock,
    shared_shell: fn() -> Response,
    sense_spawner: Arc<dyn reprocess::SenseSpawner>,
    speech: Arc<audio_speech::SpeechWebDeps>,
) -> Router {
    router_with_dependencies_and_speech(
        journal_root,
        clock,
        shared_shell,
        Duration::from_secs(10),
        sense_spawner,
        speech,
        false,
    )
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn router_with_test_spawner(
    journal_root: PathBuf,
    clock: Clock,
    shared_shell: fn() -> Response,
    delete_window: Duration,
    sense_spawner: Arc<dyn reprocess::SenseSpawner>,
) -> Router {
    router_with_dependencies(
        journal_root,
        clock,
        shared_shell,
        delete_window,
        sense_spawner,
        true,
    )
}

struct AppState {
    journal_root: Arc<PathBuf>,
    clock: Clock,
    shared_shell: fn() -> Response,
    sense_spawner: Arc<dyn reprocess::SenseSpawner>,
    speech: Arc<audio_speech::SpeechWebDeps>,
}

struct EmbeddedAsset {
    content_type: &'static str,
    bytes: &'static [u8],
}

pub use day::{DaySegmentRef, day_segment_list, day_segment_ref};

include!(concat!(env!("OUT_DIR"), "/transcripts_assets.rs"));

#[derive(Debug)]
pub(crate) struct TranscriptError(String);

impl std::fmt::Display for TranscriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TranscriptError {
    pub(crate) fn health(error: impl std::fmt::Display) -> Self {
        Self(error.to_string())
    }
    pub(crate) fn display(error: impl std::fmt::Display) -> Self {
        Self(error.to_string())
    }
    pub(crate) fn response(self, locale: &str) -> Response {
        solstone_core_convey_http::envelope::error_envelope(
            "internal_error",
            solstone_core_convey_http::window_catalog::text(
                locale,
                "journal.window.transcripts.response.error.that.request.didn.t.finish",
            ),
            self.0,
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response()
    }
}

fn workspace_response(bytes: &'static [u8]) -> Response {
    Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::from(bytes))
        .expect("workspace response builds")
}

fn script_response() -> Response {
    Response::builder()
        .header(header::CONTENT_TYPE, SCRIPT.content_type)
        .body(Body::from(SCRIPT.bytes))
        .expect("script response builds")
}

pub(crate) fn legacy_error_response(
    reason_code: impl Into<String>,
    message: impl Into<String>,
    detail: impl Into<String>,
    status: StatusCode,
) -> Response {
    let (status, Json(envelope)) =
        solstone_core_convey_http::envelope::error_envelope(reason_code, message, detail, status);
    let mut body = serde_json::to_vec(&envelope).expect("error envelope serializes");
    // Flask's jsonify response includes this terminal newline.
    body.push(b'\n');
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, body.len())
        .body(Body::from(body))
        .expect("legacy error response builds")
}
