// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner notices arriving on Callosum: `owner_notice` / `raise` and `clear`.
//!
//! A producer announces a fact it positively knows, under a stable episode key,
//! with the words the owner reads. This turns it into at most one push and one
//! journal card per episode start, and one per end when the producer gives
//! words for it. The episode record lives in `solstone_core_push::owner_notice`.

use serde_json::{Map, Value, json};
use solstone_core_callosum::CallosumEnvelope;
use solstone_core_push::owner_notice::{self, NoticeText, Transition};
use time::OffsetDateTime;

pub(crate) const TRACT: &str = "owner_notice";

/// Card prefix, so an episode's start and end replace each other in place.
const CARD_KEY_PREFIX: &str = "owner_notice:";

/// A single episode across checks and restarts. No mailbox or system name
/// on a lock screen. Opening a past notice always reads current mail status.
pub(crate) fn mail_keyring(
    root: std::path::PathBuf,
    portal: String,
    active: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
) -> impl Fn(bool) -> bool + Send + Sync {
    use crate::window_catalog::{ENGLISH, text};
    const KEY: &str = "mail_keyring";
    move |blocked| {
        if !active() {
            return false;
        }
        let now = OffsetDateTime::now_utc();
        let transition = if blocked {
            owner_notice::raise(
                &root,
                &portal,
                KEY,
                &NoticeText {
                    title: text(ENGLISH, "journal.window.sources.email.keyring.push.title"),
                    body: text(ENGLISH, "journal.window.sources.email.keyring.push.body"),
                    open: Some("/app/sources/email".to_owned()),
                    history_target: None,
                    record_as_event: false,
                },
                now,
            )
        } else {
            owner_notice::clear(&root, &portal, KEY, None, now)
        };
        !matches!(transition, Transition::Unavailable)
    }
}

/// Apply one announcement and return the journal card to show, if any.
pub(crate) fn handle(
    journal: &std::path::Path,
    portal: &str,
    envelope: &CallosumEnvelope,
    now: OffsetDateTime,
) -> Option<Map<String, Value>> {
    if envelope.tract != TRACT {
        return None;
    }
    let key = field(envelope, "key")?;
    match envelope.event.as_str() {
        "raise" => {
            let text = text(envelope)?;
            let transition = owner_notice::raise(journal, portal, key, &text, now);
            // Already active is a repeat of a notice that was recorded. Marking
            // it here would publish a restored fact that did not raise again.
            if matches!(transition, Transition::Raised) {
                mark_access_published(journal, key);
            }
            match transition {
                Transition::Raised => Some(card(key, &text)),
                _ => None,
            }
        }
        "clear" => {
            let text = text(envelope);
            match owner_notice::clear(journal, portal, key, text.as_ref(), now) {
                Transition::Cleared => text.map(|text| card(key, &text)),
                _ => None,
            }
        }
        _ => None,
    }
}

fn field<'a>(envelope: &'a CallosumEnvelope, name: &str) -> Option<&'a str> {
    envelope
        .extra
        .get(name)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn text(envelope: &CallosumEnvelope) -> Option<NoticeText> {
    Some(NoticeText {
        title: field(envelope, "title")?.to_owned(),
        body: field(envelope, "message").unwrap_or_default().to_owned(),
        // Only a journal app path: a notice never opens anywhere else.
        open: field(envelope, "action")
            .filter(|path| {
                path.starts_with("/app/") && !path.contains("//") && !path.contains("..")
            })
            .map(str::to_owned),
        history_target: field(envelope, "history_target")
            .filter(|path| access_target(path))
            .map(str::to_owned),
        record_as_event: field(envelope, "record") == Some("event"),
    })
}

fn access_target(path: &str) -> bool {
    let Some(occurrence) = path
        .strip_prefix("/app/network?highlight=")
        .or_else(|| path.strip_prefix("/app/agents?highlight="))
    else {
        return false;
    };
    solstone_core_push::valid_hex_id(occurrence)
}

fn highlight_target(surface: &str, occurrence: &str) -> String {
    format!("/app/{surface}?highlight={occurrence}")
}

fn mark_access_published(journal: &std::path::Path, key: &str) {
    let Some(occurrence) = key.strip_prefix("access:") else {
        return;
    };
    if !solstone_core_push::valid_hex_id(occurrence) {
        return;
    }
    if solstone_core_journal_io::access_facts::mark_published(journal, occurrence).is_err() {
        log::warn!("access notice could not be marked");
    }
}

/// Raise each unpublished access fact once. A raise that is unavailable leaves
/// that fact unpublished and does not mark a different one.
pub(crate) fn recover_access_notices(journal: &std::path::Path, portal: &str, now: OffsetDateTime) {
    recover_access_notices_with(journal, now, |journal, key, text, now, _| {
        owner_notice::raise(journal, portal, key, text, now)
    });
}

fn recover_access_notices_with<F>(journal: &std::path::Path, now: OffsetDateTime, mut raise_fn: F)
where
    F: FnMut(&std::path::Path, &str, &NoticeText, OffsetDateTime, &str) -> Transition,
{
    let pending = match solstone_core_journal_io::access_facts::unpublished(journal) {
        Ok(pending) => pending,
        Err(_) => {
            log::warn!("access notice recover could not read its facts");
            return;
        }
    };
    for fact in pending {
        let open = match fact.kind.as_str() {
            "device" | "device_move" => "/app/network",
            "agent" => "/app/agents",
            _ => continue,
        };
        let text = recovered_text(&fact.kind, &fact.label, &fact.occurrence, open);
        match raise_fn(
            journal,
            &format!("access:{}", fact.occurrence),
            &text,
            now,
            &fact.occurrence,
        ) {
            Transition::Raised | Transition::AlreadyActive => {
                if solstone_core_journal_io::access_facts::mark_published(journal, &fact.occurrence)
                    .is_err()
                {
                    log::warn!("access notice could not be marked");
                }
            }
            Transition::Unavailable => {}
            Transition::Cleared | Transition::AlreadyClear => {}
        }
    }
}

fn recovered_text(kind: &str, label: &str, occurrence: &str, open: &str) -> NoticeText {
    use crate::window_catalog::{ENGLISH, strings, text};
    if kind == "device_move" {
        let (title, body) = crate::network::moved_copy(label);
        return NoticeText {
            title,
            body,
            open: Some(open.to_owned()),
            history_target: Some(highlight_target("network", occurrence)),
            record_as_event: true,
        };
    }
    let (named, unnamed, body) = if kind == "device" {
        (
            "journal.window.network.pair.success.named.device",
            "journal.window.network.success.heading.unnamed",
            "journal.window.network.notice.pair.body",
        )
    } else {
        (
            "journal.window.agents.notice.connected.named.title",
            "journal.window.agents.notice.connected.unnamed.title",
            "journal.window.agents.notice.connected.body",
        )
    };
    let title = if label.is_empty() {
        text(ENGLISH, unnamed)
    } else if kind == "device" {
        strings(ENGLISH, named, [("device_name", label)])
    } else {
        strings(ENGLISH, named, [("agent_name", label)])
    };
    NoticeText {
        title,
        body: text(ENGLISH, body),
        open: Some(open.to_owned()),
        history_target: Some(highlight_target(
            if kind == "device" {
                "network"
            } else {
                "agents"
            },
            occurrence,
        )),
        record_as_event: true,
    }
}

fn card(key: &str, text: &NoticeText) -> Map<String, Value> {
    let mut fields = Map::from_iter([
        ("app".to_owned(), json!("journal")),
        ("icon".to_owned(), json!("bell")),
        ("title".to_owned(), json!(text.title)),
        ("message".to_owned(), json!(text.body)),
        ("key".to_owned(), json!(format!("{CARD_KEY_PREFIX}{key}"))),
    ]);
    if let Some(open) = &text.open {
        fields.insert("action".to_owned(), json!(open));
    }
    fields
}

pub(crate) async fn network_access_highlight(
    axum::extract::Extension(root): axum::extract::Extension<
        std::sync::Arc<solstone_core_journal_io::JournalRoot>,
    >,
    basis: Option<axum::extract::Extension<solstone_core_convey_http::identity::AccessBasis>>,
    headers: axum::http::HeaderMap,
    raw_query: axum::extract::RawQuery,
    axum::extract::Path(occurrence): axum::extract::Path<String>,
) -> axum::response::Response {
    solstone_core_push::access_highlight::respond(
        "network",
        "device",
        solstone_core_push::access_highlight::RequestContext {
            journal: root.canonical_path().to_path_buf(),
            basis,
            headers,
            raw_query,
            occurrence,
        },
        device_highlight,
    )
    .await
}

fn device_highlight(
    journal: &std::path::Path,
    fact: &solstone_core_journal_io::access_facts::AccessFact,
) -> serde_json::Value {
    use solstone_core_sol_link::client_description::{cid_short_16, disambiguated_labels};
    use solstone_core_sol_link::client_description_store::read_descriptions;
    use solstone_core_sol_link::ledger::{AuthorizationLedger, AuthorizedClientsRead};

    let mut ledger = AuthorizationLedger::new(journal);
    let rows = match ledger.read_state() {
        AuthorizedClientsRead::Present(rows) => rows,
        AuthorizedClientsRead::Missing => Vec::new(),
        AuthorizedClientsRead::Unreadable
        | AuthorizedClientsRead::Malformed
        | AuthorizedClientsRead::DuplicateCid => {
            return json!({"banner": "quiet", "label": fact.label});
        }
    };
    let descriptions = read_descriptions(journal).unwrap_or_default();
    let canonical = disambiguated_labels(&rows, &descriptions, "");
    match rows.into_iter().find(|row| {
        solstone_core_journal_io::access_facts::sha256_hex(row.fingerprint.as_bytes())
            == fact.lookup
    }) {
        Some(row) => {
            let label = canonical
                .get(&row.fingerprint)
                .filter(|s| !s.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| {
                    let base = row.base_label().trim();
                    if base.is_empty() {
                        fact.label.trim().to_owned()
                    } else {
                        row.display_label()
                    }
                });
            json!({
                "card": row.fingerprint,
                "cid_short": cid_short_16(&row.fingerprint),
                "label": label,
            })
        }
        None => json!({"banner": "removed", "label": fact.label}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mail_lock_is_one_private_episode_across_restart_with_a_live_target_and_silent_clear() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let producer = |active| {
            mail_keyring(
                root.to_owned(),
                String::new(),
                std::sync::Arc::new(move || active),
            )
        };
        let keys = || owner_notice::active_keys(root, "mail_keyring");
        assert!(!producer(false)(true));
        assert!(keys().is_empty());
        assert!(producer(true)(true));
        assert!(producer(true)(true));
        assert_eq!(keys(), ["mail_keyring"]);
        assert!(solstone_core_push::has_target(root, "/app/sources/email"));
        let path = root.join("health/owner-notices.json");
        let saved = std::fs::read(&path).unwrap();
        // An I/O failure must leave the clear pending until a later check.
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(!producer(true)(false));
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, saved).unwrap();
        assert!(producer(true)(false));
        assert!(keys().is_empty());
    }

    fn envelope(event: &str, extra: Value) -> CallosumEnvelope {
        CallosumEnvelope {
            tract: TRACT.to_owned(),
            event: event.to_owned(),
            ts: None,
            extra: extra.as_object().cloned().unwrap_or_default(),
        }
    }

    #[test]
    fn a_raise_shows_once_and_a_worded_clear_replaces_it() {
        let journal = tempfile::tempdir().expect("journal");
        let now = OffsetDateTime::UNIX_EPOCH;
        let raise = envelope(
            "raise",
            json!({"key":"disk_low","title":"space is low","message":"free some up","action":"/app/health"}),
        );
        let first = handle(journal.path(), "", &raise, now).expect("first raise shows");
        assert_eq!(first["key"], "owner_notice:disk_low");
        assert_eq!(first["action"], "/app/health");
        assert!(handle(journal.path(), "", &raise, now).is_none());

        let clear = envelope("clear", json!({"key":"disk_low","title":"space is back"}));
        let cleared = handle(journal.path(), "", &clear, now).expect("worded clear shows");
        assert_eq!(cleared["key"], first["key"]);
        assert!(handle(journal.path(), "", &clear, now).is_none());
    }

    #[test]
    fn malformed_or_foreign_announcements_show_nothing() {
        let journal = tempfile::tempdir().expect("journal");
        let now = OffsetDateTime::UNIX_EPOCH;
        for event in [
            envelope("raise", json!({"title":"no key"})),
            envelope("raise", json!({"key":"k"})),
            envelope("other", json!({"key":"k","title":"t"})),
        ] {
            assert!(handle(journal.path(), "", &event, now).is_none());
        }
        for (key, action) in [("k1", "https://example.com"), ("k2", "/app/../secret")] {
            let offsite = envelope("raise", json!({"key":key,"title":"t","action":action}));
            let card = handle(journal.path(), "", &offsite, now).expect("shows");
            assert!(card.get("action").is_none(), "{action}");
        }
    }

    fn journal() -> tempfile::TempDir {
        tempfile::tempdir().expect("journal")
    }

    fn app(
        root: &std::path::Path,
        basis: solstone_core_convey_http::identity::AccessBasis,
    ) -> axum::Router {
        use axum::Extension;
        use axum::routing::get;
        use std::sync::Arc;
        axum::Router::new()
            .route(
                "/app/network/api/access-highlight/{occurrence}",
                get(super::network_access_highlight),
            )
            .layer(Extension(Arc::new(
                solstone_core_journal_io::JournalRoot::open(root).unwrap(),
            )))
            .layer(Extension(basis))
    }

    async fn read_response(response: axum::response::Response) -> (axum::http::StatusCode, String) {
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    fn highlight_api(surface: &str, occurrence: &str) -> String {
        format!("/app/{surface}/api/access-highlight/{occurrence}")
    }

    fn remember(journal: &std::path::Path, surface: &str, occurrence: &str) {
        let notice = envelope(
            "raise",
            json!({
                "key": format!("access:{occurrence}"),
                "title": "t",
                "message": "m",
                "action": format!("/app/{surface}"),
                "history_target": format!("/app/{surface}?highlight={occurrence}"),
                "record": "event",
            }),
        );
        assert!(handle(journal, "", &notice, OffsetDateTime::now_utc()).is_some());
    }

    #[tokio::test]
    async fn the_access_page_names_only_that_grant_and_escapes_a_hostile_label() {
        use axum::body::Body;
        use axum::http::Request;
        use solstone_core_convey_http::identity::{AccessBasis, Carrier};
        use solstone_core_journal_io::access_facts::{record_device, sha256_hex};
        use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
        use tower::ServiceExt;

        let journal = journal();
        let fingerprint = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let other = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let recorded = record_device(journal.path(), fingerprint, "phone").unwrap();
        record_device(journal.path(), other, "phone").unwrap();
        let mut ledger = AuthorizationLedger::new(journal.path());
        ledger
            .add(ClientEntry::new(
                fingerprint,
                "phone",
                "2026-01-01T00:00:00Z",
                "instance-a",
                ClientRole::Roleless,
            ))
            .unwrap();
        ledger
            .add(ClientEntry::new(
                other,
                "phone",
                "2026-01-01T00:00:00Z",
                "instance-b",
                ClientRole::Roleless,
            ))
            .unwrap();
        remember(journal.path(), "network", &recorded.occurrence);
        let router = app(journal.path(), AccessBasis::Localhost);
        let facts_before =
            std::fs::read(journal.path().join("health/access-notice-facts.json")).unwrap();
        let response = router
            .clone()
            .oneshot(
                Request::get(highlight_api("network", &recorded.occurrence))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = read_response(response).await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let present: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(present["card"], fingerprint);
        assert_eq!(present["cid_short"], "aaaaaaaaaaaaaaaa");
        assert_eq!(present["label"], "phone", "{body}");
        assert!(present.get("banner").is_none(), "{body}");
        assert!(!body.contains(other), "{body}");
        assert_eq!(
            std::fs::read(journal.path().join("health/access-notice-facts.json")).unwrap(),
            facts_before,
            "opening the highlight does not change the fact"
        );

        // Colliding owner labels disambiguate canonically with (cid6).
        let meta = solstone_core_sol_link::client_description::JournalIdentityMeta {
            name: None,
            version: "2.0.116".to_owned(),
        };
        solstone_core_sol_link::client_description_store::patch_owner_label(
            journal.path(),
            fingerprint,
            Some("Studio".to_owned()),
            OffsetDateTime::UNIX_EPOCH,
            meta.clone(),
        )
        .unwrap();
        solstone_core_sol_link::client_description_store::patch_owner_label(
            journal.path(),
            other,
            Some("studio".to_owned()),
            OffsetDateTime::UNIX_EPOCH,
            meta,
        )
        .unwrap();
        let response = router
            .clone()
            .oneshot(
                Request::get(highlight_api("network", &recorded.occurrence))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = read_response(response).await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let collided: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(collided["card"], fingerprint);
        assert_eq!(collided["cid_short"], "aaaaaaaaaaaaaaaa");
        assert_eq!(collided["label"], "Studio (aaaaaa)", "{body}");
        let mut agent_mismatch = Request::get(highlight_api("agents", &recorded.occurrence))
            .body(Body::empty())
            .unwrap();
        agent_mismatch
            .extensions_mut()
            .insert(AccessBasis::Localhost);
        let mismatch = solstone_core_mcp_endpoint::owner_routes(journal.path().to_path_buf())
            .oneshot(agent_mismatch)
            .await
            .unwrap();
        let (status, body) = read_response(mismatch).await;
        assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
        assert_eq!(body, "not found");

        let gone = record_device(
            journal.path(),
            "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
            "kept-name",
        )
        .unwrap();
        remember(journal.path(), "network", &gone.occurrence);
        let response = router
            .clone()
            .oneshot(
                Request::get(highlight_api("network", &gone.occurrence))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let (_, body) = read_response(response).await;
        let removed_body: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(removed_body["banner"], "removed");
        assert_eq!(removed_body["label"], "kept-name");
        assert!(removed_body.get("card").is_none(), "{body}");
        assert!(!body.contains("phone 1"), "{body}");
        assert!(!body.contains(fingerprint), "{body}");

        let hostile = "cc".repeat(16);
        let hostile_label = "<img src=x onerror=alert(1)>";
        std::fs::write(
            journal.path().join("health/access-notice-facts.json"),
            format!(
                r#"{{"version":1,"facts":[{{"occurrence":"{hostile}","kind":"device","lookup":"{}","label":"{hostile_label}","published":false}}]}}"#,
                sha256_hex(b"missing")
            ),
        )
        .unwrap();
        remember(journal.path(), "network", &hostile);
        let response = app(journal.path(), AccessBasis::Localhost)
            .oneshot(
                Request::get(highlight_api("network", &hostile))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let content_type = response
            .headers()
            .get(axum::http::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let (_, body) = read_response(response).await;
        assert_eq!(content_type.as_deref(), Some("application/json"));
        let hostile_body: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(hostile_body["label"], hostile_label);
        assert_eq!(hostile_body["banner"], "removed");

        for path in [
            format!("{}?x=1", highlight_api("network", &hostile)),
            format!("{}?%ZZ", highlight_api("network", &hostile)),
            highlight_api("network", &"AA".repeat(16)),
            "/app/network/api/access-highlight/abcd".to_owned(),
            highlight_api("network", &"d".repeat(32)),
        ] {
            let response = app(journal.path(), AccessBasis::Localhost)
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(
                response.headers().get(axum::http::header::CACHE_CONTROL),
                Some(&axum::http::HeaderValue::from_static("no-store"))
            );
            let (status, body) = read_response(response).await;
            assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
            assert_eq!(body, "not found");
        }
        // Bare trailing `?` stays equivalent to an empty query and preserves Cache-Control: no-store.
        let bare_query = app(journal.path(), AccessBasis::Localhost)
            .oneshot(
                Request::get(format!("{}?", highlight_api("network", &hostile)))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            bare_query.headers().get(axum::http::header::CACHE_CONTROL),
            Some(&axum::http::HeaderValue::from_static("no-store"))
        );
        assert_eq!(bare_query.status(), axum::http::StatusCode::OK);

        // Missing AccessBasis extension returns 403 with Cache-Control: no-store instead of 500.
        let missing_basis = axum::Router::new()
            .route(
                "/app/network/api/access-highlight/{occurrence}",
                axum::routing::get(network_access_highlight),
            )
            .layer(axum::Extension(std::sync::Arc::new(
                solstone_core_journal_io::JournalRoot::open(journal.path()).unwrap(),
            )))
            .oneshot(
                Request::get(highlight_api("network", &hostile))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing_basis.status(), axum::http::StatusCode::FORBIDDEN);
        assert_eq!(
            missing_basis
                .headers()
                .get(axum::http::header::CACHE_CONTROL),
            Some(&axum::http::HeaderValue::from_static("no-store"))
        );

        std::fs::write(journal.path().join("health/access-notice-facts.json"), b"{").unwrap();
        let response = app(journal.path(), AccessBasis::Localhost)
            .oneshot(
                Request::get(highlight_api("network", &hostile))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = read_response(response).await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(body, "{}");
        assert!(!body.contains(hostile_label), "{body}");
        assert!(!body.contains("kept-name"), "{body}");

        let response = app(
            journal.path(),
            AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            },
        )
        .oneshot(
            Request::get(highlight_api("network", &hostile))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
        let (status, body) = read_response(response).await;
        assert_eq!(status, axum::http::StatusCode::FORBIDDEN);
        assert!(!body.contains("kept-name"), "{body}");
        assert!(!body.contains(hostile_label), "{body}");
    }

    #[tokio::test]
    async fn an_agent_page_shows_that_grant_or_that_it_still_has_access() {
        use axum::body::Body;
        use axum::http::Request;
        use solstone_core_convey_http::identity::{AccessBasis, Carrier};
        use solstone_core_journal_io::access_facts::sha256_hex;
        use tower::ServiceExt;

        let journal = journal();
        let client = "https://agent.example/cimd.json";
        let subject = sha256_hex(client.as_bytes());
        let verifier = "A".repeat(43);
        std::fs::create_dir_all(journal.path().join("mcp-endpoint")).unwrap();
        std::fs::write(
            journal.path().join("mcp-endpoint/oauth.json"),
            format!(
                r#"{{"schema":2,"pairing_generation":0,"clients":[],"pending":[],"pairing":null,"grants":[{{"id":"grant-one","client_record_id":"rec","client_id":"{client}","access_verifier":"{verifier}","refresh_verifier":"{verifier}","refresh_generation":0,"revocation_generation":0,"access_expires_at":"2026-12-13T00:00:00Z","refresh_expires_at":"2026-12-13T00:00:00Z","created_at":"2026-01-02T03:04:05Z"}},{{"id":"grant-two","client_record_id":"rec","client_id":"{client}","access_verifier":"{verifier}","refresh_verifier":"{verifier}","refresh_generation":0,"revocation_generation":0,"access_expires_at":"2026-12-14T00:00:00Z","refresh_expires_at":"2026-12-14T00:00:00Z","created_at":"2026-06-07T08:09:10Z"}}]}}"#
            ),
        )
        .unwrap();
        let present = "a".repeat(32);
        let reused = "b".repeat(32);
        let removed_occurrence = "c".repeat(32);
        std::fs::create_dir_all(journal.path().join("health")).unwrap();
        std::fs::write(
            journal.path().join("health/access-notice-facts.json"),
            format!(
                r#"{{"version":1,"facts":[{{"occurrence":"{present}","kind":"agent","lookup":"grant-one","subject":"{subject}","label":"Agent","published":false}},{{"occurrence":"{reused}","kind":"agent","lookup":"grant-gone","subject":"{subject}","label":"Agent","published":false}},{{"occurrence":"{removed_occurrence}","kind":"agent","lookup":"grant-old","subject":"{}","label":"Agent","published":false}}]}}"#,
                sha256_hex(b"https://other.example/cimd.json")
            ),
        )
        .unwrap();
        remember(journal.path(), "agents", &present);
        remember(journal.path(), "agents", &reused);
        remember(journal.path(), "agents", &removed_occurrence);
        let router = solstone_core_mcp_endpoint::owner_routes(journal.path().to_path_buf());
        let ask = |occurrence: &str, basis: AccessBasis| {
            let mut request = Request::get(highlight_api("agents", occurrence))
                .body(Body::empty())
                .unwrap();
            request.extensions_mut().insert(basis);
            request
        };
        let (status, body) = read_response(
            router
                .clone()
                .oneshot(ask(
                    &present,
                    AccessBasis::PairingPeer {
                        carrier: Carrier::Direct,
                    },
                ))
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::FORBIDDEN);
        assert!(!body.contains(client), "{body}");
        assert!(!body.contains("grant-one"), "{body}");
        let (_, present_body) = read_response(
            router
                .clone()
                .oneshot(ask(&present, AccessBasis::Localhost))
                .await
                .unwrap(),
        )
        .await;
        let present_json: serde_json::Value = serde_json::from_str(&present_body).unwrap();
        assert_eq!(present_json["card"], "oauth:grant-one");
        assert!(
            present_json["label"].as_str().unwrap().contains("Agent"),
            "{present_body}"
        );
        assert!(present_body.contains("2026-01-02"), "{present_body}");
        assert!(!present_body.contains("2026-06-07"), "{present_body}");
        assert!(!present_body.contains(client), "{present_body}");
        assert!(!present_body.contains("grant-two"), "{present_body}");
        let (_, still_body) = read_response(
            router
                .clone()
                .oneshot(ask(&reused, AccessBasis::Localhost))
                .await
                .unwrap(),
        )
        .await;
        let still_json: serde_json::Value = serde_json::from_str(&still_body).unwrap();
        assert_eq!(still_json["banner"], "still");
        assert!(still_json.get("card").is_none(), "{still_body}");
        assert!(!still_body.contains("2026-06-07"), "{still_body}");
        assert!(!still_body.contains("grant-two"), "{still_body}");
        let (_, removed_body) = read_response(
            router
                .oneshot(ask(&removed_occurrence, AccessBasis::Localhost))
                .await
                .unwrap(),
        )
        .await;
        let removed_json: serde_json::Value = serde_json::from_str(&removed_body).unwrap();
        assert_eq!(removed_json["banner"], "removed");
        assert!(removed_json.get("card").is_none(), "{removed_body}");
        assert!(!removed_body.contains("2026-01-02"), "{removed_body}");
        assert!(!removed_body.contains("grant-one"), "{removed_body}");
    }

    #[tokio::test]
    async fn expiry_and_deletion_leave_access_and_do_not_reissue() {
        use axum::body::Body;
        use axum::http::{Request, StatusCode};
        use solstone_core_convey_http::identity::AccessBasis;
        use solstone_core_journal_io::access_facts::record_device;
        use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
        use tower::ServiceExt;

        let journal = journal();
        let fingerprint = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let recorded = record_device(journal.path(), fingerprint, "phone").unwrap();
        let mut ledger = AuthorizationLedger::new(journal.path());
        ledger
            .add(ClientEntry::new(
                fingerprint,
                "phone",
                "2026-01-01T00:00:00Z",
                "instance-a",
                ClientRole::Roleless,
            ))
            .unwrap();
        let occurrence = recorded.occurrence;
        let notice = envelope(
            "raise",
            json!({
                "key": format!("access:{occurrence}"),
                "title": "phone",
                "message": "paired",
                "action": "/app/network",
                "history_target": format!("/app/network?highlight={occurrence}"),
                "record": "event",
            }),
        );
        let now = OffsetDateTime::UNIX_EPOCH;
        assert!(handle(journal.path(), "", &notice, now).is_some());
        let kept = record_device(
            journal.path(),
            "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "tablet",
        )
        .unwrap();
        let ledger_before = AuthorizationLedger::new(journal.path()).snapshot().len();
        let history_before_get =
            std::fs::read(journal.path().join("health/notifications.json")).unwrap();
        let notifications = solstone_core_push::api_router(journal.path(), "")
            .layer(axum::Extension(AccessBasis::Localhost));
        let listed = notifications
            .clone()
            .oneshot(
                Request::get("/api/notifications")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = read_response(listed).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let listed: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert!(
            listed["items"].as_array().unwrap().is_empty(),
            "an event older than 90 days is filtered on GET"
        );
        // GET is strictly read-only: notifications.json is untouched on disk.
        assert_eq!(
            std::fs::read(journal.path().join("health/notifications.json")).unwrap(),
            history_before_get
        );
        // One-shot access event never wrote to health/owner-notices.json.
        assert!(!journal.path().join("health/owner-notices.json").exists());
        // Highlight returns 404 for the expired notice even before a mutating write persists GC.
        let (status, body) = read_response(
            app(journal.path(), AccessBasis::Localhost)
                .oneshot(
                    Request::get(highlight_api("network", &occurrence))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(!body.contains("phone"), "{body}");

        // A mutating write persists retention + GC, moves `access:` out of `episodes` into
        // `retired_episodes`, and still suppresses re-issue.
        let trigger = envelope(
            "raise",
            json!({
                "key": "disk_low:gc-trigger",
                "title": "disk",
                "message": "low",
                "action": "/app/settings",
            }),
        );
        assert!(handle(journal.path(), "", &trigger, OffsetDateTime::now_utc()).is_some());
        let stored: serde_json::Value = serde_json::from_slice(
            &std::fs::read(journal.path().join("health/notifications.json")).unwrap(),
        )
        .unwrap();
        let access_key = format!("access:{occurrence}");
        assert!(stored["episodes"].get(&access_key).is_none());
        assert!(
            stored["retired_episodes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry.as_str() == Some(&access_key))
        );
        assert!(handle(journal.path(), "", &notice, OffsetDateTime::now_utc()).is_none());
        let facts: serde_json::Value = serde_json::from_slice(
            &std::fs::read(journal.path().join("health/access-notice-facts.json")).unwrap(),
        )
        .unwrap();
        let rows = facts["facts"].as_array().unwrap();
        assert!(
            rows.iter().all(|row| row["occurrence"] != occurrence),
            "an expired notice does not keep its label after retention persists"
        );
        assert!(
            rows.iter()
                .any(|row| row["occurrence"] == kept.occurrence && row["published"] == false),
            "an unpublished fact stays for recovery"
        );
        assert_eq!(
            AuthorizationLedger::new(journal.path()).snapshot().len(),
            ledger_before
        );
        std::fs::write(
            journal.path().join("health/access-notice-facts.json"),
            format!(
                r#"{{"version":1,"facts":[{{"occurrence":"{occurrence}","kind":"device","lookup":"restored","label":"phone","published":false}},{{"occurrence":"{}","kind":"device","lookup":"kept","label":"tablet","published":false}}]}}"#,
                kept.occurrence
            ),
        )
        .unwrap();
        assert!(handle(journal.path(), "", &notice, OffsetDateTime::now_utc()).is_none());
        let restored: serde_json::Value = serde_json::from_slice(
            &std::fs::read(journal.path().join("health/access-notice-facts.json")).unwrap(),
        )
        .unwrap();
        assert!(
            restored["facts"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["occurrence"] == occurrence && row["published"] == false),
            "a restored unpublished fact is not replayed and is not dropped"
        );
        let stored: serde_json::Value = serde_json::from_slice(
            &std::fs::read(journal.path().join("health/notifications.json")).unwrap(),
        )
        .unwrap();
        assert!(
            stored["items"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["target"].as_str()
                    != Some(&format!("/app/network?highlight={occurrence}")))
        );

        let fresh = tempfile::tempdir().expect("journal");
        let recorded = record_device(fresh.path(), fingerprint, "phone").unwrap();
        let mut fresh_ledger = AuthorizationLedger::new(fresh.path());
        fresh_ledger
            .add(ClientEntry::new(
                fingerprint,
                "phone",
                "2026-01-01T00:00:00Z",
                "instance-a",
                ClientRole::Roleless,
            ))
            .unwrap();
        let occurrence = recorded.occurrence;
        let notice = envelope(
            "raise",
            json!({
                "key": format!("access:{occurrence}"),
                "title": "phone",
                "message": "paired",
                "action": "/app/network",
                "history_target": format!("/app/network?highlight={occurrence}"),
                "record": "event",
            }),
        );
        assert!(handle(fresh.path(), "", &notice, OffsetDateTime::now_utc()).is_some());
        let notifications = solstone_core_push::api_router(fresh.path(), "")
            .layer(axum::Extension(AccessBasis::Localhost));
        let listed = notifications
            .clone()
            .oneshot(
                Request::get("/api/notifications")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let (_, body) = read_response(listed).await;
        let listed: serde_json::Value = serde_json::from_str(&body).unwrap();
        let item = &listed["items"][0];
        let deleted = notifications
            .oneshot(
                Request::delete(format!(
                    "/api/notifications/{}",
                    item["id"].as_str().unwrap()
                ))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "protocol_version": 1,
                        "generation": listed["generation"],
                        "operation_id": "b".repeat(32),
                        "revision": item["revision"],
                        "attention_revision": item["attention_revision"],
                    })
                    .to_string(),
                ))
                .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = read_response(deleted).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(handle(fresh.path(), "", &notice, OffsetDateTime::now_utc()).is_none());
        let facts: serde_json::Value = serde_json::from_slice(
            &std::fs::read(fresh.path().join("health/access-notice-facts.json")).unwrap(),
        )
        .unwrap();
        assert!(
            facts["facts"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["occurrence"] != occurrence),
            "deleting the notice drops its published fact"
        );
        assert_eq!(AuthorizationLedger::new(fresh.path()).snapshot().len(), 1);
        let (status, body) = read_response(
            app(fresh.path(), AccessBasis::Localhost)
                .oneshot(
                    Request::get(highlight_api("network", &occurrence))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(!body.contains("phone"), "{body}");
    }

    #[test]
    fn recovering_a_move_preserves_the_warning_and_device_target() {
        use solstone_core_journal_io::access_facts;
        let journal = journal();
        let saved =
            access_facts::record_device_move(journal.path(), "sha256:local", "tablet").unwrap();
        let now = OffsetDateTime::UNIX_EPOCH;
        recover_access_notices(journal.path(), "", now);
        assert!(
            access_facts::unpublished(journal.path())
                .unwrap()
                .is_empty()
        );
        let history: serde_json::Value = serde_json::from_slice(
            &std::fs::read(journal.path().join("health/notifications.json")).unwrap(),
        )
        .unwrap();
        let target = highlight_target("network", &saved.occurrence);
        let item = history["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["target"] == target)
            .expect("recovered notice opens the device");
        let (title, body) = crate::network::moved_copy("tablet");
        assert_eq!(item["title"], title);
        assert_eq!(item["body"], body);
        let access_facts::FactsRead::Ready(rows) = access_facts::read_facts(journal.path()) else {
            panic!()
        };
        assert_eq!(rows[0].kind, "device");
    }

    #[test]
    fn an_unavailable_recover_does_not_mark_a_different_fact() {
        let journal = journal();
        let first = solstone_core_journal_io::access_facts::record_device(
            journal.path(),
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "phone",
        )
        .unwrap();
        let second = solstone_core_journal_io::access_facts::record_device(
            journal.path(),
            "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "tablet",
        )
        .unwrap();
        let blocked = first.occurrence.clone();
        recover_access_notices_with(
            journal.path(),
            OffsetDateTime::UNIX_EPOCH,
            |journal, key, text, now, occurrence| {
                if occurrence == blocked {
                    Transition::Unavailable
                } else {
                    owner_notice::raise(journal, "", key, text, now)
                }
            },
        );
        match solstone_core_journal_io::access_facts::read_facts(journal.path()) {
            solstone_core_journal_io::access_facts::FactsRead::Ready(facts) => {
                let first_row = facts
                    .iter()
                    .find(|fact| fact.occurrence == first.occurrence)
                    .unwrap();
                let second_row = facts
                    .iter()
                    .find(|fact| fact.occurrence == second.occurrence)
                    .unwrap();
                assert!(!first_row.published);
                assert!(second_row.published);
            }
            other => panic!("facts readable, got {other:?}"),
        }
    }
}
