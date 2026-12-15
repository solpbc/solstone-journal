// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared async handler for `/app/{network,agents}/api/access-highlight/{occurrence}`.

use std::path::{Path, PathBuf};

use axum::extract::{Extension, RawQuery};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::window_catalog;
use solstone_core_journal_io::access_facts::{self, AccessFact, FactsRead};

const LOCALE_HEADER: &str = "x-solstone-locale";

pub struct RequestContext {
    pub journal: PathBuf,
    pub basis: Option<Extension<AccessBasis>>,
    pub headers: HeaderMap,
    pub raw_query: RawQuery,
    pub occurrence: String,
}

pub async fn respond<F>(
    surface: &'static str,
    expected_kind: &'static str,
    ctx: RequestContext,
    resolve: F,
) -> Response
where
    F: FnOnce(&Path, &AccessFact) -> Value + Send + 'static,
{
    let admitted = matches!(ctx.basis, Some(Extension(ref b)) if require_access(b));
    if !admitted {
        let locale = request_locale(&ctx.headers);
        return with_no_store(
            (
                StatusCode::FORBIDDEN,
                window_catalog::text(
                    locale,
                    "journal.window.network.error.pairing.request.invalid.owner.access.is.required",
                ),
            )
                .into_response(),
        );
    }
    if ctx.raw_query.0.as_deref().is_some_and(|q| !q.is_empty())
        || !crate::valid_hex_id(&ctx.occurrence)
    {
        return not_found();
    }
    let journal = ctx.journal;
    let occurrence = ctx.occurrence;
    let lookup = tokio::task::spawn_blocking(move || {
        let target = format!("/app/{surface}?highlight={occurrence}");
        let facts = match access_facts::read_facts(&journal) {
            FactsRead::Missing => return None,
            FactsRead::Unreadable => {
                return crate::has_target(&journal, &target).then(|| json!({}));
            }
            FactsRead::Ready(facts) => facts,
        };
        let fact = facts
            .into_iter()
            .find(|fact| fact.occurrence == occurrence)?;
        if fact.kind != expected_kind {
            return None;
        }
        if !crate::has_target(&journal, &target) {
            return None;
        }
        Some(resolve(&journal, &fact))
    })
    .await;

    match lookup {
        Ok(Some(body)) => json_highlight(body),
        Ok(None) | Err(_) => not_found(),
    }
}

fn with_no_store(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn not_found() -> Response {
    with_no_store((StatusCode::NOT_FOUND, "not found").into_response())
}

fn json_highlight(body: Value) -> Response {
    let mut response = (
        StatusCode::OK,
        serde_json::to_string(&body).unwrap_or_else(|_| "{}".to_owned()),
    )
        .into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    with_no_store(response)
}

fn request_locale(headers: &HeaderMap) -> &'static str {
    let mut values = headers.get_all(LOCALE_HEADER).iter();
    let Some(value) = values.next().and_then(|value| value.to_str().ok()) else {
        return window_catalog::ENGLISH;
    };
    if values.next().is_some() {
        return window_catalog::ENGLISH;
    }
    window_catalog::packaged_locale(Some(value))
}
