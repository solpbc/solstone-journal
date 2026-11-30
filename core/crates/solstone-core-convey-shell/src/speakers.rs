// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::body::Body;
use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_journal_config::owner_zone;

use crate::JournalRoot;
use crate::asset_response;
use crate::assets;

pub async fn shell() -> Response {
    asset_response("/static/shell.html")
}

pub async fn shell_for_day(Path(day): Path<String>) -> Response {
    if day.len() == 8 && day.bytes().all(|byte| byte.is_ascii_digit()) {
        return shell().await;
    }
    empty_day_not_found_response()
}

/// Match Python's bare `return "", 404`, deliberately unlike the HTML fallback.
fn empty_day_not_found_response() -> Response {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::empty())
        .expect("empty speakers day response builds")
}

pub async fn workspace() -> Response {
    asset_response("/app/speakers/workspace")
}

pub async fn who_is_this() -> Response {
    asset_response("/app/speakers/static/who_is_this.js")
}

/// State does no journal work, so its speaker filter name is always null. The
/// segments response, which already reads the journal's entities, names the
/// filtered speaker instead.
pub async fn state(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    fixed_clock: Option<Extension<crate::FixedClock>>,
) -> Response {
    let copy = assets::copy_tables(crate::window_catalog::response_locale(locale));
    let speaker_copy: Value =
        serde_json::from_str(copy.speakers).expect("generated speaker copy parses");
    let zone = owner_zone(&journal.0);
    let now = fixed_clock
        .and_then(|Extension(clock)| clock.0)
        .unwrap_or_else(Timestamp::now);
    let today = solstone_core_time::day_key(now.to_zoned_datetime(zone).date());
    Json(json!({
        "today": today,
        "owner_min_statements": 30,
        "owner_status_routing_tokens": {"candidate": "candidate", "confirmed": "confirmed", "identity_needed": crate::speakers_owner::OWNER_IDENTITY_NEEDED_STATUS},
        "not_in_new_voices_copy": copy.not_in_new_voices,
        "speaker_copy": speaker_copy,
        "speaker_filter_name": Value::Null,
    }))
    .into_response()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    struct EstablishedJournal(tempfile::TempDir);

    impl EstablishedJournal {
        fn new() -> Self {
            let dir = tempfile::TempDir::new_in("/var/tmp").expect("temporary journal creates");
            fs::create_dir(dir.path().join("config")).expect("config directory creates");
            fs::write(
                dir.path().join("config/journal.json"),
                br#"{"setup":{"completed_at":1767225600}}"#,
            )
            .expect("journal config writes");
            Self(dir)
        }
    }

    async fn get(app: axum::Router, path: &str) -> axum::response::Response {
        app.oneshot(
            Request::get(path)
                .body(Body::empty())
                .expect("request builds"),
        )
        .await
        .expect("router responds")
    }

    #[tokio::test]
    async fn speakers_day_matches_python_empty_and_shell_responses() {
        let journal = EstablishedJournal::new();
        let app = crate::router(journal.0.path().to_path_buf());

        let invalid = get(app.clone(), "/app/speakers/notaday").await;
        assert_eq!(invalid.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            invalid.headers()["content-type"],
            "text/html; charset=utf-8"
        );
        assert!(
            to_bytes(invalid.into_body(), usize::MAX)
                .await
                .expect("invalid day body reads")
                .is_empty()
        );

        let valid = get(app.clone(), "/app/speakers/20260731").await;
        assert_eq!(valid.status(), StatusCode::OK);
        let valid_body = to_bytes(valid.into_body(), usize::MAX)
            .await
            .expect("valid day body reads");

        let shell = get(app, "/app/speakers/").await;
        assert_eq!(shell.status(), StatusCode::OK);
        let shell_body = to_bytes(shell.into_body(), usize::MAX)
            .await
            .expect("shell body reads");
        assert_eq!(valid_body, shell_body);
    }
}
