use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use tempfile::TempDir;
use time::OffsetDateTime;
use tower::ServiceExt;

use super::install_before_post;
use crate::envelope::format_notification_at;
use crate::history::{
    TestPending, TestingRow, testing_delete, testing_insert, testing_mark_read,
    testing_mark_unread, testing_push_pending, testing_set_state,
};
use crate::owner_notice::{NoticeText, Transition, clear_with_transport, raise_with_transport};
use crate::relay::{RelayFault, RelayReply, RelayTransport};
use crate::router::{
    DeliveryProbe, RecipientSnapshot, install_delivery_probe, reason_is_transient,
    recipient_snapshot,
};
use crate::weekly::{
    OnceState, WeeklyHeadsUpRecord, next_due, observe_with_transport, poll_with_transport,
};

fn journal() -> TempDir {
    let root = TempDir::new_in("/var/tmp").expect("journal");
    fs::create_dir_all(root.path().join("config")).unwrap();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Phoenix"}}"#,
    )
    .unwrap();
    root
}

fn utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> OffsetDateTime {
    let date =
        time::Date::from_calendar_date(year, time::Month::try_from(month).unwrap(), day).unwrap();
    OffsetDateTime::new_utc(date, time::Time::from_hms(hour, minute, second).unwrap())
}

fn stamp(now: OffsetDateTime, minutes: i64) -> String {
    format_notification_at(now.checked_add(time::Duration::minutes(minutes)).unwrap())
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

fn write_ios(root: &Path, cid: &str, token: &str) {
    let ca_dir = root.join("link/ca");
    fs::create_dir_all(&ca_dir).unwrap();
    if !ca_dir.join("cert.pem").exists() {
        let ca = solstone_core_sol_link::ca::generate_ca().expect("ca");
        let spki_der = ca.spki_der().to_vec();
        let instance_id = solstone_core_sol_link::ca::jid_from_spki(&spki_der).expect("jid");
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            root.join("link/state.json"),
            format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
        )
        .unwrap();
    }
    let mut ledger = solstone_core_sol_link::ledger::AuthorizationLedger::new(root);
    let _ = ledger.add(solstone_core_sol_link::ledger::ClientEntry::new(
        cid,
        "Test Device",
        "2026-08-01T00:00:00Z",
        "inst-1",
        solstone_core_sol_link::ledger::ClientRole::Roleless,
    ));
    let path = root.join("config/push-registry.json");
    let mut reg = if path.exists() {
        serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap()
    } else {
        json!({"version": 2, "devices": []})
    };
    reg["devices"].as_array_mut().unwrap().push(json!({
        "platform": "ios",
        "cid": cid,
        "device_token": token,
        "bundle_id": "com.solstone.test",
        "environment": "development",
        "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
        "registered_at": "2026-08-10T12:00:00Z"
    }));
    fs::write(path, serde_json::to_string(&reg).unwrap()).unwrap();
}

fn selected(root: &Path) -> Vec<String> {
    match recipient_snapshot(root) {
        RecipientSnapshot::Selected(hashes) => hashes,
        other => panic!("expected a device snapshot, got {other:?}"),
    }
}

fn history(root: &Path) -> Value {
    let path = root.join("health/notifications.json");
    if !path.exists() {
        return Value::Null;
    }
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn pending_len(root: &Path) -> usize {
    history(root)["pending"]
        .as_array()
        .map(|rows| rows.len())
        .unwrap_or(0)
}

fn item_count(root: &Path) -> usize {
    history(root)["items"]
        .as_array()
        .map(|rows| rows.len())
        .unwrap_or(0)
}

fn arm(root: &Path, now: OffsetDateTime, pending: TestPending) -> String {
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

fn week_file(root: &Path, day: &str) {
    let dir = root.join("reflections/weekly");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join(format!("{day}.json")),
        r#"{"memories":[{"id":"mem-0"}]}"#,
    )
    .unwrap();
}

fn write_week_row(root: &Path, day: &str, due: &str, state: OnceState, reselect: bool) {
    fs::create_dir_all(root.join("health/weekly-heads-up")).unwrap();
    let record = WeeklyHeadsUpRecord {
        version: 1,
        week: day.to_owned(),
        state,
        due: due.to_owned(),
        reselect,
        failed: Vec::new(),
    };
    fs::write(
        root.join(format!("health/weekly-heads-up/{day}.json")),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
}

fn week_record(root: &Path, day: &str) -> WeeklyHeadsUpRecord {
    serde_json::from_slice(
        &fs::read(root.join(format!("health/weekly-heads-up/{day}.json"))).unwrap(),
    )
    .unwrap()
}

enum Kind {
    Sent,
    DispatchTimeout,
    DispatchStatus(u16),
    EnrollStatus(u16),
    Mixed,
    FirstTimeoutThenSent,
}

struct Relay {
    journal: PathBuf,
    posts: AtomicUsize,
    dispatches: Mutex<Vec<Vec<String>>>,
    history_at_dispatch: Mutex<Vec<Vec<u8>>>,
    week_at_dispatch: Mutex<Vec<Option<Vec<u8>>>>,
    kind: Kind,
    week_day: String,
}

impl Relay {
    fn new(journal: &Path, kind: Kind) -> Self {
        Self {
            journal: journal.to_path_buf(),
            posts: AtomicUsize::new(0),
            dispatches: Mutex::new(Vec::new()),
            history_at_dispatch: Mutex::new(Vec::new()),
            week_at_dispatch: Mutex::new(Vec::new()),
            kind,
            week_day: "20260809".to_owned(),
        }
    }

    fn capture(&self) {
        let history = fs::read(self.journal.join("health/notifications.json")).unwrap_or_default();
        self.history_at_dispatch.lock().unwrap().push(history);
        let week = self
            .journal
            .join(format!("health/weekly-heads-up/{}.json", self.week_day));
        let bytes = week.exists().then(|| fs::read(week).unwrap());
        self.week_at_dispatch.lock().unwrap().push(bytes);
    }
}

impl RelayTransport for Relay {
    fn post_json(
        &self,
        url: &str,
        body: &[u8],
        _bearer: Option<&str>,
    ) -> Result<RelayReply, RelayFault> {
        self.posts.fetch_add(1, Ordering::SeqCst);
        if url.ends_with("/relay-token") {
            if let Kind::EnrollStatus(status) = self.kind {
                return Ok(RelayReply {
                    status,
                    body: b"{}".to_vec(),
                });
            }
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
        self.capture();
        let parsed: Value = serde_json::from_slice(body).unwrap();
        let tokens: Vec<String> = parsed["devices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|device| device["token"].as_str().unwrap().to_owned())
            .collect();
        let attempt = self.dispatches.lock().unwrap().len();
        self.dispatches.lock().unwrap().push(tokens.clone());
        match self.kind {
            Kind::DispatchTimeout => Err(RelayFault::Timeout),
            Kind::FirstTimeoutThenSent if attempt == 0 => Err(RelayFault::Timeout),
            Kind::DispatchStatus(status) => Ok(RelayReply {
                status,
                body: b"{}".to_vec(),
            }),
            Kind::Mixed => {
                let results: Vec<Value> = tokens
                    .iter()
                    .enumerate()
                    .map(|(index, token)| {
                        if index == 0 {
                            json!({"token": token, "outcome": "failed", "reason": "relay_timeout"})
                        } else {
                            json!({"token": token, "outcome": "failed", "reason": "Unregistered"})
                        }
                    })
                    .collect();
                Ok(RelayReply {
                    status: 200,
                    body: serde_json::to_vec(&json!({"results": results})).unwrap(),
                })
            }
            Kind::Sent | Kind::FirstTimeoutThenSent | Kind::EnrollStatus(_) => {
                let results: Vec<Value> = tokens
                    .iter()
                    .map(|token| json!({"token": token, "outcome": "sent"}))
                    .collect();
                Ok(RelayReply {
                    status: 200,
                    body: serde_json::to_vec(&json!({"results": results})).unwrap(),
                })
            }
        }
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

fn raise(root: &Path, key: &str, now: OffsetDateTime, relay: &Relay) -> Transition {
    raise_with_transport(
        root,
        "https://portal.test",
        key,
        &notice("started"),
        now,
        relay,
    )
}

fn clear(
    root: &Path,
    key: &str,
    text: Option<&str>,
    now: OffsetDateTime,
    relay: &Relay,
) -> Transition {
    let owned = text.map(notice);
    clear_with_transport(root, "https://portal.test", key, owned.as_ref(), now, relay)
}

const CID: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const CID_2: &str = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const TOKEN: &str = "0123456789abcdef";
const TOKEN_2: &str = "fedcba9876543210";

#[test]
fn transient_reasons_are_only_the_allowlist() {
    for reason in [
        "relay_timeout",
        "relay_unreachable",
        "endpoint_timeout",
        "endpoint_unreachable",
        "relay_response_unverifiable",
        "relay_rejected_408",
        "relay_rejected_429",
        "relay_rejected_500",
        "relay_rejected_599",
        "endpoint_rejected_408",
        "endpoint_rejected_429",
        "endpoint_rejected_500",
        "endpoint_rejected_599",
    ] {
        assert!(reason_is_transient(reason), "{reason}");
    }
    for reason in [
        "sent",
        "revoked",
        "Unregistered",
        "encrypt_failed",
        "unspecified",
        "relay_enrollment_rejected",
        "relay_refused",
        "identity_unavailable",
        "vapid_key_unavailable",
        "endpoint_invalid",
        "endpoint_rejected_400",
        "relay_rejected_400",
        "relay_rejected_404",
        "relay_rejected_200",
        "relay_rejected_600",
    ] {
        assert!(!reason_is_transient(reason), "{reason}");
    }
}

#[test]
fn owner_raise_sends_once_and_a_later_poll_is_quiet() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    let relay = Relay::new(root.path(), Kind::Sent);
    let probe = Arc::new(DeliveryProbe::default());
    install_delivery_probe(Some(probe.clone()));
    let committed = Arc::new(Mutex::new(None));
    let committed_hook = committed.clone();
    let probe_hook = probe.clone();
    install_before_post(Some(Box::new(move |journal| {
        assert_eq!(probe_hook.calls.load(Ordering::SeqCst), 0);
        let stored = history(journal);
        *committed_hook.lock().unwrap() = Some(stored["pending"][0].clone());
    })));
    assert_eq!(
        raise(root.path(), "disk_low:journal", now, &relay),
        Transition::Raised
    );
    install_before_post(None);
    install_delivery_probe(None);
    let committed = committed.lock().unwrap().clone().expect("commit image");
    assert_eq!(committed["starts"], 1);
    assert_eq!(committed["recorded"], false);
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(relay.dispatches.lock().unwrap()[0], vec![TOKEN.to_owned()]);
    write_ios(root.path(), CID_2, TOKEN_2);
    assert_eq!(
        raise(root.path(), "disk_low:journal", now, &relay),
        Transition::AlreadyActive
    );
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(next_due(root.path(), now), None);
    assert!(!history(root.path()).to_string().contains(TOKEN));
}

#[test]
fn owner_timeout_retries_once_five_minutes_later_without_a_weekly_directory() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    let relay = Relay::new(root.path(), Kind::FirstTimeoutThenSent);
    assert_eq!(
        raise(root.path(), "disk_low:journal", now, &relay),
        Transition::Raised
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    let due = now.checked_add(time::Duration::minutes(5)).unwrap();
    assert_eq!(next_due(root.path(), now), Some(due));
    assert!(!root.path().join("health/weekly-heads-up").exists());
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    assert_eq!(relay.dispatches.lock().unwrap()[1], vec![TOKEN.to_owned()]);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(next_due(root.path(), due), None);
}

#[test]
fn owner_timeout_inside_the_last_five_minutes_schedules_nothing() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    arm(
        root.path(),
        now,
        TestPending {
            hashes: selected(root.path()),
            starts: 0,
            recorded: false,
            due: stamp(now, 0),
            occurrence_end: Some(stamp(now, 2)),
            week: None,
        },
    );
    let relay = Relay::new(root.path(), Kind::DispatchTimeout);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(next_due(root.path(), now), None);
    poll_with_transport(
        root.path(),
        "https://portal.test",
        now.checked_add(time::Duration::minutes(5)).unwrap(),
        &relay,
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
}

#[test]
fn owner_crash_image_sends_once_inside_the_hour_and_not_at_the_hour() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    let hashes = selected(root.path());
    arm(
        root.path(),
        now,
        TestPending {
            hashes: hashes.clone(),
            starts: 1,
            recorded: false,
            due: stamp(now, -30),
            occurrence_end: Some(stamp(now, 10)),
            week: None,
        },
    );
    assert!(next_due(root.path(), now).unwrap() <= now);
    let relay = Relay::new(root.path(), Kind::Sent);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(pending_len(root.path()), 0);

    let closed = journal();
    write_ios(closed.path(), CID, TOKEN);
    arm(
        closed.path(),
        now,
        TestPending {
            hashes: selected(closed.path()),
            starts: 1,
            recorded: false,
            due: stamp(now, -30),
            occurrence_end: Some(stamp(now, 0)),
            week: None,
        },
    );
    let relay = Relay::new(closed.path(), Kind::Sent);
    poll_with_transport(closed.path(), "https://portal.test", now, &relay);
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(pending_len(closed.path()), 0);
    assert_eq!(next_due(closed.path(), now), None);
}

#[test]
fn a_never_started_owner_send_stops_at_the_occurrence_hour() {
    let now = utc(2026, 8, 16, 18, 0, 0);
    let open = journal();
    write_ios(open.path(), CID, TOKEN);
    arm(
        open.path(),
        now,
        TestPending {
            hashes: selected(open.path()),
            starts: 0,
            recorded: false,
            due: stamp(now, -30),
            occurrence_end: Some(stamp(now, 10)),
            week: None,
        },
    );
    let relay = Relay::new(open.path(), Kind::Sent);
    poll_with_transport(open.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(relay.dispatches.lock().unwrap()[0], vec![TOKEN.to_owned()]);
    assert_eq!(pending_len(open.path()), 0);

    let closed = journal();
    write_ios(closed.path(), CID, TOKEN);
    arm(
        closed.path(),
        now,
        TestPending {
            hashes: selected(closed.path()),
            starts: 0,
            recorded: false,
            due: stamp(now, -120),
            occurrence_end: Some(stamp(now, -60)),
            week: None,
        },
    );
    let relay = Relay::new(closed.path(), Kind::Sent);
    poll_with_transport(closed.path(), "https://portal.test", now, &relay);
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(pending_len(closed.path()), 0);
    assert_eq!(next_due(closed.path(), now), None);
}

#[test]
fn a_worded_clear_sends_its_recovery_and_the_next_raise_sends_once() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    let relay = Relay::new(root.path(), Kind::Sent);
    assert_eq!(
        raise(root.path(), "disk_low:journal", now, &relay),
        Transition::Raised
    );
    assert_eq!(
        clear(root.path(), "disk_low:journal", Some("ended"), now, &relay),
        Transition::Cleared
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    assert_eq!(
        raise(root.path(), "disk_low:journal", now, &relay),
        Transition::Raised
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 3);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 3);
}

#[test]
fn a_silent_clear_sends_nothing() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    let relay = Relay::new(root.path(), Kind::Sent);
    assert_eq!(
        raise(root.path(), "disk_low:journal", now, &relay),
        Transition::Raised
    );
    assert_eq!(
        clear(root.path(), "disk_low:journal", None, now, &relay),
        Transition::Cleared
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(pending_len(root.path()), 0);
}

#[test]
fn a_read_between_choice_and_post_sends_nothing() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    let path = root.path().to_path_buf();
    install_before_post(Some(Box::new(move |journal| {
        let stored = history(journal);
        let id = stored["items"][0]["id"].as_str().unwrap();
        assert!(testing_mark_read(journal, id, now));
    })));
    let relay = Relay::new(&path, Kind::Sent);
    assert_eq!(
        raise(&path, "disk_low:journal", now, &relay),
        Transition::Raised
    );
    install_before_post(None);
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(relay.posts.load(Ordering::SeqCst), 0);
    assert_eq!(pending_len(&path), 0);
    assert_eq!(history(&path)["items"][0]["read"], true);
}

#[test]
fn read_withdrawn_resolved_and_deleted_rows_are_not_sent() {
    let now = utc(2026, 8, 16, 18, 0, 0);
    for state in ["read", "withdrawn", "resolved", "deleted"] {
        let root = journal();
        write_ios(root.path(), CID, TOKEN);
        let id = arm(
            root.path(),
            now,
            TestPending {
                hashes: selected(root.path()),
                starts: 0,
                recorded: false,
                due: stamp(now, 0),
                occurrence_end: Some(stamp(now, 60)),
                week: None,
            },
        );
        match state {
            "read" => assert!(testing_mark_read(root.path(), &id, now)),
            "withdrawn" | "resolved" => testing_set_state(root.path(), &id, state, now),
            "deleted" => assert!(testing_delete(root.path(), &id, now)),
            _ => unreachable!(),
        }
        let relay = Relay::new(root.path(), Kind::Sent);
        poll_with_transport(root.path(), "https://portal.test", now, &relay);
        assert!(relay.dispatches.lock().unwrap().is_empty(), "{state}");
        assert_eq!(pending_len(root.path()), 0, "{state}");
        assert_eq!(next_due(root.path(), now), None, "{state}");
    }
}

#[test]
fn an_expired_event_is_dropped_and_an_old_active_row_is_sent() {
    let now = utc(2026, 8, 16, 18, 0, 0);
    let old = format_notification_at(now.checked_sub(time::Duration::days(91)).unwrap());
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let hashes = selected(root.path());
    let event = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk_low",
            title: "title",
            body: "body",
            target: Some("/app/settings"),
            state: "event",
            created_at: &old,
            resolved_at: None,
            read: false,
        },
    );
    testing_push_pending(
        root.path(),
        &event,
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
    let relay = Relay::new(root.path(), Kind::Sent);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(pending_len(root.path()), 0);

    let active = testing_insert(
        root.path(),
        TestingRow {
            kind: "disk_low",
            title: "title",
            body: "body",
            target: Some("/app/settings"),
            state: "active",
            created_at: &old,
            resolved_at: None,
            read: false,
        },
    );
    testing_push_pending(
        root.path(),
        &active,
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
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
}

#[test]
fn explicit_unread_does_not_arm_a_send() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    let id = arm(
        root.path(),
        now,
        TestPending {
            hashes: selected(root.path()),
            starts: 0,
            recorded: false,
            due: stamp(now, 30),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
    );
    assert!(testing_mark_read(root.path(), &id, now));
    assert_eq!(pending_len(root.path()), 0);
    assert!(testing_mark_unread(root.path(), &id, now));
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(history(root.path())["items"][0]["read"], false);
    let relay = Relay::new(root.path(), Kind::Sent);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert!(relay.dispatches.lock().unwrap().is_empty());
}

#[test]
fn an_unreadable_registry_commits_the_rows_and_sends_nothing() {
    let root = journal();
    fs::create_dir_all(root.path().join("config/push-registry.json")).unwrap();
    let now = utc(2026, 8, 16, 18, 0, 0);
    let relay = Relay::new(root.path(), Kind::Sent);
    assert_eq!(
        raise(root.path(), "disk_low:journal", now, &relay),
        Transition::Raised
    );
    assert_eq!(item_count(root.path()), 1);
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(
        clear(root.path(), "disk_low:journal", Some("ended"), now, &relay),
        Transition::Cleared
    );
    assert_eq!(item_count(root.path()), 2);
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(relay.posts.load(Ordering::SeqCst), 0);
    assert_eq!(next_due(root.path(), now), None);
    fs::remove_dir(root.path().join("config/push-registry.json")).unwrap();
    write_ios(root.path(), CID, TOKEN);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.posts.load(Ordering::SeqCst), 0);
}

#[test]
fn a_replaced_generation_sends_nothing_and_drops_pending() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    arm(
        root.path(),
        now,
        TestPending {
            hashes: selected(root.path()),
            starts: 0,
            recorded: false,
            due: stamp(now, 0),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
    );
    let path = root.path().join("health/notifications.json");
    let mut stored: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let embedded = stored["pending"][0]["generation"]
        .as_str()
        .unwrap()
        .to_owned();
    stored["generation"] = json!("0123456789abcdef0123456789abcdef");
    assert_ne!(stored["generation"].as_str().unwrap(), embedded);
    fs::write(&path, serde_json::to_vec(&stored).unwrap()).unwrap();
    let relay = Relay::new(root.path(), Kind::Sent);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(next_due(root.path(), now), None);
}

#[test]
fn a_restored_due_week_does_not_ring() {
    let day = "20260809";
    let now = utc(2026, 8, 16, 22, 0, 0);
    let due = stamp(now, 0);
    for (label, state, with_pending) in [
        ("pending-stale", OnceState::Pending, true),
        ("retry-stale", OnceState::Retry, true),
        ("pending-absent", OnceState::Pending, false),
        ("retry-absent", OnceState::Retry, false),
    ] {
        let root = journal();
        write_ios(root.path(), CID, TOKEN);
        let id = crate::history::ensure_weekly(root.path(), day, now, true).unwrap();
        assert_eq!(item_count(root.path()), 1, "{label}");
        if with_pending {
            testing_push_pending(
                root.path(),
                &id,
                TestPending {
                    hashes: selected(root.path()),
                    starts: u8::from(state == OnceState::Retry),
                    recorded: state == OnceState::Retry,
                    due: due.clone(),
                    occurrence_end: None,
                    week: Some(day.to_owned()),
                },
                now,
            );
        }
        let path = root.path().join("health/notifications.json");
        let mut stored: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        if with_pending {
            let embedded = stored["pending"][0]["generation"]
                .as_str()
                .unwrap()
                .to_owned();
            stored["generation"] = json!("0123456789abcdef0123456789abcdef");
            assert_ne!(stored["generation"].as_str().unwrap(), embedded, "{label}");
        } else {
            stored["generation"] = json!("0123456789abcdef0123456789abcdef");
        }
        fs::write(&path, serde_json::to_vec(&stored).unwrap()).unwrap();
        write_ios(root.path(), CID_2, TOKEN_2);
        write_week_row(root.path(), day, &due, state, false);
        let relay = Relay::new(root.path(), Kind::Sent);
        poll_with_transport(root.path(), "https://portal.test", now, &relay);
        assert!(relay.dispatches.lock().unwrap().is_empty(), "{label}");
        assert_eq!(pending_len(root.path()), 0, "{label}");
        assert_eq!(item_count(root.path()), 1, "{label}");
        assert_eq!(
            week_record(root.path(), day).state,
            OnceState::Done,
            "{label}"
        );
        assert_eq!(week_record(root.path(), day).due, due, "{label}");
        assert_eq!(next_due(root.path(), now), None, "{label}");
    }
}

#[test]
fn review_deferred_week_after_restore_must_not_request_live_alert() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    week_file(root.path(), "20260809");
    let relay = Relay::new(root.path(), Kind::Sent);
    let early = utc(2026, 8, 16, 10, 15, 0);
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        early,
        &relay,
    );
    let mut restored = history(root.path());
    assert_eq!(pending_len(root.path()), 1);
    assert_eq!(item_count(root.path()), 0);
    restored["generation"] = json!("0123456789abcdef0123456789abcdef");
    fs::write(
        root.path().join("health/notifications.json"),
        serde_json::to_vec(&restored).unwrap(),
    )
    .unwrap();
    let due = utc(2026, 8, 16, 16, 0, 0);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(next_due(root.path(), due), None);
    assert_eq!(item_count(root.path()), 1);
    assert_eq!(history(root.path())["items"][0]["read"], false);
    assert_eq!(history(root.path())["changes"][0]["alert"], false);
}

#[test]
fn a_fresh_week_with_no_phones_still_alerts() {
    let root = journal();
    week_file(root.path(), "20260809");
    let relay = Relay::new(root.path(), Kind::Sent);
    let early = utc(2026, 8, 16, 10, 15, 0);
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        early,
        &relay,
    );
    assert_eq!(item_count(root.path()), 0);
    assert_eq!(pending_len(root.path()), 1);
    let due = utc(2026, 8, 16, 16, 0, 0);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(item_count(root.path()), 1);
    assert_eq!(history(root.path())["items"][0]["read"], false);
    assert_eq!(history(root.path())["changes"][0]["alert"], true);
    assert_eq!(week_record(root.path(), "20260809").state, OnceState::Done);
}

#[test]
fn weekly_snapshot_excludes_a_device_registered_after_observe() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    week_file(root.path(), "20260809");
    let early = utc(2026, 8, 16, 10, 15, 0);
    let relay = Relay::new(root.path(), Kind::Sent);
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        early,
        &relay,
    );
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(item_count(root.path()), 0);
    assert_eq!(pending_len(root.path()), 1);
    write_ios(root.path(), CID_2, TOKEN_2);
    let due = utc(2026, 8, 16, 16, 0, 0);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(relay.dispatches.lock().unwrap()[0], vec![TOKEN.to_owned()]);
    assert_eq!(item_count(root.path()), 1);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(next_due(root.path(), due), None);
}

#[test]
fn weekly_crash_bytes_send_one_recovery_and_the_next_image_sends_none() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    week_file(root.path(), "20260809");
    let now = utc(2026, 8, 16, 19, 0, 0);
    let relay = Relay::new(root.path(), Kind::Sent);
    let probe = Arc::new(DeliveryProbe::default());
    install_delivery_probe(Some(probe.clone()));
    let images = Arc::new(Mutex::new(Vec::<(Vec<u8>, Vec<u8>)>::new()));
    let calls_at_commit = Arc::new(Mutex::new(Vec::<usize>::new()));
    let images_hook = images.clone();
    let calls_hook = calls_at_commit.clone();
    let probe_hook = probe.clone();
    install_before_post(Some(Box::new(move |journal| {
        calls_hook
            .lock()
            .unwrap()
            .push(probe_hook.calls.load(Ordering::SeqCst));
        let history = fs::read(journal.join("health/notifications.json")).unwrap();
        let week = fs::read(journal.join("health/weekly-heads-up/20260809.json")).unwrap();
        images_hook.lock().unwrap().push((history, week));
    })));
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        now,
        &relay,
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(calls_at_commit.lock().unwrap().as_slice(), &[0]);
    let (history_image, week_image) = images.lock().unwrap()[0].clone();
    let image: Value = serde_json::from_slice(&history_image).unwrap();
    assert_eq!(image["pending"][0]["starts"], 1);
    assert_eq!(image["pending"][0]["recorded"], false);
    fs::write(
        root.path().join("health/notifications.json"),
        &history_image,
    )
    .unwrap();
    fs::write(
        root.path().join("health/weekly-heads-up/20260809.json"),
        &week_image,
    )
    .unwrap();
    write_ios(root.path(), CID_2, TOKEN_2);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    assert_eq!(relay.dispatches.lock().unwrap()[1], vec![TOKEN.to_owned()]);
    assert_eq!(calls_at_commit.lock().unwrap().as_slice(), &[0, 1]);
    let (second_history, second_week) = images.lock().unwrap()[1].clone();
    let second: Value = serde_json::from_slice(&second_history).unwrap();
    assert_eq!(second["pending"][0]["starts"], 2);
    fs::write(
        root.path().join("health/notifications.json"),
        &second_history,
    )
    .unwrap();
    fs::write(
        root.path().join("health/weekly-heads-up/20260809.json"),
        &second_week,
    )
    .unwrap();
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    install_before_post(None);
    install_delivery_probe(None);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(next_due(root.path(), now), None);
}

#[test]
fn lead_legacy_pending_keeps_history_without_reselecting() {
    let root = journal();
    let now = utc(2026, 8, 16, 21, 30, 0);
    week_file(root.path(), "20260809");
    write_week_row(
        root.path(),
        "20260809",
        &stamp(now, 0),
        OnceState::Pending,
        false,
    );
    write_ios(root.path(), CID, TOKEN);
    let relay = Relay::new(root.path(), Kind::Sent);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(item_count(root.path()), 1);
}

#[test]
fn lead_retry_saved_before_week_update_survives_restart() {
    let root = journal();
    let now = utc(2026, 8, 16, 21, 30, 0);
    write_ios(root.path(), CID, TOKEN);
    week_file(root.path(), "20260809");
    let relay = Relay::new(root.path(), Kind::DispatchTimeout);
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        now,
        &relay,
    );
    assert_eq!(pending_len(root.path()), 1);
    write_week_row(
        root.path(),
        "20260809",
        &stamp(now, 0),
        OnceState::Pending,
        false,
    );
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    poll_with_transport(
        root.path(),
        "https://portal.test",
        utc(2026, 8, 16, 22, 0, 0),
        &relay,
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
}

#[test]
fn lead_corrupt_history_never_wakes_immediately_forever() {
    let root = journal();
    let now = utc(2026, 8, 16, 21, 30, 0);
    write_week_row(
        root.path(),
        "20260809",
        &stamp(now, 0),
        OnceState::Pending,
        false,
    );
    fs::write(root.path().join("health/notifications.json"), b"{").unwrap();
    let relay = Relay::new(root.path(), Kind::Sent);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert!(next_due(root.path(), now).is_none_or(|due| due > now));
}

#[test]
fn a_finished_week_restored_to_pending_does_not_send_to_a_later_device() {
    let now = utc(2026, 8, 16, 19, 0, 0);
    for afterwards in ["kept", "unread", "deleted"] {
        let root = journal();
        write_ios(root.path(), CID, TOKEN);
        week_file(root.path(), "20260809");
        let relay = Relay::new(root.path(), Kind::Sent);
        observe_with_transport(
            root.path(),
            "https://portal.test",
            "weekly_reflection",
            "20260809",
            now,
            &relay,
        );
        assert_eq!(relay.dispatches.lock().unwrap().len(), 1, "{afterwards}");
        assert_eq!(pending_len(root.path()), 0, "{afterwards}");
        assert_eq!(item_count(root.path()), 1, "{afterwards}");
        let id = history(root.path())["items"][0]["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let due = week_record(root.path(), "20260809").due;
        match afterwards {
            "kept" => {}
            "unread" => {
                assert!(testing_mark_read(root.path(), &id, now));
                assert!(testing_mark_unread(root.path(), &id, now));
            }
            "deleted" => assert!(testing_delete(root.path(), &id, now)),
            _ => unreachable!(),
        }
        write_week_row(root.path(), "20260809", &due, OnceState::Pending, false);
        write_ios(root.path(), CID_2, TOKEN_2);
        poll_with_transport(root.path(), "https://portal.test", now, &relay);
        assert_eq!(relay.dispatches.lock().unwrap().len(), 1, "{afterwards}");
        assert_eq!(pending_len(root.path()), 0, "{afterwards}");
        assert_eq!(next_due(root.path(), now), None, "{afterwards}");
        assert_eq!(
            week_record(root.path(), "20260809").state,
            OnceState::Done,
            "{afterwards}"
        );
        assert_eq!(
            week_record(root.path(), "20260809").due,
            due,
            "{afterwards}"
        );
        let expected_items = if afterwards == "deleted" { 0 } else { 1 };
        assert_eq!(item_count(root.path()), expected_items, "{afterwards}");
    }
}

#[test]
fn a_yesterday_pending_snapshot_sends_once_to_those_hashes() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 19, 0, 0);
    let day = "20260809";
    write_week_row(
        root.path(),
        day,
        "2026-08-15T16:00:00Z",
        OnceState::Pending,
        false,
    );
    testing_push_pending(
        root.path(),
        &"ab".repeat(16),
        TestPending {
            hashes: selected(root.path()),
            starts: 0,
            recorded: false,
            due: "2026-08-15T16:00:00Z".to_owned(),
            occurrence_end: None,
            week: Some(day.to_owned()),
        },
        now,
    );
    write_ios(root.path(), CID_2, TOKEN_2);
    let relay = Relay::new(root.path(), Kind::Sent);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(relay.dispatches.lock().unwrap()[0], vec![TOKEN.to_owned()]);
    assert_eq!(pending_len(root.path()), 0);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(next_due(root.path(), now), None);
}

#[test]
fn weekly_retry_sends_inside_its_hour_and_a_timeout_there_ends_it() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    week_file(root.path(), "20260809");
    let now = utc(2026, 8, 16, 21, 30, 0);
    let relay = Relay::new(root.path(), Kind::DispatchTimeout);
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        now,
        &relay,
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    let record = week_record(root.path(), "20260809");
    assert_eq!(record.state, OnceState::Retry);
    assert!(!record.reselect);
    assert_eq!(record.due, "2026-08-16T22:00:00Z");
    let due = utc(2026, 8, 16, 22, 0, 0);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    assert_eq!(relay.dispatches.lock().unwrap()[1], vec![TOKEN.to_owned()]);
    assert_eq!(week_record(root.path(), "20260809").state, OnceState::Done);
    assert_eq!(pending_len(root.path()), 0);
    let later = utc(2026, 8, 16, 23, 0, 0);
    poll_with_transport(root.path(), "https://portal.test", later, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    assert_eq!(next_due(root.path(), later), None);
}

#[test]
fn a_weekly_retry_past_its_hour_sends_nothing() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 23, 0, 0);
    let day = "20260809";
    write_week_row(
        root.path(),
        day,
        "2026-08-16T22:00:00Z",
        OnceState::Retry,
        false,
    );
    testing_push_pending(
        root.path(),
        &"cd".repeat(16),
        TestPending {
            hashes: selected(root.path()),
            starts: 1,
            recorded: true,
            due: "2026-08-16T22:00:00Z".to_owned(),
            occurrence_end: None,
            week: Some(day.to_owned()),
        },
        now,
    );
    let relay = Relay::new(root.path(), Kind::Sent);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert!(relay.dispatches.lock().unwrap().is_empty());
    assert_eq!(week_record(root.path(), day).state, OnceState::Done);
    assert_eq!(pending_len(root.path()), 0);
    assert_eq!(next_due(root.path(), now), None);
}

#[test]
fn a_planted_reselect_is_finished_without_a_send() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let day = "20260809";
    write_week_row(
        root.path(),
        day,
        "2026-08-16T16:00:00Z",
        OnceState::Retry,
        true,
    );
    let now = utc(2026, 8, 16, 20, 0, 0);
    let relay = Relay::new(root.path(), Kind::Sent);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.posts.load(Ordering::SeqCst), 0);
    assert_eq!(week_record(root.path(), day).state, OnceState::Done);
    assert!(!week_record(root.path(), day).reselect);
    write_ios(root.path(), CID_2, TOKEN_2);
    poll_with_transport(root.path(), "https://portal.test", now, &relay);
    assert_eq!(relay.posts.load(Ordering::SeqCst), 0);
    assert_eq!(next_due(root.path(), now), None);
}

#[test]
fn mixed_timeout_and_unregistered_retries_only_the_timeout() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    write_ios(root.path(), CID_2, TOKEN_2);
    week_file(root.path(), "20260809");
    let now = utc(2026, 8, 16, 21, 30, 0);
    let relay = Relay::new(root.path(), Kind::Mixed);
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        now,
        &relay,
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(relay.dispatches.lock().unwrap()[0].len(), 2);
    let due = utc(2026, 8, 16, 22, 0, 0);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    assert_eq!(relay.dispatches.lock().unwrap()[1], vec![TOKEN.to_owned()]);
    assert_eq!(week_record(root.path(), "20260809").state, OnceState::Done);
}

#[test]
fn relay_rejected_500_retries_once_and_400_does_not() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    week_file(root.path(), "20260809");
    let now = utc(2026, 8, 16, 21, 30, 0);
    let relay = Relay::new(root.path(), Kind::DispatchStatus(500));
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        now,
        &relay,
    );
    assert_eq!(week_record(root.path(), "20260809").state, OnceState::Retry);
    let due = utc(2026, 8, 16, 22, 0, 0);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 2);
    assert_eq!(week_record(root.path(), "20260809").state, OnceState::Done);
    assert_eq!(pending_len(root.path()), 0);

    let other = journal();
    write_ios(other.path(), CID, TOKEN);
    week_file(other.path(), "20260809");
    let relay = Relay::new(other.path(), Kind::DispatchStatus(400));
    observe_with_transport(
        other.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        now,
        &relay,
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
    assert_eq!(week_record(other.path(), "20260809").state, OnceState::Done);
    poll_with_transport(other.path(), "https://portal.test", due, &relay);
    assert_eq!(relay.dispatches.lock().unwrap().len(), 1);
}

#[test]
fn enrollment_http_500_retries_once() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    week_file(root.path(), "20260809");
    let now = utc(2026, 8, 16, 21, 30, 0);
    let relay = Relay::new(root.path(), Kind::EnrollStatus(500));
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        now,
        &relay,
    );
    assert_eq!(relay.dispatches.lock().unwrap().len(), 0);
    assert!(relay.posts.load(Ordering::SeqCst) > 0);
    assert_eq!(week_record(root.path(), "20260809").state, OnceState::Retry);
    let posts = relay.posts.load(Ordering::SeqCst);
    let due = utc(2026, 8, 16, 22, 0, 0);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert!(relay.posts.load(Ordering::SeqCst) > posts);
    assert_eq!(week_record(root.path(), "20260809").state, OnceState::Done);
    let posts = relay.posts.load(Ordering::SeqCst);
    poll_with_transport(root.path(), "https://portal.test", due, &relay);
    assert_eq!(relay.posts.load(Ordering::SeqCst), posts);
}

#[test]
fn overlapping_owner_polls_send_once_without_holding_locks() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    arm(
        root.path(),
        now,
        TestPending {
            hashes: selected(root.path()),
            starts: 0,
            recorded: false,
            due: stamp(now, 0),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
    );
    let release = Arc::new((Mutex::new(false), Condvar::new()));
    let release_on_failure = Release(release.clone());
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let transport = Arc::new(BlockingRelay {
        journal: root.path().to_path_buf(),
        posts: AtomicUsize::new(0),
        dispatches: Mutex::new(Vec::new()),
        entered: Mutex::new(Some(entered_tx)),
        release: release.clone(),
        history_held: std::sync::atomic::AtomicBool::new(false),
        history_lock: root.path().join("health/notifications.lock"),
    });
    let finished = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..2 {
        let transport = transport.clone();
        let finished = finished.clone();
        let path = root.path().to_path_buf();
        handles.push(std::thread::spawn(move || {
            poll_with_transport(&path, "https://portal.test", now, transport.as_ref());
            finished.fetch_add(1, Ordering::SeqCst);
        }));
    }
    entered_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("entered");
    let started = std::time::Instant::now();
    while finished.load(Ordering::SeqCst) < 1 {
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "loser did not return"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!transport.history_held.load(Ordering::SeqCst));
    *release.0.lock().unwrap() = true;
    release.1.notify_all();
    for handle in handles {
        handle.join().unwrap();
    }
    drop(release_on_failure);
    assert_eq!(transport.dispatches.lock().unwrap().len(), 1);
    assert_eq!(
        transport.dispatches.lock().unwrap()[0],
        vec![TOKEN.to_owned()]
    );
    assert_eq!(pending_len(root.path()), 0);
}

struct Release(Arc<(Mutex<bool>, Condvar)>);

impl Drop for Release {
    fn drop(&mut self) {
        *self.0.0.lock().unwrap() = true;
        self.0.1.notify_all();
    }
}

struct BlockingRelay {
    journal: PathBuf,
    posts: AtomicUsize,
    dispatches: Mutex<Vec<Vec<String>>>,
    entered: Mutex<Option<std::sync::mpsc::Sender<()>>>,
    release: Arc<(Mutex<bool>, Condvar)>,
    history_held: std::sync::atomic::AtomicBool,
    history_lock: PathBuf,
}

impl BlockingRelay {
    fn block_first(&self) {
        if self.posts.fetch_add(1, Ordering::SeqCst) != 0 {
            return;
        }
        self.history_held.store(
            solstone_core_journal_io::lock_is_held(&self.history_lock).unwrap(),
            Ordering::SeqCst,
        );
        if let Some(sender) = self.entered.lock().unwrap().take() {
            sender.send(()).unwrap();
        }
        let (lock, cv) = &*self.release;
        let mut guard = lock.lock().unwrap();
        while !*guard {
            guard = cv.wait(guard).unwrap();
        }
    }
}

impl RelayTransport for BlockingRelay {
    fn post_json(
        &self,
        url: &str,
        body: &[u8],
        _bearer: Option<&str>,
    ) -> Result<RelayReply, RelayFault> {
        if url.ends_with("/relay-token") {
            self.block_first();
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
        self.posts.fetch_add(1, Ordering::SeqCst);
        let parsed: Value = serde_json::from_slice(body).unwrap();
        let tokens: Vec<String> = parsed["devices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|device| device["token"].as_str().unwrap().to_owned())
            .collect();
        self.dispatches.lock().unwrap().push(tokens.clone());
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
        self.block_first();
        Ok(200)
    }
}

#[tokio::test]
async fn public_notification_json_omits_pending_and_the_device_token() {
    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let now = utc(2026, 8, 16, 18, 0, 0);
    let hashes = selected(root.path());
    let hash = hashes[0].clone();
    arm(
        root.path(),
        now,
        TestPending {
            hashes,
            starts: 0,
            recorded: false,
            due: stamp(now, 30),
            occurrence_end: Some(stamp(now, 60)),
            week: None,
        },
    );
    assert!(history(root.path()).to_string().contains("pending"));
    assert!(!history(root.path()).to_string().contains(TOKEN));
    let app = crate::router::api_router(root.path(), "https://portal.test");
    let (status, listed) = call(&app, "GET", "/api/notifications").await;
    assert_eq!(status, StatusCode::OK);
    let listed_text = listed.to_string();
    assert!(!listed_text.contains("pending"), "{listed_text}");
    assert!(!listed_text.contains(TOKEN));
    assert!(!listed_text.contains(&hash));
    let id = history(root.path())["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, detail) = call(&app, "GET", &format!("/api/notifications/{id}")).await;
    assert_eq!(status, StatusCode::OK);
    let detail_text = detail.to_string();
    assert!(!detail_text.contains("pending"));
    assert!(!detail_text.contains(TOKEN));
    assert!(!detail_text.contains(&hash));
    assert_eq!(pending_len(root.path()), 1);
}

#[test]
fn an_access_notice_keeps_the_phone_path_across_retry() {
    install_delivery_probe(None);
    for (surface, open) in [("network", "/app/network"), ("agents", "/app/agents")] {
        let root = journal();
        write_ios(root.path(), CID, TOKEN);
        let occurrence = "ab".repeat(16);
        let highlight = format!("/app/{surface}?highlight={occurrence}");
        let text = NoticeText {
            title: "phone".to_owned(),
            body: "paired".to_owned(),
            open: Some(open.to_owned()),
            history_target: Some(highlight.clone()),
            record_as_event: true,
        };
        let probe = Arc::new(DeliveryProbe::default());
        install_delivery_probe(Some(probe.clone()));
        let relay = Relay::new(root.path(), Kind::DispatchTimeout);
        let now = utc(2026, 8, 16, 18, 0, 0);
        assert_eq!(
            raise_with_transport(
                root.path(),
                "https://portal.test",
                &format!("access:{occurrence}"),
                &text,
                now,
                &relay,
            ),
            Transition::Raised,
            "{surface}"
        );
        let stored = history(root.path());
        let committed_id = stored["items"][0]["id"].as_str().expect("committed id");
        let expected_open = if cfg!(feature = "sealed-notice-links") {
            Some(format!("/app/notifications/{committed_id}"))
        } else {
            Some(open.to_owned())
        };
        assert_eq!(
            probe.opens.lock().expect("opens").as_slice(),
            std::slice::from_ref(&expected_open),
            "{surface}"
        );
        assert_eq!(stored["items"][0]["target"], highlight, "{surface}");
        assert_eq!(stored["pending"][0]["open"], open, "{surface}");
        probe.opens.lock().expect("opens").clear();
        poll_with_transport(
            root.path(),
            "https://portal.test",
            now.checked_add(time::Duration::minutes(5)).unwrap(),
            &relay,
        );
        assert_eq!(
            probe.opens.lock().expect("opens").as_slice(),
            &[expected_open],
            "{surface} retry"
        );
        assert_eq!(
            history(root.path())["items"][0]["target"],
            highlight,
            "{surface}"
        );
        install_delivery_probe(None);
    }

    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let occurrence = "cd".repeat(16);
    let text = NoticeText {
        title: "phone".to_owned(),
        body: "paired".to_owned(),
        open: Some("/app/network".to_owned()),
        history_target: Some(format!("/app/network?highlight={occurrence}")),
        record_as_event: true,
    };
    let probe = Arc::new(DeliveryProbe::default());
    install_delivery_probe(Some(probe.clone()));
    let relay = Relay::new(root.path(), Kind::DispatchTimeout);
    let now = utc(2026, 8, 16, 18, 0, 0);
    assert_eq!(
        raise_with_transport(
            root.path(),
            "https://portal.test",
            &format!("access:{occurrence}"),
            &text,
            now,
            &relay,
        ),
        Transition::Raised
    );
    assert_eq!(probe.calls.load(Ordering::SeqCst), 1);
    let id = history(root.path())["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(testing_mark_read(root.path(), &id, now));
    assert_eq!(pending_len(root.path()), 0);
    poll_with_transport(
        root.path(),
        "https://portal.test",
        now.checked_add(time::Duration::minutes(5)).unwrap(),
        &relay,
    );
    assert_eq!(probe.calls.load(Ordering::SeqCst), 1);
    install_delivery_probe(None);

    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    let relay = Relay::new(root.path(), Kind::DispatchTimeout);
    let now = utc(2026, 8, 16, 18, 0, 0);
    assert_eq!(
        raise_with_transport(
            root.path(),
            "https://portal.test",
            "disk_low:journal",
            &notice("disk"),
            now,
            &relay,
        ),
        Transition::Raised
    );
    assert!(history(root.path())["pending"][0].get("open").is_none());

    let root = journal();
    write_ios(root.path(), CID, TOKEN);
    week_file(root.path(), "20260809");
    let relay = Relay::new(root.path(), Kind::Sent);
    observe_with_transport(
        root.path(),
        "https://portal.test",
        "weekly_reflection",
        "20260809",
        utc(2026, 8, 16, 10, 15, 0),
        &relay,
    );
    assert_eq!(pending_len(root.path()), 1);
    assert!(history(root.path())["pending"][0].get("open").is_none());
}

async fn call(app: &axum::Router, method: &str, uri: &str) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}
