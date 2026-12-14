// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::convert::Infallible;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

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

// The response body owns the connection, including while waiting for a message.
// Dropping the body drops the connection and signals its transport task to stop.
struct LiveEvents {
    next: Option<NextEvent>,
    journal: Option<PathBuf>,
}

fn next_event(
    mut connection: CallosumSocketConnection,
    mut startup: Option<StartupReader>,
) -> NextEvent {
    Box::pin(async move {
        let mut terminal = false;
        let received = if let Some(reader) = &mut startup {
            tokio::select! {
                biased;
                event = reader.capture.next(&mut reader.cursor) => Received::Startup(event),
                event = connection.next_event() => Received::Bus(event),
            }
        } else {
            Received::Bus(connection.next_event().await)
        };
        let event = match received {
            Received::Startup(Some(event)) => {
                terminal = event.terminal;
                Some(Event::default().event(event.name).data(event.data))
            }
            Received::Startup(None) => {
                terminal = true;
                None
            }
            Received::Bus(event) => match event {
                Some(CallosumReceiveEvent::Envelope { envelope, .. }) => {
                    Some(Event::default().json_data(envelope).expect("JSON envelope"))
                }
                Some(CallosumReceiveEvent::Continuity {
                    generation,
                    epoch,
                    phase,
                }) => {
                    let state = match phase {
                        CallosumConnectionPhase::Connecting { .. } => "connecting",
                        CallosumConnectionPhase::Unavailable { .. } => "unavailable",
                        CallosumConnectionPhase::Connected => "connected",
                        CallosumConnectionPhase::Gapped { .. } => "gapped",
                        CallosumConnectionPhase::Stopped { .. } => {
                            terminal = true;
                            "stopped"
                        }
                    };
                    Some(
                        Event::default()
                            .event("continuity")
                            .json_data(json!({
                                "state": state, "generation": generation, "epoch": epoch,
                            }))
                            .expect("JSON continuity"),
                    )
                }
                None => None,
            },
        };
        (connection, startup, event, terminal)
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
            next: Some(next_event(connection, startup)),
            journal,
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
        let Some(next) = self.next.as_mut() else {
            return Poll::Ready(None);
        };
        let Poll::Ready((connection, startup, event, terminal)) = next.as_mut().poll(cx) else {
            return Poll::Pending;
        };
        self.next = if terminal {
            None
        } else {
            event.as_ref().map(|_| next_event(connection, startup))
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

struct Heartbeating<S> {
    hello: Option<Event>,
    inner: S,
    heartbeat: Pin<Box<dyn Future<Output = Event> + Send>>,
    notes: NoteWait,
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
        let hello = Event::default()
            .event("hello")
            .retry(RECONNECT_DELAY)
            .json_data(json!({ "server_build": build }))
            .expect("JSON hello");
        Self {
            hello: Some(hello),
            inner,
            heartbeat: next_heartbeat(period, journal.clone(), changed.clone()),
            notes: next_notification(journal.clone(), None),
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

#[cfg(test)]
type RearmAction = Box<dyn FnOnce() + Send>;

#[cfg(test)]
static REARM_HOOK: std::sync::Mutex<Option<(PathBuf, RearmAction)>> = std::sync::Mutex::new(None);

#[cfg(test)]
fn run_rearm_hook(journal: &Option<PathBuf>) {
    let taken = {
        let mut hook = REARM_HOOK.lock().unwrap_or_else(|err| err.into_inner());
        let matches = match (&*hook, journal) {
            (Some((path, _)), Some(current)) => path == current,
            _ => false,
        };
        if matches {
            hook.take().map(|(_, hook)| hook)
        } else {
            None
        }
    };
    if let Some(hook) = taken {
        hook();
    }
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
            #[cfg(test)]
            run_rearm_hook(&self.journal);
            self.notes = next_notification(self.journal.clone(), Some(stamp));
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

    struct ClearRearm;

    impl Drop for ClearRearm {
        fn drop(&mut self) {
            let _ = super::REARM_HOOK
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .take();
        }
    }

    #[tokio::test]
    async fn a_notice_committed_during_rearm_still_wakes_the_stream() {
        let _clear = ClearRearm;
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().to_path_buf();
        let response = events(journal.clone(), None, Arc::new(tokio::sync::Notify::new())).await;
        let mut body = response.into_body().into_data_stream();
        let hello = read_wire(&mut body, "\n\n").await;
        assert!(hello.starts_with("event: hello\n"), "{hello}");
        let before = solstone_core_push::notification_listener_count(&journal);
        let journal_for_hook = journal.clone();
        *super::REARM_HOOK
            .lock()
            .unwrap_or_else(|err| err.into_inner()) = Some((
            journal.clone(),
            Box::new(move || {
                let text = solstone_core_push::owner_notice::NoticeText {
                    title: "second notice".to_owned(),
                    body: "landed in the gap".to_owned(),
                    open: None,
                    history_target: None,
                    record_as_event: false,
                };
                assert_eq!(
                    solstone_core_push::owner_notice::raise(
                        &journal_for_hook,
                        "https://portal.test",
                        "disk_low:gap",
                        &text,
                        time::OffsetDateTime::UNIX_EPOCH,
                    ),
                    solstone_core_push::owner_notice::Transition::Raised
                );
            }),
        ));
        let reader = tokio::spawn(async move {
            let mut wire = String::new();
            tokio::time::timeout(Duration::from_secs(3), async {
                while wire.matches("event: changed").count() < 2 {
                    let chunk = body.next().await.expect("stream open").unwrap();
                    wire.push_str(std::str::from_utf8(&chunk).unwrap());
                }
                wire
            })
            .await
        });
        tokio::time::timeout(Duration::from_secs(2), async {
            while solstone_core_push::notification_listener_count(&journal) == before {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("notes waiter did not arm");
        let text = solstone_core_push::owner_notice::NoticeText {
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
                &text,
                time::OffsetDateTime::UNIX_EPOCH,
            ),
            solstone_core_push::owner_notice::Transition::Raised
        );
        let wire = reader.await.expect("reader").expect("second changed frame");
        let _ = super::REARM_HOOK
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .take();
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
    async fn a_callosum_notifications_changed_envelope_reaches_sse_without_words() {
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
        let response = events(journal.clone(), None, Arc::new(tokio::sync::Notify::new())).await;
        let mut body = response.into_body().into_data_stream();
        let hello = read_wire(&mut body, "\n\n").await;
        assert!(hello.starts_with("event: hello\n"), "{hello}");
        let reader = tokio::spawn(async move { read_wire(&mut body, "\"notifications\"").await });
        tokio::time::timeout(Duration::from_secs(2), async {
            while bus.client_count() == 0 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("SSE connected to Callosum");
        let sender =
            solstone_core_callosum::CallosumOneShotSender::new(&socket, Duration::from_secs(2));
        tokio::task::spawn_blocking(move || {
            sender
                .send_line("{\"tract\":\"notifications\",\"event\":\"changed\"}\n")
                .unwrap();
        })
        .await
        .unwrap();
        let wire = reader.await.expect("reader");
        let delivered = frames(&wire)
            .into_iter()
            .find(|(_, data)| data["tract"] == "notifications" && data["event"] == "changed")
            .unwrap_or_else(|| panic!("missing notifications/changed frame: {wire}"));
        assert_eq!(delivered.0, None, "bus envelope uses default SSE message");
        let object = delivered.1.as_object().expect("JSON object");
        assert_eq!(object.get("tract"), Some(&json!("notifications")));
        assert_eq!(object.get("event"), Some(&json!("changed")));
        assert!(
            object
                .keys()
                .all(|key| matches!(key.as_str(), "tract" | "event" | "ts")),
            "unexpected fields on Callosum notifications/changed: {object:?}"
        );
    }
}
