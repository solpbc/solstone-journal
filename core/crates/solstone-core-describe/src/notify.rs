// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use solstone_core_callosum::CallosumOneShotSender;
use solstone_core_format::paths::relative_to_journal;
use solstone_core_format::segment::{is_date_key, segment_key};
use solstone_core_window_catalog::{ENGLISH, text};

/// Best-effort live callosum notification for blocked work the owner has to
/// fix. Any other reason, or none, sends nothing: the run is still deferred,
/// its reason logged and its work retried.
/// Notification failure never changes media handling.
pub fn blocked(journal: &Path, work_key: &str, reason_code: Option<&str>) {
    if let Some(row) = blocked_row(work_key, reason_code) {
        let inserted = match (
            row.get("key").and_then(Value::as_str),
            row.get("title").and_then(Value::as_str),
            row.get("message").and_then(Value::as_str),
        ) {
            (Some(key), Some(title), Some(message)) => {
                solstone_core_push::remember_quiet(journal, key, title, message, "/app/thinking")
                    == solstone_core_push::QuietMemory::Fresh
            }
            _ => false,
        };
        send(journal, &row);
        if inserted {
            notifications_changed(journal);
        }
    }
}

fn blocked_row(work_key: &str, reason_code: Option<&str>) -> Option<serde_json::Value> {
    let code = reason_code?;
    let message = text(ENGLISH, owner_fix_message(code)?);
    Some(json!({
        "tract": "notification",
        "event": "show",
        "app": "thinking",
        "icon": "eye",
        "title": text(ENGLISH, "journal.window.describe.notification.blocked.title"),
        "message": message,
        "action": "/app/thinking",
        "key": format!("observe.describe:{code}"),
        "work_key": work_key,
        "reason_code": code,
    }))
}

/// What the owner has to do for a blocked reason that waiting will not clear.
/// Every other reason returns `None` and stays quiet: loading, installing, a
/// busy or unreachable engine, and usage limits, which providers also report
/// for short rate limits that clear on their own.
fn owner_fix_message(reason_code: &str) -> Option<&'static str> {
    Some(match reason_code {
        "provider_key_invalid" => {
            "journal.window.describe.notification.blocked.provider.key.invalid"
        }
        "provider_key_missing" => {
            "journal.window.describe.notification.blocked.provider.key.missing"
        }
        "chatgpt_sign_in_required" => {
            "journal.window.describe.notification.blocked.chatgpt.sign.in.required"
        }
        "chatgpt_not_eligible" => {
            "journal.window.describe.notification.blocked.chatgpt.not.eligible"
        }
        "confidential_access_ended" => {
            "journal.window.describe.notification.blocked.confidential.access.ended"
        }
        _ => return None,
    })
}

/// Return the first date-key ancestor, matching Python's `day_from_path` scan.
pub fn day_for_path(path: &Path) -> Option<String> {
    path.ancestors().find_map(|ancestor| {
        let name = ancestor.file_name()?.to_str()?;
        is_date_key(name).then(|| name.to_owned())
    })
}

/// Return the immediate parent segment key, matching Python's `get_segment_key`.
pub fn segment_for_video_path(video_path: &Path) -> Option<String> {
    video_path
        .parent()?
        .file_name()?
        .to_str()
        .and_then(segment_key)
}

/// Best-effort successful-description event. Sending failure never changes media handling.
pub fn described(
    journal: &Path,
    input: &Path,
    output: &Path,
    duration_ms: u64,
    day: Option<&str>,
    segment: Option<&str>,
    observer: Option<&str>,
) {
    let input = relative_to_journal(journal, input).unwrap_or_else(|| input.display().to_string());
    let output =
        relative_to_journal(journal, output).unwrap_or_else(|| output.display().to_string());
    let mut row = json!({
        "tract":"observe",
        "event":"described",
        "input":input,
        "output":output,
        "duration_ms":duration_ms,
    });
    if let Some(day) = day {
        row["day"] = json!(day);
    }
    if let Some(segment) = segment {
        row["segment"] = json!(segment);
    }
    if let Some(observer) = observer.filter(|observer| !observer.is_empty()) {
        row["observer"] = json!(observer);
    }
    send(journal, &row);
}

/// Best-effort Callosum notice that quiet description history changed in this
/// process. Carries no words or alert flag; open views re-read history.
pub(crate) fn notifications_changed(journal: &Path) {
    send(
        journal,
        &json!({
            "tract": "notifications",
            "event": "changed",
        }),
    );
}

/// One framed line through the local Callosum transport: the Unix socket, or
/// on Windows the resident's authenticated named pipe. Best effort, as above.
fn send(journal: &Path, row: &serde_json::Value) {
    if send_with_test_sender(journal, row) {
        return;
    }
    let _ = CallosumOneShotSender::new(journal.join("health/callosum.sock"), SEND_TIMEOUT)
        .send_line(&format!("{row}\n"));
}

#[cfg(test)]
type CardSender =
    std::sync::Arc<dyn Fn(&Path, &serde_json::Value) -> std::io::Result<()> + Send + Sync>;

#[cfg(test)]
thread_local! {
    static CARD_SENDER: std::cell::RefCell<Option<CardSender>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn install_card_sender(sender: Option<CardSender>) {
    CARD_SENDER.with(|cell| *cell.borrow_mut() = sender);
}

#[cfg(test)]
fn send_with_test_sender(journal: &Path, row: &serde_json::Value) -> bool {
    let installed = CARD_SENDER.with(|cell| cell.borrow().clone());
    if let Some(sender) = installed {
        let _ = sender(journal, row);
        true
    } else {
        false
    }
}

#[cfg(not(test))]
fn send_with_test_sender(_journal: &Path, _row: &serde_json::Value) -> bool {
    false
}

const SEND_TIMEOUT: Duration = Duration::from_secs(2);

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::path::Path;

    use super::{blocked_row, day_for_path, segment_for_video_path};

    #[test]
    fn a_reason_the_owner_must_fix_gets_a_titled_notice_with_a_route() {
        let row = blocked_row("work-1", Some("provider_key_invalid")).expect("owner-fixable");
        assert_eq!(row["tract"], "notification");
        assert_eq!(row["event"], "show");
        assert!(!row["title"].as_str().unwrap_or_default().is_empty());
        assert!(!row["message"].as_str().unwrap_or_default().is_empty());
        assert_eq!(row["action"], "/app/thinking");
        assert_eq!(row["key"], "observe.describe:provider_key_invalid");
        assert_eq!(row["work_key"], "work-1");
    }

    #[test]
    fn every_other_reason_or_no_reason_stays_quiet() {
        for code in [
            "local_model_loading",
            "local_model_installing",
            "install_busy",
            "provider_unavailable",
            "provider_quota_exceeded",
            "chatgpt_usage_limit",
            "local_endpoint_unreachable",
            "thinking_engine_not_chosen",
            "unknown",
        ] {
            assert!(blocked_row("work-1", Some(code)).is_none(), "{code}");
        }
        assert!(blocked_row("work-1", None).is_none());
    }

    #[test]
    fn day_scan_matches_date_key_ancestors_only() {
        assert_eq!(
            day_for_path(Path::new(
                "/journal/chronicle/20260102/143022_300/screen.webm"
            )),
            Some("20260102".to_owned())
        );
        assert_eq!(
            day_for_path(Path::new("/journal/no-date/143022_300/screen.webm")),
            None
        );
        assert_eq!(
            day_for_path(Path::new("/journal/no-date/20260102.webm")),
            None
        );
    }

    #[test]
    fn segment_scan_is_limited_to_the_immediate_parent() {
        assert_eq!(
            segment_for_video_path(Path::new("/journal/20260102/143022_300/screen.webm")),
            Some("143022_300".to_owned())
        );
        assert_eq!(
            segment_for_video_path(Path::new("/journal/20260102/not-a-segment/screen.webm")),
            None
        );
        assert_eq!(segment_for_video_path(Path::new("screen.webm")), None);
    }
}

#[cfg(test)]
mod quiet_history {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use serde_json::Value;
    use solstone_core_convey_http::identity::AccessBasis;
    use tower::ServiceExt;

    use super::{SEND_TIMEOUT, blocked, blocked_row, install_card_sender};

    fn journal() -> tempfile::TempDir {
        tempfile::TempDir::new().expect("journal")
    }

    struct SenderGuard;

    impl Drop for SenderGuard {
        fn drop(&mut self) {
            install_card_sender(None);
        }
    }

    fn install_counting_sender(rows: Arc<Mutex<Vec<Value>>>) -> (Arc<AtomicUsize>, SenderGuard) {
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_for_sender = Arc::clone(&calls);
        install_card_sender(Some(Arc::new(move |_journal, row| {
            calls_for_sender.fetch_add(1, Ordering::SeqCst);
            rows.lock().expect("rows").push(row.clone());
            Err(std::io::Error::other("card transport unavailable"))
        })));
        (calls, SenderGuard)
    }

    async fn api_call(
        app: &axum::Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let request = Request::builder().method(method).uri(uri);
        let mut request = if let Some(body) = body {
            request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .expect("request")
        } else {
            request.body(Body::empty()).expect("request")
        };
        request.extensions_mut().insert(AccessBasis::Localhost);
        let response = app.clone().oneshot(request).await.expect("response");
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let value = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        };
        (status, value)
    }

    #[test]
    fn only_owner_fix_reasons_are_remembered_and_only_those_send_a_card() {
        let rows = Arc::new(Mutex::new(Vec::new()));
        let (calls, _guard) = install_counting_sender(Arc::clone(&rows));
        let quiet = journal();
        for code in [
            Some("model_not_found"),
            Some("analysis_failed"),
            Some("provider_unavailable"),
            Some("provider_quota_exceeded"),
            Some("chatgpt_usage_limit"),
            None,
        ] {
            blocked(quiet.path(), "quiet-work-key-7f3c9a", code);
        }
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(!quiet.path().join("health/notifications.json").exists());

        for code in [
            "provider_key_invalid",
            "provider_key_missing",
            "chatgpt_sign_in_required",
            "chatgpt_not_eligible",
            "confidential_access_ended",
        ] {
            let root = journal();
            let before = calls.load(Ordering::SeqCst);
            let card = blocked_row("quiet-work-key-7f3c9a", Some(code)).expect("card");
            blocked(root.path(), "quiet-work-key-7f3c9a", Some(code));
            assert_eq!(calls.load(Ordering::SeqCst), before + 2);
            let emitted = rows.lock().expect("rows");
            let pair = &emitted[before..before + 2];
            assert_eq!(pair[0]["tract"], "notification");
            assert_eq!(pair[0]["event"], "show");
            assert_eq!(
                pair[1],
                serde_json::json!({"tract": "notifications", "event": "changed"})
            );
            drop(emitted);
            let stored: Value = serde_json::from_slice(
                &std::fs::read(root.path().join("health/notifications.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(stored["items"].as_array().unwrap().len(), 1);
            assert_eq!(stored["items"][0]["title"], card["title"]);
            assert_eq!(stored["items"][0]["body"], card["message"]);
            assert_eq!(stored["items"][0]["target"], "/app/thinking");
            assert_eq!(stored["items"][0]["state"], "active");
        }
    }

    #[tokio::test]
    async fn blocked_stores_a_quiet_upsert_and_still_sends_after_delete() {
        let root = journal();
        let app = solstone_core_push::api_router(root.path(), "https://portal.test");
        let (status, listed) = api_call(&app, "GET", "/api/notifications", None).await;
        assert_eq!(status, StatusCode::OK);
        let generation = listed["generation"].as_str().unwrap().to_owned();
        let rows = Arc::new(Mutex::new(Vec::new()));
        let (calls, _guard) = install_counting_sender(Arc::clone(&rows));
        blocked(root.path(), "work-a", Some("provider_key_invalid"));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        let stored: Value = serde_json::from_slice(
            &std::fs::read(root.path().join("health/notifications.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(stored["changes"][0]["alert"], false);
        assert_eq!(stored["changes"][0]["op"], "upsert");
        let revision = stored["revision"].clone();
        let changes = stored["changes"].as_array().unwrap().len();
        blocked(root.path(), "work-b", Some("provider_key_invalid"));
        assert_eq!(calls.load(Ordering::SeqCst), 3);
        let again: Value = serde_json::from_slice(
            &std::fs::read(root.path().join("health/notifications.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(again["revision"], revision);
        assert_eq!(again["changes"].as_array().unwrap().len(), changes);
        assert_eq!(again["items"].as_array().unwrap().len(), 1);

        let item = &again["items"][0];
        let (status, _) = api_call(
            &app,
            "DELETE",
            &format!("/api/notifications/{}", item["id"].as_str().unwrap()),
            Some(serde_json::json!({
                "protocol_version": 1,
                "generation": generation,
                "operation_id": "c".repeat(32),
                "revision": item["revision"],
                "attention_revision": item["attention_revision"]
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        blocked(root.path(), "work-c", Some("provider_key_invalid"));
        assert_eq!(calls.load(Ordering::SeqCst), 4);
        {
            let emitted = rows.lock().expect("rows");
            assert_eq!(
                emitted
                    .iter()
                    .filter(|row| row["tract"] == "notifications" && row["event"] == "changed")
                    .count(),
                1,
                "only the fresh insert announces a history change"
            );
            assert_eq!(
                emitted
                    .iter()
                    .filter(|row| row["tract"] == "notification" && row["event"] == "show")
                    .count(),
                3
            );
        }
        let (status, listed) = api_call(&app, "GET", "/api/notifications", None).await;
        assert_eq!(status, StatusCode::OK);
        assert!(listed["items"].as_array().unwrap().is_empty());
    }

    #[test]
    fn the_work_key_stays_on_the_card_and_out_of_history() {
        let root = journal();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (_calls, _guard) = install_counting_sender(Arc::clone(&seen));
        let work_key = "quiet-work-key-7f3c9a";
        blocked(root.path(), work_key, Some("provider_key_invalid"));
        let rows = seen.lock().expect("rows");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["tract"], "notification");
        assert!(rows[0].to_string().contains(work_key));
        assert_eq!(
            rows[1],
            serde_json::json!({"tract": "notifications", "event": "changed"})
        );
        assert!(!rows[1].to_string().contains(work_key));
        let bytes = std::fs::read(root.path().join("health/notifications.json")).unwrap();
        assert!(!String::from_utf8(bytes).unwrap().contains(work_key));
    }

    #[test]
    fn the_card_sender_runs_after_the_history_lock_is_released() {
        let root = journal();
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_for_sender = Arc::clone(&calls);
        install_card_sender(Some(Arc::new(move |journal, _row| {
            calls_for_sender.fetch_add(1, Ordering::SeqCst);
            let bytes = std::fs::read(journal.join("health/notifications.json")).expect("history");
            assert!(bytes.windows(6).any(|window| window == b"active"));
            let _lock = solstone_core_journal_io::hold_lock(
                journal.join("health/notifications.lock"),
                solstone_core_journal_io::LockOptions {
                    timeout: Duration::from_millis(200),
                    ..solstone_core_journal_io::LockOptions::default()
                },
            )
            .expect("history lock is free while the card is sent");
            Err(std::io::Error::other("card transport unavailable"))
        })));
        let _guard = SenderGuard;
        blocked(
            root.path(),
            "quiet-work-key-7f3c9a",
            Some("provider_key_invalid"),
        );
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert!(root.path().join("health/notifications.json").exists());
    }

    #[test]
    fn a_missing_card_sender_still_uses_the_two_second_callosum_timeout() {
        install_card_sender(None);
        assert_eq!(SEND_TIMEOUT, Duration::from_secs(2));
        let root = journal();
        blocked(
            root.path(),
            "quiet-work-key-7f3c9a",
            Some("provider_key_invalid"),
        );
        assert!(root.path().join("health/notifications.json").exists());
        assert!(!root.path().join("health/callosum.sock").exists());
    }

    #[test]
    fn corrupt_history_still_sends_the_card_and_is_not_rewritten() {
        let root = journal();
        let path = root.path().join("health/notifications.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"not history").unwrap();
        let before = std::fs::read(&path).unwrap();
        let rows = Arc::new(Mutex::new(Vec::new()));
        let (calls, _guard) = install_counting_sender(Arc::clone(&rows));
        blocked(
            root.path(),
            "quiet-work-key-7f3c9a",
            Some("provider_key_invalid"),
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(rows.lock().expect("rows")[0]["tract"], "notification");
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(solstone_core_push::current_describe_episodes(root.path()).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
}
