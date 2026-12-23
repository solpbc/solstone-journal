// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Makes a change once, however often its request arrives.
//!
//! A browser that finds a used connection cut before any reply sends the same
//! request again by itself, and the page that sent it is never told. By then the
//! first copy may have been carried out. So the page names each change it sends
//! (`static/api.js`), a repeated request repeats the name, and only the first to
//! arrive with it reaches a handler.
//!
//! This layer runs inside the two gates that decide who may ask: the browser's
//! access on the local port, and a device's authorization on the paired door. A
//! caller they turn away takes no name. The owner's socket has no gate, and shares
//! its names with the local port. It runs outside everything else, so a
//! name is taken before anything is changed. That includes `session_gate`: a
//! change sent before setup is done, or during a restore, is refused with its
//! name taken.
//!
//! A name stays taken whatever becomes of the first copy: one whose connection
//! went may have been carried out. Any other copy is answered with [`TAKEN`],
//! which says that the outcome isn't known here, never that the change was
//! refused. The page gives each send its own name, so the owner trying again is
//! never a copy.
//!
//! A router serves one journal and holds its own names. They are kept in memory,
//! as hashes: no request, reply or name is stored or logged. A restart forgets
//! them, and a change without a name goes on as if this layer weren't there.

use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::identity::AccessBasis;

/// The page's name for one change: 32 lowercase hex digits.
const NAME: HeaderName = HeaderName::from_static("x-solstone-change");
/// The type of the answer to every copy but the first. A phone's private link
/// passes on only the headers it knows, and the type is one of them.
const TAKEN: &str = "application/json; solstone-change=taken";

/// How long a name stays taken once its request is over. A browser repeats a
/// request at once.
const KEPT: Duration = Duration::from_secs(10 * 60);
/// The most names kept for requests that are over, oldest out first. One still
/// running always keeps its own.
const MOST_KEPT: usize = 4096;

type Key = [u8; 32];

#[derive(Default)]
struct Names {
    taken: HashSet<Key>,
    over: VecDeque<(Instant, Key)>,
}

impl Names {
    fn take(&mut self, key: Key, now: Instant) -> bool {
        self.let_go(now);
        self.taken.insert(key)
    }

    fn finish(&mut self, key: Key, now: Instant) {
        self.over.push_back((now, key));
        self.let_go(now);
    }

    fn let_go(&mut self, now: Instant) {
        while self.over.len() > MOST_KEPT
            || self
                .over
                .front()
                .is_some_and(|(at, _)| now.duration_since(*at) >= KEPT)
        {
            if let Some((_, old)) = self.over.pop_front() {
                self.taken.remove(&old);
            }
        }
    }
}

type Shared = Arc<Mutex<Names>>;

fn lock(names: &Shared) -> MutexGuard<'_, Names> {
    names
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Held while the first copy runs. Dropped with it, also when its connection
/// goes and the handler is never finished.
struct Running {
    names: Shared,
    key: Key,
}

impl Drop for Running {
    fn drop(&mut self) {
        lock(&self.names).finish(self.key, Instant::now());
    }
}

/// Puts the layer on every route `router` has now. Apply it before the gate that
/// decides who is asking.
pub(crate) fn apply(router: Router) -> Router {
    router.route_layer(middleware::from_fn_with_state(Shared::default(), once))
}

async fn once(State(names): State<Shared>, request: Request, next: Next) -> Response {
    if matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS | Method::TRACE
    ) {
        return next.run(request).await;
    }
    let name = match name_of(request.headers()) {
        Ok(None) => return next.run(request).await,
        Ok(Some(name)) => name,
        Err(()) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "reason_code": "change_name_invalid" })),
            )
                .into_response();
        }
    };
    let key = key_of(&request, name);
    if !lock(&names).take(key, Instant::now()) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            [(CONTENT_TYPE, HeaderValue::from_static(TAKEN))],
            r#"{"reason_code":"change_already_taken"}"#,
        )
            .into_response();
    }
    let _running = Running { names, key };
    next.run(request).await
}

/// `Err` for a name this page's code can't have sent.
fn name_of(headers: &HeaderMap) -> Result<Option<&[u8]>, ()> {
    let mut values = headers.get_all(NAME).iter();
    let Some(value) = values.next() else {
        return Ok(None);
    };
    let name = value.as_bytes();
    let hex = |byte: &u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    if values.next().is_some() || name.len() != 32 || !name.iter().all(hex) {
        return Err(());
    }
    Ok(Some(name))
}

fn key_of(request: &Request, name: &[u8]) -> Key {
    let (kind, id): (&[u8], &[u8]) = match request.extensions().get::<AccessBasis>() {
        Some(AccessBasis::Localhost) => (b"owner", b""),
        Some(AccessBasis::LinkedDevice { cid, .. }) => (b"device", cid.as_str().as_bytes()),
        Some(AccessBasis::PairingPeer { .. }) => (b"pairing", b""),
        None => (b"none", b""),
    };
    let target = request
        .uri()
        .path_and_query()
        .map_or("", |target| target.as_str());
    let mut hash = Sha256::new();
    for part in [
        kind,
        id,
        request.method().as_str().as_bytes(),
        target.as_bytes(),
        name,
    ] {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part);
    }
    hash.finalize().into()
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::body::Body;
    use axum::routing::post;
    use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
    use tokio::sync::Notify;
    use tower::ServiceExt;

    use super::*;

    const ONE: &str = "00112233445566778899aabbccddeeff";
    const TWO: &str = "ffeeddccbbaa99887766554433221100";

    #[derive(Default)]
    struct Journal {
        made: AtomicUsize,
        started: Notify,
        go: Notify,
    }

    fn app(journal: &Arc<Journal>) -> Router {
        let add = |State(journal): State<Arc<Journal>>| async move {
            journal.made.fetch_add(1, Ordering::SeqCst);
            "added"
        };
        let slow = |State(journal): State<Arc<Journal>>| async move {
            journal.made.fetch_add(1, Ordering::SeqCst);
            journal.started.notify_one();
            journal.go.notified().await;
            "added"
        };
        apply(
            Router::new()
                .route("/add", post(add).put(add).delete(add).get(add))
                .route("/other", post(add))
                .route("/slow", post(slow))
                .with_state(Arc::clone(journal)),
        )
    }

    fn change(method: Method, target: &str, name: Option<&str>) -> Request {
        let mut request = Request::builder().method(method).uri(target);
        if let Some(name) = name {
            request = request.header(NAME, name);
        }
        request
            .extension(AccessBasis::Localhost)
            .body(Body::empty())
            .unwrap()
    }

    async fn send(app: &Router, request: Request) -> Response {
        app.clone().oneshot(request).await.unwrap()
    }

    fn made(journal: &Journal) -> usize {
        journal.made.load(Ordering::SeqCst)
    }

    async fn assert_taken(response: Response) {
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(response.headers()[CONTENT_TYPE], TAKEN);
        let body = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        assert_eq!(&body[..], br#"{"reason_code":"change_already_taken"}"#);
    }

    #[tokio::test]
    async fn a_repeated_change_is_made_once_and_the_repeat_says_so() {
        for method in [Method::POST, Method::PUT, Method::DELETE] {
            let journal = Arc::new(Journal::default());
            let app = app(&journal);
            let first = send(&app, change(method.clone(), "/add?a=1", Some(ONE))).await;
            assert_eq!(first.status(), StatusCode::OK);
            assert!(
                first
                    .headers()
                    .get(CONTENT_TYPE)
                    .is_none_or(|kind| kind != TAKEN)
            );
            for _ in 0..5 {
                assert_taken(send(&app, change(method.clone(), "/add?a=1", Some(ONE))).await).await;
            }
            assert_eq!(made(&journal), 1, "{method}");
        }
    }

    #[tokio::test]
    async fn a_repeat_does_not_wait_for_the_first_or_run_beside_it() {
        let journal = Arc::new(Journal::default());
        let app = app(&journal);
        let first = tokio::spawn({
            let app = app.clone();
            async move { send(&app, change(Method::POST, "/slow", Some(ONE))).await }
        });
        journal.started.notified().await;
        assert_taken(send(&app, change(Method::POST, "/slow", Some(ONE))).await).await;
        journal.go.notify_one();
        assert_eq!(first.await.unwrap().status(), StatusCode::OK);
        assert_taken(send(&app, change(Method::POST, "/slow", Some(ONE))).await).await;
        assert_eq!(made(&journal), 1);
    }

    #[tokio::test]
    async fn a_first_copy_cut_off_halfway_still_holds_its_name() {
        let journal = Arc::new(Journal::default());
        let app = app(&journal);
        let first = tokio::spawn({
            let app = app.clone();
            async move { send(&app, change(Method::POST, "/slow", Some(ONE))).await }
        });
        journal.started.notified().await;
        first.abort();
        assert!(first.await.unwrap_err().is_cancelled());
        assert_taken(send(&app, change(Method::POST, "/slow", Some(ONE))).await).await;
        assert_eq!(made(&journal), 1);
    }

    #[tokio::test]
    async fn another_name_method_address_or_caller_is_another_change() {
        let device = |id: char| AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(
                format!("sha256:{}", id.to_string().repeat(64)).as_str(),
            )
            .unwrap(),
            leaf_spki: vec![1],
        };
        let journal = Arc::new(Journal::default());
        let app = app(&journal);
        let mut requests = vec![
            change(Method::POST, "/add", Some(ONE)),
            change(Method::POST, "/add", Some(TWO)),
            change(Method::PUT, "/add", Some(ONE)),
            change(Method::POST, "/add?day=2", Some(ONE)),
            change(Method::POST, "/other", Some(ONE)),
        ];
        for basis in [device('a'), device('b')] {
            let mut request = change(Method::POST, "/add", Some(ONE));
            request.extensions_mut().insert(basis);
            requests.push(request);
        }
        let count = requests.len();
        for request in requests {
            assert_eq!(send(&app, request).await.status(), StatusCode::OK);
        }
        assert_eq!(made(&journal), count);

        // The same device by another way in is the same caller.
        let mut again = change(Method::POST, "/add", Some(ONE));
        let mut basis = device('a');
        if let AccessBasis::LinkedDevice { carrier, .. } = &mut basis {
            *carrier = Carrier::ViaSpl;
        }
        again.extensions_mut().insert(basis);
        assert_taken(send(&app, again).await).await;
    }

    #[tokio::test]
    async fn a_change_without_a_name_and_a_read_go_on_as_before() {
        let journal = Arc::new(Journal::default());
        let app = app(&journal);
        for request in [
            change(Method::POST, "/add", None),
            change(Method::POST, "/add", None),
            change(Method::GET, "/add", Some(ONE)),
            change(Method::GET, "/add", Some(ONE)),
        ] {
            assert_eq!(send(&app, request).await.status(), StatusCode::OK);
        }
        assert_eq!(made(&journal), 4);
    }

    #[tokio::test]
    async fn a_name_this_page_cannot_have_sent_changes_nothing() {
        let journal = Arc::new(Journal::default());
        let app = app(&journal);
        let mut twice = change(Method::POST, "/add", Some(ONE));
        twice
            .headers_mut()
            .append(NAME, HeaderValue::from_static(TWO));
        let mut requests = vec![twice];
        for name in ["", "0011", &ONE.to_uppercase(), &format!("{ONE}0")] {
            requests.push(change(Method::POST, "/add", Some(name)));
        }
        for request in requests {
            assert_eq!(send(&app, request).await.status(), StatusCode::BAD_REQUEST);
        }
        assert_eq!(made(&journal), 0);
    }

    #[tokio::test]
    async fn a_caller_the_gate_turns_away_takes_no_name() {
        let journal = Arc::new(Journal::default());
        let gated = |open: bool, app: Router| {
            app.layer(middleware::from_fn(
                move |request: Request, next: Next| async move {
                    if open {
                        next.run(request).await
                    } else {
                        StatusCode::FORBIDDEN.into_response()
                    }
                },
            ))
        };
        let app = app(&journal);
        let refused = send(
            &gated(false, app.clone()),
            change(Method::POST, "/add", Some(ONE)),
        )
        .await;
        assert_eq!(refused.status(), StatusCode::FORBIDDEN);
        let allowed = send(&gated(true, app), change(Method::POST, "/add", Some(ONE))).await;
        assert_eq!(allowed.status(), StatusCode::OK);
        assert_eq!(made(&journal), 1);
    }

    #[tokio::test]
    async fn an_unknown_address_stays_unknown() {
        let journal = Arc::new(Journal::default());
        let app = app(&journal);
        for _ in 0..2 {
            let missing = send(&app, change(Method::POST, "/missing", Some(ONE))).await;
            assert_eq!(missing.status(), StatusCode::NOT_FOUND);
        }
    }

    #[test]
    fn names_are_let_go_by_age_and_number_but_never_while_running() {
        let key = |n: usize| {
            let mut key = [0; 32];
            key[..8].copy_from_slice(&(n as u64).to_be_bytes());
            key
        };
        let start = Instant::now();
        let mut names = Names::default();
        assert!(names.take(key(0), start), "still running all along");
        assert!(names.take(key(1), start));
        names.finish(key(1), start);
        let just_before = start + KEPT - Duration::from_millis(1);
        assert!(!names.take(key(1), just_before));
        assert!(names.take(key(1), start + KEPT));

        // All at once, and all over together with no new one behind them.
        for n in 2..MOST_KEPT + 100 {
            assert!(names.take(key(n), start + KEPT));
        }
        for n in 2..MOST_KEPT + 100 {
            names.finish(key(n), start + KEPT);
            assert!(names.over.len() <= MOST_KEPT);
        }
        // With the two still running.
        assert_eq!(names.taken.len(), MOST_KEPT + 2);
        assert!(!names.take(key(MOST_KEPT + 99), start + KEPT));
        assert!(names.take(key(2), start + KEPT), "the oldest went first");
        assert!(!names.take(key(0), start + KEPT * 100));
    }
}
