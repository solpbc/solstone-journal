// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashMap;
use std::convert::Infallible;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use axum::response::IntoResponse;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_core::Stream;
use serde_json::{Map, json};
use solstone_core_callosum::{
    BrainStartupCapture, BrainStartupCursor, CallosumConnectionPhase, CallosumReceiveEvent,
    CallosumSocketConnection,
};

type NextEvent = Pin<
    Box<
        dyn Future<
                Output = (
                    CallosumSocketConnection,
                    Option<StartupReader>,
                    Option<Event>,
                    bool,
                    bool,
                    bool,
                ),
            > + Send,
    >,
>;

struct StartupReader {
    capture: Arc<BrainStartupCapture>,
    cursor: BrainStartupCursor,
}
enum Received {
    Bus(Option<CallosumReceiveEvent>),
    Startup(Option<solstone_core_callosum::BrainStartupEvent>),
}

// Cache the latest live cortex status per journal root within the same 7 s
// retention window supervisor uses (5 s tick + 2 s slack), so a newly opened
// status page receives the live count immediately once supervisor confirms
// cortex is running instead of waiting up to 5 s for the next cortex tick.
// Cleared on bus loss, supervisor status-error, or supervisor reporting cortex down.
const CORTEX_STATUS_TTL: Duration = Duration::from_secs(7);

fn cortex_status_cache() -> &'static Mutex<HashMap<PathBuf, (Instant, serde_json::Value)>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, (Instant, serde_json::Value)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn remember_cortex_status(journal: &Option<PathBuf>, value: serde_json::Value) {
    let Some(root) = journal.as_ref() else {
        return;
    };
    if let Ok(mut map) = cortex_status_cache().lock() {
        map.insert(root.clone(), (Instant::now(), value));
    }
}

fn clear_cortex_status(journal: &Option<PathBuf>) {
    let Some(root) = journal.as_ref() else {
        return;
    };
    if let Ok(mut map) = cortex_status_cache().lock() {
        map.remove(root);
    }
}

fn recent_cortex_status(journal: &Option<PathBuf>) -> Option<Event> {
    let root = journal.as_ref()?;
    let map = cortex_status_cache().lock().ok()?;
    let (at, value) = map.get(root)?;
    if at.elapsed() > CORTEX_STATUS_TTL {
        return None;
    }
    Event::default().json_data(value).ok()
}

// The response body owns the connection, including while waiting for a message.
// Dropping the body drops the connection and signals its transport task to stop.
struct LiveEvents {
    next: Option<NextEvent>,
    journal: Option<PathBuf>,
    pending_cortex: Option<Event>,
    cortex_replayed: bool,
}

fn supervisor_confirms_cortex_up(value: &serde_json::Value) -> bool {
    let crashed_has_cortex = value
        .get("crashed")
        .and_then(|v| v.as_array())
        .is_some_and(|arr| {
            arr.iter()
                .any(|item| item.get("name").and_then(|n| n.as_str()) == Some("cortex"))
        });
    if crashed_has_cortex {
        return false;
    }
    value
        .get("services")
        .and_then(|v| v.as_array())
        .is_some_and(|arr| {
            arr.iter()
                .any(|item| item.get("name").and_then(|n| n.as_str()) == Some("cortex"))
        })
}

fn next_event(
    mut connection: CallosumSocketConnection,
    mut startup: Option<StartupReader>,
    journal: Option<PathBuf>,
    cortex_replayed: bool,
) -> NextEvent {
    Box::pin(async move {
        let mut terminal = false;
        let mut replay_cortex = false;
        let mut saw_cortex = cortex_replayed;
        let event = loop {
            let received = if let Some(reader) = &mut startup {
                tokio::select! {
                    biased;
                    event = reader.capture.next(&mut reader.cursor) => Received::Startup(event),
                    event = connection.next_event() => Received::Bus(event),
                }
            } else {
                Received::Bus(connection.next_event().await)
            };
            match received {
                Received::Startup(Some(event)) => {
                    terminal = event.terminal;
                    break Some(Event::default().event(event.name).data(event.data));
                }
                Received::Startup(None) => {
                    terminal = true;
                    break None;
                }
                Received::Bus(event) => match event {
                    Some(CallosumReceiveEvent::Envelope { envelope, .. }) => {
                        if envelope.tract == "notifications" && envelope.event == "changed" {
                            if let Some(path) = journal.clone() {
                                let _ = tokio::task::spawn_blocking(move || {
                                    solstone_core_push::sync_external_change(&path);
                                })
                                .await;
                            }
                            continue;
                        }
                        if envelope.tract == "cortex"
                            && envelope.event == "status"
                            && let Ok(val) = serde_json::to_value(&envelope)
                        {
                            saw_cortex = true;
                            remember_cortex_status(&journal, val);
                        } else if envelope.tract == "supervisor" && envelope.event == "status-error"
                        {
                            clear_cortex_status(&journal);
                        } else if envelope.tract == "supervisor" && envelope.event == "status" {
                            if let Ok(val) = serde_json::to_value(&envelope)
                                && supervisor_confirms_cortex_up(&val)
                            {
                                if !saw_cortex {
                                    replay_cortex = true;
                                    saw_cortex = true;
                                }
                            } else {
                                clear_cortex_status(&journal);
                            }
                        }
                        break Some(Event::default().json_data(envelope).expect("JSON envelope"));
                    }
                    Some(CallosumReceiveEvent::Continuity {
                        generation,
                        epoch,
                        phase,
                    }) => {
                        let state = match phase {
                            CallosumConnectionPhase::Connecting { attempt } => {
                                if attempt > 1 {
                                    clear_cortex_status(&journal);
                                    saw_cortex = false;
                                }
                                "connecting"
                            }
                            CallosumConnectionPhase::Unavailable { .. } => {
                                clear_cortex_status(&journal);
                                saw_cortex = false;
                                "unavailable"
                            }
                            CallosumConnectionPhase::Connected => "connected",
                            CallosumConnectionPhase::Gapped { .. } => {
                                clear_cortex_status(&journal);
                                saw_cortex = false;
                                "gapped"
                            }
                            CallosumConnectionPhase::Stopped { .. } => {
                                clear_cortex_status(&journal);
                                saw_cortex = false;
                                terminal = true;
                                "stopped"
                            }
                        };
                        break Some(
                            Event::default()
                                .event("continuity")
                                .json_data(json!({
                                    "state": state, "generation": generation, "epoch": epoch,
                                }))
                                .expect("JSON continuity"),
                        );
                    }
                    None => break None,
                },
            }
        };
        (
            connection,
            startup,
            event,
            terminal,
            replay_cortex,
            saw_cortex,
        )
    })
}

impl LiveEvents {
    fn new(
        mut connection: CallosumSocketConnection,
        capture: Option<Arc<BrainStartupCapture>>,
        journal: Option<PathBuf>,
    ) -> Self {
        connection.start();
        if let Some(ref j) = journal {
            solstone_core_transcripts_web::note_dashboard_stream(j, true);
        }
        let startup = capture.map(|capture| StartupReader {
            capture,
            cursor: BrainStartupCursor::default(),
        });
        Self {
            next: Some(next_event(connection, startup, journal.clone(), false)),
            journal,
            pending_cortex: None,
            cortex_replayed: false,
        }
    }
}

impl Drop for LiveEvents {
    fn drop(&mut self) {
        if let Some(ref j) = self.journal {
            solstone_core_transcripts_web::note_dashboard_stream(j, false);
        }
    }
}

impl Stream for LiveEvents {
    type Item = Result<Event, Infallible>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if let Some(event) = self.pending_cortex.take() {
            return Poll::Ready(Some(Ok(event)));
        }
        let Some(next) = self.next.as_mut() else {
            return Poll::Ready(None);
        };
        let Poll::Ready((connection, startup, event, terminal, replay_cortex, saw_cortex)) =
            next.as_mut().poll(cx)
        else {
            return Poll::Pending;
        };
        self.cortex_replayed = saw_cortex;
        if replay_cortex && !terminal {
            self.pending_cortex = recent_cortex_status(&self.journal);
        }
        self.next = if terminal {
            None
        } else {
            event.as_ref().map(|_| {
                next_event(
                    connection,
                    startup,
                    self.journal.clone(),
                    self.cortex_replayed,
                )
            })
        };
        Poll::Ready(event.map(Ok))
    }
}

/// How often the stream says it is alive with a named event a page can see.
/// A comment line keeps intermediaries open but never reaches the page.
pub const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
/// How long the browser waits before reconnecting a dropped stream itself.
pub const RECONNECT_DELAY: Duration = Duration::from_secs(2);

/// The live events, opened by one `hello` naming this build and carrying the
/// browser's reconnect delay, with a named heartbeat at a steady interval. The heartbeat frame also carries the plain comment line older
/// readers and intermediaries rely on. Ends when the live events end.
type NoteWait = Pin<Box<dyn Future<Output = (Event, u64)> + Send>>;
type NoteArmer = Box<dyn FnMut(Option<PathBuf>, Option<u64>) -> NoteWait + Send>;

struct Heartbeating<S> {
    hello: Option<Event>,
    inner: S,
    heartbeat: Pin<Box<dyn Future<Output = Event> + Send>>,
    notes: NoteWait,
    arm_note: NoteArmer,
    period: Duration,
    changed: Arc<tokio::sync::Notify>,
    done: bool,
    journal: Option<PathBuf>,
}

impl<S> Heartbeating<S> {
    fn new(
        inner: S,
        build: &str,
        period: Duration,
        journal: Option<PathBuf>,
        changed: Arc<tokio::sync::Notify>,
    ) -> Self {
        Self::with_note_armer(
            inner,
            build,
            period,
            journal,
            changed,
            Box::new(next_notification),
        )
    }

    fn with_note_armer(
        inner: S,
        build: &str,
        period: Duration,
        journal: Option<PathBuf>,
        changed: Arc<tokio::sync::Notify>,
        mut arm_note: NoteArmer,
    ) -> Self {
        let hello = Event::default()
            .event("hello")
            .retry(RECONNECT_DELAY)
            .json_data(json!({ "server_build": build }))
            .expect("JSON hello");
        let notes = arm_note(journal.clone(), None);
        Self {
            hello: Some(hello),
            inner,
            heartbeat: next_heartbeat(period, journal.clone(), changed.clone()),
            notes,
            arm_note,
            period,
            changed,
            done: false,
            journal,
        }
    }
}

fn next_notification(journal: Option<PathBuf>, after: Option<u64>) -> NoteWait {
    // Stamp the wait when the future is built, not when it is first polled,
    // so a commit before the next poll is still delivered. A follow-up wait
    // continues from the stamp the previous event observed.
    let wait = journal.as_deref().map(|path| match after {
        Some(stamp) => solstone_core_push::notifications_changed_after(path, stamp),
        None => solstone_core_push::notifications_changed(path),
    });
    Box::pin(async move {
        let Some(wait) = wait else {
            std::future::pending().await
        };
        let (generation, revision, stamp) = wait.await;
        let event = Event::default()
            .event("changed")
            .json_data(json!({
                "tract": "notifications",
                "event": "changed",
                "generation": generation,
                "revision": revision,
            }))
            .expect("JSON notification change");
        (event, stamp)
    })
}

fn next_heartbeat(
    period: Duration,
    journal: Option<PathBuf>,
    changed: Arc<tokio::sync::Notify>,
) -> Pin<Box<dyn Future<Output = Event> + Send>> {
    let tick = tokio::time::sleep(period);
    let notification = changed.notified_owned();
    Box::pin(async move {
        tokio::select! { _ = tick => {}, _ = notification => {} }
        // A host CLI reset never passes through Convey. Each heartbeat reads
        // the authoritative policy; file I/O never runs in the stream poll.
        let revision = match journal {
            Some(journal) => tokio::task::spawn_blocking(move || {
                let policy = solstone_core_journal_config::dashboard_lock::read(&journal).ok()?;
                Some(
                    solstone_core_journal_config::dashboard_lock::revision(policy.as_ref())
                        .to_owned(),
                )
            })
            .await
            .ok()
            .flatten(),
            None => None,
        };
        heartbeat_event(revision)
    })
}

fn heartbeat_event(revision: Option<String>) -> Event {
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or(0);
    Event::default()
        .comment("heartbeat")
        .event("heartbeat")
        .json_data(json!({ "at": at, "dashboard_lock_revision": revision }))
        .expect("JSON heartbeat")
}

impl<S> Stream for Heartbeating<S>
where
    S: Stream<Item = Result<Event, Infallible>> + Unpin,
{
    type Item = Result<Event, Infallible>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.done {
            return Poll::Ready(None);
        }
        if let Some(hello) = self.hello.take() {
            return Poll::Ready(Some(Ok(hello)));
        }
        // The tick first: it is ready at most once a period, so a busy
        // stream still beats, and the live events are never starved.
        if let Poll::Ready(event) = self.heartbeat.as_mut().poll(cx) {
            self.heartbeat =
                next_heartbeat(self.period, self.journal.clone(), self.changed.clone());
            return Poll::Ready(Some(Ok(event)));
        }
        if let Poll::Ready((event, stamp)) = self.notes.as_mut().poll(cx) {
            let journal = self.journal.clone();
            self.notes = (self.arm_note)(journal, Some(stamp));
            return Poll::Ready(Some(Ok(event)));
        }
        match Pin::new(&mut self.inner).poll_next(cx) {
            Poll::Ready(None) => {
                self.done = true;
                Poll::Ready(None)
            }
            other => other,
        }
    }
}

/// What a read-only journal says on its live stream. It has no bus behind it
/// and never reaches for one. It reads as the journal at rest that it shows:
/// connected, with this serving process as its one running service, and
/// nothing queued, held, crashed or thinking. Both statuses repeat at the
/// heartbeat interval, as a supervisor and cortex at rest would send them.
struct ReadOnlyLive {
    continuity: bool,
    cortex: bool,
    status: Pin<Box<tokio::time::Sleep>>,
    period: Duration,
}

impl ReadOnlyLive {
    fn new(period: Duration) -> Self {
        Self {
            continuity: true,
            cortex: false,
            // The first statuses follow the continuity frame at once.
            status: Box::pin(tokio::time::sleep(Duration::ZERO)),
            period,
        }
    }
}

fn serving_since() -> std::time::Instant {
    static SINCE: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    *SINCE.get_or_init(std::time::Instant::now)
}

fn read_only_supervisor_status() -> Map<String, serde_json::Value> {
    let mut status = solstone_core_system::status_wire::project_supervisor_status(
        solstone_core_system::status_wire::SupervisorStatusWireInput {
            services: vec![
                solstone_core_system::status_wire::ServiceCandidate::SupervisorSelf {
                    reference: "supervisor".into(),
                    pid: std::process::id(),
                    uptime_seconds: serving_since().elapsed().as_secs(),
                },
            ],
            crashed: Vec::new(),
            queue: solstone_core_system::queue::TaskQueueStatusSnapshot {
                thinking_retry_at_ms: None,
                tasks: Vec::new(),
                recent_tasks: Vec::new(),
                queues: Default::default(),
                held: Vec::new(),
                queue_hold: None,
            },
            stale_heartbeats: Vec::new(),
            schedules: Vec::new(),
            callosum_clients: 0,
            sense_pending_queue_depth: None,
            sense_pending_age_ms: None,
            sense_pending_received: false,
        },
    );
    status.insert("tract".into(), json!("supervisor"));
    status.insert("event".into(), json!("status"));
    // Nothing here ever takes stock of the work, so a view must not wait for it.
    status.insert("read_only".into(), json!(true));
    status
}

fn read_only_cortex_status() -> serde_json::Value {
    json!({"tract": "cortex", "event": "status", "running_uses": 0, "uses": [], "queue_depth": 0})
}

impl Stream for ReadOnlyLive {
    type Item = Result<Event, Infallible>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if std::mem::take(&mut self.continuity) {
            let event = Event::default()
                .event("continuity")
                .json_data(json!({"state": "connected", "generation": 0, "epoch": 0}))
                .expect("JSON continuity");
            return Poll::Ready(Some(Ok(event)));
        }
        if std::mem::take(&mut self.cortex) {
            let event = Event::default()
                .json_data(read_only_cortex_status())
                .expect("JSON cortex status");
            return Poll::Ready(Some(Ok(event)));
        }
        if self.status.as_mut().poll(cx).is_pending() {
            return Poll::Pending;
        }
        let deadline = tokio::time::Instant::now() + self.period;
        self.status.as_mut().reset(deadline);
        self.cortex = true;
        let event = Event::default()
            .json_data(read_only_supervisor_status())
            .expect("JSON supervisor status");
        Poll::Ready(Some(Ok(event)))
    }
}

/// The live stream of a journal served read-only: the same `hello` and
/// heartbeat as [`events`], over [`ReadOnlyLive`] instead of the bus.
pub async fn read_only_events(
    journal_root: PathBuf,
    changed: Arc<tokio::sync::Notify>,
) -> axum::response::Response {
    serving_since();
    let stream = Heartbeating::new(
        ReadOnlyLive::new(HEARTBEAT_INTERVAL),
        crate::assets::server_build(),
        HEARTBEAT_INTERVAL,
        Some(journal_root),
        changed,
    );
    sse_response(stream)
}

fn sse_response<S>(stream: S) -> axum::response::Response
where
    S: Stream<Item = Result<Event, Infallible>> + Send + 'static,
{
    let mut response = Sse::new(stream)
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("heartbeat"),
        )
        .into_response();
    response.headers_mut().insert(
        axum::http::header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("no-cache"),
    );
    response.headers_mut().insert(
        "x-accel-buffering",
        axum::http::HeaderValue::from_static("no"),
    );
    response
}

pub async fn events(
    journal_root: PathBuf,
    capture: Option<Arc<BrainStartupCapture>>,
    changed: Arc<tokio::sync::Notify>,
) -> axum::response::Response {
    let connection =
        CallosumSocketConnection::new(journal_root.join("health/callosum.sock"), Map::new());
    let live = LiveEvents::new(connection, capture, Some(journal_root.clone()));
    let stream = Heartbeating::new(
        live,
        crate::assets::server_build(),
        HEARTBEAT_INTERVAL,
        Some(journal_root),
        changed,
    );
    sse_response(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::StreamExt;
    use serde_json::Value;
    use solstone_core_callosum::CallosumRetrySource;

    struct ClosedRetries;

    impl CallosumRetrySource for ClosedRetries {
        fn next_attempt(&mut self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
            Box::pin(async { false })
        }
    }

    fn quiet_live_events() -> impl Stream<Item = Result<Event, Infallible>> + Unpin {
        futures_util::stream::pending()
    }

    async fn read_wire(
        body: &mut (impl futures_core::Stream<Item = Result<axum::body::Bytes, axum::Error>> + Unpin),
        until: &str,
    ) -> String {
        let mut wire = String::new();
        tokio::time::timeout(Duration::from_secs(2), async {
            while !wire.contains(until) {
                let chunk = body.next().await.expect("stream open").unwrap();
                wire.push_str(std::str::from_utf8(&chunk).unwrap());
            }
        })
        .await
        .expect("frame arrives");
        wire
    }

    fn frames(wire: &str) -> Vec<(Option<&str>, Value)> {
        wire.split("\n\n")
            .filter_map(|frame| {
                let event = frame.lines().find_map(|line| line.strip_prefix("event: "));
                let data = frame.lines().find_map(|line| line.strip_prefix("data: "))?;
                Some((event, serde_json::from_str(data).expect("JSON data frame")))
            })
            .collect()
    }

    #[tokio::test]
    async fn read_only_stream_is_connected_and_repeats_a_journal_at_rest() {
        let stream = Heartbeating::new(
            ReadOnlyLive::new(Duration::from_millis(40)),
            "build",
            Duration::from_secs(60),
            None,
            Arc::new(tokio::sync::Notify::new()),
        );
        let mut body = Sse::new(stream)
            .into_response()
            .into_body()
            .into_data_stream();
        let first = read_wire(&mut body, "\"tract\":\"cortex\"").await;
        let first = frames(&first);
        assert_eq!(first[0].0, Some("hello"), "{first:?}");
        assert_eq!(first[1].0, Some("continuity"), "{first:?}");
        assert_eq!(first[1].1["state"], "connected");
        let supervisor = &first[2].1;
        assert_eq!(first[2].0, None);
        assert_eq!(supervisor["tract"], "supervisor");
        assert_eq!(supervisor["event"], "status");
        assert_eq!(supervisor["read_only"], true);
        let services = supervisor["services"].as_array().expect("services");
        assert_eq!(services.len(), 1, "{supervisor}");
        assert_eq!(services[0]["name"], "supervisor");
        assert_eq!(services[0]["phase"], "running");
        assert_eq!(services[0]["pid"], std::process::id());
        for empty in [
            "crashed",
            "tasks",
            "recent_tasks",
            "held",
            "stale_heartbeats",
            "stale_heartbeat_details",
            "schedules",
        ] {
            assert_eq!(supervisor[empty], json!([]), "{empty}: {supervisor}");
        }
        assert_eq!(supervisor["queues"], json!({}));
        assert_eq!(supervisor["queue_hold"], Value::Null);
        assert!(
            supervisor
                .get("thinking_retry_at_ms")
                .is_none_or(Value::is_null),
            "{supervisor}"
        );
        assert_eq!(
            first[3].1,
            json!({"tract": "cortex", "event": "status", "running_uses": 0, "uses": [], "queue_depth": 0})
        );
        // Health's freshness window is 30 s; both statuses repeat well inside it.
        let again = frames(&read_wire(&mut body, "\"tract\":\"cortex\"").await)
            .into_iter()
            .map(|(event, data)| (event.map(str::to_owned), data["tract"].clone()))
            .collect::<Vec<_>>();
        assert_eq!(
            again,
            vec![(None, json!("supervisor")), (None, json!("cortex"))],
        );
    }

    #[tokio::test]
    async fn stream_opens_with_its_build_and_reconnect_delay() {
        let stream = Heartbeating::new(
            quiet_live_events(),
            "0123456789abcdef",
            HEARTBEAT_INTERVAL,
            None,
            Arc::new(tokio::sync::Notify::new()),
        );
        let response = Sse::new(stream).into_response();
        let mut body = response.into_body().into_data_stream();
        let wire = read_wire(&mut body, "\n\n").await;
        assert!(wire.starts_with("event: hello\n"), "{wire}");
        assert!(wire.contains("retry: 2000\n"), "{wire}");
        assert!(
            wire.contains("data: {\"server_build\":\"0123456789abcdef\"}\n"),
            "{wire}"
        );
        assert!(!wire.contains("id:"), "{wire}");
    }

    #[tokio::test]
    async fn quiet_stream_sends_a_named_heartbeat_beside_the_comment() {
        let stream = Heartbeating::new(
            quiet_live_events(),
            "build",
            Duration::from_millis(30),
            None,
            Arc::new(tokio::sync::Notify::new()),
        );
        let response = Sse::new(stream).into_response();
        let mut body = response.into_body().into_data_stream();
        let wire = read_wire(&mut body, "\"at\":").await;
        assert!(wire.contains(": heartbeat\n"), "{wire}");
        assert!(wire.contains("event: heartbeat\n"), "{wire}");
        assert!(wire.contains("data: {\"at\":"), "{wire}");
    }

    #[tokio::test]
    async fn dashboard_lock_heartbeat_rereads_disk_on_notification_and_periodically() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("config")).unwrap();
        let path = dir.path().join("config/journal.json");
        std::fs::write(&path, "{}").unwrap();
        let changes = Arc::new(tokio::sync::Notify::new());
        let stream = Heartbeating::new(
            quiet_live_events(),
            "build",
            Duration::from_millis(50),
            Some(dir.path().to_owned()),
            changes.clone(),
        );
        let mut body = Sse::new(stream)
            .into_response()
            .into_body()
            .into_data_stream();
        read_wire(&mut body, "event: hello").await;
        changes.notify_waiters();
        let wire = read_wire(&mut body, "dashboard_lock_revision").await;
        assert!(wire.contains(r#""dashboard_lock_revision":"off""#));
        // A local reset or an edit outside Convey emits no notification.
        std::fs::write(&path, r#"{"dashboard_lock":null}"#).unwrap();
        let wire = read_wire(&mut body, "dashboard_lock_revision").await;
        assert!(wire.contains(r#""dashboard_lock_revision":null"#));
    }

    #[tokio::test]
    async fn heartbeats_keep_coming_while_events_flow_and_stop_with_the_stream() {
        let (sender, receiver) =
            tokio::sync::mpsc::unbounded_channel::<Result<Event, Infallible>>();
        let live = tokio_stream_from(receiver);
        let mut stream = Heartbeating::new(
            live,
            "build",
            Duration::from_millis(20),
            None,
            Arc::new(tokio::sync::Notify::new()),
        );
        let hello = stream.next().await.unwrap().unwrap();
        let _ = hello;
        let mut beats = 0;
        let mut envelopes = 0;
        let deadline = tokio::time::Instant::now() + Duration::from_millis(200);
        while tokio::time::Instant::now() < deadline {
            sender.send(Ok(Event::default().data("{}"))).unwrap();
            match tokio::time::timeout(Duration::from_millis(50), stream.next()).await {
                Ok(Some(Ok(event))) => {
                    if format!("{event:?}").contains("heartbeat") {
                        beats += 1;
                    } else {
                        envelopes += 1;
                    }
                }
                _ => break,
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert!(envelopes > 0);
        assert!(beats > 0, "a busy stream still sends heartbeats");
        drop(sender);
        let rest = tokio::time::timeout(Duration::from_secs(1), async {
            while let Some(_event) = stream.next().await {}
        })
        .await;
        assert!(rest.is_ok(), "the stream ends when the live events end");
    }

    fn tokio_stream_from(
        mut receiver: tokio::sync::mpsc::UnboundedReceiver<Result<Event, Infallible>>,
    ) -> impl Stream<Item = Result<Event, Infallible>> + Unpin {
        Box::pin(futures_util::stream::poll_fn(move |cx| {
            receiver.poll_recv(cx)
        }))
    }

    #[tokio::test]
    async fn stopped_reader_closes_sse_so_the_browser_can_retry() {
        let connection = CallosumSocketConnection::with_retry_source(
            "unused.sock",
            Map::new(),
            1,
            Box::new(ClosedRetries),
        );
        let response = Sse::new(LiveEvents::new(connection, None, None)).into_response();
        let mut body = response.into_body().into_data_stream();
        let wire = tokio::time::timeout(Duration::from_secs(1), async {
            let mut wire = String::new();
            while let Some(chunk) = body.next().await {
                wire.push_str(std::str::from_utf8(&chunk.unwrap()).unwrap());
            }
            wire
        })
        .await
        .expect("terminal reader must close the SSE response");
        assert!(wire.contains("event: continuity\n"));
        assert!(wire.contains("\"state\":\"stopped\""));
    }
    #[tokio::test]
    async fn a_stored_notice_wakes_both_streams_without_its_words() {
        let title = "sse private title";
        for (kind, read_only) in [("events", false), ("read-only", true)] {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().to_path_buf();
            let response = if read_only {
                read_only_events(journal.clone(), Arc::new(tokio::sync::Notify::new())).await
            } else {
                events(journal.clone(), None, Arc::new(tokio::sync::Notify::new())).await
            };
            let mut body = response.into_body().into_data_stream();
            let hello = read_wire(&mut body, "\n\n").await;
            assert!(hello.starts_with("event: hello\n"), "{kind} {hello}");
            assert!(!hello.contains("event: changed"), "{kind} {hello}");
            let before = solstone_core_push::notification_listener_count(&journal);
            let reader = tokio::spawn(async move { read_wire(&mut body, "event: changed").await });
            tokio::time::timeout(Duration::from_secs(2), async {
                while solstone_core_push::notification_listener_count(&journal) == before {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap_or_else(|_| panic!("{kind} notes waiter did not arm"));
            let text = solstone_core_push::owner_notice::NoticeText {
                title: title.to_owned(),
                body: "sse private body".to_owned(),
                open: Some("/app/settings".to_owned()),
                history_target: None,
                record_as_event: false,
            };
            assert_eq!(
                solstone_core_push::owner_notice::raise(
                    &journal,
                    "https://portal.test",
                    "disk_low:sse",
                    &text,
                    time::OffsetDateTime::UNIX_EPOCH,
                ),
                solstone_core_push::owner_notice::Transition::Raised
            );
            let wire = reader.await.expect("reader");
            assert!(
                !wire.contains("event: heartbeat"),
                "{kind} woke through the heartbeat: {wire}"
            );
            let changed = frames(&wire)
                .into_iter()
                .find(|(event, _)| *event == Some("changed"))
                .unwrap_or_else(|| panic!("{kind} missing changed: {wire}"));
            assert_eq!(changed.1["tract"], "notifications");
            assert_eq!(changed.1["event"], "changed");
            assert!(changed.1["generation"].is_string(), "{kind} {wire}");
            assert!(changed.1["revision"].is_number(), "{kind} {wire}");
            let encoded = changed.1.to_string();
            assert!(!encoded.contains(title), "{kind} {encoded}");
            assert!(!encoded.contains("sse private body"), "{kind} {encoded}");
        }
    }

    async fn render_event(event: Event) -> String {
        let resp = Sse::new(futures_util::stream::once(async {
            Ok::<_, Infallible>(event)
        }))
        .into_response();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn a_notice_committed_during_rearm_still_wakes_the_stream() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().to_path_buf();
        let mut raised_in_gap = false;
        let mut stream = Heartbeating::with_note_armer(
            futures_util::stream::pending::<Result<Event, Infallible>>(),
            "test-build",
            Duration::from_secs(60),
            Some(journal.clone()),
            Arc::new(tokio::sync::Notify::new()),
            Box::new(move |path, after| {
                // Commit the second notice *inside* the rearm boundary, right after the
                // first wait resolves and right before the follow-up wait is constructed.
                // Dropping `Some(stamp)` to `None` would sample the post-gap stamp and miss it.
                if after.is_some() && !raised_in_gap {
                    raised_in_gap = true;
                    let second_text = solstone_core_push::owner_notice::NoticeText {
                        title: "second notice".to_owned(),
                        body: "landed in the gap".to_owned(),
                        open: None,
                        history_target: None,
                        record_as_event: false,
                    };
                    assert_eq!(
                        solstone_core_push::owner_notice::raise(
                            path.as_deref().unwrap(),
                            "https://portal.test",
                            "disk_low:gap",
                            &second_text,
                            time::OffsetDateTime::UNIX_EPOCH,
                        ),
                        solstone_core_push::owner_notice::Transition::Raised
                    );
                }
                next_notification(path, after)
            }),
        );
        let hello = render_event(stream.next().await.unwrap().unwrap()).await;
        assert!(hello.starts_with("event: hello\n"), "{hello}");

        let first_text = solstone_core_push::owner_notice::NoticeText {
            title: "first notice".to_owned(),
            body: "opens the stream".to_owned(),
            open: None,
            history_target: None,
            record_as_event: false,
        };
        assert_eq!(
            solstone_core_push::owner_notice::raise(
                &journal,
                "https://portal.test",
                "disk_low:first",
                &first_text,
                time::OffsetDateTime::UNIX_EPOCH,
            ),
            solstone_core_push::owner_notice::Transition::Raised
        );
        let first_wire = render_event(
            tokio::time::timeout(Duration::from_secs(2), stream.next())
                .await
                .expect("first frame")
                .unwrap()
                .unwrap(),
        )
        .await;
        let second_wire = render_event(
            tokio::time::timeout(Duration::from_secs(2), stream.next())
                .await
                .expect("second frame")
                .unwrap()
                .unwrap(),
        )
        .await;

        let wire = format!("{first_wire}{second_wire}");
        let changed: Vec<_> = frames(&wire)
            .into_iter()
            .filter(|(event, _)| *event == Some("changed"))
            .collect();
        assert_eq!(changed.len(), 2, "{wire}");
        let first = changed[0].1["revision"].as_u64().unwrap();
        let second = changed[1].1["revision"].as_u64().unwrap();
        assert!(second > first, "{wire}");
        assert!(!wire.contains("first notice"), "{wire}");
        assert!(!wire.contains("second notice"), "{wire}");
        assert!(!wire.contains("landed in the gap"), "{wire}");
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn stop_during_prefix_handoff_is_terminal_and_cannot_certify_replacement() {
        let capture = BrainStartupCapture::new();
        let (emitter, _receiver) =
            solstone_core_callosum::test_support::diagnostic_fixture_with_startup_capture(
                64,
                Arc::clone(&capture),
            );
        assert!(emitter.emit("supervisor","brain_observation",serde_json::from_value(serde_json::json!({
            "observation_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","caller":"mobile_refresh","phase":"terminal","outcome":"ready"
        })).unwrap()));
        let connection = CallosumSocketConnection::with_retry_source(
            "unused",
            Map::new(),
            1,
            Box::new(ClosedRetries),
        );
        let response = Sse::new(LiveEvents::new(
            connection,
            Some(Arc::clone(&capture)),
            None,
        ))
        .into_response();
        let mut body = response.into_body().into_data_stream();
        let first = String::from_utf8(body.next().await.unwrap().unwrap().to_vec()).unwrap();
        assert!(first.contains("event: brain_startup\n"));
        capture.close();
        let closed = String::from_utf8(body.next().await.unwrap().unwrap().to_vec()).unwrap();
        assert!(closed.contains("\"coverage\":\"closed\""));
        assert!(body.next().await.is_none());
        let replacement = BrainStartupCapture::new();
        let replacement = replacement
            .next(&mut BrainStartupCursor::default())
            .await
            .unwrap();
        let replacement: serde_json::Value = serde_json::from_str(&replacement.data).unwrap();
        assert_eq!(replacement["through"], 0);
        assert!(!first.contains(replacement["generation"].as_str().unwrap()));
    }

    #[tokio::test]
    async fn a_callosum_notifications_changed_envelope_emits_one_unified_event_and_wakes_changes() {
        use axum::body::Body;
        use axum::http::Request;
        use tower::ServiceExt;

        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().to_path_buf();
        let socket = journal.join("health/callosum.sock");
        std::fs::create_dir_all(socket.parent().unwrap()).unwrap();
        #[cfg(windows)]
        let _namespace =
            solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
        let bus = solstone_core_callosum::CallosumSocketServer::bind(&socket)
            .await
            .unwrap();

        // Connect both weekly_heads_up and /sse/events to Callosum simultaneously.
        let root = Arc::new(solstone_core_journal_io::JournalRoot::open(&journal).unwrap());
        let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);
        let bg = tokio::spawn(
            crate::weekly_heads_up::subscribe_weekly_heads_up_until_stopped(
                Arc::clone(&root),
                "https://portal.test".to_owned(),
                stop_rx,
                Arc::new(|| true),
            ),
        );
        let response = events(journal.clone(), None, Arc::new(tokio::sync::Notify::new())).await;
        let mut body = response.into_body().into_data_stream();
        let hello = read_wire(&mut body, "\n\n").await;
        assert!(hello.starts_with("event: hello\n"), "{hello}");

        tokio::time::timeout(Duration::from_secs(3), async {
            while bus.client_count() < 2 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("both SSE and weekly_heads_up connected to Callosum");

        // Send Callosum notifications/changed while history is missing: must not emit a frame.
        let send_changed = |sock: PathBuf| async move {
            let sender =
                solstone_core_callosum::CallosumOneShotSender::new(&sock, Duration::from_secs(2));
            tokio::task::spawn_blocking(move || {
                sender
                    .send_line("{\"tract\":\"notifications\",\"event\":\"changed\"}\n")
                    .unwrap();
            })
            .await
            .unwrap();
        };
        send_changed(socket.clone()).await;

        // Park a /api/notifications/changes?wait=25 client against the fresh journal generation.
        let push_app = solstone_core_push::api_router(&journal, "https://portal.test").layer(
            axum::Extension(solstone_core_convey_http::identity::AccessBasis::Localhost),
        );
        let list_resp = push_app
            .clone()
            .oneshot(
                Request::get("/api/notifications")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let list_bytes = axum::body::to_bytes(list_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let list_json: serde_json::Value = serde_json::from_slice(&list_bytes).unwrap();
        let initial_gen = list_json["generation"].as_str().unwrap().to_owned();
        let before_listeners = solstone_core_push::notification_listener_count(&journal);
        let parked_app = push_app.clone();
        let parked_uri =
            format!("/api/notifications/changes?generation={initial_gen}&since=0&wait=25");
        let parked = tokio::spawn(async move {
            let resp = parked_app
                .oneshot(Request::get(&parked_uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
                .await
                .unwrap();
            serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()
        });
        tokio::time::timeout(Duration::from_secs(2), async {
            while solstone_core_push::notification_listener_count(&journal) <= before_listeners {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("changes waiter parked");

        // Simulate an out-of-process write to health/notifications.json + Callosum changed signal.
        let ext_gen = "11111111111111111111111111111111";
        std::fs::write(
            journal.join("health/notifications.json"),
            serde_json::to_vec(&json!({
                "version": 1,
                "generation": ext_gen,
                "revision": 7,
                "changes_floor": 0,
                "changes": [{"revision": 7, "id": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "op": "upsert", "alert": false}],
                "items": [{
                    "id": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                    "kind": "observe.describe",
                    "title": "secret notice title",
                    "body": "secret notice body",
                    "created_at": "2026-08-16T12:00:00Z",
                    "target": "/app/thinking",
                    "state": "active",
                    "read": false,
                    "viewed_at": null,
                    "revision": 1,
                    "attention_revision": 1
                }],
                "episodes": {}
            }))
            .unwrap(),
        )
        .unwrap();
        send_changed(socket.clone()).await;

        let changes_json = tokio::time::timeout(Duration::from_secs(3), parked)
            .await
            .expect("parked changes woke")
            .unwrap();
        assert_eq!(changes_json["generation"], ext_gen);
        assert_eq!(changes_json["revision"], 7);
        assert_eq!(changes_json["reset"], true);

        let send_marker = |sock: PathBuf, name: &'static str| async move {
            tokio::task::spawn_blocking(move || {
                let sender = solstone_core_callosum::CallosumOneShotSender::new(
                    &sock,
                    Duration::from_secs(2),
                );
                sender
                    .send_line(&format!("{{\"tract\":\"test\",\"event\":\"{name}\"}}\n"))
                    .unwrap();
            })
            .await
            .unwrap();
        };

        // AC 2(a)+(c): send a duplicate unchanged Callosum signal, then marker-1, and
        // prove exactly ONE unified changed frame arrived for the external rev=7 write.
        send_changed(socket.clone()).await;
        send_marker(socket.clone(), "marker-1").await;

        let wire1 =
            tokio::time::timeout(Duration::from_secs(3), read_wire(&mut body, "\"marker-1\""))
                .await
                .expect("read up to marker-1");
        let parsed1 = frames(&wire1);
        let notif_frames1: Vec<_> = parsed1
            .iter()
            .filter(|(_, data)| data["tract"] == "notifications" && data["event"] == "changed")
            .collect();
        assert_eq!(
            notif_frames1.len(),
            1,
            "expected exactly one unified changed frame for external write, got: {wire1}"
        );
        assert_eq!(notif_frames1[0].0, Some("changed"));
        assert_eq!(notif_frames1[0].1["generation"], ext_gen);
        assert_eq!(notif_frames1[0].1["revision"], 7);
        assert!(!wire1.contains("secret notice title"), "{wire1}");
        assert!(!wire1.contains("secret notice body"), "{wire1}");

        // AC 2(b): in-process write followed by a Callosum notifications/changed echo
        // must emit exactly ONE unified changed frame at rev=8 (zero duplicate frame).
        assert_eq!(
            solstone_core_push::remember_quiet(
                &journal,
                "observe.describe:in_process_echo",
                "quiet notice title",
                "quiet notice body",
                "/app/thinking",
            ),
            solstone_core_push::QuietMemory::Fresh
        );
        send_changed(socket.clone()).await;
        send_marker(socket.clone(), "marker-2").await;

        let wire2 =
            tokio::time::timeout(Duration::from_secs(3), read_wire(&mut body, "\"marker-2\""))
                .await
                .expect("read up to marker-2");
        let parsed2 = frames(&wire2);
        let notif_frames2: Vec<_> = parsed2
            .iter()
            .filter(|(_, data)| data["tract"] == "notifications" && data["event"] == "changed")
            .collect();
        assert_eq!(
            notif_frames2.len(),
            1,
            "expected exactly one unified changed frame for in-process write + echo, got: {wire2}"
        );
        assert_eq!(notif_frames2[0].0, Some("changed"));
        assert_eq!(notif_frames2[0].1["generation"], ext_gen);
        assert_eq!(notif_frames2[0].1["revision"], 8);
        assert!(!wire2.contains("quiet notice title"), "{wire2}");
        assert!(!wire2.contains("quiet notice body"), "{wire2}");

        let _ = stop_tx.send(true);
        let _ = tokio::time::timeout(Duration::from_secs(2), bg).await;
    }

    #[tokio::test]
    async fn cached_cortex_status_replays_only_after_supervisor_confirms_cortex_up() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().to_path_buf();
        let socket = journal.join("health/callosum.sock");
        std::fs::create_dir_all(socket.parent().unwrap()).unwrap();
        #[cfg(windows)]
        let _namespace =
            solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
        let bus = solstone_core_callosum::CallosumSocketServer::bind(&socket)
            .await
            .unwrap();

        // Stream 1 observes a live cortex:status envelope and populates the per-journal cache.
        let response1 = events(journal.clone(), None, Arc::new(tokio::sync::Notify::new())).await;
        let mut body1 = response1.into_body().into_data_stream();
        let _hello1 = read_wire(&mut body1, "\n\n").await;
        tokio::time::timeout(Duration::from_secs(3), async {
            while bus.client_count() < 1 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("stream 1 connected to Callosum");

        let send_line = |sock: PathBuf, line: &'static str| async move {
            tokio::task::spawn_blocking(move || {
                let sender = solstone_core_callosum::CallosumOneShotSender::new(
                    &sock,
                    Duration::from_secs(2),
                );
                sender.send_line(line).unwrap();
            })
            .await
            .unwrap();
        };

        send_line(
            socket.clone(),
            "{\"tract\":\"cortex\",\"event\":\"status\",\"running_uses\":3,\"uses\":[]}\n",
        )
        .await;
        let _seen = tokio::time::timeout(
            Duration::from_secs(3),
            read_wire(&mut body1, "\"running_uses\":3"),
        )
        .await
        .expect("stream 1 observed cortex status");

        // Stream 2 opens cold: initial Connecting(attempt=1) must NOT clear the cache,
        // and the cached cortex status must wait until supervisor confirms cortex is up.
        let response2 = events(journal.clone(), None, Arc::new(tokio::sync::Notify::new())).await;
        let mut body2 = response2.into_body().into_data_stream();
        let hello2 = read_wire(&mut body2, "\n\n").await;
        tokio::time::timeout(Duration::from_secs(3), async {
            while bus.client_count() < 2 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("stream 2 connected to Callosum");

        send_line(
            socket.clone(),
            "{\"tract\":\"supervisor\",\"event\":\"status\",\"services\":[{\"name\":\"convey\"},{\"name\":\"cortex\"}],\"crashed\":[]}\n",
        )
        .await;
        let rest2 = tokio::time::timeout(
            Duration::from_secs(3),
            read_wire(&mut body2, "\"running_uses\":3"),
        )
        .await
        .expect("stream 2 received cached cortex status after supervisor confirmed cortex up");
        let wire2 = format!("{hello2}{rest2}");

        let parsed = frames(&wire2);
        let hello_idx = parsed
            .iter()
            .position(|(ev, _)| *ev == Some("hello"))
            .expect("hello frame");
        let connecting_idx = parsed
            .iter()
            .position(|(ev, d)| *ev == Some("continuity") && d["state"] == "connecting");
        let connected_idx = parsed
            .iter()
            .position(|(ev, d)| *ev == Some("continuity") && d["state"] == "connected")
            .expect("continuity connected frame");
        let sup_idx = parsed
            .iter()
            .position(|(ev, d)| {
                ev.is_none() && d["tract"] == "supervisor" && d["event"] == "status"
            })
            .expect("supervisor status frame");
        let cortex_idx = parsed
            .iter()
            .position(|(ev, d)| ev.is_none() && d["tract"] == "cortex" && d["event"] == "status")
            .expect("replayed cortex status frame");
        if let Some(connecting_idx) = connecting_idx {
            assert!(
                hello_idx < connecting_idx && connecting_idx < connected_idx,
                "expected hello < connecting < connected, got: {wire2}"
            );
        }
        assert!(
            hello_idx < connected_idx && connected_idx < sup_idx && sup_idx < cortex_idx,
            "expected hello < connected < supervisor < cortex status, got: {wire2}"
        );
        assert_eq!(parsed[cortex_idx].1["running_uses"], 3);

        // Stream 3 opens while cache is still warm, but receives supervisor status
        // reporting cortex crashed/absent: must clear cache and emit ZERO stale cortex status.
        let response3 = events(journal.clone(), None, Arc::new(tokio::sync::Notify::new())).await;
        let mut body3 = response3.into_body().into_data_stream();
        let _hello3 = read_wire(&mut body3, "\n\n").await;
        tokio::time::timeout(Duration::from_secs(3), async {
            while bus.client_count() < 3 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("stream 3 connected to Callosum");

        send_line(
            socket.clone(),
            "{\"tract\":\"supervisor\",\"event\":\"status\",\"services\":[{\"name\":\"convey\"}],\"crashed\":[{\"name\":\"cortex\",\"phase\":\"crashed\"}]}\n",
        )
        .await;
        send_line(
            socket.clone(),
            "{\"tract\":\"test\",\"event\":\"after-crash\"}\n",
        )
        .await;
        let wire3 = tokio::time::timeout(
            Duration::from_secs(3),
            read_wire(&mut body3, "\"after-crash\""),
        )
        .await
        .expect("stream 3 observed post-crash marker");
        assert!(
            !wire3.contains("\"tract\":\"cortex\""),
            "crashed cortex must never replay stale cached status: {wire3}"
        );
        assert!(
            recent_cortex_status(&Some(journal.clone())).is_none(),
            "supervisor status reporting cortex down must clear cache"
        );

        // supervisor:status-error must also clear any cached cortex status.
        remember_cortex_status(
            &Some(journal.clone()),
            json!({"tract": "cortex", "event": "status", "running_uses": 1, "uses": []}),
        );
        send_line(
            socket.clone(),
            "{\"tract\":\"supervisor\",\"event\":\"status-error\",\"error\":\"stalled\"}\n",
        )
        .await;
        let _err = tokio::time::timeout(
            Duration::from_secs(3),
            read_wire(&mut body1, "\"status-error\""),
        )
        .await
        .expect("stream 1 observed supervisor status-error");
        assert!(
            recent_cortex_status(&Some(journal.clone())).is_none(),
            "supervisor:status-error must clear cached cortex status"
        );
    }

    #[tokio::test]
    async fn cached_cortex_status_not_replayed_when_bus_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let journal = Some(dir.path().to_path_buf());
        remember_cortex_status(
            &journal,
            json!({"tract": "cortex", "event": "status", "running_uses": 2, "uses": []}),
        );

        let connection = CallosumSocketConnection::with_retry_source(
            "unused.sock",
            Map::new(),
            1,
            Box::new(ClosedRetries),
        );
        let response = Sse::new(LiveEvents::new(connection, None, journal.clone())).into_response();
        let mut body = response.into_body().into_data_stream();
        let wire = tokio::time::timeout(Duration::from_secs(1), async {
            let mut wire = String::new();
            while let Some(chunk) = body.next().await {
                wire.push_str(std::str::from_utf8(&chunk.unwrap()).unwrap());
            }
            wire
        })
        .await
        .expect("stopped stream closes");
        assert!(
            !wire.contains("\"tract\":\"cortex\""),
            "must not replay cached status when bus is unavailable: {wire}"
        );
        assert!(wire.contains("\"state\":\"stopped\""), "{wire}");
        assert!(recent_cortex_status(&journal).is_none());
    }
}
