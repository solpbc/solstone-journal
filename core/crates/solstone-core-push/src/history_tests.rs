use std::sync::atomic::Ordering;
use std::sync::{Arc, Barrier};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use solstone_core_convey_http::identity::{AccessBasis, Carrier};
use tempfile::TempDir;
use time::{Duration as TimeSpan, OffsetDateTime};
use tower::ServiceExt;

use super::{TestingRow, notification_listener_count, testing_insert};
use crate::envelope::format_notification_at;
use crate::owner_notice::{NoticeText, Transition, raise_with_transport};
use crate::router::{api_router, api_router_with_transport};
use crate::test_support::{
    CID_A, CID_B, CountingRelay, PORTAL_URL, QuietRelay, ScriptedRelay, TOKEN_A, add_ios_device,
    authorize_device, call, history_json, linked_basis, localhost, phoenix_journal, stamp,
    temp_journal,
};
use crate::weekly::observe_with_transport;

const FIXTURE: &str = include_str!("../../../../contracts/notifications/v1-cases.json");
const TEST_FIXTURE: &str = include_str!("../../../../contracts/notifications/test-endpoint.json");
const DEVICE_FIXTURE: &str =
    include_str!("../../../../contracts/notifications/device-endpoint.json");

fn counted(root: &std::path::Path) -> (axum::Router, Arc<CountingRelay>) {
    let transport = CountingRelay::new();
    let app = api_router_with_transport(root, PORTAL_URL, transport.clone());
    (app, transport)
}

static OPERATION_IDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn journal() -> TempDir {
    temp_journal()
}

fn text(title: &str, body: &str, open: &str) -> NoticeText {
    NoticeText {
        title: title.to_owned(),
        body: body.to_owned(),
        open: Some(open.to_owned()),
        history_target: None,
        record_as_event: false,
    }
}

fn linked() -> AccessBasis {
    linked_basis(CID_A)
}

fn raise(root: &std::path::Path, key: &str, title: &str, body: &str, open: &str) -> Transition {
    raise_with_transport(
        root,
        PORTAL_URL,
        key,
        &text(title, body, open),
        OffsetDateTime::UNIX_EPOCH,
        &QuietRelay,
    )
}

async fn park_changes(
    app: &axum::Router,
    journal: &std::path::Path,
    generation: &str,
    since: u64,
) -> tokio::task::JoinHandle<(StatusCode, Value, Option<String>)> {
    crate::test_support::park_changes(app, journal, generation, since, localhost()).await
}

fn assert_live_then_catch_up(changed: &Value, caught: &Value, id: &str) {
    assert_eq!(changed["protocol_version"], 1);
    assert_eq!(changed["reset"], false);
    let live = changed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .expect("live row");
    assert_eq!(live["op"], "upsert");
    assert_eq!(live["alert"], true);
    assert_eq!(caught["reset"], false);
    let same = caught["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .expect("catch-up row");
    assert_eq!(same["alert"], false);
}

#[tokio::test]
async fn a_notice_is_stored_before_delivery_and_survives_no_recipient() {
    let root = journal();
    let open = "/app/settings";
    let title = "disk is full";
    let body = "free some space";
    let app = api_router(root.path(), PORTAL_URL);
    let (status, listed, cache) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cache.as_deref(), Some("no-store"));
    assert_eq!(listed["protocol_version"], 1);
    assert_eq!(listed["revision"], 0);
    assert!(listed["items"].as_array().unwrap().is_empty());
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let waiting = park_changes(&app, root.path(), &generation, 0).await;
    let no_recipient_relay = CountingRelay::new();
    assert_eq!(
        raise_with_transport(
            root.path(),
            PORTAL_URL,
            "disk_low:journal",
            &text(title, body, open),
            OffsetDateTime::UNIX_EPOCH,
            no_recipient_relay.as_ref(),
        ),
        Transition::Raised
    );
    assert_eq!(no_recipient_relay.count(), 0);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(root.path().join("health/notifications.json"))
            .expect("history")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
    let (status, changed, _) = waiting.await.expect("changes");
    assert_eq!(status, StatusCode::OK);
    let (status, stored, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stored["items"][0]["title"], title);
    assert_eq!(stored["items"][0]["body"], body);
    assert_eq!(stored["items"][0]["target"], open);
    assert_eq!(stored["items"][0]["state"], "active");
    let id = stored["items"][0]["id"].as_str().unwrap();
    assert_eq!(id.len(), 32);
    let (status, caught, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since=0&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_live_then_catch_up(&changed, &caught, id);
    if cfg!(feature = "sealed-notice-links") {
        assert_eq!(changed["sealed_notice_links"].as_bool(), Some(true));
        assert_eq!(caught["sealed_notice_links"].as_bool(), Some(true));
    } else {
        assert!(changed.get("sealed_notice_links").is_none());
        assert!(caught.get("sealed_notice_links").is_none());
    }
    assert_eq!(
        raise_with_transport(
            root.path(),
            PORTAL_URL,
            "disk_low:journal",
            &text(title, body, open),
            OffsetDateTime::UNIX_EPOCH,
            no_recipient_relay.as_ref(),
        ),
        Transition::AlreadyActive
    );
    assert_eq!(no_recipient_relay.count(), 0);

    // With a registered recipient, history is committed before delivery and the
    // encrypted wire envelope carries the expected open target.
    let wired = journal();
    add_ios_device(wired.path(), CID_A, TOKEN_A, "Phone");
    let relay = ScriptedRelay::with_journal(wired.path());
    assert_eq!(
        raise_with_transport(
            wired.path(),
            PORTAL_URL,
            "disk_low:journal",
            &text(title, body, open),
            OffsetDateTime::now_utc(),
            relay.as_ref(),
        ),
        Transition::Raised
    );
    assert_eq!(*relay.file_ready_at_dispatch.lock().unwrap(), vec![true]);
    assert_eq!(relay.sent_tokens(), vec![vec![TOKEN_A.to_owned()]]);
    let wired_id = history_json(wired.path())["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let expected_open = if cfg!(feature = "sealed-notice-links") {
        Some(format!("/app/notifications/{wired_id}"))
    } else {
        Some(open.to_owned())
    };
    let envelopes = relay.open_envelopes();
    assert_eq!(envelopes.len(), 1);
    assert_eq!(envelopes[0].open, expected_open);
}

#[tokio::test]
async fn a_due_week_is_stored_before_no_recipient_delivery() {
    let root = phoenix_journal();
    let day = "20260809";
    crate::test_support::write_week_file(root.path(), day);
    let app = api_router(root.path(), PORTAL_URL);
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let waiting = park_changes(&app, root.path(), &generation, 0).await;
    let now = OffsetDateTime::new_utc(
        OffsetDateTime::now_utc().date(),
        time::Time::from_hms(21, 0, 0).expect("time"),
    );
    let relay = CountingRelay::new();
    observe_with_transport(
        root.path(),
        PORTAL_URL,
        "weekly_reflection",
        day,
        now,
        relay.as_ref(),
    );
    assert_eq!(relay.count(), 0);
    let open = format!("/app/home/week/{day}");
    let (status, changed, _) = waiting.await.expect("changes");
    assert_eq!(status, StatusCode::OK);
    let (_, stored, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(stored["items"].as_array().unwrap().len(), 1);
    assert_eq!(stored["items"][0]["title"], "your week is ready");
    assert_eq!(stored["items"][0]["body"], "");
    assert_eq!(stored["items"][0]["target"], open);
    assert_eq!(stored["items"][0]["state"], "event");
    let id = stored["items"][0]["id"].as_str().unwrap();
    let (_, caught, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since=0&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    if cfg!(feature = "sealed-notice-links") {
        assert_eq!(changed["sealed_notice_links"].as_bool(), Some(true));
        assert_eq!(caught["sealed_notice_links"].as_bool(), Some(true));
    } else {
        assert!(changed.get("sealed_notice_links").is_none());
        assert!(caught.get("sealed_notice_links").is_none());
    }
    assert_live_then_catch_up(&changed, &caught, id);
}

#[tokio::test]
async fn corrupt_history_is_not_replaced_and_does_not_mark_the_episode() {
    let root = journal();
    add_ios_device(root.path(), CID_A, TOKEN_A, "Phone");
    std::fs::create_dir_all(root.path().join("health")).unwrap();
    let episode = root.path().join("health/owner-notices.json");
    std::fs::write(&episode, br#"{"version":1,"active":{}}"#).unwrap();
    let before = std::fs::read(&episode).unwrap();
    std::fs::write(root.path().join("health/notifications.json"), b"{").unwrap();
    let relay = CountingRelay::new();
    assert_eq!(
        raise_with_transport(
            root.path(),
            PORTAL_URL,
            "disk_low:journal",
            &text("disk is full", "free some space", "/app/settings"),
            OffsetDateTime::now_utc(),
            relay.as_ref(),
        ),
        Transition::Unavailable
    );
    assert_eq!(relay.count(), 0);
    assert_eq!(std::fs::read(&episode).unwrap(), before);
    assert_eq!(
        std::fs::read(root.path().join("health/notifications.json")).unwrap(),
        b"{"
    );
    let app = api_router(root.path(), PORTAL_URL);
    let (status, body, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "notifications_unavailable");
}

#[test]
fn old_episode_keys_are_not_rewritten_into_history() {
    let root = journal();
    std::fs::create_dir_all(root.path().join("health")).unwrap();
    std::fs::write(
        root.path().join("health/owner-notices.json"),
        br#"{"version":1,"active":{"disk_low:old":{"since":"2026-01-01T00:00:00Z"}}}"#,
    )
    .unwrap();
    assert_eq!(
        raise(root.path(), "disk_low:old", "old", "words", "/app/settings"),
        Transition::AlreadyActive
    );
    assert!(!root.path().join("health/notifications.json").exists());
    assert_eq!(
        raise(root.path(), "disk_low:new", "new", "words", "/app/settings"),
        Transition::Raised
    );
    let history = history_json(root.path());
    assert_eq!(history["items"].as_array().unwrap().len(), 1);
    assert_eq!(history["items"][0]["title"], "new");
    let episode: Value = serde_json::from_slice(
        &std::fs::read(root.path().join("health/owner-notices.json")).unwrap(),
    )
    .unwrap();
    let mut keys: Vec<_> = episode.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(keys, ["active", "version"]);
    for entry in episode["active"].as_object().unwrap().values() {
        let mut entry_keys: Vec<_> = entry.as_object().unwrap().keys().cloned().collect();
        entry_keys.sort();
        assert_eq!(entry_keys, ["since"]);
    }
}

#[tokio::test]
async fn read_state_resolution_and_deletion_stay_distinct() {
    let root = journal();
    add_ios_device(root.path(), CID_A, TOKEN_A, "Phone");
    let relay = ScriptedRelay::new();
    let now = OffsetDateTime::now_utc();
    assert_eq!(
        raise_with_transport(
            root.path(),
            PORTAL_URL,
            "disk_low:journal",
            &text("disk is full", "free some space", "/app/settings"),
            now,
            relay.as_ref(),
        ),
        Transition::Raised
    );
    assert_eq!(relay.sent_tokens().len(), 1);
    let app = api_router(root.path(), PORTAL_URL);
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let item = &listed["items"][0];
    let id = item["id"].as_str().unwrap();
    let generation = listed["generation"].as_str().unwrap();
    let body = json!({
        "protocol_version": 1,
        "generation": generation,
        "operation_id": "a".repeat(32),
        "revision": item["revision"],
        "attention_revision": item["attention_revision"],
        "read": true
    });
    let (status, updated, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{id}/read"),
        Some(localhost()),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["protocol_version"], 1);
    assert_eq!(updated["item"]["read"], true);
    assert_eq!(updated["item"]["viewed_at"], Value::Null);
    assert_eq!(updated["item"]["state"], "active");
    assert_eq!(
        crate::owner_notice::clear_with_transport(
            root.path(),
            PORTAL_URL,
            "disk_low:journal",
            Some(&text(
                "space is free",
                "the disk recovered",
                "/app/settings"
            )),
            now,
            relay.as_ref(),
        ),
        Transition::Cleared
    );
    assert_eq!(relay.sent_tokens().len(), 2);
    let (_, after, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let rows = after["items"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    let original = rows
        .iter()
        .find(|row| row["title"] == "disk is full")
        .unwrap();
    assert_eq!(original["state"], "resolved");
    assert_eq!(original["read"], true);
    let recovery = rows
        .iter()
        .find(|row| row["title"] == "space is free")
        .unwrap();
    assert_eq!(recovery["state"], "event");
    let (status, feed, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since=0&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(feed["items"].as_array().unwrap().iter().any(|change| {
        change["id"] == original["id"] && change["op"] == "cancel" && change["alert"] == false
    }));
    assert_eq!(original["id"], id);
}

#[tokio::test]
async fn deleting_history_does_not_let_the_episode_raise_again() {
    let root = journal();
    add_ios_device(root.path(), CID_A, TOKEN_A, "Phone");
    let relay = ScriptedRelay::new();
    assert_eq!(
        raise_with_transport(
            root.path(),
            PORTAL_URL,
            "disk_low:journal",
            &text("disk is full", "free some space", "/app/settings"),
            OffsetDateTime::now_utc(),
            relay.as_ref(),
        ),
        Transition::Raised
    );
    assert_eq!(relay.sent_tokens().len(), 1);
    let app = api_router(root.path(), PORTAL_URL);
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let item = &listed["items"][0];
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/notifications/{}", item["id"].as_str().unwrap()),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": listed["generation"],
            "operation_id": "b".repeat(32),
            "revision": item["revision"],
            "attention_revision": item["attention_revision"]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        raise_with_transport(
            root.path(),
            PORTAL_URL,
            "disk_low:journal",
            &text("disk is full", "again", "/app/settings"),
            OffsetDateTime::now_utc(),
            relay.as_ref(),
        ),
        Transition::AlreadyActive
    );
    assert_eq!(relay.sent_tokens().len(), 1);
    let episode: Value = serde_json::from_slice(
        &std::fs::read(root.path().join("health/owner-notices.json")).unwrap(),
    )
    .unwrap();
    assert!(episode["active"]["disk_low:journal"].is_object());
}

#[tokio::test]
async fn fixture_cases_drive_the_real_router() {
    let root = journal();
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let app = api_router(root.path(), "https://portal.test");
    for case in fixture["cases"].as_array().unwrap() {
        let key = case["key"].as_str().unwrap();
        assert_eq!(
            raise(
                root.path(),
                key,
                case["title"].as_str().unwrap(),
                case["body"].as_str().unwrap(),
                case["target"].as_str().unwrap(),
            ),
            Transition::Raised,
            "{}",
            case["name"]
        );
        let (_, listed, _) = call(
            &app,
            "GET",
            "/api/notifications?limit=50",
            Some(localhost()),
            None,
        )
        .await;
        let item = listed["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["title"] == case["title"])
            .unwrap()
            .clone();
        let mut current = item;
        let generation = listed["generation"].as_str().unwrap().to_owned();
        let mut sent: Vec<Value> = Vec::new();
        let mut viewed_at: Option<String> = None;
        for step in case["steps"].as_array().unwrap() {
            let request = if step["do"] == "replay" {
                sent[step["step"].as_u64().unwrap() as usize].clone()
            } else {
                let revision = current["revision"].as_u64().unwrap() as i64
                    + step["revision_delta"].as_i64().unwrap_or(0);
                let attention = current["attention_revision"].as_u64().unwrap() as i64
                    + step["attention_delta"].as_i64().unwrap_or(0);
                let mut body = json!({
                    "protocol_version": 1,
                    "generation": generation,
                    "operation_id": format!(
                        "{:032x}",
                        OPERATION_IDS.fetch_add(1, Ordering::SeqCst)
                    ),
                    "revision": revision,
                    "attention_revision": attention,
                });
                if step["do"] == "read" {
                    body["read"] = step["read"].clone();
                }
                body
            };
            let id = current["id"].as_str().unwrap();
            let path = match step["do"].as_str().unwrap() {
                "read" => format!("/api/notifications/{id}/read"),
                "replay" => {
                    if sent[step["step"].as_u64().unwrap() as usize]
                        .get("read")
                        .is_some()
                    {
                        format!("/api/notifications/{id}/read")
                    } else {
                        format!("/api/notifications/{id}/view")
                    }
                }
                _ => format!("/api/notifications/{id}/view"),
            };
            let (status, response, _) = call(
                &app,
                "POST",
                &path,
                Some(localhost()),
                Some(request.clone()),
            )
            .await;
            assert_eq!(
                status.as_u16(),
                step["expect_status"].as_u64().unwrap() as u16,
                "{} {}",
                case["name"],
                step
            );
            let remembered_view = viewed_at.clone();
            if status == StatusCode::OK {
                if let Some(item) = response.get("item").filter(|item| item.is_object()) {
                    current = item.clone();
                }
            } else {
                let (_, again, _) = call(
                    &app,
                    "GET",
                    &format!("/api/notifications/{id}"),
                    Some(localhost()),
                    None,
                )
                .await;
                if again["item"].is_object() {
                    current = again["item"].clone();
                }
            }
            if let Some(expect_read) = step.get("expect_read") {
                assert_eq!(&current["read"], expect_read, "{}", case["name"]);
            }
            if let Some(expect_viewed) = step.get("expect_viewed") {
                assert_eq!(
                    current["viewed_at"].is_string(),
                    expect_viewed.as_bool().unwrap()
                );
            }
            if step["expect_viewed_same"] == true {
                assert_eq!(
                    current["viewed_at"].as_str(),
                    remembered_view.as_deref(),
                    "{}",
                    case["name"]
                );
            }
            if viewed_at.is_none()
                && let Some(seen) = current["viewed_at"].as_str()
            {
                viewed_at = Some(seen.to_owned());
            }
            if step.get("expect_alert").is_some() || step.get("expect_op").is_some() {
                // Catch-up forces alert false, so the stored change is the
                // record that a live wait would surface.
                let stored: Value = serde_json::from_slice(
                    &std::fs::read(root.path().join("health/notifications.json")).unwrap(),
                )
                .unwrap();
                let change = stored["changes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .rev()
                    .find(|change| change["id"] == current["id"])
                    .unwrap();
                if let Some(expect_alert) = step.get("expect_alert") {
                    assert_eq!(&change["alert"], expect_alert, "{}", case["name"]);
                }
                if let Some(expect_op) = step.get("expect_op") {
                    assert_eq!(&change["op"], expect_op, "{}", case["name"]);
                }
            }
            if step["do"] != "replay" {
                sent.push(request);
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_overlapping_views_keep_the_first_view_time() {
    let root = journal();
    assert_eq!(
        raise(
            root.path(),
            "disk_low:race",
            "disk is full",
            "free some space",
            "/app/settings"
        ),
        Transition::Raised
    );
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let item = listed["items"][0].clone();
    let barrier = Arc::new(Barrier::new(2));
    let mut handles = Vec::new();
    for index in 0..2 {
        let app = app.clone();
        let barrier = barrier.clone();
        let item = item.clone();
        let generation = listed["generation"].clone();
        handles.push(tokio::spawn(async move {
            barrier.wait();
            call(
                &app,
                "POST",
                &format!("/api/notifications/{}/view", item["id"].as_str().unwrap()),
                Some(localhost()),
                Some(json!({
                    "protocol_version": 1,
                    "generation": generation,
                    "operation_id": format!("{:032x}", index + 3),
                    "revision": item["revision"],
                    "attention_revision": item["attention_revision"]
                })),
            )
            .await
        }));
    }
    let mut viewed = Vec::new();
    for handle in handles {
        let (status, body, _) = handle.await.unwrap();
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["item"]["read"], true);
        viewed.push(body["item"]["viewed_at"].as_str().unwrap().to_owned());
    }
    assert_eq!(viewed[0], viewed[1]);
    let mut locked = super::lock_history(root.path()).expect("history");
    let id = item["id"].as_str().unwrap().to_owned();
    let stored = locked
        .store
        .items
        .iter()
        .find(|row| row.id == id)
        .expect("row");
    assert_eq!(stored.viewed_at.as_deref(), Some(viewed[0].as_str()));
    let revision = stored.revision;
    let attention = stored.attention_revision;
    let seen = stored.viewed_at.clone().expect("viewed");
    let later = OffsetDateTime::now_utc().saturating_add(TimeSpan::seconds(2));
    assert_ne!(format_notification_at(later), seen);
    assert!(matches!(
        super::apply_write(
            &mut locked.store,
            &super::WriteRequest {
                id: id.clone(),
                operation_id: "e".repeat(32),
                revision,
                attention_revision: attention,
                op: super::WriteOp::View,
            },
            later,
        ),
        super::WriteResult::Current
    ));
    let stored = locked
        .store
        .items
        .iter()
        .find(|row| row.id == id)
        .expect("row");
    assert_eq!(stored.viewed_at.as_deref(), Some(seen.as_str()));
}

#[test]
fn a_view_one_second_later_keeps_the_first_view_time() {
    let root = journal();
    let created = format_notification_at(OffsetDateTime::now_utc());
    let id = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk",
            title: "seen once",
            body: "body",
            target: Some("/app/settings"),
            state: "event",
            created_at: &created,
            resolved_at: None,
            read: false,
        },
    );
    let mut locked = super::lock_history(root.path()).expect("history");
    let stored = locked
        .store
        .items
        .iter()
        .find(|row| row.id == id)
        .expect("row");
    let revision = stored.revision;
    let attention = stored.attention_revision;
    let first = OffsetDateTime::UNIX_EPOCH.saturating_add(TimeSpan::seconds(1_700_000_000));
    let later = first.saturating_add(TimeSpan::seconds(2));
    let first_text = format_notification_at(first);
    assert_ne!(first_text, format_notification_at(later));
    assert!(matches!(
        super::apply_write(
            &mut locked.store,
            &super::WriteRequest {
                id: id.clone(),
                operation_id: "c".repeat(32),
                revision,
                attention_revision: attention,
                op: super::WriteOp::View,
            },
            first,
        ),
        super::WriteResult::Current
    ));
    let attention = locked
        .store
        .items
        .iter()
        .find(|row| row.id == id)
        .expect("row")
        .attention_revision;
    assert!(matches!(
        super::apply_write(
            &mut locked.store,
            &super::WriteRequest {
                id: id.clone(),
                operation_id: "d".repeat(32),
                revision,
                attention_revision: attention,
                op: super::WriteOp::View,
            },
            later,
        ),
        super::WriteResult::Current
    ));
    let stored = locked
        .store
        .items
        .iter()
        .find(|row| row.id == id)
        .expect("row");
    assert_eq!(stored.viewed_at.as_deref(), Some(first_text.as_str()));
}

#[tokio::test]
async fn list_pages_newest_first_and_rejects_writes_that_do_not_apply() {
    let root = journal();
    let base = OffsetDateTime::now_utc();
    let mut oldest = String::new();
    for index in 0..30 {
        let at = format_notification_at(base.saturating_sub(TimeSpan::seconds(29 - index)));
        let title = format!("notice {index}");
        let id = testing_insert(
            root.path(),
            TestingRow {
                kind: "disk",
                title: &title,
                body: "body",
                target: Some("/app/home"),
                state: "event",
                created_at: &at,
                resolved_at: None,
                read: false,
            },
        );
        if index == 0 {
            oldest = id;
        }
    }
    let app = api_router(root.path(), "https://portal.test");
    let (status, page, cache) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cache.as_deref(), Some("no-store"));
    assert_eq!(page["protocol_version"], 1);
    assert_eq!(page["total"], 30);
    assert_eq!(page["items"].as_array().unwrap().len(), 25);
    assert!(page["cursor"].is_string());
    assert_eq!(page["items"][0]["title"], "notice 29");
    let cursor = page["cursor"].as_str().unwrap();
    let (status, rest, _) = call(
        &app,
        "GET",
        &format!("/api/notifications?cursor={cursor}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rest["items"].as_array().unwrap().len(), 5);
    assert!(rest["cursor"].is_null());
    let (status, detail, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{oldest}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["protocol_version"], 1);
    assert_eq!(detail["item"]["title"], "notice 0");
    let generation = page["generation"].as_str().unwrap();
    let before = std::fs::read(root.path().join("health/notifications.json")).unwrap();
    let (status, body, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{oldest}/view"),
        Some(localhost()),
        Some(json!("not json")),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "request_invalid");
    let (status, body, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{oldest}/view"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 2,
            "generation": generation,
            "operation_id": "c".repeat(32),
            "revision": 1,
            "attention_revision": 1
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "request_invalid");
    let (status, _, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{oldest}/view"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "nope",
            "revision": 1,
            "attention_revision": 1
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{oldest}/view"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": "not-the-file",
            "operation_id": "d".repeat(32),
            "revision": 1,
            "attention_revision": 1
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(
        std::fs::read(root.path().join("health/notifications.json")).unwrap(),
        before
    );
    let (status, _, _) = call(
        &app,
        "GET",
        "/api/notifications/changes?generation=x&since=0&wait=26",
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn basis_gates_the_notice_body() {
    let root = journal();
    assert_eq!(
        raise(
            root.path(),
            "disk_low:journal",
            "secret title",
            "secret body",
            "/app/settings"
        ),
        Transition::Raised
    );
    let app = api_router(root.path(), "https://portal.test");
    for basis in [Some(localhost()), Some(linked())] {
        let (status, body, _) = call(&app, "GET", "/api/notifications", basis, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["items"][0]["title"], "secret title");
    }
    for basis in [
        None,
        Some(AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        }),
    ] {
        let (status, body, _) = call(&app, "GET", "/api/notifications", basis, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "forbidden");
        assert!(!body.to_string().contains("secret title"));
    }
}

#[tokio::test]
async fn test_rows_are_not_unread_and_push_test_writes_no_history() {
    let root = journal();
    let at = format_notification_at(OffsetDateTime::now_utc());
    testing_insert(
        root.path(),
        TestingRow {
            kind: "disk",
            title: "real",
            body: "body",
            target: Some("/app/home"),
            state: "event",
            created_at: &at,
            resolved_at: None,
            read: false,
        },
    );
    testing_insert(
        root.path(),
        TestingRow {
            kind: "test",
            title: "synthetic",
            body: "body",
            target: None,
            state: "event",
            created_at: &at,
            resolved_at: None,
            read: false,
        },
    );
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(
        &app,
        "GET",
        "/api/notifications?unread=1",
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(listed["unread_total"], 1);
    assert_eq!(listed["items"].as_array().unwrap().len(), 1);
    assert_eq!(listed["items"][0]["title"], "real");
    let _ = call(&app, "POST", "/api/push/test", Some(localhost()), None).await;
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(listed["items"].as_array().unwrap().len(), 2);
}

/// Once its cause is gone a notice asks nothing, so it reads as done and leaves
/// the count, whether or not the owner opened it. One that still holds doesn't,
/// and neither does a device's own, whose words now say that it recovered.
#[tokio::test]
async fn a_notice_whose_cause_is_gone_reads_as_done() {
    let root = journal();
    let now = format_notification_at(OffsetDateTime::now_utc());
    for (title, kind, state, ended) in [
        ("fixed", "security_update", "resolved", Some(now.as_str())),
        ("called off", "disk", "withdrawn", Some(now.as_str())),
        ("still true", "disk", "active", None),
        (
            "recovered",
            "windows_offline",
            "resolved",
            Some(now.as_str()),
        ),
    ] {
        testing_insert(
            root.path(),
            TestingRow {
                kind,
                title,
                body: "body",
                target: None,
                state,
                created_at: &now,
                resolved_at: ended,
                read: false,
            },
        );
    }
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(listed["unread_total"], 2);
    let rows = listed["items"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    for row in rows {
        let done = row["title"] == "fixed" || row["title"] == "called off";
        assert_eq!(row["read"], done, "{row}");
        assert_eq!(row["settled"], done, "{row}");
    }
    let path = "/api/notifications?unread=1&limit=2";
    let (_, listed, _) = call(&app, "GET", path, Some(localhost()), None).await;
    assert_eq!(listed["total"], 2);
    let rows = listed["items"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row["read"] == false), "{rows:?}");
}

#[tokio::test]
async fn retention_follows_resolution_and_compaction_resets_the_feed() {
    let root = journal();
    let now = OffsetDateTime::now_utc();
    let days = |count| format_notification_at(now.saturating_sub(TimeSpan::days(count)));
    let created_old = days(100);
    let resolved_today = days(0);
    let resolved_long_ago = days(91);
    let event_old = days(91);
    testing_insert(
        root.path(),
        TestingRow {
            kind: "disk",
            title: "resolved today",
            body: "body",
            target: Some("/app/home"),
            state: "resolved",
            created_at: &created_old,
            resolved_at: Some(&resolved_today),
            read: false,
        },
    );
    testing_insert(
        root.path(),
        TestingRow {
            kind: "disk",
            title: "resolved long ago",
            body: "body",
            target: Some("/app/home"),
            state: "resolved",
            created_at: &created_old,
            resolved_at: Some(&resolved_long_ago),
            read: true,
        },
    );
    testing_insert(
        root.path(),
        TestingRow {
            kind: "disk",
            title: "still active",
            body: "body",
            target: Some("/app/home"),
            state: "active",
            created_at: &created_old,
            resolved_at: None,
            read: false,
        },
    );
    testing_insert(
        root.path(),
        TestingRow {
            kind: "disk",
            title: "old event",
            body: "body",
            target: None,
            state: "event",
            created_at: &event_old,
            resolved_at: None,
            read: true,
        },
    );
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(
        &app,
        "GET",
        "/api/notifications?limit=50",
        Some(localhost()),
        None,
    )
    .await;
    let titles: Vec<_> = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["title"].as_str().unwrap().to_owned())
        .collect();
    assert!(titles.contains(&"resolved today".to_owned()), "{titles:?}");
    assert!(titles.contains(&"still active".to_owned()), "{titles:?}");
    assert!(!titles.iter().any(|title| title == "resolved long ago"));
    assert!(!titles.iter().any(|title| title == "old event"));

    let fresh = journal();
    for index in 0..33 {
        let title = format!("row {index}");
        let at = format_notification_at(now.saturating_sub(TimeSpan::seconds(index)));
        testing_insert(
            fresh.path(),
            TestingRow {
                kind: "disk",
                title: &title,
                body: "body",
                target: None,
                state: "event",
                created_at: &at,
                resolved_at: None,
                read: true,
            },
        );
    }
    let stored: Value = serde_json::from_slice(
        &std::fs::read(fresh.path().join("health/notifications.json")).unwrap(),
    )
    .unwrap();
    assert!(stored["changes"].as_array().unwrap().len() <= 32);
    assert!(stored["changes_floor"].as_u64().unwrap() > 0);
    let app = api_router(fresh.path(), "https://portal.test");
    let generation = stored["generation"].as_str().unwrap();
    let (status, feed, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since=0&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(feed["reset"], true);
    assert!(
        feed["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["alert"] != true)
    );
}

#[tokio::test]
async fn reading_cancels_a_late_view_keeps_unread_and_a_future_cursor_resets() {
    let root = journal();
    assert_eq!(
        raise(
            root.path(),
            "disk_low:view",
            "seen",
            "body",
            "/app/settings"
        ),
        Transition::Raised
    );
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let item = listed["items"][0].clone();
    let id = item["id"].as_str().unwrap().to_owned();
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let seen_at = listed["revision"].as_u64().unwrap();
    let (status, viewed, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{id}/view"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "e".repeat(32),
            "revision": item["revision"],
            "attention_revision": item["attention_revision"]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(viewed["item"]["read"], true);
    assert!(viewed["item"]["viewed_at"].is_string());
    let (status, feed, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since={seen_at}&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(feed["reset"], false);
    let change = feed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|change| change["id"] == id)
        .unwrap();
    assert_eq!(change["op"], "cancel");
    assert_eq!(change["alert"], false);
    let (_, detail, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(detail["item"]["title"], "seen");
    assert_eq!(detail["item"]["read"], true);

    assert_eq!(
        raise(
            root.path(),
            "disk_low:late",
            "late",
            "still unread",
            "/app/home"
        ),
        Transition::Raised
    );
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let late = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["title"] == "late")
        .unwrap()
        .clone();
    let late_id = late["id"].as_str().unwrap().to_owned();
    let original_attention = late["attention_revision"].clone();
    let before_read = listed["revision"].as_u64().unwrap();
    let (status, marked, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{late_id}/read"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "f".repeat(32),
            "revision": late["revision"],
            "attention_revision": original_attention,
            "read": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(marked["item"]["read"], true);
    assert!(marked["item"]["viewed_at"].is_null());
    let (status, feed, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since={before_read}&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(feed["reset"], false);
    let change = feed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|change| change["id"] == late_id)
        .unwrap();
    assert_eq!(change["op"], "cancel");
    assert_eq!(change["alert"], false);
    let (status, unread, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{late_id}/read"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "1".repeat(32),
            "revision": marked["item"]["revision"],
            "attention_revision": marked["item"]["attention_revision"],
            "read": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(unread["item"]["read"], false);
    assert!(unread["item"]["viewed_at"].is_null());
    let (status, late_view, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{late_id}/view"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "2".repeat(32),
            "revision": unread["item"]["revision"],
            "attention_revision": original_attention
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(late_view["item"]["read"], false);
    assert!(late_view["item"]["viewed_at"].is_string());
    let current = late_view["revision"].as_u64().unwrap();
    let (status, caught, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since={current}&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(caught["reset"], false);
    assert!(caught["items"].as_array().unwrap().is_empty());
    let (status, ahead, _) = call(
        &app,
        "GET",
        &format!(
            "/api/notifications/changes?generation={generation}&since={}&wait=0",
            current + 1
        ),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ahead["reset"], true);
    assert!(ahead["items"].as_array().unwrap().is_empty());
}

#[test]
fn a_weekly_record_still_rejects_an_unknown_field() {
    let mut value = serde_json::to_value(crate::weekly::WeeklyHeadsUpRecord {
        version: 1,
        week: "20260809".to_owned(),
        state: crate::weekly::OnceState::Pending,
        due: "2026-08-16T16:00:00Z".to_owned(),
        reselect: false,
        failed: Vec::new(),
    })
    .unwrap();
    value
        .as_object_mut()
        .unwrap()
        .insert("extra".to_owned(), json!(1));
    assert!(serde_json::from_value::<crate::weekly::WeeklyHeadsUpRecord>(value).is_err());
}

fn hex_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

#[tokio::test]
async fn notification_test_local_records_one_removable_row_and_does_not_deliver() {
    let fixture: Value = serde_json::from_str(TEST_FIXTURE).unwrap();
    assert_eq!(fixture["request"]["delivery"], json!(["local", "paired"]));
    assert_eq!(fixture["success"]["v"], 1);
    assert_eq!(fixture["success"]["id"], "32 lowercase hex");
    assert_eq!(fixture["success"]["requested"], true);
    assert_eq!(
        fixture["errors"],
        json!([
            "request_invalid",
            "forbidden",
            "conflict",
            "notifications_unavailable"
        ])
    );
    assert!(!TEST_FIXTURE.contains(crate::router::TEST_ALERT_TITLE));
    assert!(!TEST_FIXTURE.contains(crate::router::TEST_ALERT_BODY));
    assert_eq!(
        fixture["paired"]["registrations_counted_before_grant"],
        true
    );
    assert_eq!(fixture["paired"]["grant"], "envelope");
    assert_eq!(fixture["paired"]["one_registration_without_grant"], "plain");
    assert_eq!(
        fixture["paired"]["one_registration_with_grant"],
        "presentation"
    );
    assert_eq!(fixture["paired"]["grant_registered_at_mismatch"], "plain");
    assert_eq!(fixture["paired"]["two_registrations_one_grant"], "conflict");
    assert_eq!(fixture["paired"]["equal_labels"], "remote_controls_only");

    let root = journal();
    raise(root.path(), "disk_low:keep", "real", "body", "/app/home");
    let (app, transport) = counted(root.path());
    let (_, before, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(before["unread_total"], 1);
    let generation = before["generation"].as_str().unwrap().to_owned();
    let since = before["revision"].as_u64().unwrap();
    let waiting = park_changes(&app, root.path(), &generation, since).await;
    let (status, body, _) = call(
        &app,
        "POST",
        "/api/notifications/test",
        Some(localhost()),
        Some(json!({"delivery": "local"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["v"], fixture["success"]["v"]);
    assert_eq!(body["requested"], true);
    let id = body["id"].as_str().unwrap();
    assert!(hex_id(id));
    assert_eq!(transport.posts.load(Ordering::SeqCst), 0);

    let (status, feed, _) = waiting.await.unwrap();
    assert_eq!(status, StatusCode::OK);
    let change = feed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .unwrap();
    assert_eq!(change["op"], "upsert");
    assert_eq!(change["alert"], false);

    let (_, listed, _) = call(
        &app,
        "GET",
        "/api/notifications?unread=1",
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(listed["unread_total"], 1);
    assert!(
        listed["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["id"] != id)
    );
    let (_, all, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let item = all["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .unwrap();
    assert_eq!(item["kind"], "test");
    assert_eq!(item["title"], crate::router::TEST_ALERT_TITLE);
    assert_eq!(item["body"], crate::router::TEST_ALERT_BODY);
    assert!(item["target"].is_null());
    assert_eq!(item["state"], "event");
    assert_eq!(item["read"], false);
    assert!(item["viewed_at"].is_null());
    for field in fixture["row"].as_array().unwrap() {
        assert!(item.get(field.as_str().unwrap()).is_some());
    }

    let (status, second, _) = call(
        &app,
        "POST",
        "/api/notifications/test",
        Some(linked()),
        Some(json!({"delivery": "local"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let second_id = second["id"].as_str().unwrap();
    assert_ne!(second_id, id);
    let stored: Value = serde_json::from_slice(
        &std::fs::read(root.path().join("health/notifications.json")).unwrap(),
    )
    .unwrap();
    assert!(
        stored["pending"]
            .as_array()
            .map(|rows| rows.is_empty())
            .unwrap_or(true)
    );
    let due = CountingRelay::new();
    crate::delivery::dispatch_due_owners(
        root.path(),
        PORTAL_URL,
        OffsetDateTime::now_utc()
            .checked_add(TimeSpan::days(1))
            .unwrap(),
        due.as_ref(),
        &|_| {
            Some(crate::envelope::Notification {
                at: OffsetDateTime::UNIX_EPOCH,
                kind: "test".to_owned(),
                title: crate::router::TEST_ALERT_TITLE.to_owned(),
                body: crate::router::TEST_ALERT_BODY.to_owned(),
                open: None,
            })
        },
    );
    assert_eq!(due.count(), 0);
    assert_eq!(transport.count(), 0);

    let item = all["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .unwrap();
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/notifications/{id}"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "a".repeat(32),
            "revision": item["revision"],
            "attention_revision": item["attention_revision"]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, after, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let ids: Vec<_> = after["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    assert!(!ids.contains(&id));
    assert!(ids.contains(&second_id));
}

#[tokio::test]
async fn notification_test_other_deliveries_write_nothing_and_a_corrupt_history_stays_put() {
    let root = journal();
    let (app, transport) = counted(root.path());
    let sentence = crate::router::TEST_ALERT_BODY;
    for (basis, delivery, status_code, reason) in [
        (
            Some(localhost()),
            json!({"delivery": "paired"}),
            StatusCode::FORBIDDEN,
            "forbidden",
        ),
        (
            Some(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            }),
            json!({"delivery": "paired"}),
            StatusCode::FORBIDDEN,
            "forbidden",
        ),
        (
            Some(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            }),
            json!({"delivery": "local"}),
            StatusCode::FORBIDDEN,
            "forbidden",
        ),
        (
            Some(linked()),
            json!({"delivery": "paired"}),
            StatusCode::CONFLICT,
            "conflict",
        ),
        (
            Some(localhost()),
            json!({"delivery": "elsewhere"}),
            StatusCode::BAD_REQUEST,
            "request_invalid",
        ),
        (
            Some(localhost()),
            json!({"delivery": "local", "id": "x"}),
            StatusCode::BAD_REQUEST,
            "request_invalid",
        ),
        (None, json!({}), StatusCode::FORBIDDEN, "forbidden"),
        (
            Some(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            }),
            json!({"delivery": "elsewhere"}),
            StatusCode::FORBIDDEN,
            "forbidden",
        ),
        (
            Some(localhost()),
            json!([{"delivery": "local"}]),
            StatusCode::BAD_REQUEST,
            "request_invalid",
        ),
    ] {
        let (status, body, _) = call(
            &app,
            "POST",
            "/api/notifications/test",
            basis,
            Some(delivery),
        )
        .await;
        assert_eq!(status, status_code);
        assert_eq!(body["reason_code"], reason);
        assert!(!body.to_string().contains(sentence));
    }
    assert!(!root.path().join("health/notifications.json").exists());
    assert_eq!(transport.posts.load(Ordering::SeqCst), 0);

    std::fs::create_dir_all(root.path().join("health")).unwrap();
    let damaged = root.path().join("health/notifications.json");
    std::fs::write(&damaged, b"{").unwrap();
    let (status, body, _) = call(
        &app,
        "POST",
        "/api/notifications/test",
        Some(localhost()),
        Some(json!({"delivery": "local"})),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "notifications_unavailable");
    assert_eq!(std::fs::read(&damaged).unwrap(), b"{");
    assert_eq!(transport.posts.load(Ordering::SeqCst), 0);
}

// Restore generation rotation and upgrade/downgrade isolation tests.

fn restore_history_bytes(root: &std::path::Path) -> Vec<u8> {
    std::fs::read(root.join("health/notifications.json")).expect("history")
}

/// Stand in for the file a finished restore leaves: same history, new top-level
/// generation, before any later open.
fn replace_top_level_generation(root: &std::path::Path) -> (String, u64, Value) {
    let stored: Value = serde_json::from_slice(&restore_history_bytes(root)).unwrap();
    let generation = stored["generation"].as_str().unwrap().to_owned();
    let revision = stored["revision"].as_u64().unwrap();
    let next = "f".repeat(32);
    assert_ne!(next, generation);
    let mut rewritten = stored.clone();
    rewritten["generation"] = json!(next);
    std::fs::write(
        root.join("health/notifications.json"),
        serde_json::to_vec_pretty(&rewritten).unwrap(),
    )
    .unwrap();
    (generation, revision, stored)
}

fn restore_object_keys(value: &Value) -> std::collections::BTreeSet<String> {
    value.as_object().unwrap().keys().cloned().collect()
}

fn restore_write_body(
    generation: &str,
    revision: u64,
    attention: u64,
    operation_id: &str,
    read: bool,
) -> Value {
    json!({
        "protocol_version": 1,
        "generation": generation,
        "operation_id": operation_id,
        "revision": revision,
        "attention_revision": attention,
        "read": read
    })
}

#[tokio::test]
async fn a_replaced_generation_keeps_history_and_resets_the_old_generation() {
    let root = journal();
    assert_eq!(
        raise(
            root.path(),
            "disk_low:earlier",
            "earlier",
            "first body",
            "/app/home"
        ),
        Transition::Raised
    );
    assert_eq!(
        raise(
            root.path(),
            "disk_low:restore",
            "kept",
            "body",
            "/app/settings"
        ),
        Transition::Raised
    );
    let episode = std::fs::read(root.path().join("health/owner-notices.json")).unwrap();
    let week = root.path().join("health/weekly-heads-up/20260809.json");
    std::fs::create_dir_all(week.parent().unwrap()).unwrap();
    let week_bytes = br#"{"version":1,"week":"20260809","state":"done","due":"1970-01-01T00:00:00Z","reselect":false,"failed":[]}"#;
    std::fs::write(&week, week_bytes).unwrap();
    let before_app = api_router(root.path(), "https://portal.test");
    let (status, before, _) = call(
        &before_app,
        "GET",
        "/api/notifications",
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let item = before["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["title"] == "kept")
        .unwrap()
        .clone();
    let id = item["id"].as_str().unwrap().to_owned();
    let (generation, revision, stored) = replace_top_level_generation(root.path());
    let behind = revision - 1;
    assert!(behind > 0);
    assert!(behind >= stored["changes_floor"].as_u64().unwrap());
    let keys = restore_object_keys(&stored);
    let episode_id = stored["episodes"]["disk_low:restore"].clone();
    assert_eq!(episode_id, id);
    assert_eq!(before["generation"], generation);
    assert_eq!(before["revision"], revision);
    drop(before_app);

    // Reopen through fresh application state after restore rotates the file.
    let app = api_router(root.path(), "https://portal.test");
    let (status, listed, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::OK);
    let new_generation = listed["generation"].as_str().unwrap().to_owned();
    assert_ne!(new_generation, generation);
    assert_eq!(listed["revision"], revision);
    let row = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["id"] == id)
        .unwrap();
    assert_eq!(row["id"], id);
    assert_eq!(row["title"], "kept");
    assert_eq!(row["body"], "body");
    assert_eq!(row["read"], false);
    assert!(row["viewed_at"].is_null());
    assert_eq!(row["state"], item["state"]);
    assert_eq!(row["target"], item["target"]);
    assert_eq!(row["revision"], item["revision"]);
    let after = serde_json::from_slice::<Value>(&restore_history_bytes(root.path())).unwrap();
    assert_eq!(after["version"], 1);
    assert_eq!(restore_object_keys(&after), keys);
    assert_eq!(after["episodes"]["disk_low:restore"], episode_id);
    assert_eq!(after["revision"], revision);
    assert_eq!(
        std::fs::read(root.path().join("health/owner-notices.json")).unwrap(),
        episode
    );
    assert_eq!(std::fs::read(&week).unwrap(), week_bytes);

    // Positive control: the in-range cursor does not reset on the current
    // generation and returns the silent catch-up delta.
    let (status, in_range, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={new_generation}&since={behind}&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(in_range["reset"], false);
    assert_eq!(in_range["generation"], new_generation);
    assert_eq!(in_range["revision"], revision);
    let delta_items = in_range["items"].as_array().unwrap();
    assert_eq!(delta_items.len(), 1);
    assert_eq!(delta_items[0]["id"], id);
    assert_eq!(delta_items[0]["alert"], false);

    // The stale generation resets silently at the tip, at that same in-range
    // cursor, and at zero.
    for since in [revision, behind, 0] {
        let (status, feed, _) = call(
            &app,
            "GET",
            &format!("/api/notifications/changes?generation={generation}&since={since}&wait=0"),
            Some(localhost()),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "since={since}");
        assert_eq!(feed["reset"], true, "since={since}");
        assert!(
            feed["items"].as_array().unwrap().is_empty(),
            "since={since}"
        );
        assert_eq!(feed["generation"], new_generation, "since={since}");
        assert_eq!(feed["revision"], revision, "since={since}");
        assert!(
            feed["items"]
                .as_array()
                .unwrap()
                .iter()
                .all(|item| item["alert"] != true),
            "since={since}"
        );
    }
    let (status, current, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={new_generation}&since={revision}&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(current["reset"], false);
    assert!(current["items"].as_array().unwrap().is_empty());

    let item_revision = item["revision"].as_u64().unwrap();
    let attention = item["attention_revision"].as_u64().unwrap();
    for (method, path, body) in [
        (
            "POST",
            format!("/api/notifications/{id}/view"),
            restore_write_body(
                &generation,
                item_revision,
                attention,
                &"a".repeat(32),
                false,
            ),
        ),
        (
            "POST",
            format!("/api/notifications/{id}/read"),
            restore_write_body(&generation, item_revision, attention, &"c".repeat(32), true),
        ),
        (
            "DELETE",
            format!("/api/notifications/{id}"),
            restore_write_body(
                &generation,
                item_revision,
                attention,
                &"d".repeat(32),
                false,
            ),
        ),
    ] {
        let (status, _, _) = call(&app, method, &path, Some(localhost()), Some(body)).await;
        assert_eq!(status, StatusCode::CONFLICT, "{method} {path}");
    }
    // Inspect the exact same row after refused writes.
    let (status, detail, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["item"]["id"], id);
    assert_eq!(detail["item"]["read"], false);
    assert!(detail["item"]["viewed_at"].is_null());
    assert_eq!(detail["item"]["revision"], item_revision);
    assert_eq!(detail["item"]["attention_revision"], attention);
    assert_eq!(detail["revision"], revision);
    assert_eq!(detail["generation"], new_generation);

    let (status, viewed, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{id}/view"),
        Some(localhost()),
        Some(restore_write_body(
            &new_generation,
            item_revision,
            attention,
            &"b".repeat(32),
            false,
        )),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(viewed["item"]["read"], true);
    let viewed_at = viewed["item"]["viewed_at"].clone();
    assert!(viewed_at.is_string());
    let viewed_attention = viewed["item"]["attention_revision"].clone();
    let viewed_store_revision = viewed["revision"].clone();

    // Old-generation mutations reusing an already-stored operation_id still fail
    // with 409 and leave that exact row unchanged.
    for (method, path, read) in [
        ("POST", format!("/api/notifications/{id}/view"), false),
        ("DELETE", format!("/api/notifications/{id}"), false),
        ("POST", format!("/api/notifications/{id}/read"), false),
    ] {
        let (status, _, _) = call(
            &app,
            method,
            &path,
            Some(localhost()),
            Some(restore_write_body(
                &generation,
                item_revision,
                attention,
                &"b".repeat(32),
                read,
            )),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{method} {path}");
    }
    let (status, kept_detail, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(kept_detail["item"]["id"], id);
    assert_eq!(kept_detail["item"]["read"], true);
    assert_eq!(kept_detail["item"]["viewed_at"], viewed_at);
    assert_eq!(kept_detail["item"]["attention_revision"], viewed_attention);
    assert_eq!(kept_detail["revision"], viewed_store_revision);
    assert_eq!(kept_detail["generation"], new_generation);

    let (status, listed_again, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed_again["generation"], new_generation);
}

#[tokio::test]
async fn an_ordinary_restart_keeps_the_generation() {
    let root = journal();
    assert_eq!(
        raise(
            root.path(),
            "disk_low:restart",
            "kept across restart",
            "body",
            "/app/settings"
        ),
        Transition::Raised
    );
    let first_app = api_router(root.path(), "https://portal.test");
    let (status, listed, _) = call(
        &first_app,
        "GET",
        "/api/notifications",
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let revision = listed["revision"].as_u64().unwrap();
    let id = listed["items"][0]["id"].as_str().unwrap().to_owned();
    drop(first_app);

    let restarted_app = api_router(root.path(), "https://portal.test");
    let (status, again, _) = call(
        &restarted_app,
        "GET",
        "/api/notifications",
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(again["generation"], generation);
    assert_eq!(again["revision"], revision);
    assert_eq!(again["items"][0]["id"], id);

    let (status, feed, _) = call(
        &restarted_app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since={revision}&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(feed["reset"], false);
    assert!(feed["items"].as_array().unwrap().is_empty());

    let (status, catchup, _) = call(
        &restarted_app,
        "GET",
        &format!(
            "/api/notifications/changes?generation={generation}&since={}&wait=0",
            revision - 1
        ),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(catchup["reset"], false);
    assert_eq!(catchup["items"].as_array().unwrap().len(), 1);
    assert_eq!(catchup["items"][0]["id"], id);
    assert_eq!(catchup["items"][0]["alert"], false);
}

#[test]
fn an_older_episode_does_not_create_history() {
    let root = journal();
    std::fs::create_dir_all(root.path().join("health")).unwrap();
    std::fs::write(
        root.path().join("health/owner-notices.json"),
        r#"{"version":1,"active":{"disk_low:old":{"since":"1970-01-01T00:00:00Z"}}}"#,
    )
    .unwrap();
    assert_eq!(
        raise(root.path(), "disk_low:old", "old", "body", "/app/home"),
        Transition::AlreadyActive
    );
    assert!(!root.path().join("health/notifications.json").exists());
}

#[tokio::test]
async fn a_replaced_generation_leaves_suppression_and_a_removed_history_stays_suppressed() {
    let root = journal();
    let key = "disk_low:episode";
    assert_eq!(
        raise(root.path(), key, "episode", "body", "/app/settings"),
        Transition::Raised
    );
    let episode = std::fs::read(root.path().join("health/owner-notices.json")).unwrap();
    let (generation, _, stored) = replace_top_level_generation(root.path());
    let episode_id = stored["episodes"][key].clone();
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_ne!(listed["generation"], generation);
    let after = serde_json::from_slice::<Value>(&restore_history_bytes(root.path())).unwrap();
    assert_eq!(after["episodes"][key], episode_id);
    assert_eq!(
        std::fs::read(root.path().join("health/owner-notices.json")).unwrap(),
        episode
    );
    assert_eq!(
        raise(root.path(), key, "episode", "body", "/app/settings"),
        Transition::AlreadyActive
    );
    std::fs::remove_file(root.path().join("health/notifications.json")).unwrap();
    assert_eq!(
        raise(root.path(), key, "episode", "body", "/app/settings"),
        Transition::AlreadyActive
    );
    assert!(!root.path().join("health/notifications.json").exists());
}

#[tokio::test]
async fn a_rotated_v1_history_stays_compatible_with_pre_pending_and_current_readers() {
    // Shape of the earlier v1 store (before `pending` was added, without
    // `deny_unknown_fields`): verifies downgrade readability and re-upgrade.
    #[derive(serde::Deserialize, serde::Serialize)]
    struct EarlierV1Store {
        version: u32,
        generation: String,
        revision: u64,
        changes_floor: u64,
        changes: Vec<Value>,
        items: Vec<Value>,
        episodes: std::collections::BTreeMap<String, String>,
        #[serde(default)]
        operations: Vec<String>,
    }

    let root = journal();
    let item_id = "1".repeat(32);
    let old_gen = "2".repeat(32);
    let pre_pending = json!({
        "version": 1,
        "generation": old_gen,
        "revision": 3,
        "changes_floor": 2,
        "changes": [{"revision": 3, "id": item_id, "op": "upsert", "alert": true}],
        "items": [{
            "id": item_id,
            "kind": "system",
            "title": "older v1 item",
            "body": "saved before pending existed",
            "created_at": "2026-08-16T10:00:00Z",
            "target": "/app/settings",
            "state": "active",
            "read": false,
            "viewed_at": null,
            "revision": 1,
            "attention_revision": 1
        }],
        "episodes": {"disk_low:legacy": item_id},
        "operations": []
    });
    std::fs::create_dir_all(root.path().join("health")).unwrap();
    std::fs::write(
        root.path().join("health/notifications.json"),
        serde_json::to_vec_pretty(&pre_pending).unwrap(),
    )
    .unwrap();
    let (generation, revision, _) = replace_top_level_generation(root.path());
    assert_eq!(generation, old_gen);
    assert_eq!(revision, 3);

    // Current reader opens rotated pre-pending v1 document cleanly.
    let app = api_router(root.path(), "https://portal.test");
    let (status, listed, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::OK);
    let new_generation = listed["generation"].as_str().unwrap().to_owned();
    assert_ne!(new_generation, old_gen);
    assert_eq!(listed["revision"], 3);
    assert_eq!(listed["items"][0]["id"], item_id);
    drop(app);

    // Add a pending entry (embedding the old generation) to match a post-delivery
    // rotated file, then downgrade-read and re-save through the earlier v1 shape.
    let mut with_pending: Value =
        serde_json::from_slice(&restore_history_bytes(root.path())).unwrap();
    with_pending["pending"] = json!([{
        "id": item_id,
        "generation": old_gen,
        "hashes": [],
        "starts": 0,
        "recorded": false,
        "due": "2026-08-16T16:00:00Z"
    }]);
    let rotated_with_pending = serde_json::to_vec_pretty(&with_pending).unwrap();
    let downgraded: EarlierV1Store = serde_json::from_slice(&rotated_with_pending).unwrap();
    assert_eq!(downgraded.version, 1);
    assert_eq!(downgraded.generation, new_generation);
    assert_eq!(downgraded.revision, 3);
    assert_eq!(downgraded.items.len(), 1);
    assert_eq!(
        downgraded
            .episodes
            .get("disk_low:legacy")
            .map(String::as_str),
        Some(item_id.as_str())
    );

    // Re-upgrade: current reader opens the file re-saved by the earlier v1 reader
    // and keeps the rotated generation and silent reset on the old generation.
    std::fs::write(
        root.path().join("health/notifications.json"),
        serde_json::to_vec_pretty(&downgraded).unwrap(),
    )
    .unwrap();
    let reupgraded = api_router(root.path(), "https://portal.test");
    let (status, feed, _) = call(
        &reupgraded,
        "GET",
        &format!("/api/notifications/changes?generation={old_gen}&since=3&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(feed["reset"], true);
    assert_eq!(feed["generation"], new_generation);
    assert!(feed["items"].as_array().unwrap().is_empty());
}

fn history_bytes(root: &std::path::Path) -> Vec<u8> {
    std::fs::read(root.join("health/notifications.json")).expect("history")
}

fn quiet(root: &std::path::Path, code: &str, title: &str, body: &str) -> super::QuietMemory {
    super::remember_quiet(
        root,
        &format!("observe.describe:{code}"),
        title,
        body,
        "/app/thinking",
    )
}

fn episode_key(code: &str) -> String {
    format!("observe.describe:{code}")
}

async fn park_since(
    app: &axum::Router,
    journal: &std::path::Path,
    generation: &str,
    since: u64,
) -> tokio::task::JoinHandle<(StatusCode, Value, Option<String>)> {
    park_changes(app, journal, generation, since).await
}

fn write_body(generation: &str, item: &Value, operation: &str, read: Option<bool>) -> Value {
    let mut body = json!({
        "protocol_version": 1,
        "generation": generation,
        "operation_id": operation,
        "revision": item["revision"],
        "attention_revision": item["attention_revision"],
    });
    if let Some(read) = read {
        body["read"] = json!(read);
    }
    body
}

fn stored_change<'a>(store: &'a Value, id: &str) -> &'a Value {
    store["changes"]
        .as_array()
        .expect("changes")
        .iter()
        .rev()
        .find(|change| change["id"] == id)
        .expect("stored change")
}

#[tokio::test]
async fn a_quiet_describe_notice_is_stored_without_an_alert() {
    let root = journal();
    let app = api_router(root.path(), "https://portal.test");
    let (status, listed, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["revision"], 0);
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let waiting = park_since(&app, root.path(), &generation, 0).await;
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Provider key",
            "Replace the key"
        ),
        super::QuietMemory::Fresh
    );
    let (status, changed, _) = waiting.await.expect("changes");
    assert_eq!(status, StatusCode::OK);
    let live = changed["items"].as_array().unwrap();
    assert_eq!(live.len(), 1);
    assert_eq!(live[0]["op"], "upsert");
    assert_eq!(live[0]["alert"], false);
    let stored = history_json(root.path());
    let id = stored["episodes"]["observe.describe:provider_key_invalid"]
        .as_str()
        .unwrap();
    assert_eq!(id.len(), 32);
    assert!(
        id.bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    );
    let item = stored["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .unwrap();
    assert_eq!(item["kind"], "observe.describe");
    assert_eq!(item["target"], "/app/thinking");
    assert_eq!(item["state"], "active");
    assert_eq!(item["title"], "Provider key");
    assert_eq!(item["body"], "Replace the key");
    let change = stored_change(&stored, id);
    assert_eq!(change["op"], "upsert");
    assert_eq!(change["alert"], false);
    let revision = stored["revision"].as_u64().unwrap();
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Provider key",
            "Replace the key"
        ),
        super::QuietMemory::Duplicate
    );
    let again = history_json(root.path());
    assert_eq!(again["items"].as_array().unwrap().len(), 1);
    assert_eq!(again["changes"].as_array().unwrap().len(), 1);
    assert_eq!(again["revision"], revision);
    assert!(!root.path().join("health/owner-notices.json").exists());
}

#[tokio::test]
async fn reading_a_quiet_notice_leaves_it_active_and_suppressed() {
    let root = journal();
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Provider key",
            "Replace the key"
        ),
        super::QuietMemory::Fresh
    );
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let item = &listed["items"][0];
    let id = item["id"].as_str().unwrap().to_owned();
    let generation = listed["generation"].as_str().unwrap();
    let (status, updated, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{id}/read"),
        Some(localhost()),
        Some(write_body(generation, item, &"a".repeat(32), Some(true))),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["item"]["read"], true);
    assert_eq!(updated["item"]["viewed_at"], Value::Null);
    assert_eq!(updated["item"]["state"], "active");
    let stored = history_json(root.path());
    assert_eq!(
        stored["episodes"]["observe.describe:provider_key_invalid"].as_str(),
        Some(id.as_str())
    );
    assert_eq!(
        quiet(root.path(), "provider_key_invalid", "again", "again"),
        super::QuietMemory::Duplicate
    );
    assert_eq!(
        history_json(root.path())["items"].as_array().unwrap().len(),
        1
    );
}

#[tokio::test]
async fn deleting_a_quiet_notice_keeps_the_suppression_key() {
    let root = journal();
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Provider key",
            "Replace the key"
        ),
        super::QuietMemory::Fresh
    );
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let item = &listed["items"][0];
    let id = item["id"].as_str().unwrap().to_owned();
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let since = listed["revision"].as_u64().unwrap();
    let waiting = park_since(&app, root.path(), &generation, since).await;
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/notifications/{id}"),
        Some(localhost()),
        Some(write_body(&generation, item, &"b".repeat(32), None)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, changed, _) = waiting.await.expect("changes");
    assert_eq!(status, StatusCode::OK);
    let live = changed["items"].as_array().unwrap();
    assert_eq!(live.len(), 1);
    assert_eq!(live[0]["id"], id);
    assert_eq!(live[0]["op"], "cancel");
    assert_eq!(live[0]["alert"], false);
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert!(listed["items"].as_array().unwrap().is_empty());
    let stored = history_json(root.path());
    assert_eq!(
        stored["episodes"][&episode_key("provider_key_invalid")].as_str(),
        Some(id.as_str())
    );
    let change = stored_change(&stored, &id);
    assert_eq!(change["op"], "cancel");
    assert_eq!(change["alert"], false);
    assert_eq!(
        quiet(root.path(), "provider_key_invalid", "again", "again"),
        super::QuietMemory::Duplicate
    );
    assert!(
        history_json(root.path())["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let revision_before = history_json(root.path())["revision"].clone();
    let snapshot = super::current_describe_episodes(root.path()).unwrap();
    assert_eq!(snapshot.len(), 1);
    assert_eq!(
        super::withdraw_describe_episodes(root.path(), &snapshot),
        Ok(false)
    );
    let cleared = history_json(root.path());
    assert_eq!(cleared["revision"], revision_before);
    assert!(
        cleared["episodes"]
            .get(episode_key("provider_key_invalid"))
            .is_none()
    );
}

#[tokio::test]
async fn withdrawal_retires_only_the_snapshotted_describe_episodes() {
    let root = journal();
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Invalid",
            "Replace the key"
        ),
        super::QuietMemory::Fresh
    );
    assert_eq!(
        quiet(root.path(), "provider_key_missing", "Missing", "Add a key"),
        super::QuietMemory::Fresh
    );
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let missing = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["title"] == "Missing")
        .unwrap();
    let missing_id = missing["id"].as_str().unwrap().to_owned();
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/notifications/{missing_id}"),
        Some(localhost()),
        Some(write_body(&generation, missing, &"c".repeat(32), None)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let snapshot = super::current_describe_episodes(root.path()).unwrap();
    assert_eq!(
        quiet(
            root.path(),
            "chatgpt_sign_in_required",
            "Sign in",
            "Sign in again"
        ),
        super::QuietMemory::Fresh
    );
    let (_, after_sign_in, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let since = after_sign_in["revision"].as_u64().unwrap();
    let waiting = park_since(&app, root.path(), &generation, since).await;
    let changes_before = history_json(root.path())["changes"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(
        super::withdraw_describe_episodes(root.path(), &snapshot),
        Ok(true)
    );
    let (status, changed, _) = waiting.await.expect("changes");
    assert_eq!(status, StatusCode::OK);
    let live = changed["items"].as_array().unwrap();
    assert_eq!(live.len(), 1);
    assert_eq!(live[0]["op"], "cancel");
    assert_eq!(live[0]["alert"], false);
    let stored = history_json(root.path());
    let invalid_id = snapshot
        .iter()
        .find(|episode| episode.key == episode_key("provider_key_invalid"))
        .unwrap()
        .id
        .clone();
    assert_eq!(live[0]["id"], invalid_id);
    let invalid = stored["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == invalid_id)
        .unwrap();
    assert_eq!(invalid["title"], "Invalid");
    assert_eq!(invalid["body"], "Replace the key");
    assert_eq!(invalid["target"], "/app/thinking");
    assert_eq!(invalid["read"], false);
    assert_eq!(invalid["viewed_at"], Value::Null);
    assert_eq!(invalid["state"], "withdrawn");
    assert!(
        stored["episodes"]
            .get(episode_key("provider_key_missing"))
            .is_none()
    );
    assert!(
        !stored["changes"]
            .as_array()
            .unwrap()
            .iter()
            .skip(changes_before)
            .any(|change| change["id"] == missing_id)
    );
    let sign_in = stored["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["title"] == "Sign in")
        .unwrap();
    assert_eq!(sign_in["state"], "active");
    assert_eq!(
        stored["episodes"][&episode_key("chatgpt_sign_in_required")],
        sign_in["id"]
    );
    assert!(!live.iter().any(|change| change["id"] == sign_in["id"]));
    let newer = stored["changes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|change| change["revision"].as_u64().unwrap() > since)
        .collect::<Vec<_>>();
    assert_eq!(newer.len(), 1);
    assert_eq!(newer[0]["id"], invalid_id);
    assert_eq!(newer[0]["op"], "cancel");
    assert_eq!(newer[0]["alert"], false);
}

#[tokio::test]
async fn a_viewed_notice_stays_viewed_when_it_is_withdrawn() {
    let root = journal();
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Invalid",
            "Replace the key"
        ),
        super::QuietMemory::Fresh
    );
    let app = api_router(root.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let item = listed["items"][0].clone();
    let id = item["id"].as_str().unwrap().to_owned();
    let generation = listed["generation"].as_str().unwrap().to_owned();
    let (status, viewed, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{id}/view"),
        Some(localhost()),
        Some(write_body(&generation, &item, &"d".repeat(32), None)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let viewed_at = viewed["item"]["viewed_at"].as_str().unwrap().to_owned();
    assert_eq!(viewed["item"]["read"], true);
    assert_eq!(viewed["item"]["title"], "Invalid");
    assert_eq!(viewed["item"]["body"], "Replace the key");
    assert_eq!(viewed["item"]["target"], "/app/thinking");
    let since = viewed["revision"].as_u64().unwrap();
    assert_eq!(
        since,
        history_json(root.path())["revision"].as_u64().unwrap()
    );
    let snapshot = super::current_describe_episodes(root.path()).unwrap();
    let waiting = park_since(&app, root.path(), &generation, since).await;
    assert_eq!(
        super::withdraw_describe_episodes(root.path(), &snapshot),
        Ok(true)
    );
    let (status, changed, _) = waiting.await.expect("changes");
    assert_eq!(status, StatusCode::OK);
    let live = changed["items"].as_array().unwrap();
    assert_eq!(live.len(), 1);
    assert_eq!(live[0]["op"], "cancel");
    assert_eq!(live[0]["alert"], false);
    assert_eq!(live[0]["id"], id);
    let stored = history_json(root.path());
    let item = stored["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == id)
        .unwrap();
    assert_eq!(item["viewed_at"].as_str(), Some(viewed_at.as_str()));
    assert_eq!(item["title"], "Invalid");
    assert_eq!(item["body"], "Replace the key");
    assert_eq!(item["target"], "/app/thinking");
    assert_eq!(item["read"], true);
    assert_eq!(item["state"], "withdrawn");
    assert!(
        stored["episodes"]
            .get(episode_key("provider_key_invalid"))
            .is_none()
    );
    let newer = stored["changes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|change| change["revision"].as_u64().unwrap() > since)
        .collect::<Vec<_>>();
    assert_eq!(newer.len(), 1);
    assert_eq!(newer[0]["op"], "cancel");
    assert_eq!(newer[0]["alert"], false);
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Invalid",
            "Replace the key"
        ),
        super::QuietMemory::Fresh
    );
    let restored = history_json(root.path());
    let ids = restored["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["title"] == "Invalid")
        .map(|item| item["id"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&id));
    assert_ne!(
        restored["episodes"][&episode_key("provider_key_invalid")].as_str(),
        Some(id.as_str())
    );
}

#[test]
fn an_empty_snapshot_does_not_create_history_or_touch_another_episode() {
    let empty = journal();
    assert!(
        super::current_describe_episodes(empty.path())
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        super::withdraw_describe_episodes(empty.path(), &[]),
        Ok(false)
    );
    assert!(!empty.path().join("health/notifications.json").exists());

    let root = journal();
    assert_eq!(
        super::remember_quiet(
            root.path(),
            "disk_low:journal",
            "Disk",
            "Free space",
            "/app/settings"
        ),
        super::QuietMemory::Fresh
    );
    assert_eq!(
        super::remember_quiet(
            root.path(),
            "observe:other_source",
            "Observe",
            "Other observe notice",
            "/app/thinking"
        ),
        super::QuietMemory::Fresh
    );
    assert!(!root.path().join("health/owner-notices.json").exists());
    let before = history_bytes(root.path());
    let stored_before = history_json(root.path());
    let revision = stored_before["revision"].clone();
    let disk_id = stored_before["episodes"]["disk_low:journal"]
        .as_str()
        .unwrap()
        .to_owned();
    let observe_id = stored_before["episodes"]["observe:other_source"]
        .as_str()
        .unwrap()
        .to_owned();

    let snapshot = super::current_describe_episodes(root.path()).unwrap();
    assert!(snapshot.is_empty());
    assert_eq!(
        super::withdraw_describe_episodes(root.path(), &snapshot),
        Ok(false)
    );
    assert_eq!(history_bytes(root.path()), before);

    let forged = vec![
        super::DescribeEpisode {
            key: "disk_low:journal".to_owned(),
            id: disk_id,
        },
        super::DescribeEpisode {
            key: "observe:other_source".to_owned(),
            id: observe_id,
        },
    ];
    assert_eq!(
        super::withdraw_describe_episodes(root.path(), &forged),
        Ok(false)
    );
    assert_eq!(history_bytes(root.path()), before);
    let stored_after = history_json(root.path());
    assert_eq!(stored_after["revision"], revision);
    assert!(stored_after["episodes"]["disk_low:journal"].is_string());
    assert!(stored_after["episodes"]["observe:other_source"].is_string());
    assert!(
        stored_after["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["state"] == "active")
    );
}

#[tokio::test]
async fn withdrawal_keeps_a_remapped_episode_and_stamps_resolved_at() {
    let root = journal();
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Invalid",
            "Replace the key"
        ),
        super::QuietMemory::Fresh
    );
    let path = root.path().join("health/notifications.json");
    let mut stored: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let created =
        format_notification_at(OffsetDateTime::now_utc().saturating_sub(TimeSpan::days(100)));
    stored["items"][0]["created_at"] = json!(created.clone());
    std::fs::write(&path, serde_json::to_vec_pretty(&stored).unwrap()).unwrap();
    let snapshot = super::current_describe_episodes(root.path()).unwrap();
    let original_id = snapshot[0].id.clone();
    let mut remapped: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    remapped["episodes"][&episode_key("provider_key_invalid")] =
        json!("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    std::fs::write(&path, serde_json::to_vec_pretty(&remapped).unwrap()).unwrap();
    assert_eq!(
        super::withdraw_describe_episodes(root.path(), &snapshot),
        Ok(false)
    );
    let kept = history_json(root.path());
    assert_eq!(
        kept["episodes"][&episode_key("provider_key_invalid")],
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    );
    assert_eq!(
        kept["items"][0]["state"], "active",
        "a key that now points at another id is not a withdrawal"
    );
    assert_eq!(kept["items"][0]["id"], original_id);

    let fresh = journal();
    assert_eq!(
        quiet(
            fresh.path(),
            "provider_key_invalid",
            "Invalid",
            "Replace the key"
        ),
        super::QuietMemory::Fresh
    );
    let path = fresh.path().join("health/notifications.json");
    let mut stored: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    stored["items"][0]["created_at"] = json!(created);
    std::fs::write(&path, serde_json::to_vec_pretty(&stored).unwrap()).unwrap();
    let snapshot = super::current_describe_episodes(fresh.path()).unwrap();
    assert_eq!(
        super::withdraw_describe_episodes(fresh.path(), &snapshot),
        Ok(true)
    );
    let stored = history_json(fresh.path());
    let resolved_at = stored["items"][0]["resolved_at"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(
        resolved_at,
        stored["items"][0]["created_at"].as_str().unwrap()
    );
    let app = api_router(fresh.path(), "https://portal.test");
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(listed["items"].as_array().unwrap().len(), 1);
    let mut stored = history_json(fresh.path());
    stored["items"][0]["resolved_at"] = json!(format_notification_at(
        OffsetDateTime::now_utc().saturating_sub(TimeSpan::days(91))
    ));
    std::fs::write(&path, serde_json::to_vec_pretty(&stored).unwrap()).unwrap();
    let (_, listed, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert!(listed["items"].as_array().unwrap().is_empty());
}

#[test]
fn quiet_history_does_not_deliver_or_register_a_device() {
    let throwaway = journal();
    add_ios_device(throwaway.path(), CID_A, TOKEN_A, "Phone");
    let relay = ScriptedRelay::new();
    assert_eq!(
        raise_with_transport(
            throwaway.path(),
            PORTAL_URL,
            "disk_low:journal",
            &text("Disk", "Free space", "/app/settings"),
            OffsetDateTime::now_utc(),
            relay.as_ref(),
        ),
        Transition::Raised
    );
    assert_eq!(relay.sent_tokens().len(), 1);

    let root = journal();
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Invalid",
            "Replace the key"
        ),
        super::QuietMemory::Fresh
    );
    let snapshot = super::current_describe_episodes(root.path()).unwrap();
    assert_eq!(
        super::withdraw_describe_episodes(root.path(), &snapshot),
        Ok(true)
    );
    let stored = history_json(root.path());
    assert!(
        stored["pending"]
            .as_array()
            .map(|rows| rows.is_empty())
            .unwrap_or(true)
    );
    assert!(!root.path().join("config/push_devices.json").exists());
    assert!(!root.path().join("config/push-registry.json").exists());
    assert!(!root.path().join("health/owner-notices.json").exists());
    let idle = CountingRelay::new();
    crate::delivery::dispatch_due_owners(
        root.path(),
        PORTAL_URL,
        OffsetDateTime::now_utc(),
        idle.as_ref(),
        &|_| None,
    );
    assert_eq!(idle.count(), 0);
}

#[test]
fn an_unreadable_history_file_is_left_unchanged() {
    let root = journal();
    let path = root.path().join("health/notifications.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"not history").unwrap();
    let before = std::fs::read(&path).unwrap();
    assert!(super::current_describe_episodes(root.path()).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(
        quiet(
            root.path(),
            "provider_key_invalid",
            "Invalid",
            "Replace the key"
        ),
        super::QuietMemory::Unavailable
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

const DEVICE_CID_A: &str = CID_A;
const DEVICE_CID_B: &str = CID_B;

fn linked_cid(cid: &str) -> AccessBasis {
    linked_basis(cid)
}

fn authorize_ledger_device(root: &std::path::Path, cid: &str, label: &str) {
    authorize_device(root, cid, label);
}

async fn call_raw(
    app: &axum::Router,
    uri: &str,
    basis: Option<AccessBasis>,
    body: Vec<u8>,
) -> (StatusCode, Value, Option<String>) {
    let mut request = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .expect("request");
    if let Some(basis) = basis {
        request.extensions_mut().insert(basis);
    }
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let cache = response
        .headers()
        .get(header::CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, value, cache)
}

#[tokio::test]
async fn device_notification_enforces_fixture_auth_schema_and_ledger_boundaries() {
    let spec: Value = serde_json::from_str(DEVICE_FIXTURE).expect("device fixture");
    assert_eq!(spec["route"], "POST /api/notifications/device");
    assert_eq!(spec["body_limit_bytes"], 4096);
    assert_eq!(spec["push_registration_required"], false);

    let root = journal();
    authorize_ledger_device(root.path(), DEVICE_CID_A, "Studio Mac");
    let (app, transport) = counted(root.path());
    let now = format_notification_at(OffsetDateTime::now_utc());
    let event_id = "11111111111111111111111111111111";

    // Wrong or absent AccessBasis fails closed BEFORE reading an oversized/invalid body.
    let huge = vec![b'x'; 5000];
    for basis in [
        None,
        Some(localhost()),
        Some(AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        }),
    ] {
        let (status, body, cache) =
            call_raw(&app, "/api/notifications/device", basis, huge.clone()).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "linked_device_required");
        assert_eq!(cache.as_deref(), Some("no-store"));
    }

    // Revoked / unlisted linked device is refused on direct api_router.
    let valid_mac = json!({
        "event_id": event_id,
        "kind": "mac_update",
        "at": now,
        "read": false,
    });
    let (status, body, cache) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_B)),
        Some(valid_mac.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["reason_code"], "forbidden");
    assert_eq!(cache.as_deref(), Some("no-store"));

    // Oversized body (> 4096 bytes) rejected.
    let (status, body, cache) = call_raw(
        &app,
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        huge,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "request_invalid");
    assert_eq!(cache.as_deref(), Some("no-store"));

    // Duplicate JSON keys rejected.
    let dup_key = format!(
        r#"{{"event_id":"{event_id}","event_id":"{event_id}","kind":"mac_update","at":"{now}","read":false}}"#
    );
    let (status, body, cache) = call_raw(
        &app,
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        dup_key.into_bytes(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "request_invalid");
    assert_eq!(cache.as_deref(), Some("no-store"));

    // Schema rejections: bad event_id, unknown kind, signed/negative-year/non-UTC timestamps,
    // explicit null recovered_at, recovered_at on mac_update, recovered_at < at, and extra fields.
    let earlier =
        format_notification_at(OffsetDateTime::now_utc().saturating_sub(TimeSpan::seconds(60)));
    let invalid_bodies: Vec<Value> = vec![
        json!({"event_id": "1111111111111111111111111111111G", "kind": "mac_update", "at": now, "read": false}),
        json!({"event_id": "1111111111111111111111111111111A", "kind": "mac_update", "at": now, "read": false}),
        json!({"event_id": event_id, "kind": "linux_update", "at": now, "read": false}),
        json!({"event_id": event_id, "kind": "mac_update", "at": "-026-12-13T00:00:00Z", "read": false}),
        json!({"event_id": event_id, "kind": "mac_update", "at": "+026-12-13T00:00:00Z", "read": false}),
        json!({"event_id": event_id, "kind": "mac_update", "at": "2026-12-13T00:00:00.000Z", "read": false}),
        json!({"event_id": event_id, "kind": "mac_update", "at": "2026-12-13T00:00:00+00:00", "read": false}),
        json!({"event_id": event_id, "kind": "mac_update", "at": "2026-02-30T00:00:00Z", "read": false}),
        json!({"event_id": event_id, "kind": "mac_update", "at": now, "read": "false"}),
        json!({"event_id": event_id, "kind": "mac_update", "at": now, "read": false, "recovered_at": now}),
        json!({"event_id": event_id, "kind": "mac_update", "at": now, "read": false, "recovered_at": null}),
        json!({"event_id": event_id, "kind": "windows_offline", "at": now, "read": false, "recovered_at": null}),
        json!({"event_id": event_id, "kind": "windows_offline", "at": now, "read": false, "recovered_at": earlier}),
        json!({"event_id": event_id, "kind": "windows_offline", "at": now, "read": false, "recovered_at": "-026-12-13T00:00:00Z"}),
        json!({"event_id": event_id, "kind": "mac_update", "at": now, "read": false, "device_name": "spoof"}),
        json!({"event_id": event_id, "kind": "mac_update", "at": now, "read": false, "title": "spoof"}),
        json!({"event_id": event_id, "kind": "mac_update", "at": now, "read": false, "body": "spoof"}),
        json!({"event_id": event_id, "kind": "mac_update", "at": now, "read": false, "target": "/app/settings"}),
        json!({"event_id": event_id, "kind": "mac_update", "at": now, "read": false, "logs": "raw"}),
        json!({"event_id": event_id, "kind": "mac_update", "at": now, "read": false, "path": "/tmp/x"}),
    ];
    for payload in invalid_bodies {
        let (status, body, cache) = call(
            &app,
            "POST",
            "/api/notifications/device",
            Some(linked_cid(DEVICE_CID_A)),
            Some(payload.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{payload}");
        assert_eq!(body["reason_code"], "request_invalid", "{payload}");
        assert_eq!(cache.as_deref(), Some("no-store"));
    }
    assert!(!root.path().join("health/notifications.json").exists());

    // Every wire kind declared in the fixture succeeds and yields a 32-hex id with target=null.
    for (idx, kind_val) in spec["request"]["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .enumerate()
    {
        let kind = kind_val.as_str().expect("kind");
        let ev = format!("{:032x}", idx + 100);
        let (status, body, cache) = call(
            &app,
            "POST",
            "/api/notifications/device",
            Some(linked_cid(DEVICE_CID_A)),
            Some(json!({
                "event_id": ev,
                "kind": kind,
                "at": now,
                "read": false,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{kind}");
        assert_eq!(cache.as_deref(), Some("no-store"));
        let id = body["id"].as_str().expect("id");
        assert!(super::valid_hex_id(id), "{id}");
    }
    assert_eq!(transport.posts.load(Ordering::SeqCst), 0);

    // Unreadable / malformed / duplicate ledger returns 503 notifications_unavailable.
    let ledger_path = root.path().join("link/authorized_clients.json");
    let saved_ledger = std::fs::read(&ledger_path).unwrap();
    std::fs::write(&ledger_path, b"not json").unwrap();
    let (status, body, cache) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(valid_mac.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "notifications_unavailable");
    assert_eq!(cache.as_deref(), Some("no-store"));

    let mut rows: Vec<Value> = serde_json::from_slice(&saved_ledger).unwrap();
    rows.push(rows[0].clone());
    std::fs::write(&ledger_path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let (status, body, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(valid_mac.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "notifications_unavailable");

    // Missing ledger returns 403 forbidden.
    std::fs::remove_file(&ledger_path).unwrap();
    let (status, body, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(valid_mac),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["reason_code"], "forbidden");
}

#[tokio::test]
async fn device_notification_resolves_trusted_labels_and_ignores_push_and_pause_stores() {
    let root = journal();
    authorize_ledger_device(root.path(), DEVICE_CID_A, "Ledger Name");
    // Corrupt push registry AND corrupt/pausing real pause file must not affect device history.
    std::fs::create_dir_all(root.path().join("config")).unwrap();
    std::fs::write(root.path().join("config/push-registry.json"), b"corrupt").unwrap();
    std::fs::write(
        root.path().join("config/push-alert-pause.json"),
        b"corrupt pause",
    )
    .unwrap();

    let (app, transport) = counted(root.path());
    let now_dt = OffsetDateTime::now_utc();
    let now = format_notification_at(now_dt);
    let journal_meta = solstone_core_sol_link::JournalIdentityMeta {
        name: Some("Test Home".to_owned()),
        version: "0.1.0".to_owned(),
    };

    // 1. Corrupt client-descriptions.json falls back cleanly to ledger label (never 503).
    std::fs::write(
        root.path().join("link/client-descriptions.json"),
        b"corrupt",
    )
    .unwrap();
    let (status, created, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": "22222222222222222222222222222201",
            "kind": "mac_update",
            "at": now,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id1 = created["id"].as_str().unwrap().to_owned();
    let (_, detail1, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id1}"),
        Some(localhost()),
        None,
    )
    .await;
    assert!(
        detail1["item"]["title"]
            .as_str()
            .unwrap()
            .contains("Ledger Name")
    );
    assert!(
        detail1["item"]["body"]
            .as_str()
            .unwrap()
            .contains("Ledger Name")
    );
    assert!(
        !detail1["item"]["title"]
            .as_str()
            .unwrap()
            .contains("{ $device_name }")
    );

    // 2. Reported name overrides ledger label.
    std::fs::remove_file(root.path().join("link/client-descriptions.json")).unwrap();
    solstone_core_sol_link::put_self_description(
        root.path(),
        DEVICE_CID_A,
        solstone_core_sol_link::PutSelfDescriptionRequest {
            protocol_version: 1,
            expected_revision: 0,
            reported: Some(solstone_core_sol_link::ReportedDescription {
                name: Some("Reported Studio".to_owned()),
                platform: Some("macos".to_owned()),
                device_type: Some("desktop".to_owned()),
                app_id: Some("solstone-macos".to_owned()),
                app_version: Some("1.0.0".to_owned()),
            }),
        },
        now_dt,
        journal_meta.clone(),
    )
    .expect("put self description");
    let (status, created2, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": "22222222222222222222222222222202",
            "kind": "windows_permission",
            "at": now,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id2 = created2["id"].as_str().unwrap().to_owned();
    let (_, detail2, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id2}"),
        Some(localhost()),
        None,
    )
    .await;
    assert!(
        detail2["item"]["title"]
            .as_str()
            .unwrap()
            .contains("Reported Studio")
    );
    assert!(
        !detail2["item"]["title"]
            .as_str()
            .unwrap()
            .contains("Ledger Name")
    );

    // 3. Owner rename (PATCH /api/clients/{cid}/label -> owner_label) overrides reported.name.
    solstone_core_sol_link::patch_owner_label(
        root.path(),
        DEVICE_CID_A,
        Some("Desk Rig".to_owned()),
        now_dt,
        journal_meta,
    )
    .expect("patch owner label");
    let (status, created3, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": "22222222222222222222222222222203",
            "kind": "windows_stopped",
            "at": now,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id3 = created3["id"].as_str().unwrap().to_owned();
    let (_, detail3, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id3}"),
        Some(localhost()),
        None,
    )
    .await;
    assert!(
        detail3["item"]["title"]
            .as_str()
            .unwrap()
            .contains("Desk Rig")
    );
    assert!(
        !detail3["item"]["title"]
            .as_str()
            .unwrap()
            .contains("Reported Studio")
    );

    // 4. Blank/whitespace-only ledger label even with label_ordinal=2 uses unnamed wording (never "(2)").
    authorize_ledger_device(root.path(), DEVICE_CID_B, "   ");
    let ledger_path = root.path().join("link/authorized_clients.json");
    let mut rows: Vec<Value> =
        serde_json::from_slice(&std::fs::read(&ledger_path).unwrap()).unwrap();
    for row in &mut rows {
        if row["fingerprint"] == DEVICE_CID_B {
            row["device_label"] = json!("   ");
            row["client_label"] = json!("");
            row["label_ordinal"] = json!(2);
        }
    }
    std::fs::write(&ledger_path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let (status, created4, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_B)),
        Some(json!({
            "event_id": "22222222222222222222222222222204",
            "kind": "windows_offline",
            "at": now,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id4 = created4["id"].as_str().unwrap().to_owned();
    let (_, detail4, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id4}"),
        Some(localhost()),
        None,
    )
    .await;
    let title4 = detail4["item"]["title"].as_str().unwrap();
    let body4 = detail4["item"]["body"].as_str().unwrap();
    assert!(!title4.contains("(2)"), "{title4}");
    assert!(!body4.contains("(2)"), "{body4}");
    assert!(!title4.contains("{ $device_name }"));
    assert_eq!(detail4["item"]["target"], Value::Null);

    // 5. Whitespace-only device_label falls back to non-blank client_label (ordinal 1),
    //    and non-blank label with label_ordinal=2 formats "<base> (2)".
    for row in &mut rows {
        if row["fingerprint"] == DEVICE_CID_B {
            row["device_label"] = json!("   ");
            row["client_label"] = json!("Spare Rig");
            row["label_ordinal"] = json!(1);
        }
    }
    std::fs::write(&ledger_path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let (status, created5, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_B)),
        Some(json!({
            "event_id": "22222222222222222222222222222205",
            "kind": "windows_stopped",
            "at": now,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id5 = created5["id"].as_str().unwrap().to_owned();
    let (_, detail5, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id5}"),
        Some(localhost()),
        None,
    )
    .await;
    assert!(
        detail5["item"]["title"]
            .as_str()
            .unwrap()
            .contains("Spare Rig")
    );

    for row in &mut rows {
        if row["fingerprint"] == DEVICE_CID_B {
            row["device_label"] = json!("Office PC");
            row["label_ordinal"] = json!(2);
        }
    }
    std::fs::write(&ledger_path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let (status, created6, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_B)),
        Some(json!({
            "event_id": "22222222222222222222222222222206",
            "kind": "windows_permission",
            "at": now,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id6 = created6["id"].as_str().unwrap().to_owned();
    let (_, detail6, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id6}"),
        Some(localhost()),
        None,
    )
    .await;
    assert!(
        detail6["item"]["title"]
            .as_str()
            .unwrap()
            .contains("Office PC (2)")
    );

    // 6. Valid registered phone push device + valid paused entry in push-alert-pause.json:
    //    device history still returns 200, keeps store.pending empty, and triggers 0 relay posts.
    std::fs::write(
        root.path().join("config/push-registry.json"),
        serde_json::to_vec(&json!({
            "version": 2,
            "devices": [{
                "platform": "ios",
                "cid": DEVICE_CID_A,
                "device_token": "0123456789abcdef0123456789abcdef",
                "bundle_id": "com.solstone.test",
                "environment": "development",
                "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                "registered_at": now,
            }]
        }))
        .unwrap(),
    )
    .unwrap();
    std::fs::write(
        root.path().join("config/push-alert-pause.json"),
        serde_json::to_vec(&json!({
            "version": 1,
            "entries": [{
                "handle": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "fingerprint": DEVICE_CID_A,
                "paused": true
            }]
        }))
        .unwrap(),
    )
    .unwrap();
    let (status, created7, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": "22222222222222222222222222222207",
            "kind": "mac_update",
            "at": now,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(super::valid_hex_id(created7["id"].as_str().unwrap()));

    assert_eq!(transport.posts.load(Ordering::SeqCst), 0);
    let stored = history_json(root.path());
    assert!(stored.get("pending").is_none());
}

#[tokio::test]
async fn device_notification_covers_separation_retry_read_delete_recovery_retention_and_silent_changes()
 {
    let root = journal();
    authorize_ledger_device(root.path(), DEVICE_CID_A, "Work PC");
    authorize_ledger_device(root.path(), DEVICE_CID_B, "Studio Mac");
    let (app, transport) = counted(root.path());
    let now_dt = OffsetDateTime::now_utc();
    let at = format_notification_at(now_dt.saturating_sub(TimeSpan::minutes(10)));
    let rec = format_notification_at(now_dt.saturating_sub(TimeSpan::minutes(2)));
    let rec_later = format_notification_at(now_dt.saturating_sub(TimeSpan::minutes(1)));

    // Seed an unrelated unread notice B that must remain untouched throughout.
    let unrelated_id = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk_low",
            title: "Unrelated notice",
            body: "Stays unread",
            created_at: &at,
            target: Some("/app/settings#storage"),
            state: "active",
            read: false,
            resolved_at: None,
        },
    );
    let (_, before_list, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let generation = before_list["generation"].as_str().unwrap().to_owned();
    let start_rev = before_list["revision"].as_u64().unwrap();
    assert_eq!(before_list["unread_total"], 1);

    // Park a /changes waiter: device write must wake it with alert=false.
    let parked = park_changes(&app, root.path(), &generation, start_rev).await;

    let shared_event = "33333333333333333333333333333301";
    let (status, first, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": shared_event,
            "kind": "windows_offline",
            "at": at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id_a = first["id"].as_str().unwrap().to_owned();

    let (changes_status, changes_body, _) = parked.await.expect("changes returned");
    assert_eq!(changes_status, StatusCode::OK);
    assert_eq!(changes_body["reset"], false);
    assert_eq!(changes_body["items"].as_array().unwrap().len(), 1);
    assert_eq!(changes_body["items"][0]["id"], id_a);
    assert_eq!(changes_body["items"][0]["op"], "upsert");
    assert_eq!(changes_body["items"][0]["alert"], false);
    assert_eq!(changes_body["unread_total"], 2);

    // Device separation: Device B with the SAME event_id creates a distinct row and id.
    let (status, second, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_B)),
        Some(json!({
            "event_id": shared_event,
            "kind": "mac_update",
            "at": at,
            "read": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id_b = second["id"].as_str().unwrap().to_owned();
    assert_ne!(id_a, id_b);

    // Pre-sync read=true starts read with viewed_at=None and does not raise unread_total.
    let (_, detail_b, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id_b}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(detail_b["item"]["state"], "event");
    assert_eq!(detail_b["item"]["read"], true);
    assert_eq!(detail_b["item"]["viewed_at"], Value::Null);
    assert_eq!(detail_b["unread_total"], 2);

    // Retrying Device B with read=false never rolls back read=true and bumps nothing.
    let rev_before_noop = history_json(root.path())["revision"].as_u64().unwrap();
    let (status, retry_b, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_B)),
        Some(json!({
            "event_id": shared_event,
            "kind": "mac_update",
            "at": at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(retry_b["id"], id_b);
    assert_eq!(
        history_json(root.path())["revision"].as_u64().unwrap(),
        rev_before_noop
    );

    // Reusing the same event_id on the same device with a different kind or timestamp returns 409 conflict.
    let (status, conflict_kind, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": shared_event,
            "kind": "windows_stopped",
            "at": at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(conflict_kind["reason_code"], "conflict");
    let (status, conflict_at, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": shared_event,
            "kind": "windows_offline",
            "at": rec,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(conflict_at["reason_code"], "conflict");

    // Ordinary /view and explicit mark-unread on Device A row (attention_revision becomes 3).
    // Also confirm raw CID never appears in health/notifications.json and unrecovered Windows starts as state="event".
    let raw_history =
        std::fs::read_to_string(root.path().join("health/notifications.json")).unwrap();
    assert!(
        !raw_history.contains(DEVICE_CID_A),
        "raw cid must not persist in history"
    );
    assert!(
        !raw_history.contains(DEVICE_CID_B),
        "raw cid must not persist in history"
    );
    let (_, detail_a_before, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id_a}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(detail_a_before["item"]["state"], "event");
    let body_active = detail_a_before["item"]["body"].as_str().unwrap().to_owned();
    let (status, viewed, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{id_a}/view"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "44444444444444444444444444444401",
            "revision": 1,
            "attention_revision": 1,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(viewed["item"]["read"], true);
    let viewed_at = viewed["item"]["viewed_at"].as_str().unwrap().to_owned();
    let (status, unread_again, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{id_a}/read"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "44444444444444444444444444444402",
            "revision": 1,
            "attention_revision": 2,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(unread_again["item"]["read"], false);
    assert_eq!(unread_again["item"]["attention_revision"], 3);

    // Windows recovery updates A silently in place (active -> resolved), preserves explicit journal
    // unread (attention_revision=3) and viewed_at even when request carries read=true, and wakes /changes with cancel alert=false.
    let rev_before_rec = history_json(root.path())["revision"].as_u64().unwrap();
    let parked_rec = park_changes(&app, root.path(), &generation, rev_before_rec).await;
    let (status, rec_resp, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": shared_event,
            "kind": "windows_offline",
            "at": at,
            "read": true,
            "recovered_at": rec,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rec_resp["id"], id_a);
    let (_, rec_changes, _) = parked_rec.await.expect("recovery changes");
    assert_eq!(rec_changes["items"][0]["id"], id_a);
    assert_eq!(rec_changes["items"][0]["op"], "cancel");
    assert_eq!(rec_changes["items"][0]["alert"], false);

    let (_, detail_a_after, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id_a}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(detail_a_after["item"]["state"], "resolved");
    assert_eq!(detail_a_after["item"]["revision"], 2);
    assert_eq!(detail_a_after["item"]["read"], false);
    assert_eq!(detail_a_after["item"]["attention_revision"], 3);
    assert_eq!(detail_a_after["item"]["viewed_at"], viewed_at);
    assert_ne!(
        detail_a_after["item"]["body"].as_str().unwrap(),
        body_active
    );

    // Stale unrecovered retry and duplicate recovery with another timestamp preserve resolved state and first resolved_at.
    let rev_after_rec = history_json(root.path())["revision"].as_u64().unwrap();
    for payload in [
        json!({"event_id": shared_event, "kind": "windows_offline", "at": at, "read": false}),
        json!({"event_id": shared_event, "kind": "windows_offline", "at": at, "read": true, "recovered_at": rec_later}),
    ] {
        let (status, resp, _) = call(
            &app,
            "POST",
            "/api/notifications/device",
            Some(linked_cid(DEVICE_CID_A)),
            Some(payload),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(resp["id"], id_a);
    }
    let stored = history_json(root.path());
    assert_eq!(stored["revision"].as_u64().unwrap(), rev_after_rec);
    let row_a = stored["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == id_a)
        .unwrap();
    assert_eq!(row_a["state"], "resolved");
    assert_eq!(row_a["resolved_at"], rec);

    // Untouched row (attention_revision=1) promotes read=false -> true on retry without inventing viewed_at.
    let promo_event = "33333333333333333333333333333302";
    let (status, p1, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": promo_event,
            "kind": "windows_permission",
            "at": at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let promo_id = p1["id"].as_str().unwrap().to_owned();
    let (status, p2, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": promo_event,
            "kind": "windows_permission",
            "at": at,
            "read": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(p2["id"], promo_id);
    let (_, promo_detail, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{promo_id}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(promo_detail["item"]["read"], true);
    assert_eq!(promo_detail["item"]["viewed_at"], Value::Null);
    assert_eq!(promo_detail["item"]["attention_revision"], 2);

    // Combined pre-sync Windows recovery arrives in a single POST.
    let combined_event = "33333333333333333333333333333303";
    let (status, combined, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": combined_event,
            "kind": "windows_stopped",
            "at": at,
            "read": false,
            "recovered_at": rec,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let combined_id = combined["id"].as_str().unwrap().to_owned();
    let (_, combined_detail, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{combined_id}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(combined_detail["item"]["state"], "resolved");

    // Delete A -> device episode key moves from episodes into bounded retired_episodes,
    // and retrying A returns 410 gone without resurrecting the row.
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/notifications/{id_a}"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "44444444444444444444444444444403",
            "revision": 2,
            "attention_revision": 3,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let after_delete = history_json(root.path());
    assert!(
        !after_delete["episodes"]
            .as_object()
            .unwrap()
            .values()
            .any(|v| v == &id_a),
        "deleted device episode key must be retired from episodes"
    );
    let expected_key_a = super::routes::device_episode_key(DEVICE_CID_A, shared_event);
    assert!(
        after_delete["retired_episodes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|key| key == &expected_key_a),
        "retired device key must move into bounded retired_episodes"
    );
    let (status, gone, cache) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": shared_event,
            "kind": "windows_offline",
            "at": at,
            "read": false,
            "recovered_at": rec,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::GONE);
    assert_eq!(gone["reason_code"], "gone");
    assert_eq!(cache.as_deref(), Some("no-store"));
    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{id_a}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Retention edges:
    // 1. Fresh event older than 90 days (Mac or unrecovered Windows) returns 410 gone without polluting changes.
    let old_at = format_notification_at(now_dt.saturating_sub(TimeSpan::days(95)));
    let rev_before_old = history_json(root.path())["revision"].as_u64().unwrap();
    for (cid, ev, kind) in [
        (
            DEVICE_CID_B,
            "33333333333333333333333333333304",
            "mac_update",
        ),
        (
            DEVICE_CID_A,
            "33333333333333333333333333333305",
            "windows_offline",
        ),
    ] {
        let (status, old_resp, _) = call(
            &app,
            "POST",
            "/api/notifications/device",
            Some(linked_cid(cid)),
            Some(json!({
                "event_id": ev,
                "kind": kind,
                "at": old_at,
                "read": false,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::GONE, "{kind}");
        assert_eq!(old_resp["reason_code"], "gone", "{kind}");
    }
    assert_eq!(
        history_json(root.path())["revision"].as_u64().unwrap(),
        rev_before_old
    );

    // 2. When a live Windows event ages past 90-day retention, retain retires its
    //    device episode key out of episodes into operations and retry returns 410 gone.
    let expiring_event = "33333333333333333333333333333307";
    let (status, exp_created, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": expiring_event,
            "kind": "windows_offline",
            "at": at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let exp_id = exp_created["id"].as_str().unwrap().to_owned();
    let history_path = root.path().join("health/notifications.json");
    let mut aged = history_json(root.path());
    for row in aged["items"].as_array_mut().unwrap() {
        if row["id"] == exp_id {
            row["created_at"] = json!(old_at);
        }
    }
    std::fs::write(&history_path, serde_json::to_vec_pretty(&aged).unwrap()).unwrap();
    let (status, exp_retry, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": expiring_event,
            "kind": "windows_offline",
            "at": old_at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::GONE);
    assert_eq!(exp_retry["reason_code"], "gone");
    let stored_after_exp = history_json(root.path());
    assert!(
        !stored_after_exp["episodes"]
            .as_object()
            .unwrap()
            .values()
            .any(|v| v == &exp_id),
        "expired device episode key must be retired from episodes"
    );
    assert!(
        stored_after_exp["retired_episodes"]
            .as_array()
            .unwrap()
            .len()
            <= super::RETIRED_EPISODE_CAP,
        "retired_episodes tombstone list stays bounded"
    );
    assert!(
        stored_after_exp["operations"].as_array().unwrap().len() <= super::OPERATION_CAP,
        "operations dedup list stays bounded"
    );

    // Unrelated unread notice B stayed untouched throughout, and zero push calls happened.
    let (_, detail_unrelated, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{unrelated_id}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(detail_unrelated["item"]["read"], false);
    assert_eq!(detail_unrelated["item"]["state"], "active");
    assert_eq!(detail_unrelated["item"]["revision"], 1);
    assert_eq!(detail_unrelated["item"]["attention_revision"], 1);
    assert_eq!(transport.posts.load(Ordering::SeqCst), 0);
    assert!(stored_after_exp.get("pending").is_none());

    // Corrupt health/notifications.json returns 503 notifications_unavailable and stays untouched.
    std::fs::write(&history_path, b"{corrupt").unwrap();
    let before_corrupt = std::fs::read(&history_path).unwrap();
    let (status, body, cache) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": "33333333333333333333333333333306",
            "kind": "windows_stopped",
            "at": at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "notifications_unavailable");
    assert_eq!(cache.as_deref(), Some("no-store"));
    assert_eq!(std::fs::read(&history_path).unwrap(), before_corrupt);
}

#[tokio::test]
async fn read_only_endpoints_leave_fresh_and_read_only_journals_untouched() {
    let root = journal();
    let app = api_router(root.path(), PORTAL_URL);

    // Brand-new journal with neither health/ nor config/ present.
    let (status, first_list, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::OK);
    let generation = first_list["generation"].as_str().unwrap().to_owned();
    assert_eq!(first_list["revision"], 0);

    let (status, second_list, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(second_list["generation"], generation);

    let (status, detail, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/{}", "1".repeat(32)),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(detail["reason_code"], "not_found");

    let (status, changes, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since=0&wait=0&live=1"),
        Some(linked()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changes["reset"], false);
    assert_eq!(changes["generation"], generation);

    let (status, paired, _) = call(
        &app,
        "GET",
        "/api/push/paired-alerts",
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(paired["items"].as_array().unwrap().is_empty());

    assert!(
        super::current_describe_episodes(root.path())
            .unwrap()
            .is_empty()
    );
    assert!(!super::has_target(root.path(), "/app/settings"));
    assert!(!root.path().join("health").exists());
    assert!(!root.path().join("config").exists());

    // Seed one fresh unread notice and append one expired (>90d) notice directly
    // to notifications.json (so retain() does not evict it before the read-only checks).
    let seeded = journal();
    let now = OffsetDateTime::now_utc();
    let old_at = format_notification_at(now.saturating_sub(TimeSpan::days(95)));
    let fresh_at = format_notification_at(now.saturating_sub(TimeSpan::minutes(1)));
    let fresh_id = testing_insert(
        seeded.path(),
        TestingRow {
            kind: "disk",
            title: "fresh row",
            body: "now",
            target: Some("/app/fresh"),
            state: "active",
            created_at: &fresh_at,
            resolved_at: None,
            read: false,
        },
    );
    let expired_id = "e".repeat(32);
    let mut seeded_doc = history_json(seeded.path());
    seeded_doc["items"].as_array_mut().unwrap().push(json!({
        "id": expired_id,
        "kind": "disk",
        "title": "expired row",
        "body": "old",
        "created_at": old_at,
        "target": "/app/expired",
        "state": "event",
        "read": false,
        "viewed_at": null,
        "revision": 1,
        "attention_revision": 1
    }));
    std::fs::write(
        seeded.path().join("health/notifications.json"),
        serde_json::to_vec_pretty(&seeded_doc).unwrap(),
    )
    .unwrap();
    assert_eq!(
        history_json(seeded.path())["items"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "both fresh and expired items must be on disk before read-only checks"
    );
    let seeded_gen = history_json(seeded.path())["generation"]
        .as_str()
        .unwrap()
        .to_owned();
    let before_bytes = history_bytes(seeded.path());

    #[cfg(unix)]
    struct RestorePerms(Vec<std::path::PathBuf>);
    #[cfg(unix)]
    impl Drop for RestorePerms {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            for dir in &self.0 {
                let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755));
            }
        }
    }
    #[cfg(unix)]
    let _guard = {
        use std::os::unix::fs::PermissionsExt;
        let health_dir = seeded.path().join("health");
        std::fs::set_permissions(&health_dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        std::fs::set_permissions(seeded.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
        RestorePerms(vec![seeded.path().to_path_buf(), health_dir])
    };

    let seeded_app = api_router(seeded.path(), PORTAL_URL);
    let (status, listed, _) = call(
        &seeded_app,
        "GET",
        "/api/notifications",
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["unread_total"], 1);
    let ids: Vec<&str> = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, vec![fresh_id.as_str()]);

    let (status, _, _) = call(
        &seeded_app,
        "GET",
        &format!("/api/notifications/{expired_id}"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!super::has_target(seeded.path(), "/app/expired"));
    assert!(super::has_target(seeded.path(), "/app/fresh"));

    // LinkedDevice caller on wait=0&live=1&since=0 receives alert:true even when
    // config/ does not exist and the journal root is read-only.
    let (status, live_changes, _) = call(
        &seeded_app,
        "GET",
        &format!("/api/notifications/changes?generation={seeded_gen}&since=0&wait=0&live=1"),
        Some(linked()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let fresh_change = live_changes["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == fresh_id)
        .expect("fresh change");
    assert_eq!(fresh_change["alert"], true);
    assert_eq!(history_bytes(seeded.path()), before_bytes);
}

#[tokio::test]
async fn live_changes_contract_since_freshness_window_and_validation() {
    let root = journal();
    let app = api_router(root.path(), PORTAL_URL);
    let now = OffsetDateTime::now_utc();

    // First alert on a fresh journal (since=0) must alert under wait=0&live=1 and wait>0.
    let (_, initial, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let generation = initial["generation"].as_str().unwrap().to_owned();
    assert_eq!(
        raise_with_transport(
            root.path(),
            PORTAL_URL,
            "disk_low:first",
            &text("first", "body", "/app/settings"),
            now.saturating_sub(TimeSpan::minutes(4)),
            &QuietRelay,
        ),
        Transition::Raised
    );
    let first_id = history_json(root.path())["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();

    // Invalid live parameter fails closed with 400 + Cache-Control: no-store.
    let (status, bad_live, cache) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since=0&wait=0&live=2"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_live["reason_code"], "request_invalid");
    assert_eq!(cache.as_deref(), Some("no-store"));

    // wait=0 without live=1 forces alert: false.
    let (_, plain_catchup, _) = call(
        &app,
        "GET",
        &format!("/api/notifications/changes?generation={generation}&since=0&wait=0"),
        Some(localhost()),
        None,
    )
    .await;
    assert_eq!(plain_catchup["items"][0]["alert"], false);

    // Omitted since forces alert: false on BOTH wait=0&live=1 and wait=25.
    for uri in [
        format!("/api/notifications/changes?generation={generation}&wait=0&live=1"),
        format!("/api/notifications/changes?generation={generation}&wait=25"),
    ] {
        let (status, feed, _) = call(&app, "GET", &uri, Some(localhost()), None).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert_eq!(feed["items"][0]["id"], first_id, "{uri}");
        assert_eq!(feed["items"][0]["alert"], false, "{uri}");
    }

    // Explicit since=0 with fresh committed_at (now - 4m) preserves alert: true on both
    // wait=0&live=1 and immediate wait=25 turnaround.
    for uri in [
        format!("/api/notifications/changes?generation={generation}&since=0&wait=0&live=1"),
        format!("/api/notifications/changes?generation={generation}&since=0&wait=25"),
    ] {
        let (status, feed, _) = call(&app, "GET", &uri, Some(localhost()), None).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert_eq!(feed["items"][0]["id"], first_id, "{uri}");
        assert_eq!(feed["items"][0]["alert"], true, "{uri}");
    }

    // Add a second alert (since=1 > 0) and test stale (-6m), future-skewed (+2m),
    // and pre-upgrade missing committed_at -> all must return alert: false.
    let stale_cases = [
        ("stale_6m", Some(stamp(now, -6))),
        ("future_2m", Some(stamp(now, 2))),
        ("missing_committed_at", None),
    ];
    for (label, committed_at) in stale_cases {
        let mut stored = history_json(root.path());
        let last = stored["changes"]
            .as_array_mut()
            .unwrap()
            .last_mut()
            .unwrap();
        match committed_at {
            Some(ts) => last["committed_at"] = json!(ts),
            None => {
                last.as_object_mut().unwrap().remove("committed_at");
            }
        }
        std::fs::write(
            root.path().join("health/notifications.json"),
            serde_json::to_vec_pretty(&stored).unwrap(),
        )
        .unwrap();
        for uri in [
            format!("/api/notifications/changes?generation={generation}&since=0&wait=0&live=1"),
            format!("/api/notifications/changes?generation={generation}&since=0&wait=25"),
        ] {
            let (status, feed, _) = call(&app, "GET", &uri, Some(localhost()), None).await;
            assert_eq!(status, StatusCode::OK, "{label} {uri}");
            assert_eq!(feed["items"][0]["alert"], false, "{label} {uri}");
        }
    }
}

#[tokio::test]
async fn slot_canonical_keys_missing_generation_adoption_and_listener_drop() {
    let root = journal();
    let app = api_router(root.path(), PORTAL_URL);

    // First GET creates no file and caches a stable missing_generation.
    let (_, initial, _) = call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    let generation = initial["generation"].as_str().unwrap().to_owned();
    assert!(!root.path().join("health/notifications.json").exists());

    // A failed write (404 on missing file) must NOT discard missing_generation.
    let (status, _, _) = call(
        &app,
        "POST",
        &format!("/api/notifications/{}/view", "a".repeat(32)),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": "b".repeat(32),
            "revision": 1,
            "attention_revision": 1,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!root.path().join("health/notifications.json").exists());
    let (_, still_missing, _) =
        call(&app, "GET", "/api/notifications", Some(localhost()), None).await;
    assert_eq!(still_missing["generation"], generation);

    // Listener drop must decrement count cleanly back to zero after arming.
    {
        let mut waiter = super::notifications_changed(root.path());
        assert!(
            tokio::time::timeout(Duration::from_millis(10), &mut waiter)
                .await
                .is_err()
        );
        assert_eq!(notification_listener_count(root.path()), 1);
        drop(waiter);
    }
    assert_eq!(notification_listener_count(root.path()), 0);

    // Symlinked path on Unix shares the same Slot and claim keys as canonical path.
    #[cfg(unix)]
    let alias_path = {
        let parent = temp_journal();
        let link = parent.path().join("journal-link");
        std::os::unix::fs::symlink(root.path(), &link).unwrap();
        let _claim_canonical = super::try_claim_weekly(root.path(), "20260809").expect("claim");
        assert!(super::try_claim_weekly(&link, "20260809").is_none());
        let _occ_canonical = super::try_claim_occurrence(root.path(), "id-1").expect("occ");
        assert!(super::try_claim_occurrence(&link, "id-1").is_none());
        (parent, link)
    };

    // Parked wait on missing file adopts missing_generation on first real write
    // and wakes with reset:false, alert:true (even when woken via symlink alias).
    let waiting = park_changes(&app, root.path(), &generation, 0).await;
    assert_eq!(notification_listener_count(root.path()), 1);
    #[cfg(unix)]
    let write_root: &std::path::Path = &alias_path.1;
    #[cfg(not(unix))]
    let write_root: &std::path::Path = root.path();

    assert_eq!(
        raise_with_transport(
            write_root,
            PORTAL_URL,
            "disk_low:first",
            &text("adopted", "body", "/app/settings"),
            OffsetDateTime::now_utc(),
            &QuietRelay,
        ),
        Transition::Raised
    );
    let (status, changed, _) = waiting.await.expect("woken");
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["reset"], false);
    assert_eq!(changed["generation"], generation);
    assert_eq!(changed["items"][0]["alert"], true);
    assert_eq!(notification_listener_count(root.path()), 0);

    // Concurrent writers serialized by notifications.lock publish into SlotState
    // in exact lock order without regressing revision.
    let writer_barrier = Arc::new(Barrier::new(2));
    let mut handles = Vec::new();
    for idx in 0..2 {
        let dir = root.path().to_path_buf();
        let barrier = Arc::clone(&writer_barrier);
        handles.push(std::thread::spawn(move || {
            barrier.wait();
            raise_with_transport(
                &dir,
                PORTAL_URL,
                &format!("disk_low:concurrent-{idx}"),
                &text("concurrent", "body", "/app/settings"),
                OffsetDateTime::now_utc(),
                &QuietRelay,
            )
        }));
    }
    for handle in handles {
        assert_eq!(handle.join().unwrap(), Transition::Raised);
    }
    let disk_rev = history_json(root.path())["revision"].as_u64().unwrap();
    let slot = super::slot::slot_for(root.path());
    let slot_state = slot.state.lock().unwrap();
    assert_eq!(slot_state.revision, disk_rev);
    assert_eq!(
        slot_state.published_generation.as_deref(),
        Some(generation.as_str())
    );
}

#[tokio::test]
async fn cold_slot_pending_noop_and_replay_do_not_wake_or_rewrite() {
    // Prepare a pre-existing revision > 0 history file BEFORE initializing any Slot
    // for a brand-new directory path (copying bytes to a fresh temp dir guarantees a cold Slot).
    let seed = journal();
    let now = OffsetDateTime::now_utc();
    let old_at = format_notification_at(now.saturating_sub(TimeSpan::days(95)));
    let fresh_at = format_notification_at(now.saturating_sub(TimeSpan::minutes(1)));
    let id_live = testing_insert(
        seed.path(),
        TestingRow {
            kind: "disk",
            title: "live",
            body: "body",
            target: Some("/app/settings"),
            state: "active",
            created_at: &fresh_at,
            resolved_at: None,
            read: false,
        },
    );
    let _id_expired = testing_insert(
        seed.path(),
        TestingRow {
            kind: "disk",
            title: "expired",
            body: "body",
            target: None,
            state: "event",
            created_at: &old_at,
            resolved_at: None,
            read: false,
        },
    );
    super::testing_push_pending(
        seed.path(),
        &id_live,
        super::TestPending {
            hashes: vec!["h1".to_owned()],
            starts: 0,
            recorded: false,
            due: format_notification_at(now),
            occurrence_end: None,
            week: None,
        },
        now,
    );
    let seed_json = history_json(seed.path());
    let generation = seed_json["generation"].as_str().unwrap().to_owned();

    // Copy to a fresh cold directory so its Slot has published_generation == None.
    let cold = journal();
    std::fs::create_dir_all(cold.path().join("health")).unwrap();
    std::fs::write(
        cold.path().join("health/notifications.json"),
        history_bytes(seed.path()),
    )
    .unwrap();

    // 1. Cold-Slot pending-only commit (begin_send -> finish_send) must NOT wake waiter.
    let mut waiter = super::notifications_changed(cold.path());
    let handoff = super::begin_send(cold.path(), &id_live, now);
    assert!(matches!(handoff, super::Handoff::Send { .. }));
    let _ = super::finish_send(cold.path(), &id_live, 1, Vec::new(), None, now);
    assert!(
        tokio::time::timeout(Duration::from_millis(40), &mut waiter)
            .await
            .is_err(),
        "pending-only commit on cold Slot must not wake NotificationChanged"
    );
    drop(waiter);

    // 2. Fresh-operation_id no-op Read (already read=true) on a cold Slot must NOT wake waiter.
    let cold2 = journal();
    std::fs::create_dir_all(cold2.path().join("health")).unwrap();
    let mut no_pending = history_json(seed.path());
    no_pending["pending"] = json!([]);
    // Remove expired row so no-op Read doesn't trigger retention compaction, and mark
    // id_live already read so Read{read: true} is a no-op with a fresh operation_id.
    no_pending["items"]
        .as_array_mut()
        .unwrap()
        .retain(|row| row["id"] == id_live);
    no_pending["items"][0]["read"] = json!(true);
    let op_id = "c".repeat(32);
    std::fs::write(
        cold2.path().join("health/notifications.json"),
        serde_json::to_vec_pretty(&no_pending).unwrap(),
    )
    .unwrap();
    let app2 = api_router(cold2.path(), PORTAL_URL);
    let mut waiter2 = super::notifications_changed(cold2.path());
    let (status, _, _) = call(
        &app2,
        "POST",
        &format!("/api/notifications/{id_live}/read"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": op_id,
            "revision": 1,
            "attention_revision": 1,
            "read": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        tokio::time::timeout(Duration::from_millis(40), &mut waiter2)
            .await
            .is_err(),
        "no-op Read on cold Slot must not wake NotificationChanged"
    );
    drop(waiter2);

    // 3. Idempotent operation_id replay with an >90d expired item on disk must return 200 OK
    //    without changing on-disk bytes, revision, or waking NotificationChanged.
    let replay_dir = journal();
    std::fs::create_dir_all(replay_dir.path().join("health")).unwrap();
    let mut with_op = history_json(seed.path());
    with_op["operations"] = json!([op_id]);
    let expired_replay_id = "f".repeat(32);
    with_op["items"].as_array_mut().unwrap().push(json!({
        "id": expired_replay_id,
        "kind": "disk",
        "title": "expired on disk",
        "body": "must stay untouched on replay",
        "created_at": old_at,
        "target": null,
        "state": "event",
        "read": false,
        "viewed_at": null,
        "revision": 1,
        "attention_revision": 1
    }));
    let replay_bytes = serde_json::to_vec_pretty(&with_op).unwrap();
    let expected_rev = with_op["revision"].as_u64().unwrap();
    std::fs::write(
        replay_dir.path().join("health/notifications.json"),
        &replay_bytes,
    )
    .unwrap();
    assert_eq!(
        history_json(replay_dir.path())["items"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "expired item must be present on disk before replay"
    );
    let replay_app = api_router(replay_dir.path(), PORTAL_URL);
    let mut replay_waiter = super::notifications_changed(replay_dir.path());
    let (status, body, _) = call(
        &replay_app,
        "POST",
        &format!("/api/notifications/{id_live}/read"),
        Some(localhost()),
        Some(json!({
            "protocol_version": 1,
            "generation": generation,
            "operation_id": op_id,
            "revision": 999,
            "attention_revision": 999,
            "read": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["revision"], expected_rev);
    assert_eq!(history_bytes(replay_dir.path()), replay_bytes);
    assert_eq!(
        history_json(replay_dir.path())["items"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "expired item must remain on disk after idempotent replay"
    );
    assert!(
        tokio::time::timeout(Duration::from_millis(40), &mut replay_waiter)
            .await
            .is_err(),
        "idempotent replay must not wake NotificationChanged"
    );
}

#[test]
fn sync_external_change_bails_on_concurrent_slot_advance() {
    let root = journal();
    let gen_old = "1".repeat(32);
    let gen_new = "2".repeat(32);

    // First publish G1@1 into the slot.
    let _ = super::slot::publish_commit(root.path(), false, &gen_old, 0, &gen_old, 1);
    let mut attempt = 0usize;
    super::slot::sync_external_change_with(root.path(), || {
        attempt += 1;
        if attempt == 1 {
            // Simulate another writer publishing G2@5 while this read was in flight.
            let _ = super::slot::publish_commit(root.path(), true, &gen_old, 1, &gen_new, 5);
            // Return stale G1@1 snapshot from before the concurrent publish.
            let mut stale = super::Store::fresh_with_generation(gen_old.clone());
            stale.revision = 1;
            Ok(super::ReadStore {
                store: stale,
                existed: true,
            })
        } else {
            // Retry observes current G2@5 and stops without advancing stamp again.
            let mut fresh = super::Store::fresh_with_generation(gen_new.clone());
            fresh.revision = 5;
            Ok(super::ReadStore {
                store: fresh,
                existed: true,
            })
        }
    });
    assert_eq!(attempt, 2);
    let slot = super::slot::slot_for(root.path());
    let state = slot.state.lock().unwrap();
    assert_eq!(
        state.published_generation.as_deref(),
        Some(gen_new.as_str())
    );
    assert_eq!(state.revision, 5);
}

#[test]
fn remember_raise_event_skips_owner_notices_and_stateful_rolls_back_on_persist_error() {
    let now = OffsetDateTime::now_utc();
    let event_text = NoticeText {
        title: "New device access".to_owned(),
        body: "Connected".to_owned(),
        open: Some("/app/network".to_owned()),
        history_target: Some("/app/network?highlight=1".to_owned()),
        record_as_event: true,
    };

    // 1. record_as_event == true does not write owner-notices.json.
    let ev_root = journal();
    assert!(matches!(
        super::remember_raise(ev_root.path(), "access:ev1", &event_text, now, None),
        super::RaiseMemory::Fresh { .. }
    ));
    assert!(!ev_root.path().join("health/owner-notices.json").exists());

    // 2. record_as_event == true fails closed (Unavailable) when owner-notices.json is unreadable.
    let corrupt_root = journal();
    std::fs::create_dir_all(corrupt_root.path().join("health/owner-notices.json")).unwrap();
    assert!(matches!(
        super::remember_raise(corrupt_root.path(), "access:ev2", &event_text, now, None),
        super::RaiseMemory::Unavailable
    ));
    assert!(
        !corrupt_root
            .path()
            .join("health/notifications.json")
            .exists()
    );

    // 3. Stateful remember_raise returns Unavailable without invoking commit or writing
    //    notifications.json when activate_episode fails after episode_contains succeeds.
    let activate_fail_root = journal();
    let commit_called = std::sync::atomic::AtomicBool::new(false);
    assert!(matches!(
        super::episodes::remember_raise_with(
            activate_fail_root.path(),
            "disk_low:activate_fail",
            &text("Disk low", "Free space", "/app/settings"),
            now,
            None,
            |_, _, _| None,
            |_, _| {
                commit_called.store(true, Ordering::SeqCst);
                Ok(())
            },
        ),
        super::RaiseMemory::Unavailable
    ));
    assert!(!commit_called.load(Ordering::SeqCst));
    assert!(
        !activate_fail_root
            .path()
            .join("health/notifications.json")
            .exists()
    );

    // 4. Stateful remember_raise rolls back owner-notices.json::active if persist() fails
    //    after activate_episode() has succeeded.
    let rollback_root = journal();
    assert!(matches!(
        super::episodes::remember_raise_with(
            rollback_root.path(),
            "disk_low:rollback",
            &text("Disk low", "Free space", "/app/settings"),
            now,
            None,
            crate::owner_notice::activate_episode,
            |_, _| Err(()),
        ),
        super::RaiseMemory::Unavailable
    ));
    let after_owner: Value = serde_json::from_slice(
        &std::fs::read(rollback_root.path().join("health/owner-notices.json")).unwrap(),
    )
    .unwrap();
    assert!(after_owner["active"].as_object().unwrap().is_empty());
    assert!(
        !rollback_root
            .path()
            .join("health/notifications.json")
            .exists()
    );
}

#[tokio::test]
async fn retired_episodes_cap_survives_operations_churn_and_reads_legacy_tombstones() {
    let root = journal();
    authorize_ledger_device(root.path(), DEVICE_CID_A, "Work PC");
    let app = api_router(root.path(), PORTAL_URL);
    let now = OffsetDateTime::now_utc();
    let at = format_notification_at(now.saturating_sub(TimeSpan::minutes(5)));

    // 1. Direct unit check of retired_episodes cap at 512.
    let mut capped_store = super::Store::fresh_with_generation("a".repeat(32));
    for i in 0..(super::RETIRED_EPISODE_CAP + 40) {
        super::retire_episode(&mut capped_store, &format!("device:key-{i:04}"));
    }
    assert_eq!(
        capped_store.retired_episodes.len(),
        super::RETIRED_EPISODE_CAP
    );
    assert_eq!(
        capped_store.retired_episodes.first().map(String::as_str),
        Some("device:key-0040")
    );

    // 2. Delete a device notice, churn 260 operations (> OPERATION_CAP = 256), and confirm
    //    retrying the deleted device event still returns 410 Gone (never resurrected).
    let event_a = "55555555555555555555555555555501";
    let (status, created, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": event_a,
            "kind": "windows_offline",
            "at": at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id_a = created["id"].as_str().unwrap().to_owned();
    assert!(super::testing_delete(root.path(), &id_a, now));

    // Churn > 256 operation_ids into store.operations via a separate live item.
    let keeper_id = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk",
            title: "keeper",
            body: "body",
            target: None,
            state: "active",
            created_at: &at,
            resolved_at: None,
            read: false,
        },
    );
    let mut stored = history_json(root.path());
    let ops = stored["operations"].as_array_mut().unwrap();
    ops.clear();
    for i in 0..270u64 {
        ops.push(json!(format!("{i:032x}")));
    }
    std::fs::write(
        root.path().join("health/notifications.json"),
        serde_json::to_vec_pretty(&stored).unwrap(),
    )
    .unwrap();
    let _ = keeper_id;

    let (status, gone, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": event_a,
            "kind": "windows_offline",
            "at": at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::GONE);
    assert_eq!(gone["reason_code"], "gone");

    // 3. Pre-upgrade JSON fixture with legacy device tombstone in `operations` (no `retired_episodes`)
    //    must still return 410 Gone.
    let legacy_event = "55555555555555555555555555555502";
    let legacy_key = super::routes::device_episode_key(DEVICE_CID_A, legacy_event);
    let legacy_json = json!({
        "version": 1,
        "generation": "7".repeat(32),
        "revision": 2,
        "changes_floor": 0,
        "changes": [],
        "items": [],
        "episodes": {},
        "operations": [legacy_key],
    });
    std::fs::write(
        root.path().join("health/notifications.json"),
        serde_json::to_vec_pretty(&legacy_json).unwrap(),
    )
    .unwrap();
    let (status, legacy_gone, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": legacy_event,
            "kind": "windows_offline",
            "at": at,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::GONE);
    assert_eq!(legacy_gone["reason_code"], "gone");
}

#[tokio::test]
async fn device_notice_enforces_five_minute_future_timestamp_bound() {
    let root = journal();
    authorize_ledger_device(root.path(), DEVICE_CID_A, "Work PC");
    let app = api_router(root.path(), PORTAL_URL);
    let now = OffsetDateTime::now_utc();
    let ok_at = stamp(now, 4);
    let ok_rec = stamp(now, 4);
    let bad_future = stamp(now, 6);

    // +4m for both at and recovered_at succeeds.
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": "66666666666666666666666666666601",
            "kind": "windows_offline",
            "at": ok_at,
            "recovered_at": ok_rec,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // +6m on `at` -> 400 request_invalid.
    let (status, body, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": "66666666666666666666666666666602",
            "kind": "windows_offline",
            "at": bad_future,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "request_invalid");

    // +6m on `recovered_at` -> 400 request_invalid.
    let (status, body, _) = call(
        &app,
        "POST",
        "/api/notifications/device",
        Some(linked_cid(DEVICE_CID_A)),
        Some(json!({
            "event_id": "66666666666666666666666666666603",
            "kind": "windows_offline",
            "at": stamp(now, -1),
            "recovered_at": bad_future,
            "read": false,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "request_invalid");
}
