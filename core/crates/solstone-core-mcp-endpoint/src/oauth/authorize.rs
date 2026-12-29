// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Authorization endpoint for journal-hosted MCP OAuth.

use std::net::IpAddr;
use std::path::Path;

use solstone_core_window_catalog::{html, language_tag, packaged_locale, text};
use tokio::sync::watch;

#[cfg(all(test, not(feature = "full-tests")))]
use super::cimd::CimdAttemptIo;
#[cfg(all(test, not(feature = "full-tests")))]
use super::dcr::resolve_or_register_cimd_client_with_io;
use super::dcr::{CimdRegistrationError, resolve_or_register_cimd_client};
use super::rate_limit::PairingFailureRecord;
use super::redirect::{RedirectHost, parse_redirect_uri, redirect_uri_is_allowed};
use super::store::{
    CodeClassification, ConsentChoice, IssuedAuthorization, OAuthStore, OAuthStoreError,
    RegisteredClient,
};
use super::urlparse::{query_value_encode, validate_cimd_url};
use super::{
    AUTHORIZE_MAX_BODY_BYTES, MAX_CLIENT_ID_BYTES, MAX_CODE_BYTES, MAX_STATE_BYTES, OAuthRuntime,
    parse_urlencoded_pairs, reject_non_identity_encoding,
};
use crate::agent_state::memory_source;
use crate::http1::{HttpRequest, HttpResponse};
use crate::owner_memories::source_memory_info;
use crate::permissions::{
    PermissionStore, ReadPermission, ReadScope, resolve_permission_facet_names,
};
#[cfg(all(test, not(feature = "full-tests")))]
use crate::tokens::RandomSource;
use crate::tokens::TokenStore;

const AUTHORIZE_CSP: &str = "default-src 'none'; style-src 'self' 'unsafe-inline'; font-src 'self'; form-action 'self'; frame-ancestors 'none'";
const TOKENS_CSS: &str =
    include_str!("../../../solstone-core-convey-shell/assets/static/tokens.css");
const TOKENS_DARK_CSS: &str =
    include_str!("../../../solstone-core-convey-shell/assets/static/tokens-dark.css");
const AUTHORIZE_CSS: &str = r#"
*,*::before,*::after{box-sizing:border-box}
:root:lang(ko){word-break:keep-all;overflow-wrap:break-word}
body{margin:0;background:var(--cream);color:var(--ink);font:16px/1.5 var(--font-body);-webkit-font-smoothing:antialiased}
main{max-width:580px;margin:36px auto;background:var(--cream-bright);border:1px solid var(--hairline-2);border-radius:var(--radius);padding:26px 24px}
h1{font:700 26px/1.18 var(--font-display);margin:0 0 8px;color:var(--ink)}
:root:lang(vi) h1{line-height:1.35}
h2{font:700 15px/1.3 var(--font-body);margin:18px 0 8px;color:var(--ink)}
.sub{margin:0 0 16px;font-size:15px;color:var(--ink-soft)}
.sub strong{color:var(--ink);font-weight:600}
.muted{color:var(--ink-faint);font-size:13.5px;margin:8px 0 0}
.foot-note{margin-top:14px}
.sr-only{position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0}
.step-row{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:8px;margin-bottom:10px}
.step-label{font-size:13px;font-weight:600;color:var(--ink-faint)}
.matched{display:inline-flex;align-items:center;gap:6px;font-size:13px;font-weight:600;color:var(--success-ink);background:var(--success-wash);border-radius:7px;padding:3px 9px}
.field-label{display:block;font-weight:600;font-size:14.5px;color:var(--ink);margin-bottom:4px}
.field-hint{margin:0 0 8px}
.code-input{display:block;width:100%;min-height:54px;padding:12px 14px;font-family:var(--font-mono);font-size:22px;font-weight:700;letter-spacing:.16em;text-transform:uppercase;text-align:center;color:var(--ink);background:var(--paper);border:1.5px solid var(--hairline-2);border-radius:10px}
.code-input::placeholder{color:var(--ink-faint);opacity:.6;font-weight:500}
.code-input:focus-visible{outline:2.5px solid var(--focus);outline-offset:2px;border-color:var(--orange-ink)}
.error{background:var(--danger-wash);border-left:4px solid var(--danger);border-radius:0 8px 8px 0;padding:11px 13px;margin:12px 0;font-size:14.5px;color:var(--ink)}
.cta-row{display:flex;flex-wrap:wrap;gap:10px;margin-top:20px}
.btn{appearance:none;display:inline-flex;align-items:center;justify-content:center;gap:8px;min-height:46px;padding:10px 18px;border-radius:var(--radius-sm);border:1.5px solid var(--hairline-2);background:var(--paper);color:var(--ink);font:600 15px/1.2 var(--font-body);text-decoration:none;cursor:pointer}
.btn:hover{border-color:var(--orange-ink)}
.btn.primary{background:var(--orange);border-color:var(--orange);color:var(--ink-on-brand);font:700 16px/1.2 var(--font-body)}
.btn.primary:hover{background:color-mix(in srgb,var(--orange) 92%,var(--ink));border-color:color-mix(in srgb,var(--orange) 92%,var(--ink))}
form .cta-row .btn{width:100%}
.btn:focus-visible{outline:2.5px solid var(--focus);outline-offset:2px}
.steps{margin:18px 0 0;padding-left:22px}
.steps li{margin:8px 0;line-height:1.5}
.actions{display:flex;flex-wrap:wrap;gap:12px;margin-top:24px}
.tabs-3{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:4px;background:var(--cream);padding:4px;border-radius:10px;border:1px solid var(--hairline-2)}
.tab-radio{position:relative;display:flex;align-items:center;justify-content:center;min-height:44px;padding:8px 6px;border-radius:7px;font-size:14.5px;font-weight:600;color:var(--ink-soft);cursor:pointer;text-align:center}
.tab-radio:hover{color:var(--ink)}
.tab-radio input{position:absolute;width:1px;height:1px;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0}
.tab-radio:has(input:checked){background:var(--paper);color:var(--ink);font-weight:700;box-shadow:inset 0 0 0 1.5px var(--orange-ink),0 1px 3px rgba(26,26,26,.08)}
.tab-radio:has(input:focus-visible){outline:2.5px solid var(--focus);outline-offset:2px}
.mode-wrap:not(:has(.tabs-3 input[value="everyday"]:checked)) .panel-everyday,
.mode-wrap:not(:has(.tabs-3 input[value="everything"]:checked)) .panel-everything,
.mode-wrap:not(:has(.tabs-3 input[value="custom"]:checked)) .panel-custom,
.mode-wrap:not(:has(.tabs-3 input[value="everyday"]:checked)) .cta-everyday,
.mode-wrap:not(:has(.tabs-3 input[value="everything"]:checked)) .cta-everything,
.mode-wrap:not(:has(.tabs-3 input[value="custom"]:checked)) .cta-custom{display:none}
.receipt-box{background:var(--paper);border:1px solid var(--hairline-2);border-radius:10px;padding:14px 16px;margin-top:12px}
.receipt-row{display:grid;grid-template-columns:92px 1fr;gap:8px;padding:8px 0;border-bottom:1px solid var(--hairline);font-size:14px}
.receipt-row.is-stacked{grid-template-columns:1fr;gap:8px}
.receipt-row:first-child{padding-top:0}
.receipt-row:last-child{border-bottom:0;padding-bottom:0}
.receipt-k{color:var(--ink-faint);font-weight:600}
.receipt-v{color:var(--ink)}
.receipt-note{display:block;font-size:12.5px;color:var(--ink-faint);font-weight:400;margin-top:2px;line-height:1.45}
.diff-head{display:flex;align-items:baseline;justify-content:space-between;gap:8px}
.diff-count{font-size:12.5px;font-weight:600;color:var(--ink-faint)}
.diff-band{padding-top:6px}
.diff-band+.diff-band{margin-top:8px;padding-top:8px;border-top:1px dashed var(--hairline-2)}
.diff-band-label{display:flex;align-items:baseline;justify-content:space-between;gap:6px;font-size:12px;font-weight:600;color:var(--ink-faint);margin:0 0 5px}
.diff-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:5px 10px}
.diff-item{display:flex;align-items:baseline;gap:5px;font-size:13.5px;line-height:1.32;min-width:0}
.diff-item.is-on{color:var(--ink);font-weight:500}
.diff-item.is-on .diff-icon{color:var(--success-ink);font-weight:700;flex-shrink:0}
.diff-item.is-off{color:var(--ink-faint);font-weight:400}
.diff-item.is-off .diff-icon{color:var(--ink-faint);font-weight:600;flex-shrink:0}
.diff-item.is-off s{text-decoration:line-through;text-decoration-thickness:1.5px;text-decoration-color:currentColor}
.facets-card{margin-top:8px;background:var(--paper);border:1px solid var(--hairline-2);border-radius:10px;padding:10px 14px}
.facets-box{margin-top:8px;padding:10px 0 4px;border-top:1px solid var(--hairline)}
.facets-card:has(> .check-row > input:checked) .facets-box{display:none}
.facets-title{font-size:13px;font-weight:600;color:var(--ink-faint);margin:0 0 8px}
.facets-list{display:flex;flex-wrap:wrap;gap:8px}
.facet-pill{display:inline-flex;align-items:center;gap:7px;padding:8px 12px;min-height:44px;border-radius:9px;border:1.5px solid var(--hairline-2);background:var(--cream-bright);cursor:pointer;font-size:14.5px;font-weight:500;color:var(--ink)}
.facet-pill:has(input:checked){border-color:var(--orange-ink);background:var(--orange-wash);font-weight:600}
.facet-pill input{accent-color:var(--orange-ink);width:16px;height:16px;margin:0}
.facet-dot{width:9px;height:9px;border-radius:50%;display:inline-block;flex-shrink:0}
.kind-drawer{margin-top:8px;background:var(--paper);border:1px solid var(--hairline-2);border-radius:10px;padding:14px}
.group-head{font-size:13px;font-weight:700;color:var(--ink-faint);margin:14px 0 6px;padding-bottom:4px;border-bottom:1px solid var(--hairline)}
.group-head:first-child{margin-top:0}
.kind-item{border-bottom:1px solid var(--hairline);padding:8px 0}
.kind-item:last-child{border-bottom:0;padding-bottom:2px}
.check-row{display:flex;align-items:flex-start;gap:10px;min-height:44px;padding:4px 2px;cursor:pointer}
.check-row input{margin:3px 0 0;width:18px;height:18px;accent-color:var(--orange-ink);flex-shrink:0}
.check-main{flex:1;min-width:0}
.check-label{display:block;font-weight:600;font-size:15px;color:var(--ink)}
.check-desc{display:block;font-size:13px;color:var(--ink-soft);margin-top:1px}
.sub-wrap{border:0;margin:4px 0 4px 28px;padding:8px 12px;border-left:2px solid var(--hairline-2);background:var(--cream-bright);border-radius:0 8px 8px 0}
.kind-item:not(:has(> .check-row > input:checked)) .sub-wrap{display:none}
.sub-legend{font-size:12.5px;font-weight:600;color:var(--ink-faint);padding:0;margin:0 0 4px}
.edit-fold{margin-top:14px;background:var(--paper);border:1px solid var(--hairline-2);border-radius:10px}
.edit-fold>summary{list-style:none;cursor:pointer;padding:12px 14px;min-height:46px;display:flex;align-items:center;justify-content:space-between;gap:10px;font-weight:600;font-size:14.5px;color:var(--ink)}
.edit-fold>summary::-webkit-details-marker{display:none}
.sum-link{font-size:13.5px;font-weight:600;color:var(--orange-text-aa);text-decoration:underline;text-underline-offset:.18em;flex-shrink:0}
.edit-body{padding:4px 14px 14px;border-top:1px solid var(--hairline)}
@media(max-width:520px){
body{background:var(--cream-bright)}
main{margin:0;border:0;border-radius:0;padding:20px 16px 24px;min-height:100vh}
h1{font-size:23px}
.actions{flex-direction:column}
.actions .btn{width:100%}
.tab-radio{font-size:13.5px;padding:8px 4px}
.receipt-row{grid-template-columns:1fr;gap:2px}
.diff-grid{grid-template-columns:repeat(2,minmax(0,1fr));gap:5px 8px}
.diff-grid.is-extras{display:flex;flex-wrap:wrap;gap:5px 14px}
}
"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConsentPreset {
    Everyday,
    Everything,
    Custom,
}

#[derive(Clone, PartialEq, Eq)]
struct ConsentSelection {
    preset: ConsentPreset,
    scope: &'static str,
    facets: Vec<String>,
    categories: Vec<String>,
    places_precision: solstone_core_format::content::kinds::PlacesPrecision,
    tiles: bool,
}

impl ConsentSelection {
    fn initial() -> Self {
        Self {
            preset: ConsentPreset::Everyday,
            scope: "whole_journal",
            facets: Vec::new(),
            categories: solstone_core_format::content::kinds::default_permission_words()
                .map(str::to_owned)
                .collect(),
            places_precision: solstone_core_format::content::kinds::PlacesPrecision::Full,
            tiles: false,
        }
    }
}

fn has_pair(pairs: &[(String, String)], key: &str, value: &str) -> bool {
    pairs.iter().any(|(k, v)| k == key && v == value)
}

/// Which half of the consent flow a page serves. Step 1 asks for the pairing
/// code alone for both new connections and reconnects; the journal's facets
/// and existing-agent identity appear only once the code verifies.
#[derive(Clone, PartialEq, Eq)]
enum ConsentStage {
    Code {
        wrong_code: bool,
    },
    Choose {
        incomplete: bool,
    },
    Confirm {
        name: String,
        short_key: String,
        memory_count: usize,
        live_holder: bool,
        /// What the agent can get now, as opposed to what the form holds.
        saved: Option<ConsentSelection>,
        incomplete: bool,
    },
}

fn checked(selected: bool) -> &'static str {
    if selected { " checked" } else { "" }
}

const COMFORTAA: &[u8] =
    include_bytes!("../../../solstone-core-convey-shell/assets/static/Comfortaa-Variable.woff2");

pub(crate) fn design_css() -> HttpResponse {
    let tokens = TOKENS_CSS.replace(
        "url('Comfortaa-Variable.woff2')",
        "url('/authorize/assets/Comfortaa-Variable.woff2')",
    );
    let combined = format!("{tokens}\n{TOKENS_DARK_CSS}\n{AUTHORIZE_CSS}");
    HttpResponse::bytes(200, "OK", "text/css; charset=utf-8", combined.into_bytes()).with_header(
        "Cache-Control",
        "public, max-age=604800, immutable".to_owned(),
    )
}

pub(crate) fn comfortaa() -> HttpResponse {
    HttpResponse::bytes(200, "OK", "font/woff2", COMFORTAA.to_vec()).with_header(
        "Cache-Control",
        "public, max-age=604800, immutable".to_owned(),
    )
}

/// GET `/authorize`.
pub(crate) async fn get_authorize(
    request: &HttpRequest,
    source: IpAddr,
    oauth: &OAuthRuntime,
    shutdown: &mut watch::Receiver<bool>,
) -> HttpResponse {
    let locale = packaged_locale(request.header("X-Solstone-Locale").ok().flatten());
    if let Err(response) = require_pairing_window(locale, oauth) {
        return response;
    }
    let Some(pairs) = parse_get_pairs(request) else {
        return local_error(locale, "journal.window.oauth.error.start");
    };
    let Some(client_id) = field(&pairs, "client_id").filter(|value| !value.is_empty()) else {
        return local_error(locale, "journal.window.oauth.error.start");
    };
    let client = match resolve_live(oauth, source, client_id, shutdown).await {
        Ok(client) => client,
        Err(_) => return local_error(locale, "journal.window.oauth.error.start"),
    };
    finish_authorize_get(locale, request, &pairs, client, source, oauth)
}

/// GET `/authorize` with injected CIMD I/O.
#[cfg(all(test, not(feature = "full-tests")))]
pub(crate) async fn get_authorize_with_io<IO: CimdAttemptIo>(
    request: &HttpRequest,
    source: IpAddr,
    oauth: &OAuthRuntime,
    shutdown: &mut watch::Receiver<bool>,
    io: IO,
    random: &dyn RandomSource,
) -> HttpResponse {
    let locale = packaged_locale(request.header("X-Solstone-Locale").ok().flatten());
    if let Err(response) = require_pairing_window(locale, oauth) {
        return response;
    }
    let Some(pairs) = parse_get_pairs(request) else {
        return local_error(locale, "journal.window.oauth.error.start");
    };
    let Some(client_id) = field(&pairs, "client_id").filter(|value| !value.is_empty()) else {
        return local_error(locale, "journal.window.oauth.error.start");
    };
    let client =
        match resolve_authorize_client(oauth, source, client_id, shutdown, io, random).await {
            Ok(client) => client,
            Err(_) => return local_error(locale, "journal.window.oauth.error.start"),
        };
    finish_authorize_get(locale, request, &pairs, client, source, oauth)
}

fn parse_get_pairs(request: &HttpRequest) -> Option<Vec<(String, String)>> {
    let pairs = parse_urlencoded_pairs(query_from_target(&request.target))?;
    if oversize_authorize_get_fields(&pairs) {
        return None;
    }
    Some(pairs)
}

/// Registration and authorization answer only while the owner has a pairing
/// code open for this door. Outside that window nothing about the request is
/// parsed, no client metadata is fetched and nothing is stored.
fn require_pairing_window(locale: &str, oauth: &OAuthRuntime) -> Result<(), HttpResponse> {
    match oauth.store.pairing_window_open(&oauth.binding()) {
        Ok(true) => Ok(()),
        Ok(false) => Err(pairing_window_closed(locale)),
        Err(_) => Err(local_error(
            locale,
            "journal.window.oauth.error.unavailable",
        )),
    }
}

/// The page a browser gets when no pairing code is open. It says nothing
/// about the journal behind it.
fn pairing_window_closed(locale: &str) -> HttpResponse {
    html_status(
        locale,
        403,
        "Forbidden",
        &format!(
            "<h1>{}</h1><p class=\"muted\">{}</p><ol class=\"steps\"><li>{}</li><li>{}</li><li>{}</li></ol><div class=\"actions\"><a class=\"btn primary\" href=\"\">{}</a><a class=\"btn\" href=\"solstone://journal\">{}</a></div>",
            html(locale, "journal.window.oauth.closed.heading"),
            html(locale, "journal.window.oauth.closed.instructions"),
            html(locale, "journal.window.oauth.closed.step.one"),
            html(locale, "journal.window.oauth.closed.step.two"),
            html(locale, "journal.window.oauth.closed.step.three"),
            html(locale, "journal.window.oauth.closed.continue"),
            html(locale, "journal.window.oauth.closed.open.app"),
        ),
    )
}

fn finish_authorize_get(
    locale: &str,
    request: &HttpRequest,
    pairs: &[(String, String)],
    client: RegisteredClient,
    source: IpAddr,
    oauth: &OAuthRuntime,
) -> HttpResponse {
    let Some(redirect_uri) = field(pairs, "redirect_uri").filter(|value| !value.is_empty()) else {
        return local_error(locale, "journal.window.oauth.error.start");
    };
    if !redirect_uri_is_allowed(redirect_uri, &client.redirect_uris) {
        return local_error(locale, "journal.window.oauth.error.start");
    }
    let state = field(pairs, "state");
    let issuer = match oauth.published_origin(request) {
        Ok(issuer) => issuer,
        Err(response) => return response,
    };
    let expected_resource = match &oauth.resource_origin {
        super::ResourceOrigin::Fixed(_) | super::ResourceOrigin::Byo { .. } => {
            canonical_resource(oauth)
        }
        super::ResourceOrigin::Request => format!("{issuer}/mcp"),
    };
    if field(pairs, "response_type") != Some("code")
        || field(pairs, "code_challenge_method") != Some("S256")
        || field(pairs, "code_challenge").is_none_or(|value| value.is_empty())
        || field(pairs, "resource") != Some(expected_resource.as_str())
    {
        return error_redirect(redirect_uri, "invalid_request", state, &issuer);
    }
    let code_challenge = field(pairs, "code_challenge").expect("challenge present");
    let stored_resource = canonical_resource(oauth);
    match oauth.store.create_transaction_at_door(
        &oauth.binding(),
        &client.id,
        redirect_uri,
        &stored_resource,
        &issuer,
        code_challenge,
        "S256",
        state,
        &oauth.source_cohort(source),
    ) {
        Ok(transaction_id) => consent_page(
            locale,
            &client,
            redirect_uri,
            &transaction_id,
            oauth,
            ConsentStage::Code { wrong_code: false },
            &ConsentSelection::initial(),
        ),
        Err(OAuthStoreError::NoActivePairing) => pairing_window_closed(locale),
        Err(OAuthStoreError::Quota) => {
            error_redirect(redirect_uri, "temporarily_unavailable", state, &issuer)
        }
        Err(_) => error_redirect(redirect_uri, "server_error", state, &issuer),
    }
}

/// POST `/authorize`.
pub(crate) fn post_authorize(
    request: &HttpRequest,
    source: IpAddr,
    oauth: &OAuthRuntime,
) -> HttpResponse {
    let locale = packaged_locale(request.header("X-Solstone-Locale").ok().flatten());
    if let Err(response) = reject_non_identity_encoding(request) {
        return response;
    }
    if request.body.len() > AUTHORIZE_MAX_BODY_BYTES {
        return HttpResponse::error(
            413,
            "Payload Too Large",
            &text(locale, "journal.window.oauth.error.form.size"),
        )
        .with_header("Vary", "X-Solstone-Locale".to_owned());
    }
    let Ok(body) = std::str::from_utf8(&request.body) else {
        return local_error(locale, "journal.window.oauth.error.unavailable");
    };
    let Some(pairs) = parse_urlencoded_pairs(body) else {
        return local_error(locale, "journal.window.oauth.error.unavailable");
    };
    let transaction_id = field(&pairs, "transaction_id").unwrap_or("");
    let pairing_code = field(&pairs, "pairing_code").unwrap_or("");
    if transaction_id.is_empty()
        || transaction_id.len() > MAX_CODE_BYTES
        || pairing_code.len() > MAX_CODE_BYTES
    {
        return expired_error(locale);
    }
    if pairing_code.is_empty() {
        return post_verified_choice(locale, &pairs, transaction_id, oauth);
    }
    let generation = match oauth.store.pairing_generation() {
        Ok(generation) => generation,
        Err(_) => return local_error(locale, "journal.window.oauth.error.unavailable"),
    };
    oauth.pairing_limiter.prune_generation(generation);
    if oauth.pairing_limiter.is_limited(source, generation) {
        return too_many_wrong_codes(locale);
    }

    // Step 1 always verifies the pairing code alone and transitions to Step 2
    // without issuing a grant on Step 1. Facets and reconnect identity stay
    // hidden until the code matches.
    let classification = match oauth
        .store
        .classify_presented_code(pairing_code, &oauth.binding())
    {
        Ok(c) => c,
        Err(_) => return local_error(locale, "journal.window.oauth.error.unavailable"),
    };

    let outcome = oauth
        .store
        .verify_pairing(transaction_id, pairing_code, &oauth.binding());
    match (classification, outcome) {
        (
            CodeClassification::Matched {
                reconnect_to: Some(target),
            },
            Ok(verified_id),
        ) => render_confirm_page(locale, &verified_id, &target, oauth, None, false),
        (CodeClassification::Matched { reconnect_to: None }, Ok(verified_id)) => pending_page(
            locale,
            &verified_id,
            oauth,
            ConsentStage::Choose { incomplete: false },
            &ConsentSelection::initial(),
        ),
        (CodeClassification::NoMatch, Ok(_)) => {
            local_error(locale, "journal.window.oauth.error.unavailable")
        }
        (_, Err(OAuthStoreError::PairingMismatch)) => {
            if oauth.pairing_limiter.record_failure(source, generation)
                == PairingFailureRecord::JustTripped
            {
                let _ = oauth.store.lock_pairing_code();
                return too_many_wrong_codes(locale);
            }
            match oauth
                .store
                .pending_authorization(transaction_id, &oauth.binding())
            {
                Ok(Some(pending)) => consent_page(
                    locale,
                    &pending.client,
                    &pending.redirect_uri,
                    transaction_id,
                    oauth,
                    ConsentStage::Code { wrong_code: true },
                    &ConsentSelection::initial(),
                ),
                Ok(None) => local_error(locale, "journal.window.oauth.error.attempts"),
                Err(_) => local_error(locale, "journal.window.oauth.error.unavailable"),
            }
        }
        (_, Err(error)) => pairing_error(locale, error),
    }
}

/// Step 2 of consent: the pairing code already verified, and the owner submits
/// a preset (`everyday` / `everything`) or custom facets and kinds.
fn post_verified_choice(
    locale: &str,
    pairs: &[(String, String)],
    transaction_id: &str,
    oauth: &OAuthRuntime,
) -> HttpResponse {
    // A consent page rendered by another version may still be open.
    if !cfg!(feature = "glow-dev")
        && pairs
            .iter()
            .any(|(key, value)| (key == "category" || key == "grant_version") && value == "glows")
    {
        return local_error(locale, "journal.window.oauth.error.agent.code");
    }
    if !cfg!(feature = "tiles-dev")
        && (pairs.iter().any(|(key, _)| key == "tiles")
            || has_pair(pairs, "grant_version", "tiles"))
    {
        return local_error(locale, "journal.window.oauth.error.agent.code");
    }
    let _ = crate::agent_state::ensure_tile_permission_migrated(&oauth.journal_root, false);
    let has_tiles_version =
        cfg!(feature = "tiles-dev") && has_pair(pairs, "grant_version", "tiles");
    let has_glows_version = has_pair(pairs, "grant_version", "glows");
    let reconnect_to = oauth
        .store
        .pending_reconnect_to(transaction_id, &oauth.binding())
        .unwrap_or(None);

    let names: Vec<String> = pairs
        .iter()
        .filter(|(key, _)| key == "facet")
        .map(|(_, value)| value.clone())
        .collect();
    let all_facets =
        field(pairs, "all_facets") == Some("1") || field(pairs, "scope") == Some("whole_journal");
    let custom_scope = if all_facets {
        "whole_journal"
    } else {
        "facets"
    };

    if let Some(target) = reconnect_to {
        let places_precision = chosen_places_precision(pairs);
        let categories = chosen_categories(pairs, places_precision);
        let tiles_choice = if has_tiles_version {
            Some(has_pair(pairs, "tiles", "1"))
        } else {
            None
        };
        let tiles_selected = tiles_choice.unwrap_or(false);
        let selection = ConsentSelection {
            preset: ConsentPreset::Custom,
            scope: custom_scope,
            facets: names.clone(),
            categories: categories.clone(),
            places_precision,
            tiles: tiles_selected,
        };
        let incomplete = (!tiles_selected && categories.is_empty())
            || (!categories.is_empty() && custom_scope == "facets" && names.is_empty());
        if incomplete {
            return match oauth.store.complete_confirm_pairing(
                transaction_id,
                None,
                &oauth.binding(),
            ) {
                Err(OAuthStoreError::InvalidGrant) => {
                    local_error(locale, "journal.window.oauth.error.agent.code")
                }
                Err(error) => pairing_error(locale, error),
                Ok(_) => render_confirm_page(
                    locale,
                    transaction_id,
                    &target,
                    oauth,
                    Some(&selection),
                    true,
                ),
            };
        }
        let read = if categories.is_empty() {
            None
        } else {
            let scope = if custom_scope == "whole_journal" {
                ReadScope::WholeJournal
            } else {
                match resolve_permission_facet_names(&oauth.journal_root, &names) {
                    Ok(ids) => ReadScope::Facets { ids },
                    Err(_) => {
                        return local_error(locale, "journal.window.oauth.error.facets");
                    }
                }
            };
            Some(ReadPermission { categories, scope })
        };
        match oauth.store.complete_confirm_pairing(
            transaction_id,
            Some(ConsentChoice {
                read,
                tiles: tiles_choice,
            }),
            &oauth.binding(),
        ) {
            Ok(Some(issued)) => success_redirect(&issued),
            Ok(None) => render_confirm_page(
                locale,
                transaction_id,
                &target,
                oauth,
                Some(&selection),
                false,
            ),
            Err(OAuthStoreError::InvalidGrant) => {
                local_error(locale, "journal.window.oauth.error.agent.code")
            }
            Err(error) => pairing_error(locale, error),
        }
    } else {
        let preset = match field(pairs, "preset") {
            Some("everyday") => ConsentPreset::Everyday,
            Some("everything") => ConsentPreset::Everything,
            _ => ConsentPreset::Custom,
        };
        let (permission, tiles_choice) = match preset {
            ConsentPreset::Everyday => (
                Some(ReadPermission::default_whole_journal()),
                if cfg!(feature = "tiles-dev") {
                    Some(has_tiles_version)
                } else {
                    None
                },
            ),
            ConsentPreset::Everything => (
                Some(ReadPermission {
                    categories: solstone_core_format::content::kinds::everything_permission_words()
                        .into_iter()
                        .filter(|word| word != "glows" || has_glows_version)
                        .filter(|word| {
                            word != "transaction_rows"
                                || has_pair(pairs, "grant_version", "transaction_rows")
                        })
                        .collect(),
                    scope: ReadScope::WholeJournal,
                }),
                if cfg!(feature = "tiles-dev") {
                    Some(has_tiles_version)
                } else {
                    None
                },
            ),
            ConsentPreset::Custom => {
                let places_precision = chosen_places_precision(pairs);
                let categories = chosen_categories(pairs, places_precision);
                let tiles_selected = has_tiles_version && has_pair(pairs, "tiles", "1");
                let selection = ConsentSelection {
                    preset: ConsentPreset::Custom,
                    scope: custom_scope,
                    facets: names.clone(),
                    categories: categories.clone(),
                    places_precision,
                    tiles: tiles_selected,
                };
                let incomplete = (!tiles_selected && categories.is_empty())
                    || (!categories.is_empty() && custom_scope == "facets" && names.is_empty());
                if incomplete {
                    return pending_page(
                        locale,
                        transaction_id,
                        oauth,
                        ConsentStage::Choose { incomplete: true },
                        &selection,
                    );
                }
                let read = if categories.is_empty() {
                    None
                } else {
                    let scope = if custom_scope == "whole_journal" {
                        ReadScope::WholeJournal
                    } else {
                        match resolve_permission_facet_names(&oauth.journal_root, &names) {
                            Ok(ids) => ReadScope::Facets { ids },
                            Err(_) => {
                                return local_error(locale, "journal.window.oauth.error.facets");
                            }
                        }
                    };
                    Some(ReadPermission { categories, scope })
                };
                let tiles_choice = if cfg!(feature = "tiles-dev") {
                    Some(tiles_selected)
                } else {
                    None
                };
                (read, tiles_choice)
            }
        };
        match oauth.store.complete_verified_pairing(
            transaction_id,
            permission,
            tiles_choice,
            &oauth.binding(),
        ) {
            Ok(issued) => success_redirect(&issued),
            Err(error) => pairing_error(locale, error),
        }
    }
}

struct ConfirmTargetInfo {
    name: String,
    short_key: String,
    memory_count: usize,
    live_holder: bool,
    saved: Option<ConsentSelection>,
}

fn resolve_confirm_target(
    locale: &str,
    root: &Path,
    target: &str,
) -> Result<ConfirmTargetInfo, HttpResponse> {
    let (hex, target_grant_id) = if let Some(id) = target.strip_prefix("oauth:") {
        let src = memory_source(root, target)
            .map_err(|_| local_error(locale, "journal.window.oauth.error.unavailable"))?;
        (src.component().to_string(), Some(id))
    } else if let Some(hex) = target.strip_prefix("source:") {
        (hex.to_string(), None)
    } else {
        return Err(local_error(
            locale,
            "journal.window.oauth.error.unavailable",
        ));
    };

    let short_key = hex.chars().take(4).collect::<String>();
    let (memory_count, memory_label) = source_memory_info(root, &hex);

    let live_tokens = TokenStore::open(root)
        .list()
        .map_err(|_| local_error(locale, "journal.window.oauth.error.unavailable"))?;
    let live_grants = OAuthStore::open(root)
        .list_grants()
        .map_err(|_| local_error(locale, "journal.window.oauth.error.unavailable"))?;

    let mut live_name = None;
    let mut live_holder = false;

    for token in live_tokens {
        let conn = format!("bearer:{}", token.id);
        if let Ok(src) = memory_source(root, &conn)
            && src.component() == hex
        {
            live_holder = true;
            if live_name.is_none() {
                live_name = Some(token.label);
            }
        }
    }

    for grant in live_grants {
        let conn = format!("oauth:{}", grant.id);
        if let Ok(src) = memory_source(root, &conn)
            && src.component() == hex
        {
            live_holder = true;
            if live_name.is_none() {
                live_name = grant.client_name;
            }
        }
    }

    let name = live_name.or(memory_label).unwrap_or_else(|| {
        text(
            solstone_core_window_catalog::ENGLISH,
            "journal.window.agents.status.text.an.earlier.agent",
        )
    });

    let saved = if let Some(id) = target_grant_id {
        let perm_store = PermissionStore::open(root);
        let key = format!("oauth:{id}");
        let existing_tiles = if cfg!(feature = "tiles-dev") {
            match crate::agent_state::tile_suggestions_enabled(root, &key) {
                Ok(enabled) => enabled,
                Err(_) => {
                    return Err(local_error(
                        locale,
                        "journal.window.oauth.error.unavailable",
                    ));
                }
            }
        } else {
            false
        };
        let existing_read = match perm_store.get_permission(&key) {
            Ok(Some(record)) => record.read,
            Ok(None) => None,
            Err(_) => {
                return Err(local_error(
                    locale,
                    "journal.window.oauth.error.unavailable",
                ));
            }
        };
        match existing_read {
            Some(read_perm) => {
                let (scope, facets) = match read_perm.scope {
                    ReadScope::WholeJournal => ("whole_journal", Vec::new()),
                    ReadScope::Facets { ids } => {
                        let mut names = Vec::new();
                        if let Ok(declared) = solstone_core_facets::list_declared_facet_names(root)
                        {
                            for d_name in declared {
                                if let Ok(Some(decl)) =
                                    solstone_core_facets::read_facet_declaration(root, &d_name)
                                    && let Some(fid) =
                                        decl.value().get("id").and_then(|v| v.as_str())
                                    && ids.iter().any(|target_id| target_id == fid)
                                {
                                    names.push(d_name);
                                }
                            }
                        }
                        ("facets", names)
                    }
                };
                let places_precision =
                    solstone_core_format::content::kinds::places_precision_admitted(
                        &read_perm.categories,
                    )
                    .unwrap_or(solstone_core_format::content::kinds::PlacesPrecision::Full);
                let mut categories = read_perm.categories;
                // A grant from before the profile pics choice reads them without
                // the word. Name it, so an untouched form keeps them.
                if solstone_core_format::content::kinds::profile_pics_admitted(&categories)
                    && !categories.iter().any(|word| word == "profile_pics")
                {
                    categories.push("profile_pics".to_owned());
                }
                Some(ConsentSelection {
                    preset: ConsentPreset::Custom,
                    scope,
                    facets,
                    categories,
                    places_precision,
                    tiles: existing_tiles,
                })
            }
            None if existing_tiles => Some(ConsentSelection {
                preset: ConsentPreset::Custom,
                scope: "whole_journal",
                facets: Vec::new(),
                categories: Vec::new(),
                places_precision: solstone_core_format::content::kinds::PlacesPrecision::Full,
                tiles: true,
            }),
            None => None,
        }
    } else {
        None
    };

    Ok(ConfirmTargetInfo {
        name,
        short_key,
        memory_count,
        live_holder,
        saved,
    })
}

fn render_confirm_page(
    locale: &str,
    transaction_id: &str,
    target: &str,
    oauth: &OAuthRuntime,
    attempted: Option<&ConsentSelection>,
    incomplete: bool,
) -> HttpResponse {
    let _ = crate::agent_state::ensure_tile_permission_migrated(&oauth.journal_root, false);
    let info = match resolve_confirm_target(locale, &oauth.journal_root, target) {
        Ok(info) => info,
        Err(resp) => return resp,
    };
    let selection = attempted
        .cloned()
        .or_else(|| info.saved.clone())
        .unwrap_or_else(ConsentSelection::initial);
    pending_page(
        locale,
        transaction_id,
        oauth,
        ConsentStage::Confirm {
            name: info.name,
            short_key: info.short_key,
            memory_count: info.memory_count,
            live_holder: info.live_holder,
            saved: info.saved,
            incomplete,
        },
        &selection,
    )
}

fn chosen_places_precision(
    pairs: &[(String, String)],
) -> solstone_core_format::content::kinds::PlacesPrecision {
    use solstone_core_format::content::kinds::PlacesPrecision;
    match field(pairs, "places_precision") {
        Some(value) => {
            PlacesPrecision::from_wire_value(value).unwrap_or(PlacesPrecision::NamesOnly)
        }
        None => PlacesPrecision::Full,
    }
}

fn chosen_categories(
    pairs: &[(String, String)],
    places_precision: solstone_core_format::content::kinds::PlacesPrecision,
) -> Vec<String> {
    let mut categories: Vec<String> = pairs
        .iter()
        .filter(|(key, value)| {
            key == "category"
                && solstone_core_format::content::AdmittedCategory::from_stored_word(value)
                    .is_some()
        })
        .map(|(_, value)| value.clone())
        .collect();
    // Strip any child option whose parent kind is not ticked (CSS-hidden child
    // boxes still submit in zero-JS HTML forms).
    let parents: std::collections::HashSet<String> = categories.iter().cloned().collect();
    categories.retain(|word| {
        solstone_core_format::content::AdmittedCategory::from_stored_word(word)
            .and_then(|cat| cat.kind_spec().option_of())
            .is_none_or(|parent| parents.contains(parent))
    });
    solstone_core_format::content::kinds::record_profile_pics_choice(&mut categories);
    solstone_core_format::content::kinds::record_places_precision_choice(
        &mut categories,
        Some(places_precision),
    );
    categories
}

fn pending_page(
    locale: &str,
    transaction_id: &str,
    oauth: &OAuthRuntime,
    stage: ConsentStage,
    selection: &ConsentSelection,
) -> HttpResponse {
    let requires_verified = matches!(
        stage,
        ConsentStage::Choose { .. } | ConsentStage::Confirm { .. }
    );
    match oauth
        .store
        .pending_authorization(transaction_id, &oauth.binding())
    {
        Ok(Some(pending)) if pending.pairing_verified == requires_verified => consent_page(
            locale,
            &pending.client,
            &pending.redirect_uri,
            transaction_id,
            oauth,
            stage,
            selection,
        ),
        Ok(_) => expired_error(locale),
        Err(_) => local_error(locale, "journal.window.oauth.error.unavailable"),
    }
}

/// The code is locked after too many wrong guesses; only a new one helps.
fn too_many_wrong_codes(locale: &str) -> HttpResponse {
    html_status(
        locale,
        429,
        "Too Many Requests",
        &format!(
            "<h1>{}</h1><p class=\"muted\">{}</p>",
            html(locale, "journal.window.oauth.error.locked.heading"),
            html(locale, "journal.window.oauth.error.locked")
        ),
    )
}

fn expired_error(locale: &str) -> HttpResponse {
    local_error(locale, "journal.window.oauth.error.expired")
}

fn pairing_error(locale: &str, error: OAuthStoreError) -> HttpResponse {
    match error {
        OAuthStoreError::PairingLocked => local_error(locale, "journal.window.oauth.error.code"),
        OAuthStoreError::TransactionNotFound
        | OAuthStoreError::TransactionExpired
        | OAuthStoreError::TransactionExhausted
        | OAuthStoreError::InvalidToken => expired_error(locale),
        OAuthStoreError::NoActivePairing => {
            local_error(locale, "journal.window.oauth.error.no.code")
        }
        _ => local_error(locale, "journal.window.oauth.error.unavailable"),
    }
}

#[cfg(all(test, not(feature = "full-tests")))]
async fn resolve_authorize_client<IO: CimdAttemptIo>(
    oauth: &OAuthRuntime,
    source: IpAddr,
    client_id: &str,
    shutdown: &mut watch::Receiver<bool>,
    io: IO,
    random: &dyn RandomSource,
) -> Result<RegisteredClient, CimdRegistrationError> {
    if validate_cimd_url(client_id).is_ok() {
        resolve_or_register_cimd_client_with_io(
            oauth, source, client_id, None, shutdown, io, random,
        )
        .await
        .map(|resolved| resolved.client)
    } else {
        match oauth.lookup_client_by_cimd_url(client_id) {
            Ok(Some(client)) => Ok(client),
            Ok(None) => Err(CimdRegistrationError::Fetch),
            Err(error) => Err(CimdRegistrationError::Store(error)),
        }
    }
}

async fn resolve_live(
    oauth: &OAuthRuntime,
    source: IpAddr,
    client_id: &str,
    shutdown: &mut watch::Receiver<bool>,
) -> Result<RegisteredClient, CimdRegistrationError> {
    if validate_cimd_url(client_id).is_ok() {
        resolve_or_register_cimd_client(oauth, source, client_id, None, shutdown)
            .await
            .map(|resolved| resolved.client)
    } else {
        match oauth.lookup_client_by_cimd_url(client_id) {
            Ok(Some(client)) => Ok(client),
            Ok(None) => Err(CimdRegistrationError::Fetch),
            Err(error) => Err(CimdRegistrationError::Store(error)),
        }
    }
}

fn oversize_authorize_get_fields(pairs: &[(String, String)]) -> bool {
    for (name, value) in pairs {
        let cap = match name.as_str() {
            "client_id" | "redirect_uri" | "resource" => MAX_CLIENT_ID_BYTES,
            "state" => MAX_STATE_BYTES,
            "code_challenge" | "transaction_id" | "pairing_code" => MAX_CODE_BYTES,
            _ => continue,
        };
        if value.len() > cap {
            return true;
        }
    }
    false
}

fn field<'a>(pairs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

fn query_from_target(target: &str) -> &str {
    match target.split_once('?') {
        Some((_, query)) => query
            .split_once('#')
            .map(|(query, _)| query)
            .unwrap_or(query),
        None => "",
    }
}

fn canonical_resource(oauth: &OAuthRuntime) -> String {
    oauth.binding().canonical().to_owned()
}

fn html_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for char in value.chars() {
        match char {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn html_status(locale: &str, status: u16, reason: &'static str, body: &str) -> HttpResponse {
    html_status_with_csp(locale, status, reason, body, AUTHORIZE_CSP.to_owned())
}

/// The consent page's policy also admits the origin its form finally lands on.
///
/// A successful consent answers the form POST with a redirect to the client's
/// callback, which is on another origin. Browsers apply `form-action` to every
/// hop of that redirect, so a policy of `'self'` alone makes the browser refuse
/// the redirect and the sign-in never completes. The callback origin comes from
/// the closed redirect grammar, so it can never widen the policy past that one
/// admitted origin.
fn consent_csp(callback_origin: Option<&str>) -> String {
    match callback_origin {
        Some(origin) => AUTHORIZE_CSP.replace(
            "form-action 'self'",
            &format!("form-action 'self' {origin}"),
        ),
        None => AUTHORIZE_CSP.to_owned(),
    }
}

fn html_status_with_csp(
    locale: &str,
    status: u16,
    reason: &'static str,
    body: &str,
    csp: String,
) -> HttpResponse {
    let lang = language_tag(locale);
    HttpResponse::html(
        status,
        reason,
        format!(
            "<!DOCTYPE html><html lang=\"{lang}\"><head><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><link rel=\"stylesheet\" href=\"/authorize/assets/design.css?v=4\"></head><body><main>{body}</main></body></html>"
        ),
    )
    .with_header("Cache-Control", "no-store".to_owned())
    .with_header("Vary", "X-Solstone-Locale".to_owned())
    .with_header("Content-Security-Policy", csp)
    .with_header("X-Frame-Options", "DENY".to_owned())
}

fn local_error(locale: &str, id: &str) -> HttpResponse {
    html_status(
        locale,
        400,
        "Bad Request",
        &format!("<p>{}</p>", html_escape(&text(locale, id))),
    )
}

mod page;
use page::consent_page;

fn redirect_host_label(parsed: &super::redirect::ParsedRedirectUri) -> String {
    let host = match parsed.host {
        RedirectHost::Localhost => "localhost",
        RedirectHost::V4Loopback => "127.0.0.1",
        RedirectHost::Claude => "claude.ai",
        RedirectHost::ChatGpt => "chatgpt.com",
        RedirectHost::Gemini => "oauth-redirect.googleusercontent.com",
        RedirectHost::Grok => "grok.com",
        RedirectHost::Thunderbolt => "app.thunderbolt.io",
    };
    match parsed.port {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    }
}

fn redirect_origin(parsed: &super::redirect::ParsedRedirectUri) -> String {
    let scheme = match parsed.scheme {
        super::redirect::RedirectScheme::Http => "http",
        super::redirect::RedirectScheme::Https => "https",
    };
    format!("{scheme}://{}", redirect_host_label(parsed))
}

fn error_redirect(
    redirect_uri: &str,
    error: &str,
    state: Option<&str>,
    issuer: &str,
) -> HttpResponse {
    let mut params = vec![("error", error), ("iss", issuer)];
    if let Some(state) = state {
        params.push(("state", state));
    }
    redirect_to(redirect_uri, &params)
}

fn success_redirect(issued: &IssuedAuthorization) -> HttpResponse {
    let mut params = vec![
        ("code", issued.code.as_str()),
        ("iss", issued.issuer.as_str()),
    ];
    if let Some(state) = issued.state.as_deref() {
        params.push(("state", state));
    }
    redirect_to(&issued.redirect_uri, &params)
}

fn redirect_to(base: &str, params: &[(&str, &str)]) -> HttpResponse {
    let mut location = base.to_owned();
    let mut separator = if base.contains('?') { '&' } else { '?' };
    for (name, value) in params {
        location.push(separator);
        separator = '&';
        location.push_str(&query_value_encode(name));
        location.push('=');
        location.push_str(&query_value_encode(value));
    }
    HttpResponse::empty(302, "Found")
        .with_header("Location", location)
        .with_header("Cache-Control", "no-store".to_owned())
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::io;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::pin::Pin;
    use std::task::{Context, Poll};

    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    use sha2::{Digest, Sha256};
    use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
    use tokio::sync::watch;

    use super::{comfortaa, design_css, get_authorize_with_io, post_authorize};
    use crate::http1::{HttpMethod, HttpRequest, HttpResponse};
    use crate::oauth::cimd::CimdAttemptIo;
    use crate::oauth::rate_limit::PairingFailureRecord;
    use crate::oauth::urlparse::query_value_encode;
    use crate::oauth::{AUTHORIZE_MAX_BODY_BYTES, OAuthRuntime};
    use crate::tokens::SystemRandomSource;

    const CIMD_URL: &str = "https://client.example/cimd.json";
    const SOURCE: IpAddr = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 10));
    const ORIGIN: &str = "https://mcp.test";
    const REDIRECT: &str = "http://127.0.0.1/callback";

    fn journal_root() -> tempfile::TempDir {
        tempfile::Builder::new()
            .prefix("solstone-mcp-authorize-")
            .tempdir_in(crate::test_scratch())
            .unwrap()
    }

    /// A solstone.me runtime whose owner has a pairing code open, the only
    /// time registration and authorization answer at all.
    fn runtime(journal: &tempfile::TempDir) -> OAuthRuntime {
        let oauth = closed_runtime(journal);
        oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        oauth
    }

    /// A solstone.me runtime with no pairing code open.
    fn closed_runtime(journal: &tempfile::TempDir) -> OAuthRuntime {
        OAuthRuntime::new(journal.path(), ORIGIN.to_owned())
    }

    fn pkce_challenge() -> String {
        URL_SAFE_NO_PAD.encode(Sha256::digest(b"pkce-verifier"))
    }

    fn header<'a>(response: &'a HttpResponse, name: &str) -> Option<&'a str> {
        response
            .extra_headers
            .iter()
            .find(|(candidate, _)| candidate.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn body_text(response: &HttpResponse) -> String {
        String::from_utf8(response.body.clone()).unwrap()
    }

    fn public_addr() -> SocketAddr {
        SocketAddr::from((Ipv4Addr::new(8, 8, 8, 8), 443))
    }

    fn cimd_http(name: &str) -> Vec<u8> {
        let body = format!(
            r#"{{"client_id":"{CIMD_URL}","redirect_uris":["{REDIRECT}"],"client_name":"{name}"}}"#
        );
        format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .into_bytes()
    }

    struct FakeConnection {
        data: Vec<u8>,
        offset: usize,
    }

    impl AsyncRead for FakeConnection {
        fn poll_read(
            mut self: Pin<&mut Self>,
            _context: &mut Context<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            if self.offset >= self.data.len() {
                return Poll::Ready(Ok(()));
            }
            let remaining = self.data.len() - self.offset;
            let take = remaining.min(buf.remaining());
            buf.put_slice(&self.data[self.offset..self.offset + take]);
            self.offset += take;
            Poll::Ready(Ok(()))
        }
    }

    impl AsyncWrite for FakeConnection {
        fn poll_write(
            self: Pin<&mut Self>,
            _context: &mut Context<'_>,
            buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            Poll::Ready(Ok(buf.len()))
        }
        fn poll_flush(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }
        fn poll_shutdown(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    struct FakeIo {
        response: Vec<u8>,
        fail: bool,
    }

    impl FakeIo {
        fn ok(name: &str) -> Self {
            Self {
                response: cimd_http(name),
                fail: false,
            }
        }
        fn fail() -> Self {
            Self {
                response: Vec::new(),
                fail: true,
            }
        }
    }

    impl CimdAttemptIo for FakeIo {
        type Socket = ();
        type Connection = FakeConnection;

        async fn resolve(&mut self, _host: &str, _port: u16) -> io::Result<Vec<SocketAddr>> {
            Ok(vec![public_addr()])
        }
        async fn connect(&mut self, _address: SocketAddr) -> io::Result<Self::Socket> {
            Ok(())
        }
        async fn tls(
            &mut self,
            _socket: Self::Socket,
            _server_name: &str,
        ) -> io::Result<Self::Connection> {
            if self.fail {
                return Err(io::Error::other("CIMD TLS failed"));
            }
            Ok(FakeConnection {
                data: self.response.clone(),
                offset: 0,
            })
        }
    }

    fn get_request(query: &str) -> HttpRequest {
        let mut request = HttpRequest::from_test_parts(HttpMethod::Get, Vec::new(), Vec::new());
        request.target = format!("/authorize?{query}");
        request
    }

    fn post_request(body: &str) -> HttpRequest {
        HttpRequest::from_test_parts(HttpMethod::Post, Vec::new(), body.as_bytes().to_vec())
    }

    fn authorize_query(extra: &[(&str, &str)]) -> String {
        let challenge = pkce_challenge();
        let mut params = vec![
            ("client_id", CIMD_URL),
            ("redirect_uri", REDIRECT),
            ("response_type", "code"),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
            ("resource", "https://mcp.test/mcp"),
        ];
        for (name, value) in extra {
            if let Some(existing) = params.iter_mut().find(|(key, _)| key == name) {
                existing.1 = value;
            } else {
                params.push((name, value));
            }
        }
        params
            .into_iter()
            .map(|(name, value)| format!("{name}={}", query_value_encode(value)))
            .collect::<Vec<_>>()
            .join("&")
    }

    async fn get_with(oauth: &OAuthRuntime, io: FakeIo, query: &str) -> HttpResponse {
        let (_tx, mut shutdown) = watch::channel(false);
        get_authorize_with_io(
            &get_request(query),
            SOURCE,
            oauth,
            &mut shutdown,
            io,
            &SystemRandomSource,
        )
        .await
    }

    fn hidden_transaction_id(body: &str) -> String {
        let marker = "name=\"transaction_id\" value=\"";
        let start = body.find(marker).expect("hidden transaction_id") + marker.len();
        let end = body[start..].find('"').expect("value terminator") + start;
        body[start..end].to_owned()
    }

    #[tokio::test(start_paused = true)]
    async fn get_happy_path_renders_consent_with_security_headers() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let response = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, Some("text/html; charset=utf-8"));
        let body = body_text(&response);
        // Step 1 asks for the pairing code alone — no kinds, facets, or mark.
        assert_eq!(body.matches("name=\"pairing_code\"").count(), 1);
        assert!(!body.contains("name=\"category\""));
        assert!(!body.contains("name=\"facet\""));
        assert!(!body.contains("name=\"scope\""));
        assert!(body.contains("/authorize/assets/design.css?v=4"));
        assert!(body.contains("<meta name=\"viewport\""));
        assert!(body.contains("name=\"transaction_id\""));
        assert!(!body.contains("name=\"client_id\""));
        assert!(!body.contains("name=\"redirect_uri\""));
        assert_eq!(header(&response, "Cache-Control"), Some("no-store"));
        assert_eq!(header(&response, "X-Frame-Options"), Some("DENY"));
        let csp = header(&response, "Content-Security-Policy").unwrap();
        assert!(csp.contains("frame-ancestors 'none'"));
        // The consent form's redirect lands on the client's callback origin, and
        // browsers refuse that hop unless form-action admits it.
        assert!(
            csp.contains("form-action 'self' http://127.0.0.1;"),
            "{csp}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn get_with_no_code_open_starts_nothing_and_fetches_nothing() {
        let journal = journal_root();
        let oauth = closed_runtime(&journal);
        // A fetch would fail and answer 400; the closed door answers before any fetch.
        let query = authorize_query(&[
            ("client_id", "https://evil.example/meta.json"),
            ("state", "LEAK_SENTINEL_999"),
        ]);
        let response = get_with(&oauth, FakeIo::fail(), &query).await;
        assert_eq!(response.status, 403);
        assert_eq!(header(&response, "Cache-Control"), Some("no-store"));
        assert_eq!(header(&response, "X-Frame-Options"), Some("DENY"));
        assert_eq!(
            header(&response, "Content-Security-Policy"),
            Some(super::AUTHORIZE_CSP)
        );
        let body = body_text(&response);
        assert!(body.contains("/authorize/assets/design.css?v=4"), "{body}");
        assert!(
            body.contains("<a class=\"btn primary\" href=\"\">"),
            "{body}"
        );
        assert!(
            body.contains("<a class=\"btn\" href=\"solstone://journal\">"),
            "{body}"
        );
        assert!(body.contains("<ol class=\"steps\">"), "{body}");
        assert!(!body.contains("LEAK_SENTINEL_999"), "{body}");
        assert!(!body.contains("evil.example"), "{body}");
        assert!(!body.contains("class=\"mark"), "{body}");
        assert!(!body.contains("name=\"pairing_code\""));
        assert!(!body.contains("transaction_id"));
        assert!(
            !journal.path().join("mcp-endpoint/oauth.json").exists(),
            "a closed door stores nothing"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn only_a_live_code_for_this_door_opens_it_and_using_it_closes_it() {
        let journal = journal_root();
        let oauth = closed_runtime(&journal);
        oauth
            .store
            .generate_pairing_code_with_door("local")
            .unwrap();
        let other_door = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        assert_eq!(
            other_door.status, 403,
            "a code for this computer opens nothing here"
        );

        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let open = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        assert_eq!(open.status, 200);
        let transaction_id = hidden_transaction_id(&body_text(&open));
        let step1 = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&transaction_id),
                pairing.code
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(
            step1.status, 200,
            "the right code advances to step 2 and consumes the code"
        );
        let verified_id = hidden_transaction_id(&body_text(&step1));
        assert_ne!(verified_id, transaction_id);

        let after = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        assert_eq!(after.status, 403, "a used code closes the door again");

        let connected = post_authorize(
            &post_request(&format!(
                "transaction_id={}&preset=everyday",
                query_value_encode(&verified_id),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(connected.status, 302);
    }

    #[tokio::test(start_paused = true)]
    async fn glows_in_fresh_everything_only() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        let tx = hidden_transaction_id(&body_text(&get));
        let page = body_text(&post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&tx),
                query_value_encode(&pairing.code)
            )),
            SOURCE,
            &oauth,
        ));
        let tx = hidden_transaction_id(&page);
        assert!(page.contains(r#"name="grant_version" value="transaction_rows""#));
        let version = if page.contains(r#"name="grant_version" value="glows""#) {
            "&grant_version=glows"
        } else {
            ""
        };
        let response = post_authorize(
            &post_request(&format!(
                "transaction_id={tx}&preset=everything&grant_version=transaction_rows{version}"
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(response.status, 302);
        let location = header(&response, "Location").unwrap();
        let code = location
            .split(['?', '&'])
            .find_map(|s| s.strip_prefix("code="))
            .unwrap();
        oauth
            .store
            .redeem_authorization_code(
                code,
                CIMD_URL,
                REDIRECT,
                "https://mcp.test/mcp",
                "pkce-verifier",
                &oauth.binding(),
            )
            .unwrap();
        let grant = oauth.store.list_grants().unwrap().pop().unwrap();
        let read = crate::permissions::PermissionStore::open(journal.path())
            .get_permission(&format!("oauth:{}", grant.id))
            .unwrap()
            .unwrap()
            .read
            .unwrap();
        assert!(read.categories.iter().any(|s| s == "transaction_rows"));
        assert_eq!(
            read.categories.iter().any(|s| s == "glows"),
            cfg!(feature = "glow-dev")
        );
        assert!(
            !read
                .categories
                .iter()
                .any(|s| s == "social" || s == "shared" || s == "home")
        );
    }

    #[tokio::test(start_paused = true)]
    async fn consent_page_shows_no_mark_and_claims_no_identity() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let response = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        assert_eq!(response.status, 200);
        let body = body_text(&response);
        assert!(!body.contains("class=\"mark"), "{body}");
        assert!(!body.contains("the mark"), "{body}");
        assert!(!body.contains("this is your journal"), "{body}");
        assert!(!body_text(&design_css()).contains(".mark"));
    }

    #[tokio::test(start_paused = true)]
    async fn consent_lists_all_grantable_kinds_and_preserves_the_default_ticks() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        let tx = hidden_transaction_id(&body_text(&get));
        let step2 = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&tx),
                query_value_encode(&pairing.code)
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(step2.status, 200);
        let body = body_text(&step2);
        assert!(!body.contains("class=\"mark"), "{body}");
        assert!(body.contains(r#"name="preset" value="everyday" checked"#));
        assert!(body.contains(r#"name="preset" value="everything""#));
        assert!(body.contains(r#"name="preset" value="custom""#));
        assert_eq!(
            body.contains(r#"name="grant_version" value="glows""#),
            cfg!(feature = "glow-dev")
        );
        assert!(!body.contains(r#"value="glows" checked"#));
        assert!(body.contains(r#"name="all_facets" value="1" checked"#));
        assert_eq!(
            body.contains(r#"name="category" value="shared">"#),
            cfg!(feature = "social-memory-dev")
        );
        assert!(!body.contains(r#"value="shared" checked"#));

        for kind in [
            "facets",
            "entities",
            "profile_pics",
            "transcripts",
            "calendar",
            "notes",
            "documents",
        ] {
            assert!(
                body.contains(&format!("name=\"category\" value=\"{kind}\" checked")),
                "{kind}: {body}"
            );
        }

        for kind in [
            "social",
            "messages",
            "screen_text",
            "screenshots",
            "body",
            "womens_health",
            "places",
            "photos",
            "transactions",
            "transaction_rows",
            "home",
            "audio_media",
        ] {
            assert!(body.contains(&format!("name=\"category\" value=\"{kind}\"")));
            assert!(!body.contains(&format!("name=\"category\" value=\"{kind}\" checked")));
        }
        assert!(!body.contains(r#"name="category" value="video""#));

        // Server-side child-option guard strips orphaned children when parent is unchecked.
        let selected = [
            "notes",
            "documents",
            "calendar",
            "places",
            "photos",
            "profile_pics",
            "audio_media",
            "screenshots",
            "womens_health",
            "video",
        ]
        .map(|word| ("category".to_owned(), word.to_owned()));
        assert_eq!(
            super::chosen_categories(
                &selected,
                solstone_core_format::content::kinds::PlacesPrecision::Full
            ),
            [
                "notes",
                "documents",
                "calendar",
                "places",
                "photos",
                "places_full"
            ]
        );
    }

    #[test]
    fn consent_csp_admits_exactly_the_callback_origin_and_other_pages_do_not() {
        use super::super::redirect::parse_redirect_uri;
        use super::{AUTHORIZE_CSP, consent_csp, local_error, redirect_origin};
        let origin = |uri: &str| redirect_origin(&parse_redirect_uri(uri).unwrap());
        assert_eq!(
            origin("http://localhost:19876/callback"),
            "http://localhost:19876"
        );
        assert_eq!(origin("http://127.0.0.1/callback"), "http://127.0.0.1");
        assert_eq!(
            origin("https://claude.ai/api/mcp/auth_callback"),
            "https://claude.ai"
        );
        assert_eq!(
            origin("https://chatgpt.com/connector_platform_oauth_redirect"),
            "https://chatgpt.com"
        );
        assert!(
            consent_csp(Some("https://chatgpt.com"))
                .contains("form-action 'self' https://chatgpt.com;")
        );
        let csp = consent_csp(Some("http://localhost:19876"));
        assert!(
            csp.contains("form-action 'self' http://localhost:19876;"),
            "{csp}"
        );
        assert_eq!(csp.matches("form-action").count(), 1);
        let gemini_origin = origin(
            "https://oauth-redirect.googleusercontent.com/r/user_bound_custom-mcp-100000000000000000001-test_solstone_me",
        );
        assert_eq!(
            gemini_origin,
            "https://oauth-redirect.googleusercontent.com"
        );
        let gemini_csp = consent_csp(Some(&gemini_origin));
        assert!(
            gemini_csp.contains("form-action 'self' https://oauth-redirect.googleusercontent.com;")
        );
        assert_eq!(gemini_csp.matches("form-action").count(), 1);
        assert!(!gemini_csp.contains("https://chatgpt.com"));
        assert!(!gemini_csp.contains("https://claude.ai"));
        assert!(!gemini_csp.contains("https://app.thunderbolt.io"));
        let thunderbolt_origin = origin("https://app.thunderbolt.io/oauth/callback");
        assert_eq!(thunderbolt_origin, "https://app.thunderbolt.io");
        let thunderbolt_csp = consent_csp(Some(&thunderbolt_origin));
        assert!(
            thunderbolt_csp.contains("form-action 'self' https://app.thunderbolt.io;"),
            "{thunderbolt_csp}"
        );
        assert_eq!(thunderbolt_csp.matches("form-action").count(), 1);
        assert!(!thunderbolt_csp.contains("https://chatgpt.com"));
        assert!(!thunderbolt_csp.contains("https://claude.ai"));
        assert!(!thunderbolt_csp.contains("https://grok.com"));
        assert!(!thunderbolt_csp.contains("https://oauth-redirect.googleusercontent.com"));
        assert_eq!(consent_csp(None), AUTHORIZE_CSP);
        let error = local_error(
            solstone_core_window_catalog::ENGLISH,
            "journal.window.oauth.error.start",
        );
        assert_eq!(
            header(&error, "Content-Security-Policy"),
            Some(AUTHORIZE_CSP)
        );
    }

    #[test]
    fn design_assets_are_same_origin_and_self_contained() {
        let css = design_css();
        assert_eq!(css.content_type, Some("text/css; charset=utf-8"));
        let css_body = body_text(&css);
        assert!(css_body.contains("/authorize/assets/Comfortaa-Variable.woff2"));

        let font = comfortaa();
        assert_eq!(font.content_type, Some("font/woff2"));
        assert!(font.body.starts_with(b"wOF2"));
    }

    struct UnusedIo;

    impl CimdAttemptIo for UnusedIo {
        type Socket = ();
        type Connection = FakeConnection;

        async fn resolve(&mut self, _host: &str, _port: u16) -> io::Result<Vec<SocketAddr>> {
            Err(io::Error::other("known CIMD client must not fetch"))
        }
        async fn connect(&mut self, _address: SocketAddr) -> io::Result<Self::Socket> {
            Err(io::Error::other("known CIMD client must not fetch"))
        }
        async fn tls(
            &mut self,
            _socket: Self::Socket,
            _server_name: &str,
        ) -> io::Result<Self::Connection> {
            Err(io::Error::other("known CIMD client must not fetch"))
        }
    }

    #[tokio::test(start_paused = true)]
    async fn get_known_cimd_client_does_not_fetch() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let first = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        assert_eq!(first.status, 200);
        let (_tx, mut shutdown) = watch::channel(false);
        let second = get_authorize_with_io(
            &get_request(&authorize_query(&[])),
            SOURCE,
            &oauth,
            &mut shutdown,
            UnusedIo,
            &SystemRandomSource,
        )
        .await;
        assert_eq!(second.status, 200);
        assert!(body_text(&second).contains("name=\"transaction_id\""));
        assert!(header(&second, "Location").is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn get_unfetchable_client_has_no_location() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let response = get_with(&oauth, FakeIo::fail(), &authorize_query(&[])).await;
        assert_eq!(response.status, 400);
        assert!(header(&response, "Location").is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn get_unknown_classic_id_has_no_location() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let (_tx, mut shutdown) = watch::channel(false);
        let mut request = get_request(
            "client_id=oauth%3Adcr%3Aunknown&redirect_uri=http%3A%2F%2F127.0.0.1%2Fcallback&response_type=code&code_challenge=abc&code_challenge_method=S256&resource=https%3A%2F%2Fmcp.test%2Fmcp",
        );
        request.target = "/authorize?client_id=oauth%3Adcr%3Aunknown&redirect_uri=http%3A%2F%2F127.0.0.1%2Fcallback&response_type=code&code_challenge=abc&code_challenge_method=S256&resource=https%3A%2F%2Fmcp.test%2Fmcp".into();
        let response = get_authorize_with_io(
            &request,
            SOURCE,
            &oauth,
            &mut shutdown,
            FakeIo::fail(),
            &SystemRandomSource,
        )
        .await;
        assert_eq!(response.status, 400);
        assert!(header(&response, "Location").is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn get_unregistered_redirect_has_no_location() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let query = authorize_query(&[("redirect_uri", "http://127.0.0.1/other")]);
        let response = get_with(&oauth, FakeIo::ok("fixture"), &query).await;
        assert_eq!(response.status, 400);
        assert!(header(&response, "Location").is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn get_plain_pkce_redirects_with_encoded_state() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let state = "a&b=#x";
        for method in [None, Some("plain")] {
            let mut extras = vec![("state", state)];
            let query = if let Some(method) = method {
                extras.push(("code_challenge_method", method));
                authorize_query(&extras)
            } else {
                authorize_query(&extras).replace("&code_challenge_method=S256", "")
            };
            let response = get_with(&oauth, FakeIo::ok("fixture"), &query).await;
            assert_eq!(response.status, 302);
            let location = header(&response, "Location").unwrap();
            assert!(location.starts_with(REDIRECT));
            assert!(location.contains("error=invalid_request"));
            assert!(location.contains(&format!("iss={}", query_value_encode(ORIGIN))));
            assert!(location.contains(&format!("state={}", query_value_encode(state))));
            assert!(!location.contains("state=a&b"));
            assert!(!location.contains("#x"));
            assert_eq!(header(&response, "Cache-Control"), Some("no-store"));
        }
    }

    #[tokio::test(start_paused = true)]
    async fn get_wrong_resource_redirects() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let query = authorize_query(&[("resource", "https://mcp.test/other")]);
        let response = get_with(&oauth, FakeIo::ok("fixture"), &query).await;
        assert_eq!(response.status, 302);
        let location = header(&response, "Location").unwrap();
        assert!(location.contains("error=invalid_request"));
        assert!(location.contains(&format!("iss={}", query_value_encode(ORIGIN))));
    }

    #[test]
    fn error_redirects_identify_the_exact_issuer() {
        let issuer = "https://journal.example:443/auth";
        for error in ["invalid_request", "temporarily_unavailable", "server_error"] {
            let response = super::error_redirect(REDIRECT, error, Some("state&value"), issuer);
            let location = header(&response, "Location").unwrap();
            assert!(location.contains(&format!("iss={}", query_value_encode(issuer))));
            assert!(location.contains(&format!("error={error}")));
            assert!(location.contains("state=state%26value"));
            assert_eq!(location.matches("iss=").count(), 1);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn get_consent_escapes_client_name() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let response = get_with(
            &oauth,
            FakeIo::ok("<script>alert(1)</script>"),
            &authorize_query(&[]),
        )
        .await;
        let body = body_text(&response);
        assert!(!body.contains("<script>"));
        assert!(body.contains("&lt;script&gt;"));
    }

    #[tokio::test(start_paused = true)]
    async fn an_incomplete_custom_choice_on_step_two_preserves_selection_without_reasking_code() {
        let journal = journal_root();
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "#123456", "", None)
            .unwrap();
        let oauth = runtime(&journal);
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        let get_body = body_text(&get);
        assert_eq!(
            get_body.matches(" required").count(),
            1,
            "step 1 requires only the pairing code"
        );
        let first_id = hidden_transaction_id(&get_body);
        let step2 = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&first_id),
                query_value_encode(&pairing.code)
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(step2.status, 200);
        let verified_id = hidden_transaction_id(&body_text(&step2));
        let tx = query_value_encode(&verified_id);

        // Unchecking all_facets with no facets picked, or unchecking all kinds, keeps Step 2 open.
        for bad in [
            format!("transaction_id={tx}&preset=custom&category=entities"),
            format!("transaction_id={tx}&preset=custom&all_facets=1"),
        ] {
            let response = post_authorize(&post_request(&bad), SOURCE, &oauth);
            assert_eq!(response.status, 200, "{bad}");
            let page = body_text(&response);
            assert!(page.contains(r#"role="alert""#), "{bad}");
            assert!(
                page.contains(r#"name="preset" value="custom" checked"#),
                "{bad}"
            );
            assert!(!page.contains(r#"name="pairing_code""#), "{bad}");
            assert_eq!(hidden_transaction_id(&page), verified_id, "{bad}");
            let csp = header(&response, "Content-Security-Policy").unwrap();
            assert!(csp.starts_with("default-src 'none';") && !csp.contains("script-src"));
        }

        // Preserves chosen kinds and unchecked all_facets when facets were missing.
        let kept = body_text(&post_authorize(
            &post_request(&format!(
                "transaction_id={tx}&preset=custom&category=entities"
            )),
            SOURCE,
            &oauth,
        ));
        assert!(!kept.contains(r#"name="all_facets" value="1" checked"#));
        assert!(kept.contains(r#"value="entities" checked"#));
        assert!(!kept.contains(r#"value="transcripts" checked"#));

        // Finishing with a valid preset succeeds cleanly on the same verified transaction.
        let finished = post_authorize(
            &post_request(&format!("transaction_id={tx}&preset=everything")),
            SOURCE,
            &oauth,
        );
        assert_eq!(finished.status, 302);
        let location = header(&finished, "Location").unwrap();
        let code = location
            .split(['?', '&'])
            .find_map(|piece| piece.strip_prefix("code="))
            .unwrap();
        oauth
            .store
            .redeem_authorization_code(
                code,
                CIMD_URL,
                REDIRECT,
                "https://mcp.test/mcp",
                "pkce-verifier",
                &oauth.binding(),
            )
            .unwrap();
        let grant = oauth.store.list_grants().unwrap().pop().unwrap();
        let read = crate::permissions::PermissionStore::open(journal.path())
            .get_permission(&format!("oauth:{}", grant.id))
            .unwrap()
            .unwrap()
            .read
            .unwrap();
        assert_eq!(read.scope, crate::permissions::ReadScope::WholeJournal);
        assert_eq!(
            read.categories,
            solstone_core_format::content::kinds::everything_permission_words()
                .into_iter()
                .filter(|word| word != "glows" && word != "transaction_rows")
                .collect::<Vec<_>>()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn wrong_code_retry_comes_back_only_while_its_code_is_open() {
        let wrong = |transaction: &str| {
            format!(
                "transaction_id={}&pairing_code=00000000",
                query_value_encode(transaction)
            )
        };
        let assert_closed = |response: &HttpResponse, why: &str| {
            assert_eq!(response.status, 400, "{why}");
            let page = body_text(response);
            assert!(!page.contains(r#"name="pairing_code""#), "{why}");
            assert!(!page.contains(r#"role="alert""#), "{why}");
        };
        let journal = journal_root();
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "#123456", "", None)
            .unwrap();
        let oauth = runtime(&journal);
        assert_closed(
            &post_authorize(&post_request(&wrong("unknown")), SOURCE, &oauth),
            "an unknown request",
        );

        // Revoked while the page was open.
        let get = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        let revoked = hidden_transaction_id(&body_text(&get));
        let open = post_authorize(&post_request(&wrong(&revoked)), SOURCE, &oauth);
        assert_eq!(open.status, 200, "open code: the form comes back");
        let page = body_text(&open);
        assert!(
            !page.contains("Work"),
            "no facet name before the code verifies"
        );
        oauth.store.revoke_pairing_code().unwrap();
        assert_closed(
            &post_authorize(&post_request(&wrong(&revoked)), SOURCE, &oauth),
            "a revoked code",
        );

        // Spent by another request, and spent by this one.
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let first = hidden_transaction_id(&body_text(
            &get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await,
        ));
        let second = hidden_transaction_id(&body_text(
            &get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await,
        ));
        let step2 = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&first),
                query_value_encode(&pairing.code)
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(step2.status, 200);
        assert_closed(
            &post_authorize(&post_request(&wrong(&second)), SOURCE, &oauth),
            "a code another request spent",
        );
        assert_closed(
            &post_authorize(&post_request(&wrong(&first)), SOURCE, &oauth),
            "a code this request spent",
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_limited_sender_is_turned_away_before_an_incomplete_choice_is_read() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let get = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        let transaction = hidden_transaction_id(&body_text(&get));
        let generation = oauth.store.pairing_generation().unwrap();
        while !oauth.pairing_limiter.is_limited(SOURCE, generation) {
            oauth.pairing_limiter.record_failure(SOURCE, generation);
        }
        let response = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code=00000000&category=transcripts",
                query_value_encode(&transaction)
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(response.status, 429);
    }

    #[tokio::test(start_paused = true)]
    async fn post_happy_path_issues_a_redeemable_code() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(
            &oauth,
            FakeIo::ok("fixture"),
            &authorize_query(&[("state", "st&ate")]),
        )
        .await;
        let first_id = hidden_transaction_id(&body_text(&get));
        let step2 = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&first_id),
                query_value_encode(&pairing.code)
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(step2.status, 200);
        let verified_id = hidden_transaction_id(&body_text(&step2));
        // Submitting everyday ignores CSS-hidden custom category checkboxes.
        let response = post_authorize(
            &post_request(&format!(
                "transaction_id={}&preset=everyday&category=body&category=places",
                query_value_encode(&verified_id),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(response.status, 302);
        assert_eq!(header(&response, "Cache-Control"), Some("no-store"));
        // Returning from a client app and submitting the completed consent
        // again is an invalid request, not an unavailable authorization service.
        let repeated = post_authorize(
            &post_request(&format!(
                "transaction_id={}&preset=everyday",
                query_value_encode(&verified_id),
            )),
            SOURCE,
            &oauth,
        );
        let expired = super::expired_error(solstone_core_window_catalog::ENGLISH);
        assert_eq!(repeated.status, expired.status);
        assert_eq!(body_text(&repeated), body_text(&expired));
        assert!(header(&repeated, "Location").is_none());
        let location = header(&response, "Location").unwrap();
        assert!(location.contains(&format!("state={}", query_value_encode("st&ate"))));
        assert!(location.contains(&format!("iss={}", query_value_encode(ORIGIN))));
        let code = location
            .split(['?', '&'])
            .find_map(|piece| piece.strip_prefix("code="))
            .unwrap();
        let tokens = oauth
            .store
            .redeem_authorization_code(
                code,
                CIMD_URL,
                REDIRECT,
                "https://mcp.test/mcp",
                "pkce-verifier",
                &oauth.binding(),
            )
            .unwrap();
        assert!(!tokens.access_token.is_empty());
        let grant = oauth.store.list_grants().unwrap().pop().unwrap();
        let permission = crate::permissions::PermissionStore::open(journal.path())
            .get_permission(&format!("oauth:{}", grant.id))
            .unwrap()
            .unwrap();
        assert_eq!(permission.generation, 1);
        assert_eq!(
            permission.read.unwrap(),
            crate::permissions::ReadPermission::default_whole_journal()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn post_wrong_code_retries_then_exhausts() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        let transaction_id = hidden_transaction_id(&body_text(&get));
        let body = format!(
            "transaction_id={}&pairing_code=00000000&scope=whole_journal&category=transcripts",
            query_value_encode(&transaction_id)
        );
        for _ in 0..4 {
            let response = post_authorize(&post_request(&body), SOURCE, &oauth);
            let page = body_text(&response);
            assert!(page.contains("that code didn't match"));
            assert!(page.contains(&transaction_id));
        }
        let fifth = post_authorize(&post_request(&body), SOURCE, &oauth);
        let page = body_text(&fifth);
        assert!(page.contains("too many wrong codes for this request"));
        assert!(!page.contains("name=\"transaction_id\""));
        let sixth = post_authorize(&post_request(&body), SOURCE, &oauth);
        assert!(body_text(&sixth).contains("no longer valid"));
    }

    #[tokio::test(start_paused = true)]
    async fn post_wrong_code_preserves_client_and_hides_facets() {
        let journal = journal_root();
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "#123456", "", None)
            .unwrap();
        solstone_core_facets::create_facet(
            journal.path(),
            "personal",
            "Personal",
            "",
            "#654321",
            "",
            None,
        )
        .unwrap();
        let oauth = runtime(&journal);
        oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        let transaction_id = hidden_transaction_id(&body_text(&get));
        let response = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code=00000000&facet=work&facet=personal",
                query_value_encode(&transaction_id)
            )),
            SOURCE,
            &oauth,
        );

        let page = body_text(&response);
        assert!(page.contains("fixture wants to connect"));
        assert!(page.contains("returns to <strong>127.0.0.1</strong>"));
        assert!(page.contains(r#"name="pairing_code""#));
        assert!(!page.contains("name=\"facet\""));
        assert!(!page.contains("Work") && !page.contains("Personal"));
    }

    fn create_sensitive_facet(journal: &tempfile::TempDir) {
        solstone_core_facets::create_facet(
            journal.path(),
            "therapy",
            "Therapy with Dana",
            "",
            "#a1b2c3",
            "",
            None,
        )
        .unwrap();
    }

    fn assert_no_facet_content(page: &str) {
        for marker in ["therapy", "Therapy with Dana", "#a1b2c3", "name=\"facet\""] {
            assert!(!page.contains(marker), "{marker} leaked: {page}");
        }
    }

    /// Every door reachable from beyond this computer: solstone.me, the owner's
    /// own hostname and the LAN/VPN door.
    fn public_doors(journal: &tempfile::TempDir) -> Vec<(&'static str, OAuthRuntime, String)> {
        let lan_host = "192.168.1.20:7660";
        vec![
            ("relay", runtime(journal), format!("{ORIGIN}/mcp")),
            (
                "byo",
                OAuthRuntime::new_byo(journal.path(), "journal.example", 1),
                "https://journal.example/mcp".to_owned(),
            ),
            (
                "lan",
                OAuthRuntime::new_lan_door(journal.path()),
                format!("https://{lan_host}/mcp"),
            ),
        ]
    }

    #[tokio::test(start_paused = true)]
    async fn no_door_beyond_this_computer_shows_facets_before_the_code_verifies() {
        let (_tx, mut shutdown) = watch::channel(false);
        for door in ["relay", "byo", "lan"] {
            let journal = journal_root();
            if door == "byo" {
                let config_dir = journal.path().join("config");
                std::fs::create_dir_all(&config_dir).unwrap();
                std::fs::write(
                    config_dir.join("journal.json"),
                    serde_json::to_string(&serde_json::json!({
                        "mcp_endpoint": {
                            "byo_hostname": {
                                "hostname": "journal.example",
                                "enabled": true,
                                "generation": 1
                            }
                        }
                    }))
                    .unwrap(),
                )
                .unwrap();
            }
            create_sensitive_facet(&journal);
            let (_, oauth, resource) = public_doors(&journal)
                .into_iter()
                .find(|(name, _, _)| *name == door)
                .unwrap();
            oauth.store.generate_pairing_code_with_door(door).unwrap();
            let registration = crate::oauth::dcr::register_with_io(
                &post_request(&format!(r#"{{"redirect_uris":["{REDIRECT}"]}}"#)),
                SOURCE,
                &oauth,
                &mut shutdown,
                UnusedIo,
                &SystemRandomSource,
            )
            .await;
            assert_eq!(registration.status, 201, "{door}");
            let registered: serde_json::Value = serde_json::from_slice(&registration.body).unwrap();
            let client_id = registered["client_id"].as_str().unwrap();
            assert!(client_id.starts_with("oauth:dcr:"), "{door}");

            let mut request = HttpRequest::from_test_parts(
                HttpMethod::Get,
                vec![("Host".to_owned(), "192.168.1.20:7660".to_owned())],
                Vec::new(),
            );
            request.target = format!(
                "/authorize?{}",
                authorize_query(&[("client_id", client_id), ("resource", resource.as_str())])
            );
            let get = get_authorize_with_io(
                &request,
                SOURCE,
                &oauth,
                &mut shutdown,
                UnusedIo,
                &SystemRandomSource,
            )
            .await;
            assert_eq!(get.status, 200, "{door}");
            let page = body_text(&get);
            assert!(page.contains("name=\"pairing_code\""), "{door}");
            assert_no_facet_content(&page);

            // A wrong code re-renders the page, and whether a named facet
            // exists changes nothing in the answer.
            let transaction_id = hidden_transaction_id(&page);
            let wrong_code = |facet: &str| {
                post_authorize(
                    &post_request(&format!(
                        "transaction_id={}&pairing_code=00000000&scope=facets&facet={facet}&category=transcripts",
                        query_value_encode(&transaction_id)
                    )),
                    SOURCE,
                    &oauth,
                )
            };
            let existing = wrong_code("therapy");
            let missing = wrong_code("no-such-facet");
            let page = body_text(&existing);
            assert!(page.contains("that code didn't match"), "{door}: {page}");
            assert_no_facet_content(&page);
            assert_eq!(existing.status, missing.status, "{door}");
            assert_eq!(existing.body, missing.body, "{door}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn facets_are_chosen_after_the_code_verifies() {
        let journal = journal_root();
        create_sensitive_facet(&journal);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "#123456", "", None)
            .unwrap();
        let oauth = runtime(&journal);
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(
            &oauth,
            FakeIo::ok("fixture"),
            &authorize_query(&[("state", "st")]),
        )
        .await;
        let first_id = hidden_transaction_id(&body_text(&get));
        let verified = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&first_id),
                query_value_encode(&pairing.code)
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(verified.status, 200);
        assert!(header(&verified, "Location").is_none());
        let page = body_text(&verified);
        assert!(page.contains("code matched"));
        assert!(page.contains("name=\"facet\" value=\"therapy\""));
        assert!(page.contains("Therapy with Dana"));
        assert!(!page.contains("name=\"pairing_code\""));
        let verified_id = hidden_transaction_id(&page);
        assert_ne!(verified_id, first_id);

        // The identifier on the page served before the code was checked is spent.
        let stale = post_authorize(
            &post_request(&format!(
                "transaction_id={}&preset=custom&facet=therapy&category=transcripts",
                query_value_encode(&first_id)
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(stale.status, 400);
        assert!(body_text(&stale).contains("no longer valid"));

        let nothing_chosen = post_authorize(
            &post_request(&format!(
                "transaction_id={}&preset=custom&category=transcripts",
                query_value_encode(&verified_id)
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(nothing_chosen.status, 200);
        assert!(body_text(&nothing_chosen).contains("at least one facet"));

        let chosen = post_authorize(
            &post_request(&format!(
                "transaction_id={}&preset=custom&facet=work&category=transcripts",
                query_value_encode(&verified_id)
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(chosen.status, 302);
        let location = header(&chosen, "Location").unwrap();
        assert!(location.contains("state=st"));
        let code = location
            .split(['?', '&'])
            .find_map(|piece| piece.strip_prefix("code="))
            .unwrap();
        oauth
            .store
            .redeem_authorization_code(
                code,
                CIMD_URL,
                REDIRECT,
                "https://mcp.test/mcp",
                "pkce-verifier",
                &oauth.binding(),
            )
            .unwrap();
        let grant = oauth.store.list_grants().unwrap().pop().unwrap();
        let permission = crate::permissions::PermissionStore::open(journal.path())
            .get_permission(&format!("oauth:{}", grant.id))
            .unwrap()
            .unwrap()
            .read
            .unwrap();
        let work =
            crate::permissions::resolve_permission_facet_names(journal.path(), &["work".into()])
                .unwrap();
        assert_eq!(
            permission.scope,
            crate::permissions::ReadScope::Facets { ids: work }
        );
        assert_eq!(permission.categories, vec!["transcripts"]);
    }

    #[tokio::test(start_paused = true)]
    async fn choosing_facets_needs_a_verified_code() {
        let journal = journal_root();
        create_sensitive_facet(&journal);
        let oauth = runtime(&journal);
        oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        let transaction_id = hidden_transaction_id(&body_text(&get));
        for body in [
            "scope=facets&facet=therapy&category=transcripts",
            "scope=facets&category=transcripts",
        ] {
            let response = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&{body}",
                    query_value_encode(&transaction_id)
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(response.status, 400);
            assert!(header(&response, "Location").is_none());
            let page = body_text(&response);
            assert!(page.contains("no longer valid"));
            assert_no_facet_content(&page);
        }
        assert!(oauth.store.current_pairing_code().unwrap().is_some());
    }

    #[tokio::test(start_paused = true)]
    async fn post_twenty_failures_lock_pairing_and_then_429() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let mut last = HttpResponse::error(500, "Internal Server Error", "unset");
        for _ in 0..4 {
            let get = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
            let transaction_id = hidden_transaction_id(&body_text(&get));
            let body = format!(
                "transaction_id={}&pairing_code=00000000&scope=whole_journal&category=transcripts",
                query_value_encode(&transaction_id)
            );
            for _ in 0..5 {
                last = post_authorize(&post_request(&body), SOURCE, &oauth);
            }
        }
        // The twentieth wrong code locks the code, and says so rather than
        // sending the owner back to an agent that would find the door shut.
        assert_eq!(last.status, 429);
        assert!(
            body_text(&last).contains(&solstone_core_window_catalog::text(
                solstone_core_window_catalog::ENGLISH,
                "journal.window.oauth.error.locked"
            ))
        );
        let limited = post_authorize(
            &post_request("transaction_id=x&pairing_code=00000000"),
            SOURCE,
            &oauth,
        );
        assert_eq!(limited.status, 429);
        // The locked code opens nothing: a new request is not even started.
        let closed = get_with(&oauth, FakeIo::ok("fixture"), &authorize_query(&[])).await;
        assert_eq!(closed.status, 403);
        assert!(body_text(&closed).contains("<a class=\"btn primary\" href=\"\">"));
        let client = oauth
            .store
            .lookup_client_by_cimd_url(CIMD_URL)
            .unwrap()
            .unwrap();
        assert!(matches!(
            oauth.store.create_transaction(
                &client.id,
                REDIRECT,
                "https://mcp.test/mcp",
                ORIGIN,
                &pkce_challenge(),
                "S256",
                None,
                &SOURCE.to_string(),
            ),
            Err(crate::oauth::store::OAuthStoreError::NoActivePairing)
        ));
        assert!(
            oauth
                .store
                .current_pairing_code()
                .unwrap()
                .is_some_and(|p| p.locked)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn post_ingress_bounds_do_not_touch_the_store() {
        let journal = journal_root();
        let oauth = closed_runtime(&journal);
        let mut oversize = b"transaction_id=x&pairing_code=00000000&pad=".to_vec();
        oversize.resize(AUTHORIZE_MAX_BODY_BYTES + 1, b'x');
        let too_large = post_authorize(
            &HttpRequest::from_test_parts(HttpMethod::Post, Vec::new(), oversize),
            SOURCE,
            &oauth,
        );
        assert_eq!(too_large.status, 413);
        let encoded = post_authorize(
            &HttpRequest::from_test_parts(
                HttpMethod::Post,
                vec![("Content-Encoding".to_owned(), "gzip".to_owned())],
                b"transaction_id=x&pairing_code=00000000".to_vec(),
            ),
            SOURCE,
            &oauth,
        );
        assert_eq!(encoded.status, 400);
        assert!(!journal.path().join("mcp-endpoint/oauth.json").exists());
    }

    #[tokio::test(start_paused = true)]
    async fn post_ignores_spoofed_redirect_and_state_fields() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(
            &oauth,
            FakeIo::ok("fixture"),
            &authorize_query(&[("state", "bound")]),
        )
        .await;
        let first_id = hidden_transaction_id(&body_text(&get));
        let step2 = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}&redirect_uri={}&state=spoofed",
                query_value_encode(&first_id),
                query_value_encode(&pairing.code),
                query_value_encode("http://127.0.0.1/evil"),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(step2.status, 200);
        let verified_id = hidden_transaction_id(&body_text(&step2));
        let response = post_authorize(
            &post_request(&format!(
                "transaction_id={}&preset=everyday&redirect_uri={}&state=spoofed",
                query_value_encode(&verified_id),
                query_value_encode("http://127.0.0.1/evil"),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(response.status, 302);
        let location = header(&response, "Location").unwrap();
        assert!(location.starts_with(REDIRECT));
        assert!(!location.contains("127.0.0.1/evil"));
        assert!(location.contains(&format!("state={}", query_value_encode("bound"))));
        assert!(!location.contains("state=spoofed"));
    }

    #[tokio::test(start_paused = true)]
    async fn post_prunes_stale_generation_limiter_buckets() {
        let journal = journal_root();
        let oauth = runtime(&journal);
        oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let old_generation = oauth.store.pairing_generation().unwrap();
        let overflow = IpAddr::V4(Ipv4Addr::from(u32::MAX));
        for index in 0..u32::MAX {
            if oauth.pairing_limiter.is_limited(overflow, old_generation) {
                break;
            }
            oauth
                .pairing_limiter
                .record_failure(IpAddr::V4(Ipv4Addr::from(index)), old_generation);
        }
        assert!(oauth.pairing_limiter.is_limited(overflow, old_generation));

        oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let new_generation = oauth.store.pairing_generation().unwrap();
        assert_ne!(new_generation, old_generation);

        let response = post_authorize(
            &post_request("transaction_id=x&pairing_code=00000000"),
            SOURCE,
            &oauth,
        );
        assert_eq!(response.status, 400);
        assert!(!oauth.pairing_limiter.is_limited(overflow, old_generation));
        let fresh = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9));
        assert!(!oauth.pairing_limiter.is_limited(fresh, new_generation));
    }

    #[tokio::test(start_paused = true)]
    async fn post_authorize_on_wrong_runtime_matches_unknown_transaction_without_mutating_state() {
        let journal = journal_root();
        let unbound = OAuthRuntime::new(journal.path(), "https://mcp.test".to_owned());
        let bound = OAuthRuntime::new_bound(journal.path(), "http://127.0.0.1:7659".to_owned());

        let client = unbound
            .store
            .register_client(CIMD_URL, vec![REDIRECT.to_owned()], None, "192.0.2.1")
            .unwrap();
        let pairing = unbound
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let challenge = pkce_challenge();
        let tx = unbound
            .store
            .create_transaction(
                &client.id,
                REDIRECT,
                "https://mcp.test/mcp",
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
            )
            .unwrap();

        let unknown_resp = post_authorize(
            &post_request(
                "transaction_id=unknown-id&pairing_code=00000000&scope=whole_journal&category=transcripts",
            ),
            SOURCE,
            &bound,
        );

        // 1. Right code on wrong runtime matches unknown transaction
        let resp_right = post_authorize(
            &post_request(&format!(
                "transaction_id={tx}&pairing_code={}&scope=whole_journal&category=transcripts",
                pairing.code
            )),
            SOURCE,
            &bound,
        );
        assert_eq!(resp_right.status, unknown_resp.status);
        assert_eq!(resp_right.body, unknown_resp.body);
        assert_eq!(resp_right.extra_headers, unknown_resp.extra_headers);

        // 2. Wrong code on wrong runtime matches unknown transaction
        let resp_wrong = post_authorize(
            &post_request(&format!(
                "transaction_id={tx}&pairing_code=00000000&scope=whole_journal&category=transcripts"
            )),
            SOURCE,
            &bound,
        );
        assert_eq!(resp_wrong.status, unknown_resp.status);
        assert_eq!(resp_wrong.body, unknown_resp.body);
        assert_eq!(resp_wrong.extra_headers, unknown_resp.extra_headers);

        // failure_count stays 0 and pairing is not locked on bound
        let path = journal.path().join("mcp-endpoint/oauth.json");
        let file: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let pending = file["pending"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["transaction_id"] == tx)
            .unwrap();
        assert_eq!(pending["failure_count"], 0);
        assert_eq!(file["pairing"]["locked"], false);

        // record_failure 20 times on bound's limiter; 20th is JustTripped
        let generation = bound.store.pairing_generation().unwrap();
        for _ in 0..19 {
            assert_eq!(
                bound.pairing_limiter.record_failure(SOURCE, generation),
                PairingFailureRecord::Counted
            );
        }
        assert_eq!(
            bound.pairing_limiter.record_failure(SOURCE, generation),
            PairingFailureRecord::JustTripped
        );

        // Transaction completes on unbound
        let auth = unbound
            .store
            .complete_pairing(&tx, &pairing.code, &unbound.binding())
            .unwrap();

        // 3. Already-issued code on wrong runtime returns unknown transaction page
        let resp_already = post_authorize(
            &post_request(&format!(
                "transaction_id={tx}&pairing_code={}&scope=whole_journal&category=transcripts",
                pairing.code
            )),
            SOURCE,
            &bound,
        );
        assert_eq!(resp_already.status, unknown_resp.status);
        assert_eq!(resp_already.body, unknown_resp.body);
        assert_eq!(resp_already.extra_headers, unknown_resp.extra_headers);

        // Still redeems on unbound
        let tokens = unbound
            .store
            .redeem_authorization_code(
                &auth.code,
                CIMD_URL,
                REDIRECT,
                "https://mcp.test/mcp",
                "pkce-verifier",
                &unbound.binding(),
            )
            .unwrap();
        assert!(!tokens.access_token.is_empty());

        // 4. A transaction posted to the wrong runtime: matches unknown transaction page
        let unbound_p2 = unbound
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let tx2 = unbound
            .store
            .create_transaction(
                &client.id,
                REDIRECT,
                "https://mcp.test/mcp",
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
            )
            .unwrap();
        let resp_no_pairing = post_authorize(
            &post_request(&format!(
                "transaction_id={tx2}&pairing_code=00000000&scope=whole_journal&category=transcripts"
            )),
            SOURCE,
            &bound,
        );
        assert_eq!(resp_no_pairing.status, unknown_resp.status);
        assert_eq!(resp_no_pairing.body, unknown_resp.body);
        assert_eq!(resp_no_pairing.extra_headers, unknown_resp.extra_headers);

        assert!(
            unbound
                .store
                .complete_pairing(&tx2, &unbound_p2.code, &unbound.binding())
                .is_ok()
        );

        // 5. Pairing locked on wrong runtime: matches unknown transaction page, not locked page
        unbound
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let tx3 = unbound
            .store
            .create_transaction(
                &client.id,
                REDIRECT,
                "https://mcp.test/mcp",
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
            )
            .unwrap();
        let _bound_p3 = bound
            .store
            .generate_pairing_code_with_door("local")
            .unwrap();
        bound.store.lock_pairing_code().unwrap();
        assert!(bound.store.current_pairing_code().unwrap().unwrap().locked);

        let resp_locked = post_authorize(
            &post_request(&format!(
                "transaction_id={tx3}&pairing_code=00000000&scope=whole_journal&category=transcripts"
            )),
            SOURCE,
            &bound,
        );
        assert_eq!(resp_locked.status, unknown_resp.status);
        assert_eq!(resp_locked.body, unknown_resp.body);
        assert_eq!(resp_locked.extra_headers, unknown_resp.extra_headers);
        assert!(bound.store.current_pairing_code().unwrap().unwrap().locked);

        // 6. failure_count written to 5 directly in oauth.json, posted to wrong runtime -> row still present
        unbound
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let tx4 = unbound
            .store
            .create_transaction(
                &client.id,
                REDIRECT,
                "https://mcp.test/mcp",
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
            )
            .unwrap();
        let mut file: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let p4 = file["pending"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|p| p["transaction_id"] == tx4)
            .unwrap();
        p4["failure_count"] = serde_json::json!(5);
        std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();

        let _ = post_authorize(
            &post_request(&format!(
                "transaction_id={tx4}&pairing_code=00000000&scope=whole_journal&category=transcripts"
            )),
            SOURCE,
            &bound,
        );

        let file_after: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert!(
            file_after["pending"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["transaction_id"] == tx4)
        );
    }

    #[test]
    fn consent_error_responses_omit_cli_command_references() {
        let locked = super::pairing_error(
            solstone_core_window_catalog::ENGLISH,
            super::OAuthStoreError::PairingLocked,
        );
        let locked_body = body_text(&locked);
        assert!(!locked_body.contains("journal mcp pairing generate"));

        let no_pairing = super::pairing_error(
            solstone_core_window_catalog::ENGLISH,
            super::OAuthStoreError::NoActivePairing,
        );
        let no_pairing_body = body_text(&no_pairing);
        assert!(!no_pairing_body.contains("journal mcp pairing generate"));
    }

    #[tokio::test(start_paused = true)]
    async fn reconnect_consent_code_stage_hides_the_target_and_confirm_names_it() {
        let journal = journal_root();
        let oauth = runtime(&journal);

        // Register South Agent and issue an oauth grant
        let client_south = oauth
            .store
            .register_client(
                "https://south.example/cimd.json",
                vec![REDIRECT.to_owned()],
                Some("South Agent".to_owned()),
                &oauth.source_cohort(SOURCE),
            )
            .unwrap();
        let pairing_south = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let tx_south = oauth
            .store
            .create_transaction(
                &client_south.id,
                REDIRECT,
                "https://mcp.test/mcp",
                "https://mcp.test",
                &pkce_challenge(),
                "S256",
                None,
                "192.0.2.1",
            )
            .unwrap();
        let auth_south = oauth
            .store
            .complete_pairing_with_permission(
                &tx_south,
                &pairing_south.code,
                Some(crate::permissions::ReadPermission::default_whole_journal()),
                &oauth.binding(),
            )
            .unwrap();
        let tokens_south = oauth
            .store
            .redeem_authorization_code(
                &auth_south.code,
                &client_south.client_id,
                REDIRECT,
                "https://mcp.test/mcp",
                "pkce-verifier",
                &oauth.binding(),
            )
            .unwrap();
        let grant_id = tokens_south.token_id;

        // Set memory source for South Agent
        let hex = "a1b2c3d4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef0";
        crate::agent_state::set_memory_source(journal.path(), &format!("oauth:{grant_id}"), hex)
            .unwrap();

        // Make a pairing code for reconnecting to South Agent
        let pairing = oauth
            .store
            .generate_pairing_code_with_door_and_reconnect(
                "relay",
                Some(format!("oauth:{grant_id}")),
            )
            .unwrap();

        // Open a transaction for a new client whose CIMD name is North Client.
        // Step 1 asks for the code alone and never discloses whether the code is targeted.
        let get = get_with(&oauth, FakeIo::ok("North Client"), &authorize_query(&[])).await;
        let page_get = body_text(&get);
        assert!(!page_get.contains(r#"name="scope""#));
        assert!(!page_get.contains(r#"name="category""#));
        assert!(!page_get.contains("South Agent"));
        assert!(!page_get.contains(&hex[..4]));
        let transaction_id = hidden_transaction_id(&page_get);

        // Posting the pairing code with spoofed Step 2 fields still advances only to
        // the Step 2 confirm page and never issues a grant on Step 1.
        let grants_before = oauth.store.list_grants().unwrap();
        let body_confirm = format!(
            "transaction_id={}&pairing_code={}&preset=everything&category=transcripts",
            query_value_encode(&transaction_id),
            query_value_encode(&pairing.code),
        );
        let resp_confirm = post_authorize(&post_request(&body_confirm), SOURCE, &oauth);
        assert_eq!(resp_confirm.status, 200);
        assert!(header(&resp_confirm, "Location").is_none());
        assert_eq!(
            oauth.store.list_grants().unwrap().len(),
            grants_before.len()
        );
        let page_confirm = body_text(&resp_confirm);
        let short_hex = &hex[..4];
        assert!(page_confirm.contains(&format!(
            "<h1>connect South Agent · {short_hex} again?</h1>"
        )));
        assert!(
            page_confirm.contains(&format!("connect South Agent · {short_hex} again</button>"))
        );
        assert!(!page_confirm.contains("connect North Client"));
        assert!(!page_confirm.contains("can recall its"));
        assert!(page_confirm.contains("stops working."));
        assert!(page_confirm.contains(r#"name="all_facets""#));
    }

    #[tokio::test(start_paused = true)]
    async fn reconnect_consent_gone_target_and_wrong_code_budget() {
        let journal = journal_root();
        let oauth = runtime(&journal);

        // Register South Agent and issue an oauth grant
        let client_south = oauth
            .store
            .register_client(
                "https://south.example/cimd.json",
                vec![REDIRECT.to_owned()],
                Some("South Agent".to_owned()),
                &oauth.source_cohort(SOURCE),
            )
            .unwrap();
        let pairing_south = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let tx_south = oauth
            .store
            .create_transaction(
                &client_south.id,
                REDIRECT,
                "https://mcp.test/mcp",
                "https://mcp.test",
                &pkce_challenge(),
                "S256",
                None,
                "192.0.2.1",
            )
            .unwrap();
        let auth_south = oauth
            .store
            .complete_pairing_with_permission(
                &tx_south,
                &pairing_south.code,
                Some(crate::permissions::ReadPermission::default_whole_journal()),
                &oauth.binding(),
            )
            .unwrap();
        let tokens_south = oauth
            .store
            .redeem_authorization_code(
                &auth_south.code,
                &client_south.client_id,
                REDIRECT,
                "https://mcp.test/mcp",
                "pkce-verifier",
                &oauth.binding(),
            )
            .unwrap();
        let grant_id = tokens_south.token_id;

        let hex = "a1b2c3d4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef0";
        crate::agent_state::set_memory_source(journal.path(), &format!("oauth:{grant_id}"), hex)
            .unwrap();

        let pairing = oauth
            .store
            .generate_pairing_code_with_door_and_reconnect(
                "relay",
                Some(format!("oauth:{grant_id}")),
            )
            .unwrap();

        let get = get_with(&oauth, FakeIo::ok("North Client"), &authorize_query(&[])).await;
        let transaction_id = hidden_transaction_id(&body_text(&get));

        // Match the code and show confirm page
        let body_reconnect = format!(
            "transaction_id={}&pairing_code={}&reconnect=1",
            query_value_encode(&transaction_id),
            query_value_encode(&pairing.code),
        );
        let resp_confirm = post_authorize(&post_request(&body_reconnect), SOURCE, &oauth);
        assert_eq!(resp_confirm.status, 200);
        let page_confirm = body_text(&resp_confirm);
        let verified_tx = hidden_transaction_id(&page_confirm);

        // Revoke the target grant
        assert!(oauth.store.revoke_grant_by_id(&grant_id).unwrap());

        // Submit complete choice (transaction_id + choices, no pairing_code)
        let body_choice = format!(
            "transaction_id={}&scope=whole_journal&category=transcripts",
            query_value_encode(&verified_tx),
        );
        let resp_choice = post_authorize(&post_request(&body_choice), SOURCE, &oauth);
        let page_choice = body_text(&resp_choice);
        assert!(page_choice.contains(&solstone_core_window_catalog::text(
            solstone_core_window_catalog::ENGLISH,
            "journal.window.oauth.error.agent.code"
        )));
        assert_eq!(oauth.store.list_grants().unwrap().len(), 0);

        // Posting the same form again never falls through to an untargeted pairing.
        let resp_again = post_authorize(&post_request(&body_choice), SOURCE, &oauth);
        assert!(header(&resp_again, "Location").is_none());
        assert_eq!(oauth.store.list_grants().unwrap().len(), 0);
        assert!(
            oauth
                .store
                .pending_authorization(&verified_tx, &oauth.binding())
                .unwrap()
                .is_none()
        );

        // While a targeted code is open, wrong codes count even when posted
        // without the hidden reconnect field and without choices.
        let _targeted = oauth
            .store
            .generate_pairing_code_with_door_and_reconnect("relay", Some(format!("source:{hex}")))
            .unwrap();
        let get_t = get_with(&oauth, FakeIo::ok("Client"), &authorize_query(&[])).await;
        let tx_t = hidden_transaction_id(&body_text(&get_t));
        let body_plain_wrong = format!(
            "transaction_id={}&pairing_code=00000000",
            query_value_encode(&tx_t),
        );
        for _ in 0..4 {
            let resp = post_authorize(&post_request(&body_plain_wrong), SOURCE, &oauth);
            assert!(body_text(&resp).contains("that code didn't match"));
        }
        let fifth_plain = post_authorize(&post_request(&body_plain_wrong), SOURCE, &oauth);
        assert!(body_text(&fifth_plain).contains("too many wrong codes for this request"));

        // Separately, five wrong codes posted with the hidden reconnect=1 field
        // produce the existing too_many_wrong_codes response, and a sixth does not consume a new code.
        let _pairing2 = oauth
            .store
            .generate_pairing_code_with_door_and_reconnect("relay", None)
            .unwrap();
        let get2 = get_with(&oauth, FakeIo::ok("Client"), &authorize_query(&[])).await;
        let tx_wrong = hidden_transaction_id(&body_text(&get2));
        let body_wrong = format!(
            "transaction_id={}&pairing_code=00000000&reconnect=1",
            query_value_encode(&tx_wrong),
        );

        for _ in 0..4 {
            let resp = post_authorize(&post_request(&body_wrong), SOURCE, &oauth);
            assert!(body_text(&resp).contains("that code didn't match"));
        }
        let fifth = post_authorize(&post_request(&body_wrong), SOURCE, &oauth);
        assert!(body_text(&fifth).contains("too many wrong codes for this request"));

        // A new code is generated
        let _new_pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();

        // A sixth post with the old transaction does not consume the new code
        let sixth = post_authorize(&post_request(&body_wrong), SOURCE, &oauth);
        assert!(body_text(&sixth).contains("no longer valid"));
        assert!(oauth.store.pairing_window_open(&oauth.binding()).unwrap());
    }

    #[tokio::test]
    async fn consent_page_handles_three_tier_places_precision_and_legacy_reconnect() {
        use crate::permissions::{PermissionStore, ReadPermission, ReadScope};

        let dir = tempfile::TempDir::new_in(crate::test_scratch()).unwrap();
        let oauth = runtime(&dir);
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(&oauth, FakeIo::ok("PlacesAgent"), &authorize_query(&[])).await;
        assert_eq!(get.status, 200);
        let tx = hidden_transaction_id(&body_text(&get));
        let step2 = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&tx),
                query_value_encode(&pairing.code),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(step2.status, 200);
        let page = body_text(&step2);
        // places stays unchecked by default; full precision is pre-selected for when places is ticked.
        assert!(page.contains(r#"value="places">"#));
        assert!(page.contains(r#"name="places_precision" value="full" checked>"#));
        assert!(page.contains(r#"name="places_precision" value="approx">"#));
        assert!(page.contains(r#"name="places_precision" value="names">"#));

        // Submitting custom places + approx stores ["places", "places_approx"].
        let verified_tx = hidden_transaction_id(&page);
        let post = post_authorize(
            &post_request(&format!(
                "transaction_id={}&preset=custom&all_facets=1&category=places&places_precision=approx",
                query_value_encode(&verified_tx),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(post.status, 302);
        let location = header(&post, "Location").unwrap();
        let pairs = super::parse_urlencoded_pairs(super::query_from_target(location)).unwrap();
        let code = super::field(&pairs, "code").unwrap().to_owned();
        let client_id = oauth.store.list_clients().unwrap()[0].client_id.clone();
        let tokens = oauth
            .store
            .redeem_authorization_code(
                &code,
                &client_id,
                REDIRECT,
                oauth.binding().canonical(),
                "pkce-verifier",
                &oauth.binding(),
            )
            .unwrap();
        let key = format!("oauth:{}", tokens.token_id);
        let stored = PermissionStore::open(&oauth.journal_root)
            .get_permission(&key)
            .unwrap()
            .unwrap();
        let read = stored.read.unwrap();
        assert!(read.categories.contains(&"places".to_owned()));
        assert!(read.categories.contains(&"places_approx".to_owned()));

        // Reconnecting a legacy bare-places grant pre-selects names (not full).
        PermissionStore::open(&oauth.journal_root)
            .set_permission(
                &key,
                ReadPermission {
                    categories: vec!["places".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();
        let targeted = oauth
            .store
            .generate_pairing_code_with_door_and_reconnect("relay", Some(key.clone()))
            .unwrap();
        let get2 = get_with(&oauth, FakeIo::ok("PlacesAgent"), &authorize_query(&[])).await;
        let tx2 = hidden_transaction_id(&body_text(&get2));
        let confirm = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}&reconnect=1",
                query_value_encode(&tx2),
                query_value_encode(&targeted.code),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(confirm.status, 200);
        let confirm_html = body_text(&confirm);
        assert!(
            confirm_html.contains(r#"name="places_precision" value="names" checked>"#),
            "legacy bare places must pre-select names on reconnect: {confirm_html}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn consent_places_glows_after_messages_and_gates_behind_feature() {
        use crate::permissions::{PermissionStore, ReadPermission, ReadScope};
        use solstone_core_window_catalog as catalog;

        let dir = tempfile::TempDir::new_in(crate::test_scratch()).unwrap();
        let oauth = runtime(&dir);
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(&oauth, FakeIo::ok("GlowAgent"), &authorize_query(&[])).await;
        assert_eq!(get.status, 200);
        let tx = hidden_transaction_id(&body_text(&get));
        let step2 = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&tx),
                query_value_encode(&pairing.code),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(step2.status, 200);
        let page = body_text(&step2);

        let messages_label = super::html_escape(&catalog::text(
            "en-US",
            "journal.window.agents.permission.kind.messages.label",
        ));
        let glows_label = super::html_escape(&catalog::text(
            "en-US",
            "journal.window.agents.permission.kind.glows.label",
        ));
        let glows_desc = super::html_escape(&catalog::text(
            "en-US",
            "journal.window.agents.permission.kind.glows.description",
        ));
        let screen_label = super::html_escape(&catalog::text(
            "en-US",
            "journal.window.agents.permission.kind.screen.text.label",
        ));

        if cfg!(feature = "glow-dev") {
            let everyday_off_msg = format!(r#"<s>{messages_label}</s>"#);
            let everyday_off_glow = format!(r#"<s>{glows_label}</s>"#);
            let everyday_off_screen = format!(r#"<s>{screen_label}</s>"#);
            let msg_off_idx = page.find(&everyday_off_msg).expect("everyday messages off");
            let glow_off_idx = page.find(&everyday_off_glow).expect("everyday glows off");
            let screen_off_idx = page
                .find(&everyday_off_screen)
                .expect("everyday screen off");
            assert!(
                msg_off_idx < glow_off_idx && glow_off_idx < screen_off_idx,
                "everyday receipt places glows between messages and screen_text"
            );

            let on_msg = format!(r#"<span>{messages_label}</span></span>"#);
            let on_glow = format!(r#"<span>{glows_label}</span></span>"#);
            let on_screen = format!(r#"<span>{screen_label}</span></span>"#);
            let msg_on_idx = page.find(&on_msg).expect("everything messages on");
            let glow_on_idx = page.find(&on_glow).expect("everything glows on");
            let screen_on_idx = page.find(&on_screen).expect("everything screen on");
            assert!(
                msg_on_idx < glow_on_idx && glow_on_idx < screen_on_idx,
                "everything receipt places glows between messages and screen_text"
            );

            let cb_msg = page
                .find(r#"name="category" value="messages""#)
                .expect("messages checkbox");
            let cb_glow = page
                .find(r#"name="category" value="glows">"#)
                .expect("glows unchecked checkbox");
            let cb_screen = page
                .find(r#"name="category" value="screen_text""#)
                .expect("screen checkbox");
            assert!(
                cb_msg < cb_glow && cb_glow < cb_screen,
                "custom checkboxes place glows between messages and screen_text"
            );
            assert!(
                page.contains(&glows_desc),
                "glows checkbox renders catalog description"
            );
        } else {
            assert!(
                !page.contains(r#"value="glows""#),
                "glows absent when glow-dev is off"
            );
            assert!(
                !page.contains(&glows_desc),
                "glows description absent when glow-dev is off"
            );
        }

        // Complete a pre-glow "everything" grant (explicitly omitting glows) and verify Confirm reconnect.
        let verified_tx = hidden_transaction_id(&page);
        let post = post_authorize(
            &post_request(&format!(
                "transaction_id={}&preset=custom&all_facets=1&category=transcripts&category=messages&category=screen_text",
                query_value_encode(&verified_tx),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(post.status, 302);
        let location = header(&post, "Location").unwrap();
        let pairs = super::parse_urlencoded_pairs(super::query_from_target(location)).unwrap();
        let code = super::field(&pairs, "code").unwrap().to_owned();
        let client_id = oauth.store.list_clients().unwrap()[0].client_id.clone();
        let tokens = oauth
            .store
            .redeem_authorization_code(
                &code,
                &client_id,
                REDIRECT,
                oauth.binding().canonical(),
                "pkce-verifier",
                &oauth.binding(),
            )
            .unwrap();
        let key = format!("oauth:{}", tokens.token_id);

        // Seed a legacy pre-glow "everything" set without "glows".
        let legacy_categories: Vec<String> =
            solstone_core_format::content::kinds::everything_permission_words()
                .into_iter()
                .filter(|w| w != "glows" && w != "transaction_rows")
                .collect();
        PermissionStore::open(&oauth.journal_root)
            .set_permission(
                &key,
                ReadPermission {
                    categories: legacy_categories,
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();

        let targeted = oauth
            .store
            .generate_pairing_code_with_door_and_reconnect("relay", Some(key.clone()))
            .unwrap();
        let get2 = get_with(&oauth, FakeIo::ok("GlowAgent"), &authorize_query(&[])).await;
        let tx2 = hidden_transaction_id(&body_text(&get2));
        let confirm = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}&reconnect=1",
                query_value_encode(&tx2),
                query_value_encode(&targeted.code),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(confirm.status, 200);
        let confirm_html = body_text(&confirm);
        assert!(confirm_html.contains(r#"value="transactions" checked"#));
        assert!(confirm_html.contains(r#"value="transaction_rows">"#));
        if cfg!(feature = "glow-dev") {
            let cb_msg = confirm_html
                .find(r#"name="category" value="messages""#)
                .expect("confirm messages checkbox");
            let cb_glow = confirm_html
                .find(r#"name="category" value="glows">"#)
                .expect("confirm glows unchecked checkbox");
            let cb_screen = confirm_html
                .find(r#"name="category" value="screen_text""#)
                .expect("confirm screen checkbox");
            assert!(
                cb_msg < cb_glow && cb_glow < cb_screen,
                "confirm edit drawer places glows between messages and screen_text"
            );
            assert!(!confirm_html.contains(r#"value="glows" checked"#));
        } else {
            assert!(!confirm_html.contains(r#"value="glows""#));
        }

        // Confirming reconnect submits the pre-checked Confirm form inputs from confirm_html
        // and redeems the authorization code, proving the persisted grant keeps legacy
        // permissions without silently adding glows.
        let confirm_tx = hidden_transaction_id(&confirm_html);
        let mut confirm_fields = vec![
            format!("transaction_id={}", query_value_encode(&confirm_tx)),
            "all_facets=1".to_owned(),
            "places_precision=full".to_owned(),
        ];
        for spec in solstone_core_format::content::kinds::permission_kinds() {
            let needle = format!(r#"name="category" value="{}" checked"#, spec.stored_word);
            if confirm_html.contains(&needle) {
                confirm_fields.push(format!("category={}", query_value_encode(spec.stored_word)));
            }
        }
        let confirm_post = post_authorize(&post_request(&confirm_fields.join("&")), SOURCE, &oauth);
        assert_eq!(confirm_post.status, 302);
        let confirm_location = header(&confirm_post, "Location").unwrap();
        let confirm_pairs =
            super::parse_urlencoded_pairs(super::query_from_target(confirm_location)).unwrap();
        let confirm_code = super::field(&confirm_pairs, "code").unwrap().to_owned();
        let tokens2 = oauth
            .store
            .redeem_authorization_code(
                &confirm_code,
                &client_id,
                REDIRECT,
                oauth.binding().canonical(),
                "pkce-verifier",
                &oauth.binding(),
            )
            .unwrap();
        let after_key = format!("oauth:{}", tokens2.token_id);
        let after = PermissionStore::open(&oauth.journal_root)
            .get_permission(&after_key)
            .unwrap()
            .unwrap()
            .read
            .unwrap();
        assert!(
            after.categories.iter().any(|w| w == "messages"),
            "reconnect confirmation keeps legacy categories"
        );
        assert!(
            !after
                .categories
                .iter()
                .any(|w| w == "glows" || w == "transaction_rows"),
            "reconnect confirmation must not silently add glows"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn consent_tiles_permission_presets_custom_tiles_only_confirm_and_feature_gate() {
        use crate::agent_state::tile_suggestions_enabled;
        use crate::permissions::PermissionStore;

        let dir = tempfile::TempDir::new_in(crate::test_scratch()).unwrap();
        let oauth = runtime(&dir);
        let pairing = oauth
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let get = get_with(&oauth, FakeIo::ok("TileAgent"), &authorize_query(&[])).await;
        assert_eq!(get.status, 200);
        let tx = hidden_transaction_id(&body_text(&get));
        let step2 = post_authorize(
            &post_request(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&tx),
                query_value_encode(&pairing.code),
            )),
            SOURCE,
            &oauth,
        );
        assert_eq!(step2.status, 200);
        let csp = header(&step2, "Content-Security-Policy").expect("csp header");
        assert!(
            csp.contains("default-src 'none'") && !csp.contains("script-src"),
            "zero-JS CSP: {csp}"
        );
        let page = body_text(&step2);
        let vtx = hidden_transaction_id(&page);

        if cfg!(feature = "tiles-dev") {
            assert!(page.contains(r#"name="grant_version" value="tiles""#));
            if cfg!(feature = "glow-dev") {
                assert!(page.contains(r#"name="grant_version" value="glows""#));
            }
            assert!(page.contains(r#"name="tiles" value="1""#));
            assert!(
                !page.contains(r#"name="tiles" value="1" checked"#),
                "custom tiles checkbox starts unchecked"
            );

            // Empty custom submit is rejected (200 re-render with validation error).
            let empty = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&preset=custom&grant_version=tiles&all_facets=1",
                    query_value_encode(&vtx),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(empty.status, 200);

            // Stale everyday form without grant_version=tiles does NOT silently grant tiles.
            let stale_p = oauth
                .store
                .generate_pairing_code_with_door("relay")
                .unwrap();
            let stale_get = get_with(&oauth, FakeIo::ok("StaleAgent"), &authorize_query(&[])).await;
            let stale_tx = hidden_transaction_id(&body_text(&stale_get));
            let stale_s2 = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&pairing_code={}",
                    query_value_encode(&stale_tx),
                    query_value_encode(&stale_p.code),
                )),
                SOURCE,
                &oauth,
            );
            let stale_vtx = hidden_transaction_id(&body_text(&stale_s2));
            let stale_post = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&preset=everyday",
                    query_value_encode(&stale_vtx),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(stale_post.status, 302);
            let stale_loc = header(&stale_post, "Location").unwrap();
            let stale_pairs =
                super::parse_urlencoded_pairs(super::query_from_target(stale_loc)).unwrap();
            let stale_code = super::field(&stale_pairs, "code").unwrap().to_owned();
            let client_id = oauth.store.list_clients().unwrap()[0].client_id.clone();
            let stale_tok = oauth
                .store
                .redeem_authorization_code(
                    &stale_code,
                    &client_id,
                    REDIRECT,
                    oauth.binding().canonical(),
                    "pkce-verifier",
                    &oauth.binding(),
                )
                .unwrap();
            assert!(
                !tile_suggestions_enabled(
                    &oauth.journal_root,
                    &format!("oauth:{}", stale_tok.token_id)
                )
                .unwrap(),
                "stale everyday form without grant_version=tiles must not enable tiles"
            );

            // Tiles-only custom submit succeeds without granting any journal read categories.
            let tiles_only = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&preset=custom&grant_version=tiles&tiles=1",
                    query_value_encode(&vtx),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(tiles_only.status, 302);
            let loc = header(&tiles_only, "Location").unwrap();
            let pairs = super::parse_urlencoded_pairs(super::query_from_target(loc)).unwrap();
            let code = super::field(&pairs, "code").unwrap().to_owned();
            let tok = oauth
                .store
                .redeem_authorization_code(
                    &code,
                    &client_id,
                    REDIRECT,
                    oauth.binding().canonical(),
                    "pkce-verifier",
                    &oauth.binding(),
                )
                .unwrap();
            let key = format!("oauth:{}", tok.token_id);
            assert!(tile_suggestions_enabled(&oauth.journal_root, &key).unwrap());
            assert!(
                PermissionStore::open(&oauth.journal_root)
                    .get_permission(&key)
                    .unwrap()
                    .and_then(|r| r.read)
                    .is_none(),
                "tiles-only grant has no journal read permission"
            );

            // Reconnect Confirm preserves tiles-only without widening to journal reads.
            let rp = oauth
                .store
                .generate_pairing_code_with_door_and_reconnect("relay", Some(key.clone()))
                .unwrap();
            let rg = get_with(&oauth, FakeIo::ok("TileAgent"), &authorize_query(&[])).await;
            let rtx = hidden_transaction_id(&body_text(&rg));
            let rs2 = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&pairing_code={}&reconnect=1",
                    query_value_encode(&rtx),
                    query_value_encode(&rp.code),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(rs2.status, 200);
            let rhtml = body_text(&rs2);
            assert!(rhtml.contains(r#"name="tiles" value="1" checked"#));
            assert!(rhtml.contains(r#"name="grant_version" value="tiles""#));
            let rvtx = hidden_transaction_id(&rhtml);
            // Submit current Confirm form (with grant_version=tiles&tiles=1) -> preserves tiles-only without widening.
            let rpost = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&grant_version=tiles&tiles=1&all_facets=1",
                    query_value_encode(&rvtx),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(rpost.status, 302);
            let rloc = header(&rpost, "Location").unwrap();
            let rpairs = super::parse_urlencoded_pairs(super::query_from_target(rloc)).unwrap();
            let rcode = super::field(&rpairs, "code").unwrap().to_owned();
            let rtok = oauth
                .store
                .redeem_authorization_code(
                    &rcode,
                    &client_id,
                    REDIRECT,
                    oauth.binding().canonical(),
                    "pkce-verifier",
                    &oauth.binding(),
                )
                .unwrap();
            let rkey = format!("oauth:{}", rtok.token_id);
            assert!(tile_suggestions_enabled(&oauth.journal_root, &rkey).unwrap());
            assert!(
                PermissionStore::open(&oauth.journal_root)
                    .get_permission(&rkey)
                    .unwrap()
                    .and_then(|r| r.read)
                    .is_none()
            );

            // Stale pre-upgrade Confirm form (without grant_version=tiles, with category) leaves tiles=true unchanged.
            let srp = oauth
                .store
                .generate_pairing_code_with_door_and_reconnect("relay", Some(rkey.clone()))
                .unwrap();
            let srg = get_with(&oauth, FakeIo::ok("TileAgent"), &authorize_query(&[])).await;
            let srtx = hidden_transaction_id(&body_text(&srg));
            let srs2 = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&pairing_code={}&reconnect=1",
                    query_value_encode(&srtx),
                    query_value_encode(&srp.code),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(srs2.status, 200);
            let srvtx = hidden_transaction_id(&body_text(&srs2));
            let srpost = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&all_facets=1&category=transcripts",
                    query_value_encode(&srvtx),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(srpost.status, 302);
            let srloc = header(&srpost, "Location").unwrap();
            let srpairs = super::parse_urlencoded_pairs(super::query_from_target(srloc)).unwrap();
            let srcode = super::field(&srpairs, "code").unwrap().to_owned();
            let srtok = oauth
                .store
                .redeem_authorization_code(
                    &srcode,
                    &client_id,
                    REDIRECT,
                    oauth.binding().canonical(),
                    "pkce-verifier",
                    &oauth.binding(),
                )
                .unwrap();
            let srkey = format!("oauth:{}", srtok.token_id);
            assert!(
                tile_suggestions_enabled(&oauth.journal_root, &srkey).unwrap(),
                "stale Confirm form without grant_version=tiles must preserve existing tiles=true"
            );

            // Toggling tiles off via Confirm with grant_version=tiles (no tiles=1) turns tiles off.
            let off_p = oauth
                .store
                .generate_pairing_code_with_door_and_reconnect("relay", Some(srkey.clone()))
                .unwrap();
            let off_g = get_with(&oauth, FakeIo::ok("TileAgent"), &authorize_query(&[])).await;
            let off_tx = hidden_transaction_id(&body_text(&off_g));
            let off_s2 = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&pairing_code={}&reconnect=1",
                    query_value_encode(&off_tx),
                    query_value_encode(&off_p.code),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(off_s2.status, 200);
            let off_vtx = hidden_transaction_id(&body_text(&off_s2));
            let off_post = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&grant_version=tiles&all_facets=1&category=transcripts",
                    query_value_encode(&off_vtx),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(off_post.status, 302);
            let off_loc = header(&off_post, "Location").unwrap();
            let off_pairs =
                super::parse_urlencoded_pairs(super::query_from_target(off_loc)).unwrap();
            let off_code = super::field(&off_pairs, "code").unwrap().to_owned();
            let off_tok = oauth
                .store
                .redeem_authorization_code(
                    &off_code,
                    &client_id,
                    REDIRECT,
                    oauth.binding().canonical(),
                    "pkce-verifier",
                    &oauth.binding(),
                )
                .unwrap();
            assert!(
                !tile_suggestions_enabled(
                    &oauth.journal_root,
                    &format!("oauth:{}", off_tok.token_id)
                )
                .unwrap(),
                "Confirm with grant_version=tiles and unchecked tiles must turn tiles off"
            );

            // Everyday with grant_version=tiles + grant_version=glows grants tiles=true.
            let ep = oauth
                .store
                .generate_pairing_code_with_door("relay")
                .unwrap();
            let eg = get_with(&oauth, FakeIo::ok("EverydayAgent"), &authorize_query(&[])).await;
            let etx = hidden_transaction_id(&body_text(&eg));
            let es2 = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&pairing_code={}",
                    query_value_encode(&etx),
                    query_value_encode(&ep.code),
                )),
                SOURCE,
                &oauth,
            );
            let evtx = hidden_transaction_id(&body_text(&es2));
            let epost = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&preset=everyday&grant_version=glows&grant_version=tiles",
                    query_value_encode(&evtx),
                )),
                SOURCE,
                &oauth,
            );
            assert_eq!(epost.status, 302);
            let eloc = header(&epost, "Location").unwrap();
            let epairs = super::parse_urlencoded_pairs(super::query_from_target(eloc)).unwrap();
            let ecode = super::field(&epairs, "code").unwrap().to_owned();
            let eclient = client_id.clone();
            let etok = oauth
                .store
                .redeem_authorization_code(
                    &ecode,
                    &eclient,
                    REDIRECT,
                    oauth.binding().canonical(),
                    "pkce-verifier",
                    &oauth.binding(),
                )
                .unwrap();
            assert!(
                tile_suggestions_enabled(&oauth.journal_root, &format!("oauth:{}", etok.token_id))
                    .unwrap()
            );
        } else {
            assert!(!page.contains(r#"name="tiles""#));
            assert!(!page.contains(r#"name="grant_version" value="tiles""#));
            // Submitting tiles=1 or grant_version=tiles in a build without tiles-dev is rejected.
            let rejected = post_authorize(
                &post_request(&format!(
                    "transaction_id={}&preset=custom&tiles=1&category=transcripts&all_facets=1",
                    query_value_encode(&vtx),
                )),
                SOURCE,
                &oauth,
            );
            assert_ne!(rejected.status, 302);
        }
    }

    /// An agent whose saved grant holds exactly `words`, ready to be reconnected.
    struct SavedAgent {
        _journal: tempfile::TempDir,
        oauth: OAuthRuntime,
        client_id: String,
        key: String,
    }

    impl SavedAgent {
        fn new(words: Option<&[&str]>, scope: crate::permissions::ReadScope) -> Self {
            let journal = journal_root();
            let oauth = runtime(&journal);
            let client = oauth
                .store
                .register_client(
                    CIMD_URL,
                    vec![REDIRECT.to_owned()],
                    Some("Agent".to_owned()),
                    &oauth.source_cohort(SOURCE),
                )
                .unwrap();
            let pairing = oauth
                .store
                .generate_pairing_code_with_door("relay")
                .unwrap();
            let transaction = oauth
                .store
                .create_transaction(
                    &client.id,
                    REDIRECT,
                    oauth.binding().canonical(),
                    ORIGIN,
                    &pkce_challenge(),
                    "S256",
                    None,
                    "192.0.2.1",
                )
                .unwrap();
            let permission = words.map(|words| crate::permissions::ReadPermission {
                categories: words.iter().map(|word| (*word).to_owned()).collect(),
                scope,
            });
            let issued = oauth
                .store
                .complete_pairing_with_permission(
                    &transaction,
                    &pairing.code,
                    permission,
                    &oauth.binding(),
                )
                .unwrap();
            let mut agent = Self {
                _journal: journal,
                oauth,
                client_id: client.client_id,
                key: String::new(),
            };
            agent.key = agent.redeem(&issued.code);
            agent
        }

        fn whole(words: &[&str]) -> Self {
            Self::new(Some(words), crate::permissions::ReadScope::WholeJournal)
        }

        fn redeem(&self, code: &str) -> String {
            let tokens = self
                .oauth
                .store
                .redeem_authorization_code(
                    code,
                    &self.client_id,
                    REDIRECT,
                    self.oauth.binding().canonical(),
                    "pkce-verifier",
                    &self.oauth.binding(),
                )
                .unwrap();
            format!("oauth:{}", tokens.token_id)
        }

        /// The page the owner gets once the code for this agent matches.
        async fn confirm_page(&self) -> String {
            let pairing = self
                .oauth
                .store
                .generate_pairing_code_with_door_and_reconnect("relay", Some(self.key.clone()))
                .unwrap();
            let get = get_with(&self.oauth, FakeIo::ok("Agent"), &authorize_query(&[])).await;
            let page = self.post(&format!(
                "transaction_id={}&pairing_code={}",
                query_value_encode(&hidden_transaction_id(&body_text(&get))),
                query_value_encode(&pairing.code),
            ));
            assert_eq!(page.status, 200);
            body_text(&page)
        }

        fn post(&self, body: &str) -> HttpResponse {
            post_authorize(&post_request(body), SOURCE, &self.oauth)
        }

        /// The words stored when `form` is sent and the agent connects again.
        fn stored_after(&self, form: &str) -> std::collections::BTreeSet<String> {
            let response = self.post(form);
            assert_eq!(response.status, 302);
            let location = header(&response, "Location").unwrap();
            let pairs = super::parse_urlencoded_pairs(super::query_from_target(location)).unwrap();
            let key = self.redeem(super::field(&pairs, "code").unwrap());
            crate::permissions::PermissionStore::open(&self.oauth.journal_root)
                .get_permission(&key)
                .unwrap()
                .unwrap()
                .read
                .unwrap()
                .categories
                .into_iter()
                .collect()
        }
    }

    /// The summary above the form. The editor below it names every kind, so a
    /// search of the whole page would pass on a summary that says nothing.
    fn receipt(page: &str) -> &str {
        let form = page.find("<form").expect("the form");
        page[..form]
            .find(r#"<div class="receipt-box">"#)
            .map_or("", |start| &page[start..form])
    }

    fn receipt_value(receipt: &str, heading: &str) -> Option<String> {
        let row = format!(
            r#"<span class="receipt-k">{}</span><span class="receipt-v">"#,
            words(heading)
        );
        let start = receipt.find(&row)? + row.len();
        let end = receipt[start..].find("</span>").unwrap() + start;
        Some(receipt[start..end].to_owned())
    }

    fn current_access(page: &str) -> Option<String> {
        receipt_value(
            receipt(page),
            "journal.window.oauth.reconnect.current.access",
        )
    }

    fn words(id: &str) -> String {
        solstone_core_window_catalog::html(solstone_core_window_catalog::ENGLISH, id)
    }

    fn label(word: &str) -> String {
        match word {
            "audio_media" => words("journal.window.oauth.receipt.extra.audio"),
            "screenshots" => words("journal.window.oauth.receipt.extra.screenshots"),
            "womens_health" => words("journal.window.oauth.receipt.extra.cycle"),
            _ => {
                let spec = solstone_core_format::content::kinds::permission_kinds()
                    .find(|spec| spec.stored_word == word)
                    .unwrap();
                words(spec.permission_copy.unwrap().label_id)
            }
        }
    }

    /// The form as the browser would send it with nothing touched.
    fn untouched_form(page: &str) -> String {
        let form = &page[page.find("<form").unwrap()..];
        let mut fields = Vec::new();
        for input in form.split("<input ").skip(1) {
            let tag = &input[..input.find('>').unwrap()];
            let value_of = |name: &str| {
                let marker = format!(r#"{name}=""#);
                let start = tag.find(&marker)? + marker.len();
                Some(&tag[start..start + tag[start..].find('"')?])
            };
            if value_of("type") == Some("hidden") || tag.ends_with(" checked") {
                fields.push(format!(
                    "{}={}",
                    value_of("name").unwrap(),
                    query_value_encode(value_of("value").unwrap())
                ));
            }
        }
        fields.join("&")
    }

    #[tokio::test]
    async fn current_access_names_the_options_that_are_on() {
        let options: Vec<_> = solstone_core_format::content::kinds::permission_kinds()
            .filter_map(|spec| Some((spec.option_of()?, spec.stored_word)))
            .collect();
        for wanted in [
            ("transcripts", "audio_media"),
            ("screen_text", "screenshots"),
            ("body", "womens_health"),
            ("transactions", "transaction_rows"),
            ("entities", "profile_pics"),
        ] {
            assert!(options.contains(&wanted), "{wanted:?} in {options:?}");
        }

        for (kind, option) in options {
            let on = SavedAgent::whole(&[kind, option]).confirm_page().await;
            assert_eq!(
                current_access(&on),
                Some(format!("{}, {}", label(kind), label(option)))
            );
            let off = SavedAgent::whole(&[kind, "no_profile_pics"])
                .confirm_page()
                .await;
            assert_eq!(current_access(&off), Some(label(kind)));
            // An option is nothing without its kind, so it isn't named.
            let alone = SavedAgent::whole(&["notes", option]).confirm_page().await;
            assert_eq!(current_access(&alone), Some(label("notes")));
        }
    }

    #[tokio::test]
    async fn current_access_names_everything_once_and_leaves_the_editor_folded() {
        let everything = solstone_core_format::content::kinds::everything_permission_words();
        let everything: Vec<&str> = everything.iter().map(String::as_str).collect();
        let page = SavedAgent::whole(&everything).confirm_page().await;
        let access = current_access(&page).unwrap();
        for spec in solstone_core_format::content::kinds::permission_kinds() {
            if let Some(kind) = spec.option_of() {
                let pair = format!("{}, {}", label(kind), label(spec.stored_word));
                assert_eq!(access.matches(&pair).count(), 1, "{pair} in {access}");
            }
        }
        assert!(page.contains(r#"<details class="edit-fold"><summary>"#));
    }

    #[tokio::test]
    async fn an_untouched_reconnect_keeps_the_profile_pics_choice() {
        for (saved, on) in [
            // From before the choice: entities alone reads them.
            (vec!["entities"], true),
            (vec!["entities", "profile_pics"], true),
            (vec!["entities", "no_profile_pics"], false),
        ] {
            let agent = SavedAgent::whole(&saved);
            let page = agent.confirm_page().await;
            let access = current_access(&page).unwrap();
            assert_eq!(access.contains(&label("profile_pics")), on, "{saved:?}");
            let stored = agent.stored_after(&untouched_form(&page));
            assert_eq!(stored.contains("profile_pics"), on, "{saved:?}: {stored:?}");
            assert_eq!(stored.contains("no_profile_pics"), !on, "{saved:?}");
        }

        let agent = SavedAgent::whole(&["entities"]);
        let form = untouched_form(&agent.confirm_page().await);
        let unticked = form.replace("&category=profile_pics", "");
        assert_ne!(form, unticked);
        assert!(agent.stored_after(&unticked).contains("no_profile_pics"));

        // Without people there is nothing to tick.
        let page = SavedAgent::whole(&["transcripts"]).confirm_page().await;
        assert!(page.contains(r#"value="profile_pics">"#));
    }

    #[tokio::test]
    async fn an_incomplete_edit_leaves_current_access_as_saved() {
        let agent = SavedAgent::whole(&["entities", "transcripts", "audio_media"]);
        let page = agent.confirm_page().await;
        let saved = receipt(&page).to_owned();
        assert!(!saved.is_empty());

        // Two kinds and no facets, with the photos and audio unticked.
        let again = agent.post(&format!(
            "transaction_id={}&category=entities&category=notes",
            query_value_encode(&hidden_transaction_id(&page)),
        ));
        assert_eq!(again.status, 200);
        let again = body_text(&again);
        assert_eq!(receipt(&again), saved);
        assert!(again.contains(r#"<details class="edit-fold" open>"#));
        assert!(again.contains(r#"value="entities" checked>"#));
        assert!(again.contains(r#"value="notes" checked>"#));
        assert!(again.contains(r#"value="profile_pics">"#));
        assert!(again.contains(r#"value="transcripts">"#));
        assert!(again.contains(r#"value="audio_media">"#));
    }

    #[tokio::test]
    async fn an_agent_with_nothing_saved_has_no_current_access() {
        let page = SavedAgent::new(None, crate::permissions::ReadScope::WholeJournal)
            .confirm_page()
            .await;
        assert_eq!(receipt(&page), "");
        // The form still starts from the everyday choice, open.
        assert!(page.contains(r#"<details class="edit-fold" open>"#));
        assert!(page.contains(r#"value="transcripts" checked>"#));
    }

    #[tokio::test]
    async fn current_access_shows_tiles_only_while_they_are_saved() {
        let heading = "journal.window.agents.tiles.permission.heading";
        let agent = SavedAgent::whole(&["notes"]);
        crate::agent_state::set_tile_suggestions_enabled(
            &agent.oauth.journal_root,
            &agent.key,
            true,
        )
        .unwrap();
        let page = agent.confirm_page().await;
        assert_eq!(
            receipt_value(receipt(&page), heading).is_some(),
            cfg!(feature = "tiles-dev")
        );
        assert_eq!(current_access(&page), Some(label("notes")));
        if cfg!(feature = "tiles-dev") {
            // Sent with tiles unticked and no facets.
            let again = agent.post(&format!(
                "transaction_id={}&grant_version=tiles&category=notes",
                query_value_encode(&hidden_transaction_id(&page)),
            ));
            assert_eq!(again.status, 200);
            let again = body_text(&again);
            assert_eq!(receipt(&again), receipt(&page));
            assert!(again.contains(r#"name="tiles" value="1">"#));
        }

        let page = SavedAgent::whole(&["notes"]).confirm_page().await;
        assert_eq!(receipt_value(receipt(&page), heading), None);
    }
}
