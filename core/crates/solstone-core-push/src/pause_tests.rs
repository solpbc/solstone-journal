use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::StatusCode;
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_journal_io::{LockOptions, hold_lock};
use tempfile::TempDir;
use time::OffsetDateTime;

use crate::delivery::{dispatch_id, dispatch_id_with};
use crate::envelope::{Notification, format_notification_at, parse_notification_at};
use crate::history::{
    TestPending, TestingRow, due_owner_ids, notifications_lock_path, testing_insert,
    testing_insert_quiet, testing_notify, testing_push_pending, testing_set_generation,
};
use crate::owner_notice::{NoticeText, Transition, raise_with_transport};
use crate::relay::{RelayFault, RelayReply, RelayTransport};
use crate::router::{
    PreparedPairedTest, RecipientSnapshot, api_router, api_router_with_transport,
    prepare_paired_test, recipient_snapshot,
};
use crate::test_support::{
    CID_A, CID_B, CID_C, PUSH_KEY, TOKEN_A, TOKEN_A2, TOKEN_B, add_ios_device as add_device, call,
    history_json as history, linked_basis as basis, park_changes as park,
    phoenix_journal as journal, selected_hashes as selected, stamp, temp_journal, utc,
    write_week_file as week_file,
};
use crate::weekly::{OnceState, WeeklyHeadsUpRecord, observe_with_transport, poll_with_transport};

fn noon() -> OffsetDateTime {
    utc(2026, 8, 10, 19, 0, 0)
}

fn registration_hash(cid: &str, token: &str) -> String {
    crate::router::registration_hash(b"ios\0", cid, token)
}

fn pause_value(root: &Path) -> Value {
    serde_json::from_slice(&fs::read(root.join("config/push-alert-pause.json")).unwrap()).unwrap()
}

fn pause_bytes(root: &Path) -> Vec<u8> {
    fs::read(root.join("config/push-alert-pause.json")).unwrap_or_default()
}

fn snapshot_without_pause(root: &Path) -> Vec<String> {
    let copy = temp_journal();
    fs::create_dir_all(copy.path().join("config")).unwrap();
    fs::create_dir_all(copy.path().join("link")).unwrap();
    fs::copy(
        root.join("config/push-registry.json"),
        copy.path().join("config/push-registry.json"),
    )
    .unwrap();
    fs::copy(
        root.join("link/authorized_clients.json"),
        copy.path().join("link/authorized_clients.json"),
    )
    .unwrap();
    selected(copy.path())
}

fn try_lock(path: &Path) -> bool {
    hold_lock(
        path,
        LockOptions {
            timeout: Duration::ZERO,
            mode: Some(0o600),
            ..LockOptions::default()
        },
    )
    .is_ok()
}

fn locks_free(root: &Path) -> bool {
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        try_lock(&root.join("config/push-registry.json"))
            && try_lock(&notifications_lock_path(&root))
    })
    .join()
    .expect("lock probe thread")
}

struct Relay {
    journal: PathBuf,
    dispatches: Mutex<Vec<Vec<String>>>,
    history_at_post: Mutex<Vec<Value>>,
    fail: bool,
    check_locks: bool,
    locks_during_post: Mutex<Option<bool>>,
}

impl Relay {
    fn new(journal: &Path) -> Self {
        Self {
            journal: journal.to_path_buf(),
            dispatches: Mutex::new(Vec::new()),
            history_at_post: Mutex::new(Vec::new()),
            fail: false,
            check_locks: false,
            locks_during_post: Mutex::new(None),
        }
    }

    fn tokens(&self) -> Vec<Vec<String>> {
        self.dispatches.lock().unwrap().clone()
    }

    fn history_snapshots(&self) -> Vec<Value> {
        self.history_at_post.lock().unwrap().clone()
    }
}

impl RelayTransport for Relay {
    fn post_json(
        &self,
        url: &str,
        body: &[u8],
        _bearer: Option<&str>,
    ) -> Result<RelayReply, RelayFault> {
        if url.ends_with("/relay-token") {
            let state: Value =
                serde_json::from_slice(&fs::read(self.journal.join("link/state.json")).unwrap())
                    .unwrap();
            let instance = state["instance_id"].as_str().unwrap();
            return Ok(RelayReply {
                status: 200,
                body: serde_json::to_vec(&json!({
                    "token": "valid_bearer_token",
                    "token_type": "Bearer",
                    "instance_id": instance
                }))
                .unwrap(),
            });
        }
        if self.check_locks {
            *self.locks_during_post.lock().unwrap() = Some(locks_free(&self.journal));
        }
        self.history_at_post
            .lock()
            .unwrap()
            .push(history(&self.journal));
        let parsed: Value = serde_json::from_slice(body).unwrap();
        let tokens: Vec<String> = parsed["devices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|device| device["token"].as_str().unwrap().to_owned())
            .collect();
        self.dispatches.lock().unwrap().push(tokens.clone());
        if self.fail {
            let results: Vec<Value> = tokens
                .iter()
                .map(
                    |token| json!({"token": token, "outcome": "failed", "reason": "relay_timeout"}),
                )
                .collect();
            return Ok(RelayReply {
                status: 200,
                body: serde_json::to_vec(&json!({"results": results})).unwrap(),
            });
        }
        let results: Vec<Value> = tokens
            .iter()
            .map(|token| json!({"token": token, "outcome": "sent"}))
            .collect();
        Ok(RelayReply {
            status: 200,
            body: serde_json::to_vec(&json!({"results": results})).unwrap(),
        })
    }

    fn post_bytes(
        &self,
        _url: &str,
        _headers: &[(&str, &str)],
        _body: &[u8],
    ) -> Result<u16, RelayFault> {
        Ok(200)
    }
}

fn notice(title: &str) -> NoticeText {
    NoticeText {
        title: title.to_owned(),
        body: String::new(),
        open: Some("/app/settings".to_owned()),
        history_target: None,
        record_as_event: false,
    }
}

fn raise(root: &Path, key: &str, now: OffsetDateTime, relay: &Relay) {
    assert_eq!(
        raise_with_transport(root, "https://portal.test", key, &notice(key), now, relay,),
        Transition::Raised
    );
}

fn call_blocking(
    journal: &Path,
    method: &str,
    uri: &str,
    basis: Option<AccessBasis>,
    body: Option<Value>,
) -> (StatusCode, Value, Option<String>) {
    let journal = journal.to_path_buf();
    let method = method.to_owned();
    let uri = uri.to_owned();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async move {
            let app = api_router(&journal, "https://portal.test");
            call(&app, &method, &uri, basis, body).await
        })
    })
    .join()
    .unwrap()
}

fn items_of(value: &Value) -> Vec<Value> {
    value["items"].as_array().cloned().unwrap_or_default()
}

fn handle_for(root: &Path, cid: &str) -> String {
    let (status, body, cache) = call_blocking(
        root,
        "GET",
        "/api/push/paired-alerts",
        Some(basis(cid)),
        None,
    );
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(cache.as_deref(), Some("no-store"));
    let item = items_of(&body)
        .into_iter()
        .find(|item| item["this_device"] == true)
        .expect("this device");
    item["handle"].as_str().unwrap().to_owned()
}

fn set_paused(root: &Path, cid: &str, paused: bool) -> (StatusCode, Value) {
    let handle = super::handle_for_cid(cid);
    let (status, body, _) = call_blocking(
        root,
        "POST",
        "/api/push/paired-alerts",
        Some(basis(cid)),
        Some(json!({"handle": handle, "paused": paused})),
    );
    (status, body)
}

fn pending_ids(root: &Path) -> Vec<String> {
    history(root)["pending"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row["id"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn arm_pending(
    root: &Path,
    hashes: Vec<String>,
    pending: TestPending,
    now: OffsetDateTime,
) -> String {
    let _ = hashes;
    let created = format_notification_at(now);
    let id = testing_insert(
        root,
        TestingRow {
            kind: "disk_low",
            title: "title",
            body: "body",
            target: Some("/app/settings"),
            state: "active",
            created_at: &created,
            resolved_at: None,
            read: false,
        },
    );
    testing_push_pending(root, &id, pending, now);
    id
}

fn entry<'a>(file: &'a Value, cid: &str) -> &'a Value {
    file["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["fingerprint"] == cid)
        .expect("pause entry")
}

fn withheld(file: &Value, cid: &str) -> Vec<String> {
    entry(file, cid)["withheld"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn alert_for(body: &Value, id: &str) -> bool {
    body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .expect("change")["alert"]
        .as_bool()
        .unwrap()
}

#[tokio::test]
async fn a_paused_pairing_is_omitted_from_the_raise() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let hash_a = registration_hash(CID_A, TOKEN_A);
    let registry_before = fs::read(root.path().join("config/push-registry.json")).unwrap();
    let capability = root.path().join("config/push-capabilities.json");
    let capability_before = fs::read(&capability).ok();
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(root.path().join("config/push-alert-pause.json"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    assert_eq!(
        fs::read(root.path().join("config/push-registry.json")).unwrap(),
        registry_before
    );
    assert_eq!(fs::read(&capability).ok(), capability_before);

    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(basis(CID_A)), None).await;
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let waiting_a = park(&app, root.path(), &generation, 0, basis(CID_A)).await;
    let waiting_b = park(&app, root.path(), &generation, 0, basis(CID_B)).await;
    let relay = Relay::new(root.path());
    raise(root.path(), "disk_low:one", noon(), &relay);
    let snap = &relay.history_snapshots()[0];
    let hashes: Vec<String> = snap["pending"][0]["hashes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect();
    let control = snapshot_without_pause(root.path());
    assert!(!hashes.contains(&hash_a));
    assert!(control.contains(&hash_a));
    let posts = relay.tokens();
    assert_eq!(posts.len(), 1);
    assert!(posts[0].contains(&TOKEN_B.to_owned()));
    assert!(!posts[0].contains(&TOKEN_A.to_owned()));
    assert_eq!(history(root.path())["items"][0]["read"], false);
    let stored = &history(root.path())["changes"][0]["alert"];
    assert_eq!(stored, true);
    let (status_a, body_a, _) = waiting_a.await.unwrap();
    let (status_b, body_b, _) = waiting_b.await.unwrap();
    assert_eq!(status_a, StatusCode::OK);
    assert_eq!(status_b, StatusCode::OK);
    assert_eq!(body_a["reset"], false);
    assert_eq!(body_a["items"][0]["alert"], false);
    assert_eq!(body_b["items"][0]["alert"], true);
    let (_, catch_up, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since=0&wait=0"),
        Some(basis(CID_B)),
        None,
    )
    .await;
    assert_eq!(catch_up["items"][0]["alert"], false);
}

#[test]
fn a_new_token_stays_paused_and_an_old_retry_does_not_gain_it() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let now = noon();
    let old_hashes = snapshot_without_pause(root.path());
    let hash_a = registration_hash(CID_A, TOKEN_A);
    let hash_a2 = registration_hash(CID_A, TOKEN_A2);
    assert!(old_hashes.contains(&hash_a));
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let retry = arm_pending(
        root.path(),
        old_hashes.clone(),
        TestPending {
            hashes: old_hashes,
            starts: 1,
            recorded: true,
            due: stamp(now, 30),
            occurrence_end: None,
            week: None,
        },
        now,
    );
    let paused_bytes = pause_bytes(root.path());
    let (status, _, _) = call_blocking(
        root.path(),
        "POST",
        "/api/push/register",
        Some(basis(CID_A)),
        Some(json!({
            "platform": "ios",
            "device_token": TOKEN_A2,
            "bundle_id": "com.solstone.test",
            "environment": "development",
            "push_key": PUSH_KEY
        })),
    );
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(pause_bytes(root.path()), paused_bytes);
    let (status, listed, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        None,
    );
    assert_eq!(status, StatusCode::OK);
    let mine: Vec<Value> = items_of(&listed)
        .into_iter()
        .filter(|item| item["this_device"] == true)
        .collect();
    assert_eq!(mine.len(), 1);
    let handle = mine[0]["handle"].as_str().unwrap().to_owned();
    let known = pending_ids(root.path());
    let relay = Relay::new(root.path());
    raise(root.path(), "disk_low:second", now, &relay);
    let snap0 = &relay.history_snapshots()[0];
    let row = snap0["pending"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| !known.iter().any(|id| row["id"] == *id))
        .unwrap();
    let hashes: Vec<String> = row["hashes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect();
    let control = snapshot_without_pause(root.path());
    assert!(!hashes.contains(&hash_a));
    assert!(!hashes.contains(&hash_a2));
    assert!(control.contains(&hash_a) && control.contains(&hash_a2));
    assert_eq!(relay.tokens(), vec![vec![TOKEN_B.to_owned()]]);

    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    let after = relay.tokens().len();
    raise(root.path(), "disk_low:resumed", now, &relay);
    let posts = relay.tokens();
    assert!(posts[after].contains(&TOKEN_A2.to_owned()));
    assert!(posts[after].contains(&TOKEN_B.to_owned()));

    let before = relay.tokens().len();
    let before_snaps = relay.history_snapshots().len();
    poll_with_transport(
        root.path(),
        "https://portal.test",
        now.checked_add(time::Duration::minutes(30)).unwrap(),
        &relay,
    );
    let retry_snap = &relay.history_snapshots()[before_snaps];
    let retry_row = retry_snap["pending"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == retry)
        .unwrap();
    let hashes: Vec<String> = retry_row["hashes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect();
    let control = snapshot_without_pause(root.path());
    assert!(hashes.contains(&hash_a));
    assert!(!hashes.contains(&hash_a2));
    assert!(control.contains(&hash_a2));
    let posts = relay.tokens();
    assert_eq!(posts.len(), before + 1);
    assert!(posts[before].contains(&TOKEN_B.to_owned()));
    assert!(
        !posts[before]
            .iter()
            .any(|token| token == TOKEN_A || token == TOKEN_A2)
    );
    assert_eq!(handle.len(), 32);
}

#[tokio::test]
async fn resume_does_not_replay_and_a_second_resume_keeps_the_floor() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let now = noon();
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let relay = Relay::new(root.path());
    raise(root.path(), "disk_low:held", now, &relay);
    assert_eq!(relay.tokens(), vec![vec![TOKEN_B.to_owned()]]);
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    let floor = entry(&pause_value(root.path()), CID_A)["floor"].clone();
    let bytes = pause_bytes(root.path());
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.tokens().len(), 1);

    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(basis(CID_A)), None).await;
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let revision = listed["revision"].as_u64().unwrap();
    assert_eq!(floor["generation"], generation);
    assert_eq!(floor["revision"].as_u64(), Some(revision));

    // Same generation, revision > floor.revision returns alert: true for both A and B.
    let waiting_a = park(&app, root.path(), &generation, revision, basis(CID_A)).await;
    let waiting_b = park(&app, root.path(), &generation, revision, basis(CID_B)).await;
    raise(root.path(), "disk_low:later", now, &relay);
    let posts = relay.tokens();
    assert!(posts[1].contains(&TOKEN_A.to_owned()));
    assert!(posts[1].contains(&TOKEN_B.to_owned()));
    let later_id = history(root.path())["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["title"] == "disk_low:later")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status_a, body_a, _) = waiting_a.await.unwrap();
    let (status_b, body_b, _) = waiting_b.await.unwrap();
    assert_eq!(status_a, StatusCode::OK);
    assert_eq!(status_b, StatusCode::OK);
    assert_eq!(body_a["reset"], false);
    assert_eq!(body_b["reset"], false);
    assert!(alert_for(&body_a, &later_id));
    assert!(alert_for(&body_b, &later_id));

    // Repeating paused: false leaves floor and bytes untouched and preserves live alerts.
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    assert_eq!(pause_bytes(root.path()), bytes);
    assert_eq!(entry(&pause_value(root.path()), CID_A)["floor"], floor);
    let (_, listed2, _) = call(&app, "GET", "/api/notifications", Some(basis(CID_A)), None).await;
    let rev2 = listed2["revision"].as_u64().unwrap();
    let waiting_a2 = park(&app, root.path(), &generation, rev2, basis(CID_A)).await;
    let waiting_b2 = park(&app, root.path(), &generation, rev2, basis(CID_B)).await;
    raise(root.path(), "disk_low:after_repeat", now, &relay);
    let after_repeat_id = history(root.path())["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["title"] == "disk_low:after_repeat")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let (_, body_a2, _) = waiting_a2.await.unwrap();
    let (_, body_b2, _) = waiting_b2.await.unwrap();
    assert!(alert_for(&body_a2, &after_repeat_id));
    assert!(alert_for(&body_b2, &after_repeat_id));

    let (status, again, _) = call(
        &app,
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        again["items"][0]["handle"],
        pause_value(root.path())["entries"][0]["handle"]
    );
    assert_eq!(pause_bytes(root.path()), bytes);
}

#[tokio::test]
async fn the_park_and_the_post_do_not_hold_either_lock() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let handle_a = handle_for(root.path(), CID_A);
    let mut relay = Relay::new(root.path());
    relay.check_locks = true;
    let relay = Arc::new(relay);
    let app = api_router_with_transport(root.path(), "https://portal.test", relay.clone());
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(basis(CID_A)), None).await;
    let generation = listed["generation"].as_str().unwrap().to_owned();
    // Park A and B before pausing A so the pause takes effect while parked.
    let waiting_a = park(&app, root.path(), &generation, 0, basis(CID_A)).await;
    let waiting_b = park(&app, root.path(), &generation, 0, basis(CID_B)).await;
    assert!(locks_free(root.path()));
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        Some(json!({"handle": handle_a, "paused": true})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(locks_free(root.path()));
    raise(root.path(), "disk_low:locks", noon(), relay.as_ref());
    assert_eq!(relay.locks_during_post.lock().unwrap().clone(), Some(true));
    let (status_a, body_a, _) = waiting_a.await.unwrap();
    let (status_b, body_b, _) = waiting_b.await.unwrap();
    assert_eq!(status_a, StatusCode::OK);
    assert_eq!(status_b, StatusCode::OK);
    assert_eq!(body_a["items"][0]["alert"], false);
    assert_eq!(body_b["items"][0]["alert"], true);
}

#[test]
fn resume_on_the_last_send_posts_the_other_pairing_only() {
    let now = noon();
    for fail in [false, true] {
        let root = journal();
        add_device(root.path(), CID_A, TOKEN_A, "Phone A");
        add_device(root.path(), CID_B, TOKEN_B, "Phone B");
        let hashes = vec![
            registration_hash(CID_A, TOKEN_A),
            registration_hash(CID_B, TOKEN_B),
        ];
        let (status, _) = set_paused(root.path(), CID_A, true);
        assert_eq!(status, StatusCode::OK);
        let id = arm_pending(
            root.path(),
            hashes.clone(),
            TestPending {
                hashes: hashes.clone(),
                starts: 1,
                recorded: true,
                due: stamp(now, 0),
                occurrence_end: Some(stamp(now, 60)),
                week: None,
            },
            now,
        );
        let relay = set_fail(Relay::new(root.path()), fail);
        let notif = Notification {
            at: now,
            kind: "disk_low".to_owned(),
            title: "title".to_owned(),
            body: "body".to_owned(),
            open: Some("/app/settings".to_owned()),
        };
        let id_hook = id.clone();
        let _ = dispatch_id_with(
            root.path(),
            "https://portal.test",
            &id,
            &notif,
            now,
            &relay,
            now.checked_add(time::Duration::minutes(5)),
            |journal| {
                let row = history(journal)["pending"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| row["id"] == id_hook)
                    .cloned()
                    .unwrap();
                assert_eq!(row["starts"], 2);
                let (status, _, _) = call_blocking(
                    journal,
                    "POST",
                    "/api/push/paired-alerts",
                    Some(basis(CID_A)),
                    Some(json!({
                        "handle": super::handle_for_cid(CID_A),
                        "paused": false
                    })),
                );
                assert_eq!(status, StatusCode::OK);
                assert!(withheld(&pause_value(journal), CID_A).contains(&id_hook));
            },
        );
        let posts = relay.tokens();
        assert_eq!(posts.len(), 1, "fail={fail}");
        assert!(posts[0].contains(&TOKEN_B.to_owned()));
        assert!(!posts[0].contains(&TOKEN_A.to_owned()));
        assert!(!pending_ids(root.path()).contains(&id));
        let before = relay.tokens().len();
        poll_with_transport(
            root.path(),
            "https://portal.test",
            now.checked_add(time::Duration::minutes(1)).unwrap(),
            &relay,
        );
        assert_eq!(relay.tokens().len(), before);
    }

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let hashes = vec![
        registration_hash(CID_A, TOKEN_A),
        registration_hash(CID_B, TOKEN_B),
    ];
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    let id = arm_pending(
        root.path(),
        hashes.clone(),
        TestPending {
            hashes,
            starts: 1,
            recorded: true,
            due: stamp(now, 0),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
        now,
    );
    let relay = Relay::new(root.path());
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert!(relay.tokens()[0].contains(&TOKEN_A.to_owned()));
    assert!(!pending_ids(root.path()).contains(&id));
    let _ = id;
}

fn set_fail(mut relay: Relay, fail: bool) -> Relay {
    relay.fail = fail;
    relay
}

#[test]
fn the_later_poll_dispatches_the_copied_weekly_and_owner_rows() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let now = noon();
    let hash_a = registration_hash(CID_A, TOKEN_A);
    let hashes = vec![hash_a.clone(), registration_hash(CID_B, TOKEN_B)];
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let created = stamp(now, 0);
    let owner = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk_low",
            title: "title",
            body: "body",
            target: Some("/app/settings"),
            state: "active",
            created_at: &created,
            resolved_at: None,
            read: false,
        },
    );
    testing_push_pending(
        root.path(),
        &owner,
        TestPending {
            hashes: hashes.clone(),
            starts: 1,
            recorded: true,
            due: stamp(now, 10),
            occurrence_end: None,
            week: None,
        },
        now,
    );
    let weekly = "weekly-row-id-0000000000000001";
    testing_push_pending(
        root.path(),
        weekly,
        TestPending {
            hashes: hashes.clone(),
            starts: 0,
            recorded: false,
            due: stamp(now, 10),
            occurrence_end: None,
            week: Some("20260809".to_owned()),
        },
        now,
    );
    let advanced = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk_low",
            title: "old",
            body: "old",
            target: Some("/app/settings"),
            state: "active",
            created_at: &created,
            resolved_at: None,
            read: false,
        },
    );
    testing_push_pending(
        root.path(),
        &advanced,
        TestPending {
            hashes: hashes.clone(),
            starts: 2,
            recorded: true,
            due: stamp(now, -5),
            occurrence_end: None,
            week: None,
        },
        now,
    );
    fs::create_dir_all(root.path().join("health/weekly-heads-up")).unwrap();
    let record = WeeklyHeadsUpRecord {
        version: 1,
        week: "20260809".to_owned(),
        state: OnceState::Pending,
        due: stamp(now, 10),
        reselect: false,
        failed: Vec::new(),
    };
    fs::write(
        root.path().join("health/weekly-heads-up/20260809.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
    let due_now = due_owner_ids(root.path(), now);
    assert!(!due_now.contains(&owner));
    assert!(!due_now.contains(&weekly.to_owned()));
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    let file = pause_value(root.path());
    for id in [&owner, &weekly.to_owned(), &advanced] {
        assert!(withheld(&file, CID_A).contains(id), "{id}");
    }
    let later = now.checked_add(time::Duration::minutes(11)).unwrap();
    assert!(due_owner_ids(root.path(), later).contains(&owner));
    let relay = Relay::new(root.path());
    poll_with_transport(root.path(), "https://portal.test", later, &relay);
    let snaps = relay.history_snapshots();
    assert!(snaps.iter().any(|snap| {
        snap["pending"].as_array().unwrap().iter().any(|row| {
            row["id"] == owner
                && row["starts"] == 2
                && row["hashes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|h| h == &hash_a)
        })
    }));
    assert!(snaps.iter().any(|snap| {
        snap["pending"].as_array().unwrap().iter().any(|row| {
            row["id"] == weekly
                && row["starts"] == 1
                && row["hashes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|h| h == &hash_a)
        })
    }));
    let posts = relay.tokens();
    assert!(posts.len() >= 2, "{posts:?}");
    for post in posts.iter().take(2) {
        assert!(post.contains(&TOKEN_B.to_owned()), "{post:?}");
        assert!(!post.contains(&TOKEN_A.to_owned()), "{post:?}");
    }
}

#[test]
fn a_resume_that_cannot_copy_ids_stays_paused() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let bytes = pause_bytes(root.path());
    fs::create_dir_all(root.path().join("health")).unwrap();
    fs::write(root.path().join("health/notifications.json"), b"not-json").unwrap();
    let (status, body) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "unavailable");
    assert_eq!(pause_bytes(root.path()), bytes);

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let now = noon();
    let hashes = vec![
        registration_hash(CID_A, TOKEN_A),
        registration_hash(CID_B, TOKEN_B),
    ];
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let id = arm_pending(
        root.path(),
        hashes.clone(),
        TestPending {
            hashes,
            starts: 1,
            recorded: true,
            due: stamp(now, 5),
            occurrence_end: None,
            week: None,
        },
        now,
    );
    let path = root.path().join("config/push-registry.json");
    let guard = hold_lock(
        &path,
        LockOptions {
            timeout: Duration::from_secs(2),
            mode: Some(0o600),
            ..LockOptions::default()
        },
    )
    .unwrap();
    let root_path = root.path().to_path_buf();
    let id_thread = id.clone();
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = done.clone();
    let worker = std::thread::spawn(move || {
        let result = set_paused(&root_path, CID_A, false);
        flag.store(true, std::sync::atomic::Ordering::SeqCst);
        result
    });
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_millis(200) {
        assert!(
            !done.load(std::sync::atomic::Ordering::SeqCst),
            "resume wrote without the registry lock"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(entry(&pause_value(root.path()), CID_A)["paused"], true);
    drop(guard);
    let (status, _) = worker.join().unwrap();
    assert_eq!(status, StatusCode::OK);
    let file = pause_value(root.path());
    assert_eq!(entry(&file, CID_A)["paused"], false);
    assert!(withheld(&file, CID_A).contains(&id_thread));
}

#[tokio::test]
async fn the_parked_changes_route_reads_the_floor() {
    let kept = floor_case(false).await;
    floor_case(true).await;
    let root = kept;
    let before = entry(&pause_value(root.path()), CID_A)["floor"].clone();
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    assert_eq!(entry(&pause_value(root.path()), CID_A)["floor"], before);
    testing_set_generation(root.path(), "generation-after-floor");
    let app = api_router(root.path(), "https://portal.test");
    let waiting_a = park(&app, root.path(), "generation-after-floor", 0, basis(CID_A)).await;
    let waiting_b = park(&app, root.path(), "generation-after-floor", 0, basis(CID_B)).await;
    let created = stamp(noon(), 0);
    let id = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk_low",
            title: "next",
            body: "next",
            target: Some("/app/settings"),
            state: "active",
            created_at: &created,
            resolved_at: None,
            read: false,
        },
    );
    let (status_a, body_a, _) = waiting_a.await.unwrap();
    let (_status_b, body_b, _) = waiting_b.await.unwrap();
    assert_eq!(status_a, StatusCode::OK);
    assert_eq!(body_a["reset"], false);
    assert_eq!(body_b["reset"], false);
    assert!(alert_for(&body_a, &id));
    assert!(alert_for(&body_b, &id));
    assert_eq!(entry(&pause_value(root.path()), CID_A)["paused"], false);
}

async fn floor_case(strip_floor: bool) -> TempDir {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(basis(CID_A)), None).await;
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let revision = listed["revision"].as_u64().unwrap();
    let waiting_a = park(&app, root.path(), &generation, revision, basis(CID_A)).await;
    let waiting_b = park(&app, root.path(), &generation, revision, basis(CID_B)).await;
    let created = stamp(noon(), 0);
    let id = testing_insert_quiet(
        root.path(),
        TestingRow {
            kind: "disk_low",
            title: "quiet",
            body: "quiet",
            target: Some("/app/settings"),
            state: "active",
            created_at: &created,
            resolved_at: None,
            read: false,
        },
    );
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    let file = pause_value(root.path());
    assert_eq!(entry(&file, CID_A)["floor"]["generation"], generation);
    assert!(entry(&file, CID_A)["floor"]["revision"].as_u64().unwrap() > revision);
    assert!(!withheld(&file, CID_A).contains(&id));
    if strip_floor {
        let mut editable = file.clone();
        editable["entries"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|entry| entry["fingerprint"] == CID_A)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("floor");
        fs::write(
            root.path().join("config/push-alert-pause.json"),
            serde_json::to_vec(&editable).unwrap(),
        )
        .unwrap();
    }
    testing_notify(root.path());
    let (status_a, body_a, _) = waiting_a.await.unwrap();
    let (_, body_b, _) = waiting_b.await.unwrap();
    assert_eq!(status_a, StatusCode::OK);
    assert_eq!(body_a["reset"], false);
    assert_eq!(alert_for(&body_a, &id), strip_floor);
    assert!(alert_for(&body_b, &id));
    assert_eq!(
        history(root.path())["changes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|change| change["id"] == id)
            .unwrap()["alert"],
        true
    );
    root
}

#[test]
fn a_weekly_snapshot_omits_a_paused_pairing() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let hash_a = registration_hash(CID_A, TOKEN_A);
    week_file(root.path(), "20260809");
    let relay = Relay::new(root.path());
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        noon(),
        &relay,
    );
    let hashes: Vec<String> = relay.history_snapshots()[0]["pending"][0]["hashes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect();
    let control = snapshot_without_pause(root.path());
    assert!(!hashes.contains(&hash_a));
    assert!(control.contains(&hash_a));
    assert_eq!(relay.tokens(), vec![vec![TOKEN_B.to_owned()]]);

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    week_file(root.path(), "20260809");
    let early = utc(2026, 8, 10, 5, 0, 0);
    let relay = Relay::new(root.path());
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        early,
        &relay,
    );
    assert!(relay.tokens().is_empty());
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let record: WeeklyHeadsUpRecord = serde_json::from_slice(
        &fs::read(root.path().join("health/weekly-heads-up/20260809.json")).unwrap(),
    )
    .unwrap();
    let due = parse_notification_at(&record.due).unwrap();
    let hash_a = registration_hash(CID_A, TOKEN_A);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    let week_hashes: Vec<String> = relay.history_snapshots()[0]["pending"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["week"] == "20260809")
        .unwrap()["hashes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect();
    assert!(week_hashes.contains(&hash_a));
    assert_eq!(relay.tokens(), vec![vec![TOKEN_B.to_owned()]]);
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    poll_with_transport(
        root.path(),
        "https://portal.test",
        due.checked_add(time::Duration::minutes(1)).unwrap(),
        &relay,
    );
    assert_eq!(relay.tokens().len(), 1);
}

#[test]
fn indistinct_rows_have_no_handle_and_a_stale_handle_conflicts() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "iPad");
    add_device(root.path(), CID_B, TOKEN_B, "iPad ");
    add_device(root.path(), CID_C, TOKEN_A2, "Studio");
    let (status, body, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_C)),
        None,
    );
    assert_eq!(status, StatusCode::OK);
    let items = items_of(&body);
    assert_eq!(items.len(), 3);
    let mut seen_labels = std::collections::BTreeSet::new();
    for item in &items {
        let label = item["label"].as_str().unwrap();
        seen_labels.insert(label.to_owned());
        assert!(
            item["cid_short"].as_str().is_some_and(|s| s.len() == 16),
            "{item}"
        );
        assert!(item.get("cid").is_none(), "must not expose raw cid: {item}");
        assert_eq!(item["handle"].as_str().unwrap().len(), 32, "{item}");
        assert!(item["paused"].is_boolean(), "{item}");
        assert!(item.get("platform").is_none());
        assert!(item["registered_at"].is_string());
    }
    assert!(seen_labels.contains("Studio"));
    assert!(
        seen_labels
            .iter()
            .filter(|l| l.starts_with("iPad ("))
            .count()
            == 2,
        "colliding iPad rows should be disambiguated with (cid6): {seen_labels:?}"
    );
    let studio = items.iter().find(|item| item["label"] == "Studio").unwrap()["handle"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, again, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_C)),
        None,
    );
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        again["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["label"] == "Studio")
            .unwrap()["handle"],
        studio
    );

    // Owner rename via client_description_store overrides ledger label.
    solstone_core_sol_link::patch_owner_label(
        root.path(),
        CID_C,
        Some("Studio Pro".into()),
        OffsetDateTime::now_utc(),
        solstone_core_sol_link::JournalIdentityMeta {
            name: None,
            version: "2.0.116".into(),
        },
    )
    .unwrap();
    let (status, renamed, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_C)),
        None,
    );
    assert_eq!(status, StatusCode::OK);
    assert!(
        items_of(&renamed)
            .iter()
            .any(|item| item["label"] == "Studio Pro" && item["this_device"] == true)
    );

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "   ");
    let (status, body, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(AccessBasis::Localhost),
        None,
    );
    assert_eq!(status, StatusCode::OK);
    assert!(body["items"][0].get("handle").is_none());
    assert!(body["items"][0].get("paused").is_none());
    assert_eq!(body["items"][0]["this_device"], false);

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_A, TOKEN_A2, "Phone A");
    let (status, body, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        None,
    );
    assert_eq!(status, StatusCode::OK);
    assert_eq!(items_of(&body).len(), 1);
    assert!(body["items"][0]["handle"].is_string());

    let root = journal();
    let (status, body, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(AccessBasis::Localhost),
        None,
    );
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"].as_array().unwrap().len(), 0);

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    let path = root.path().join("link/authorized_clients.json");
    let mut rows: Vec<Value> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rows.push(rows[0].clone());
    fs::write(&path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let (status, body, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        None,
    );
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "unavailable");
    assert!(body.get("items").is_none());

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let bytes = pause_bytes(root.path());
    solstone_core_sol_link::ledger::AuthorizationLedger::new(root.path())
        .remove(CID_A)
        .unwrap();
    let handle = entry(&pause_value(root.path()), CID_A)["handle"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, body, _) = call_blocking(
        root.path(),
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_B)),
        Some(json!({"handle": handle, "paused": false})),
    );
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["reason_code"], "not_current");
    assert_eq!(pause_bytes(root.path()), bytes);
    add_device(root.path(), CID_C, TOKEN_A2, "Phone C");
    let (status, listed, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_C)),
        None,
    );
    assert_eq!(status, StatusCode::OK);
    let mine = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["this_device"] == true)
        .unwrap();
    assert_eq!(mine["paused"], false);
    let bytes = pause_bytes(root.path());

    let (status, _body, _) = call_blocking(
        root.path(),
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_B)),
        Some(json!({"handle": "0123456789abcdeffedcba9876543210", "paused": true})),
    );
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(pause_bytes(root.path()), bytes);
    let (status, _, _) = call_blocking(
        root.path(),
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_B)),
        Some(json!({"handle": "nope", "paused": true, "label": "Phone B"})),
    );
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, _) = call_blocking(root.path(), "GET", "/api/push/paired-alerts", None, None);
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[test]
fn a_damaged_pause_file_posts_to_nobody() {
    let now = noon();
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    fs::create_dir_all(root.path().join("config")).unwrap();
    let damaged = br#"{"version":1,"entries":[],"extra":true}"#;
    fs::write(root.path().join("config/push-alert-pause.json"), damaged).unwrap();
    assert!(matches!(
        recipient_snapshot(root.path()),
        RecipientSnapshot::Unreadable
    ));
    let relay = Relay::new(root.path());
    week_file(root.path(), "20260809");
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        now,
        &relay,
    );
    raise(root.path(), "disk_low:damaged", now, &relay);
    let hashes = vec![
        registration_hash(CID_A, TOKEN_A),
        registration_hash(CID_B, TOKEN_B),
    ];
    let id = arm_pending(
        root.path(),
        hashes.clone(),
        TestPending {
            hashes: hashes.clone(),
            starts: 1,
            recorded: true,
            due: stamp(now, 0),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
        now,
    );
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    let notification = Notification {
        at: now,
        kind: "disk_low".to_owned(),
        title: "title".to_owned(),
        body: String::new(),
        open: Some("/app/settings".to_owned()),
    };
    dispatch_id(
        root.path(),
        "https://portal.test",
        &id,
        &notification,
        now,
        &relay,
        Some(now),
    );
    assert!(relay.tokens().is_empty(), "{:?}", relay.tokens());
    assert!(!history(root.path())["items"].as_array().unwrap().is_empty());

    let recovery = arm_pending(
        root.path(),
        hashes.clone(),
        TestPending {
            hashes,
            starts: 0,
            recorded: false,
            due: stamp(now, 0),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
        now,
    );
    dispatch_id(
        root.path(),
        "https://portal.test",
        &recovery,
        &notification,
        now,
        &relay,
        Some(now),
    );
    assert!(relay.tokens().is_empty(), "{:?}", relay.tokens());

    let relay = Arc::new(Relay::new(root.path()));
    let app = api_router_with_transport(root.path(), "https://portal.test", relay.clone());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let (status, body, _) = runtime.block_on(call(&app, "POST", "/api/push/test", None, None));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 0);
    assert!(relay.tokens().is_empty());
    let bytes = pause_bytes(root.path());
    let (status, _, _) = call_blocking(
        root.path(),
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        Some(json!({"handle": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "paused": false})),
    );
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(pause_bytes(root.path()), bytes);

    let app = api_router(root.path(), "https://portal.test");
    let (status, listed, _) = runtime.block_on(call(
        &app,
        "GET",
        "/api/notifications",
        Some(AccessBasis::Localhost),
        None,
    ));
    assert_eq!(status, StatusCode::OK);
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let waiting = runtime.block_on(park(
        &app,
        root.path(),
        &generation,
        listed["revision"].as_u64().unwrap(),
        basis(CID_B),
    ));
    let created = stamp(now, 0);
    let quiet = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk_low",
            title: "live",
            body: "live",
            target: Some("/app/settings"),
            state: "active",
            created_at: &created,
            resolved_at: None,
            read: false,
        },
    );
    let (status, parked, _) = runtime.block_on(waiting).unwrap();
    assert_eq!(status, StatusCode::OK);
    assert!(!alert_for(&parked, &quiet));
    let (status, feed, _) = runtime.block_on(call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since=0&wait=0"),
        Some(basis(CID_B)),
        None,
    ));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(feed["reset"], false);
    let item = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["read"] == false)
        .cloned()
        .unwrap();
    let (status, _, _) = runtime.block_on(call(
        &app,
        "POST",
        &format!("/api/notifications/{}/view", item["id"].as_str().unwrap()),
        Some(AccessBasis::Localhost),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "e".repeat(32),
            "revision": item["revision"],
            "attention_revision": item["attention_revision"]
        })),
    ));
    assert_eq!(status, StatusCode::OK);

    let open = journal();
    add_device(open.path(), CID_A, TOKEN_A, "Phone A");
    add_device(open.path(), CID_B, TOKEN_B, "Phone B");
    let relay = Relay::new(open.path());
    raise(open.path(), "disk_low:open", now, &relay);
    assert!(relay.tokens()[0].contains(&TOKEN_B.to_owned()));
}

#[test]
fn push_test_and_prepare_paired_test_follow_the_pause() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "iPad");
    add_device(root.path(), CID_B, TOKEN_B, "iPad ");
    assert!(matches!(
        prepare_paired_test(root.path(), CID_A),
        PreparedPairedTest::Ready(_)
    ));
    assert!(matches!(
        prepare_paired_test(root.path(), CID_B),
        PreparedPairedTest::Ready(_)
    ));

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let path = root.path().join("link/authorized_clients.json");
    let mut rows: Vec<Value> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for row in &mut rows {
        let label = if row["fingerprint"] == CID_A {
            "iPad"
        } else {
            "iPad "
        };
        row["device_label"] = json!(label);
    }
    fs::write(&path, serde_json::to_vec(&rows).unwrap()).unwrap();
    assert!(matches!(
        prepare_paired_test(root.path(), CID_A),
        PreparedPairedTest::Conflict
    ));
    assert!(matches!(
        prepare_paired_test(root.path(), CID_B),
        PreparedPairedTest::Ready(_)
    ));
    // Add a second registration to unpaused B so it flips Ready -> Conflict on count alone.
    add_device(root.path(), CID_B, TOKEN_A2, "iPad ");
    assert!(matches!(
        prepare_paired_test(root.path(), CID_B),
        PreparedPairedTest::Conflict
    ));
    // Separate unpaused single-registration pairing flips Ready -> Unavailable on damaged pause file.
    add_device(root.path(), CID_C, "1122334455667788", "Phone C");
    assert!(matches!(
        prepare_paired_test(root.path(), CID_C),
        PreparedPairedTest::Ready(_)
    ));
    fs::write(root.path().join("config/push-alert-pause.json"), b"[]").unwrap();
    assert!(matches!(
        prepare_paired_test(root.path(), CID_C),
        PreparedPairedTest::Unavailable
    ));

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    // Listing returns deterministic handles without writing push-alert-pause.json.
    let listed_handle = handle_for(root.path(), CID_A);
    assert_eq!(listed_handle, super::handle_for_cid(CID_A));
    assert!(!root.path().join("config/push-alert-pause.json").exists());
    let relay = Arc::new(Relay::new(root.path()));
    let app = api_router_with_transport(root.path(), "https://portal.test", relay.clone());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let (status, body, _) = runtime.block_on(call(&app, "POST", "/api/push/test", None, None));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    assert_eq!(relay.tokens().len(), 1);
    assert!(relay.tokens()[0].contains(&TOKEN_A.to_owned()));
    assert!(relay.tokens()[0].contains(&TOKEN_B.to_owned()));

    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let (status, body, _) = runtime.block_on(call(&app, "POST", "/api/push/test", None, None));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(relay.tokens().last().unwrap(), &vec![TOKEN_B.to_owned()]);
    assert_eq!(body["total"], 1);

    // Resuming keeps push-alert-pause.json on disk; /api/push/test reaches both again.
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    assert!(root.path().join("config/push-alert-pause.json").exists());
    let (status, body, _) = runtime.block_on(call(&app, "POST", "/api/push/test", None, None));
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 2);
    let resumed_tokens = relay.tokens().last().unwrap().clone();
    assert!(resumed_tokens.contains(&TOKEN_A.to_owned()));
    assert!(resumed_tokens.contains(&TOKEN_B.to_owned()));
}

#[test]
fn filter_committed_fails_closed_when_registry_is_unreadable() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let hashes = vec![
        registration_hash(CID_A, TOKEN_A),
        registration_hash(CID_B, TOKEN_B),
    ];
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    fs::remove_file(root.path().join("config/push-registry.json")).unwrap();
    fs::create_dir(root.path().join("config/push-registry.json")).unwrap();
    assert!(
        super::filter_committed(root.path(), "occ-1", hashes.clone()).is_empty(),
        "paused filter must fail closed on unreadable registry"
    );

    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let now = noon();
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let withheld_id = arm_pending(
        root.path(),
        hashes.clone(),
        TestPending {
            hashes: hashes.clone(),
            starts: 0,
            recorded: false,
            due: stamp(now, 0),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
        now,
    );
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    assert!(withheld(&pause_value(root.path()), CID_A).contains(&withheld_id));
    fs::remove_file(root.path().join("config/push-registry.json")).unwrap();
    fs::create_dir(root.path().join("config/push-registry.json")).unwrap();
    assert!(
        super::filter_committed(root.path(), &withheld_id, hashes).is_empty(),
        "withheld filter must fail closed on unreadable registry"
    );
}

#[test]
fn first_post_timeout_after_resume_withholds_on_retry_and_bounds_withheld_to_pending() {
    let now = noon();
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let hashes = vec![
        registration_hash(CID_A, TOKEN_A),
        registration_hash(CID_B, TOKEN_B),
    ];
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let id = arm_pending(
        root.path(),
        hashes.clone(),
        TestPending {
            hashes: hashes.clone(),
            starts: 0,
            recorded: false,
            due: stamp(now, 0),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
        now,
    );
    let failing = set_fail(Relay::new(root.path()), true);
    let notif = Notification {
        at: now,
        kind: "disk_low".to_owned(),
        title: "title".to_owned(),
        body: "body".to_owned(),
        open: Some("/app/settings".to_owned()),
    };
    let id_hook = id.clone();
    let _ = dispatch_id_with(
        root.path(),
        "https://portal.test",
        &id,
        &notif,
        now,
        &failing,
        now.checked_add(time::Duration::minutes(5)),
        |journal| {
            let (status, _, _) = call_blocking(
                journal,
                "POST",
                "/api/push/paired-alerts",
                Some(basis(CID_A)),
                Some(json!({
                    "handle": super::handle_for_cid(CID_A),
                    "paused": false
                })),
            );
            assert_eq!(status, StatusCode::OK);
            assert!(withheld(&pause_value(journal), CID_A).contains(&id_hook));
        },
    );
    assert_eq!(failing.tokens(), vec![vec![TOKEN_B.to_owned()]]);
    assert!(pending_ids(root.path()).contains(&id));

    let succeeding = Relay::new(root.path());
    poll_with_transport(
        root.path(),
        "https://portal.test",
        now.checked_add(time::Duration::minutes(5)).unwrap(),
        &succeeding,
    );
    assert_eq!(succeeding.tokens(), vec![vec![TOKEN_B.to_owned()]]);
    assert!(!pending_ids(root.path()).contains(&id));

    // Second pause/resume cycle bounds `withheld` strictly to currently-pending IDs
    // (the completed `id` is already covered by `floor`) and rejects malformed history.
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let id_second = arm_pending(
        root.path(),
        hashes.clone(),
        TestPending {
            hashes,
            starts: 0,
            recorded: false,
            due: stamp(now, 20),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
        now,
    );
    let saved_history = fs::read(root.path().join("health/notifications.json")).unwrap();
    let paused_bytes = pause_bytes(root.path());
    fs::write(root.path().join("health/notifications.json"), b"{}").unwrap();
    let (status, body) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "unavailable");
    assert_eq!(pause_bytes(root.path()), paused_bytes);

    fs::write(root.path().join("health/notifications.json"), saved_history).unwrap();
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    let kept = withheld(&pause_value(root.path()), CID_A);
    assert!(
        !kept.contains(&id),
        "completed pending id must be pruned on next resume"
    );
    assert_eq!(kept, vec![id_second]);
}

#[tokio::test]
async fn paired_test_obeys_live_pause_and_resume_for_requested_pairing_only() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let relay = Arc::new(Relay::new(root.path()));
    let app = api_router_with_transport(root.path(), "https://portal.test", relay.clone());

    // Record an existing unread notice and capture capabilities state.
    let now = noon();
    raise(root.path(), "disk_low:existing", now, relay.as_ref());
    let existing_id = history(root.path())["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let cap_path = root.path().join("config/push-capabilities.json");
    let cap_before = fs::read(&cap_path).ok();
    let base_posts = relay.tokens().len();

    // Pause A through the paired-alerts route.
    let handle_a = handle_for(root.path(), CID_A);
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        Some(json!({"handle": handle_a, "paused": true})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Paired test from paused A is refused with 409, zero transport calls, no new test row.
    let (status, body, _) = call(
        &app,
        "POST",
        "/api/notifications/test",
        Some(basis(CID_A)),
        Some(json!({"delivery": "paired"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["reason_code"], "conflict");
    assert_eq!(relay.tokens().len(), base_posts);
    assert_eq!(history(root.path())["items"].as_array().unwrap().len(), 1);

    // Paired test from unpaused B reaches B only and never A.
    let (status, body_b, _) = call(
        &app,
        "POST",
        "/api/notifications/test",
        Some(basis(CID_B)),
        Some(json!({"delivery": "paired"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_b["requested"], true);
    assert_eq!(relay.tokens().len(), base_posts + 1);
    assert_eq!(relay.tokens()[base_posts], vec![TOKEN_B.to_owned()]);

    // Resume A through the paired-alerts route.
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        Some(json!({"handle": handle_a, "paused": false})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Paired test from resumed A reaches A only and never B.
    let (status, body_a, _) = call(
        &app,
        "POST",
        "/api/notifications/test",
        Some(basis(CID_A)),
        Some(json!({"delivery": "paired"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_a["requested"], true);
    assert_eq!(relay.tokens().len(), base_posts + 2);
    assert_eq!(relay.tokens()[base_posts + 1], vec![TOKEN_A.to_owned()]);

    // Consent, prior unread item, and read cancellation remain intact.
    assert_eq!(fs::read(&cap_path).ok(), cap_before);
    let stored = history(root.path());
    let existing = stored["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == existing_id)
        .unwrap();
    assert_eq!(existing["read"], false);
    let (status, read_res, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{existing_id}/read"),
        Some(basis(CID_A)),
        Some(json!({
            "protocol_version": 1,
            "generation": stored["generation"],
            "operation_id": "f".repeat(32),
            "read": true,
            "revision": existing["revision"],
            "attention_revision": existing["attention_revision"]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{read_res}");
    assert!(
        history(root.path())["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|change| change["id"] == existing_id && change["op"] == "cancel")
    );
}

#[test]
fn pause_and_resume_do_not_rewrite_history_or_status() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    let now = noon();
    let relay = Relay::new(root.path());
    raise(root.path(), "disk_low:status", now, &relay);
    let before = history(root.path());
    let (status, _) = set_paused(root.path(), CID_A, true);
    assert_eq!(status, StatusCode::OK);
    let (status, _) = set_paused(root.path(), CID_A, false);
    assert_eq!(status, StatusCode::OK);
    let after = history(root.path());
    assert_eq!(after["items"], before["items"]);
    assert_eq!(after["episodes"], before["episodes"]);
    raise(root.path(), "disk_low:next", now, &relay);
    assert!(relay.tokens().last().unwrap().contains(&TOKEN_B.to_owned()));
    assert!(relay.tokens().last().unwrap().contains(&TOKEN_A.to_owned()));
    let (status, body, _) = call_blocking(root.path(), "GET", "/api/push/status", None, None);
    assert_eq!(status, StatusCode::OK);
    let rendered = body.to_string();
    assert!(!rendered.contains("handle"));
    assert!(rendered.contains("platform"));
    assert!(rendered.contains("target"));
}

#[test]
fn paired_alerts_validates_registry_timestamps_and_pause_file_invariants() {
    // Legacy v1 registry reads as empty (200), not 503.
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    fs::write(
        root.path().join("config/push-registry.json"),
        json!({
            "devices": {
                CID_A: {
                    "device_token": "0a1b2c",
                    "bundle_id": "app.solstone.swift",
                    "environment": "development",
                    "platform": "ios",
                    "registered_at": "2026-08-27T12:00:00Z"
                }
            }
        })
        .to_string(),
    )
    .unwrap();
    let (status, body, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        None,
    );
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(items_of(&body).len(), 0);

    // Invalid v2 registry (duplicate token across CIDs) fails with 503 like PushRegistry.
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    add_device(root.path(), CID_B, TOKEN_A, "Phone B");
    let (status, body, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        None,
    );
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");

    // Disambiguated nanosecond registered_at compares newer than whole-second in same second.
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    let reg_path = root.path().join("config/push-registry.json");
    let reg = json!({
        "version": 2,
        "devices": [
            {
                "platform": "ios",
                "cid": CID_A,
                "device_token": TOKEN_A,
                "bundle_id": "com.solstone.test",
                "environment": "development",
                "push_key": PUSH_KEY,
                "registered_at": "2026-08-10T12:00:00.000000001Z"
            },
            {
                "platform": "ios",
                "cid": CID_A,
                "device_token": TOKEN_A2,
                "bundle_id": "com.solstone.test",
                "environment": "development",
                "push_key": PUSH_KEY,
                "registered_at": "2026-08-10T12:00:00Z"
            }
        ]
    });
    fs::write(&reg_path, serde_json::to_vec(&reg).unwrap()).unwrap();
    let (status, body, _) = call_blocking(
        root.path(),
        "GET",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        None,
    );
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["items"][0]["registered_at"],
        "2026-08-10T12:00:00.000000001Z"
    );

    // Duplicate fingerprint or invalid handle in push-alert-pause.json fails closed as damaged.
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    for bad in [
        json!({
            "version": 1,
            "entries": [
                {"handle": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "fingerprint": CID_A, "paused": false},
                {"handle": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "fingerprint": CID_A, "paused": true}
            ]
        }),
        json!({
            "version": 1,
            "entries": [
                {"handle": "not-a-valid-hex-handle", "fingerprint": CID_A, "paused": false}
            ]
        }),
    ] {
        fs::write(
            root.path().join("config/push-alert-pause.json"),
            serde_json::to_vec(&bad).unwrap(),
        )
        .unwrap();
        assert!(matches!(
            prepare_paired_test(root.path(), CID_A),
            PreparedPairedTest::Unavailable
        ));
        let (status, _, _) = call_blocking(
            root.path(),
            "GET",
            "/api/push/paired-alerts",
            Some(basis(CID_A)),
            None,
        );
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[test]
fn strict_revocation_retries_pause_cleanup_after_registry_removal() {
    let root = journal();
    for (cid, token, label) in [(CID_A, TOKEN_A, "Phone A"), (CID_B, TOKEN_B, "Phone B")] {
        add_device(root.path(), cid, token, label);
        assert_eq!(set_paused(root.path(), cid, true).0, StatusCode::OK);
    }
    let path = super::pause_path(root.path());
    let bytes = pause_bytes(root.path());
    let unrelated = pause_value(root.path())["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["fingerprint"] == CID_B)
        .unwrap()
        .clone();
    fs::write(&path, b"{").unwrap();
    assert!(crate::revoke_cid_registrations(root.path(), CID_A).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"{");
    fs::write(&path, bytes).unwrap();
    for _ in 0..2 {
        crate::revoke_cid_registrations(root.path(), CID_A).unwrap();
        assert_eq!(pause_value(root.path())["entries"], json!([unrelated]));
    }
}

#[test]
fn read_only_get_first_time_post_and_pre_upgrade_random_handle_resume() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    let expected_handle = super::handle_for_cid(CID_A);
    assert!(crate::valid_hex_id(&expected_handle));

    // GET creates neither push-alert-pause.json nor push-registry.json.lock.
    let handle = handle_for(root.path(), CID_A);
    assert_eq!(handle, expected_handle);
    assert!(!root.path().join("config/push-alert-pause.json").exists());
    assert!(!root.path().join("config/push-registry.json.lock").exists());

    // First-time POST { paused: false } on absent pause file is idempotent 200 with zero writes.
    let (status, body, _) = call_blocking(
        root.path(),
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        Some(json!({"handle": expected_handle, "paused": false})),
    );
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["items"][0]["paused"], false);
    assert!(!root.path().join("config/push-alert-pause.json").exists());

    // First-time POST { paused: true } lazily creates push-alert-pause.json.
    let (status, body, _) = call_blocking(
        root.path(),
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        Some(json!({"handle": expected_handle, "paused": true})),
    );
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["items"][0]["paused"], true);
    assert_eq!(
        entry(&pause_value(root.path()), CID_A)["handle"],
        expected_handle
    );

    // Pre-upgrade random 32-hex handle on disk: GET returns deterministic handle,
    // POST resume matches by fingerprint, succeeds, and normalizes handle on disk.
    let legacy_handle = "deadbeefdeadbeefdeadbeefdeadbeef";
    assert_ne!(legacy_handle, expected_handle);
    fs::write(
        root.path().join("config/push-alert-pause.json"),
        serde_json::to_vec(&json!({
            "version": 1,
            "entries": [{
                "handle": legacy_handle,
                "fingerprint": CID_A,
                "paused": true
            }]
        }))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(handle_for(root.path(), CID_A), expected_handle);
    let (status, body, _) = call_blocking(
        root.path(),
        "POST",
        "/api/push/paired-alerts",
        Some(basis(CID_A)),
        Some(json!({"handle": expected_handle, "paused": false})),
    );
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["items"][0]["paused"], false);
    assert_eq!(
        entry(&pause_value(root.path()), CID_A)["handle"],
        expected_handle
    );
}

#[test]
fn remove_cid_registrations_always_clears_pause_entry_even_without_push_token() {
    // Case 1: CID_A paused, push-registry.json has zero tokens for CID_A (only CID_B).
    let root = journal();
    add_device(root.path(), CID_B, TOKEN_B, "Phone B");
    fs::write(
        root.path().join("config/push-alert-pause.json"),
        serde_json::to_vec(&json!({
            "version": 1,
            "entries": [
                {"handle": super::handle_for_cid(CID_A), "fingerprint": CID_A, "paused": true},
                {"handle": super::handle_for_cid(CID_B), "fingerprint": CID_B, "paused": true}
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    crate::remove_cid_registrations(root.path(), CID_A).unwrap();
    let remaining = pause_value(root.path())["entries"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0]["fingerprint"], CID_B);

    // Case 2: push-registry.json completely absent, pause entry for CID_A still present.
    let root = journal();
    fs::write(
        root.path().join("config/push-alert-pause.json"),
        serde_json::to_vec(&json!({
            "version": 1,
            "entries": [
                {"handle": super::handle_for_cid(CID_A), "fingerprint": CID_A, "paused": true},
                {"handle": super::handle_for_cid(CID_B), "fingerprint": CID_B, "paused": true}
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    crate::remove_cid_registrations(root.path(), CID_A).unwrap();
    let remaining = pause_value(root.path())["entries"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0]["fingerprint"], CID_B);
}

#[test]
fn resume_waits_for_notifications_lock_across_sample_and_commit() {
    let root = journal();
    add_device(root.path(), CID_A, TOKEN_A, "Phone A");
    assert_eq!(set_paused(root.path(), CID_A, true).0, StatusCode::OK);
    let now = noon();
    let created = stamp(now, 0);
    let _ = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk_low",
            title: "t",
            body: "b",
            target: Some("/app/settings"),
            state: "active",
            created_at: &created,
            resolved_at: None,
            read: false,
        },
    );

    // Hold config/push-registry.json lock before starting resume, then verify
    // notifications.lock is ALREADY held while resume blocks on registry_lock
    // (proving notifications.lock spans the sample AND the pause-file commit).
    let reg_lock = hold_lock(
        root.path().join("config/push-registry.json"),
        LockOptions {
            mode: Some(0o600),
            ..LockOptions::default()
        },
    )
    .unwrap();
    let path = root.path().to_path_buf();
    let handle = super::handle_for_cid(CID_A);
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let res = call_blocking(
            &path,
            "POST",
            "/api/push/paired-alerts",
            Some(basis(CID_A)),
            Some(json!({"handle": handle, "paused": false})),
        );
        let _ = done_tx.send(res.0);
    });
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let mut saw_notif_lock = false;
    while std::time::Instant::now() < deadline {
        if solstone_core_journal_io::lock_is_held(notifications_lock_path(root.path()))
            .unwrap_or(false)
        {
            saw_notif_lock = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        saw_notif_lock,
        "resume must hold notifications.lock while waiting on push-registry.json lock"
    );
    assert!(
        done_rx.try_recv().is_err(),
        "resume must not complete before push-registry.json lock is released"
    );
    drop(reg_lock);
    let status = done_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("resume completes after lock release");
    assert_eq!(status, StatusCode::OK);
    worker.join().unwrap();
}
