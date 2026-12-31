// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner control plane for journal agent connections.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use crate::{
    ActivityQuery, AuditToolName, OAuthStore, PermissionStore, ReadPermission, ReadScope,
    RecordedOutcome, TokenStore, read_activity, resolve_permission_facet_names_for, tally,
};
use axum::body::Body;
use axum::extract::{Extension, Path, Query, RawQuery};
use axum::http::{Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use jiff::SignedDuration;
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_journal_config::{
    McpEndpointCapability, mcp_endpoint_capability, read_journal_config,
};
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockOptions, mutate_journal_config,
};
use solstone_core_journal_io::paths::{PathOrDay, read_day_segments};
use x509_parser::prelude::parse_x509_certificate;

pub fn owner_routes(journal_root: PathBuf) -> Router {
    let journal = Arc::new(journal_root);
    let router = Router::new()
        .route("/app/agents/api/state", get(state))
        .route("/app/agents/api/capability", put(set_capability))
        .route("/app/agents/api/local-door", put(set_local_door))
        .route("/app/agents/api/lan-door", put(set_lan_door))
        .route("/app/agents/api/lan-door/ca.pem", get(lan_door_ca_pem))
        .route(
            "/app/agents/api/pairing",
            get(pairing_watch)
                .post(generate_pairing)
                .delete(revoke_pairing),
        )
        .route(
            "/app/agents/api/connections/{kind}/{id}",
            delete(revoke_connection).patch(rename_connection),
        )
        .route(
            "/app/agents/api/connections/{kind}/{id}/permission",
            put(set_permission),
        )
        .route(
            "/app/agents/api/connections/{kind}/{id}/pause",
            put(set_pause),
        )
        .route(
            "/app/agents/api/replay-notices/{id}/dismiss",
            post(dismiss_replay_notice),
        )
        .route(
            "/app/agents/api/solstone-me/account/replace",
            post(replace_sme_account),
        )
        .route(
            "/app/agents/api/solstone-me/account/notice/dismiss",
            post(dismiss_sme_account_notice),
        )
        .route("/app/agents/api/activity", get(activity))
        .route(
            "/app/agents/api/memories",
            get(crate::owner_memories::summary),
        )
        .route(
            "/app/agents/api/memories/{source}",
            get(crate::owner_memories::page),
        )
        .route(
            "/app/agents/api/suggestions",
            get(crate::suggestions::owner::list_suggestions),
        )
        .route(
            "/app/agents/api/suggestions/{id}/accept",
            post(crate::suggestions::owner::accept_suggestion),
        )
        .route(
            "/app/agents/api/suggestions/{id}/dismiss",
            post(crate::suggestions::owner::dismiss_suggestion),
        )
        .route(
            "/app/agents/api/suggestions/{id}/undo",
            post(crate::suggestions::owner::undo_suggestion),
        )
        .route(
            "/app/agents/api/connections/{kind}/{id}/suggestions",
            put(crate::suggestions::owner::set_connection_suggestions),
        );
    let owner = with_byo_routes(router)
        .route_layer(middleware::from_fn(admit_owner))
        .layer(Extension(journal.clone()));
    // Merged after the owner gate so a pairing peer is refused here, with the
    // same owner-access response as the network highlight, before any read.
    owner.merge(agents_access_highlight_routes(journal))
}

fn agents_access_highlight_routes(journal: Arc<PathBuf>) -> Router {
    Router::new()
        .route(
            "/app/agents/api/access-highlight/{occurrence}",
            get(agents_access_highlight),
        )
        .layer(Extension(journal))
}

async fn agents_access_highlight(
    Extension(journal): Extension<Arc<PathBuf>>,
    basis: Option<Extension<AccessBasis>>,
    headers: axum::http::HeaderMap,
    raw_query: RawQuery,
    Path(occurrence): Path<String>,
) -> Response {
    solstone_core_push::access_highlight::respond(
        "agents",
        "agent",
        solstone_core_push::access_highlight::RequestContext {
            journal: (*journal).clone(),
            basis,
            headers,
            raw_query,
            occurrence,
        },
        agent_grant_highlight,
    )
    .await
}

fn agent_grant_highlight(
    journal: &std::path::Path,
    fact: &solstone_core_journal_io::access_facts::AccessFact,
) -> Value {
    let grants = match OAuthStore::open(journal).list_grants() {
        Ok(grants) => grants,
        Err(_) => return json!({"banner": "quiet", "label": fact.label}),
    };
    if let Some(grant) = grants.iter().find(|grant| grant.id == fact.lookup) {
        return json!({
            "card": format!("oauth:{}", grant.id),
            "label": format!("{} {}", fact.label, grant.created_at),
        });
    }
    let subject = fact.subject.as_deref().unwrap_or("");
    let same_client = grants.iter().any(|grant| {
        solstone_core_journal_io::access_facts::sha256_hex(grant.client_id.as_bytes()) == subject
    });
    if same_client {
        json!({"banner": "still", "label": fact.label})
    } else {
        json!({"banner": "removed", "label": fact.label})
    }
}

fn with_byo_routes(router: Router) -> Router {
    router
        .route(
            "/app/agents/api/byo",
            put(set_byo_hostname).delete(remove_byo_hostname),
        )
        .route("/app/agents/api/byo/account", post(register_byo_account))
        .route(
            "/app/agents/api/byo/account/replace",
            post(replace_byo_account),
        )
        .route(
            "/app/agents/api/byo/relay",
            put(set_byo_relay).delete(remove_byo_relay),
        )
        .route(
            "/app/agents/api/byo/relay/commands",
            get(byo_relay_commands),
        )
        .route("/app/agents/api/byo/relay/check", post(byo_relay_check))
        .route(
            "/app/agents/api/byo/relay/trust-again",
            post(byo_relay_trust_again),
        )
        .route("/app/agents/api/byo/outside-check", post(byo_outside_check))
        .route("/app/agents/api/byo/dns-check", post(byo_dns_check))
}

tokio::task_local! {
    static OWNER_RESPONSE_LOCALE: &'static str;
    static OWNER_ACCESS_BASIS: AccessBasis;
}

pub(crate) fn owner_response_locale() -> &'static str {
    OWNER_RESPONSE_LOCALE
        .try_with(|locale| *locale)
        .unwrap_or(solstone_core_window_catalog::ENGLISH)
}

fn owner_access_basis() -> Option<AccessBasis> {
    OWNER_ACCESS_BASIS.try_with(Clone::clone).ok()
}

async fn admit_owner(request: Request<Body>, next: Next) -> Response {
    let Some(basis) = request.extensions().get::<AccessBasis>().cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !require_access(&basis) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let locale = request
        .extensions()
        .get::<solstone_core_convey_http::coalesce::ResponseLocale>()
        .map_or(solstone_core_window_catalog::ENGLISH, |locale| locale.0);
    OWNER_RESPONSE_LOCALE
        .scope(locale, OWNER_ACCESS_BASIS.scope(basis, next.run(request)))
        .await
}

pub(crate) fn refusal(code: &'static str, detail: impl ToString, status: StatusCode) -> Response {
    (
        status,
        Json(json!({
            "code": code,
            "error": code,
            "reason_code": code,
            "detail": detail.to_string()
        })),
    )
        .into_response()
}

fn sanitize_permission_for_ui(
    mut permission: crate::permissions::ConnectionPermissionRecord,
) -> crate::permissions::ConnectionPermissionRecord {
    use solstone_core_format::content::kinds::{
        NO_PROFILE_PICS, PLACES_PRECISION_APPROX, PLACES_PRECISION_FULL, PLACES_PRECISION_NAMES,
        permission_words,
    };
    let allowed: BTreeSet<&str> = permission_words().collect();
    if let Some(read) = &mut permission.read {
        read.categories.retain(|word| {
            allowed.contains(word.as_str())
                || matches!(
                    word.as_str(),
                    NO_PROFILE_PICS
                        | PLACES_PRECISION_FULL
                        | PLACES_PRECISION_APPROX
                        | PLACES_PRECISION_NAMES
                )
        });
    }
    permission
}

async fn state(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let locale = owner_response_locale();
    let basis = owner_access_basis();
    match state_value_with_iface_and_basis(
        &journal,
        &solstone_core_sol_link::pairing::addresses::SystemInterfaceSource,
        locale,
        basis.as_ref(),
        solstone_core_sol_link::local_network::platform_default_open(),
    ) {
        Ok(value) => (
            [(axum::http::header::VARY, "X-Solstone-Locale")],
            Json(value),
        )
            .into_response(),
        Err(detail) => refusal(
            "agents_state_unavailable",
            detail,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

#[cfg(test)]
pub(crate) fn state_value(root: &std::path::Path) -> Result<Value, String> {
    state_value_with_iface(
        root,
        &solstone_core_sol_link::pairing::addresses::SystemInterfaceSource,
        solstone_core_convey_http::window_catalog::ENGLISH,
    )
}

#[cfg(test)]
pub(crate) fn state_value_with_iface(
    root: &std::path::Path,
    iface_source: &dyn solstone_core_sol_link::pairing::addresses::RawInterfaceSource,
    locale: &str,
) -> Result<Value, String> {
    state_value_with_iface_and_basis(
        root,
        iface_source,
        locale,
        Some(&AccessBasis::Localhost),
        solstone_core_sol_link::local_network::platform_default_open(),
    )
}

fn can_enable_lan_door(
    root: &std::path::Path,
    config: Option<&serde_json::Map<String, Value>>,
    basis: Option<&AccessBasis>,
    default_open: bool,
) -> bool {
    if matches!(basis, Some(AccessBasis::Localhost)) {
        return true;
    }
    solstone_core_sol_link::local_network::resolve_choice_from_config(root, config, default_open)
        .open
}

fn state_value_with_iface_and_basis(
    root: &std::path::Path,
    iface_source: &dyn solstone_core_sol_link::pairing::addresses::RawInterfaceSource,
    locale: &str,
    basis: Option<&AccessBasis>,
    default_open: bool,
) -> Result<Value, String> {
    let config = read_journal_config(root).map_err(|error| error.to_string())?;
    let enabled = matches!(
        mcp_endpoint_capability(&config),
        Ok(McpEndpointCapability::Enabled)
    );
    let tokens = TokenStore::open(root)
        .list()
        .map_err(|error| error.message_for(locale))?;
    let oauth = OAuthStore::open(root);
    let grants = oauth
        .list_grants()
        .map_err(|error| error.message_for(locale))?;
    let replay_notices = oauth
        .list_replay_notices()
        .map_err(|error| error.message_for(locale))?;
    let pairing = oauth
        .current_pairing_code()
        .map_err(|error| error.message_for(locale))?;
    let permissions = PermissionStore::open(root)
        .read()
        .map_err(|error| error.message_for(locale))?;
    let by_key: BTreeMap<_, _> = permissions
        .permissions
        .into_iter()
        .map(|permission| {
            let permission = sanitize_permission_for_ui(permission);
            (permission.connection.clone(), permission)
        })
        .collect();
    let (activity_by_connection, activity_complete) = activity_this_week(root)?;
    let _ = crate::agent_state::ensure_tile_permission_migrated(root, false);
    let side_store_fault = crate::agent_state::read_store(root).is_err();
    let now = crate::oauth::current_time();
    let settings =
        crate::suggestions::store::read_settings(root).map_err(|error| error.to_string())?;
    let records =
        crate::suggestions::store::list_records(root).map_err(|error| error.to_string())?;
    let staleness = crate::suggestions::same_person::StalenessContext::from_records(root, &records);
    let mut pending_by_authority: BTreeMap<String, usize> = BTreeMap::new();
    for rec in &records {
        if crate::suggestions::owner::effective_status_with(root, rec, Some(&staleness))
            == "pending"
        {
            *pending_by_authority
                .entry(rec.authority_id.clone())
                .or_insert(0) += 1;
        }
    }
    #[cfg(feature = "tiles-dev")]
    let pending_tiles_by_authority: BTreeMap<String, usize> = {
        let mut counts = BTreeMap::new();
        if let Ok(reg) = solstone_core_tiles::store::RegistryStore::new(root).read_registry_strict()
        {
            for tile in reg.tiles {
                if tile.is_suggested()
                    && let solstone_core_tiles::model::TileOrigin::Agent { authority_id, .. } =
                        tile.origin
                {
                    *counts.entry(authority_id).or_insert(0) += 1;
                }
            }
        }
        counts
    };
    let mut connections = Vec::new();
    for token in tokens {
        let key = format!("bearer:{}", token.id);
        let activity = activity_by_connection.get(&key);
        let (memory_source, paused, paused_attempts) =
            connection_projection_fields(root, &key, None, side_store_fault, now);
        let suggestions_enabled = settings.enabled.get(&key).copied().unwrap_or(true);
        let pending_suggestions = pending_by_authority.get(&key).copied().unwrap_or(0);
        #[allow(unused_mut)]
        let mut entry = json!({
            "kind": "bearer", "id": token.id, "key": key, "name": token.label,
            "memory_source": memory_source,
            "paused": paused,
            "paused_attempts": paused_attempts,
            "auth_method": "bearer token", "created_at": solstone_core_time::utc_iso(token.created_at),
            "permission": by_key.get(&key),
            "door": Value::Null,
            "requests_this_week": activity.map_or(0, |(count, _)| *count),
            "last_request_at": activity.and_then(|(_, last)| last.map(solstone_core_time::utc_iso)),
            "activity_complete": activity_complete,
            "suggestions_enabled": suggestions_enabled,
            "pending_suggestions": pending_suggestions,
        });
        #[cfg(feature = "tiles-dev")]
        {
            entry["tiles"] = if side_store_fault {
                Value::Null
            } else {
                match crate::agent_state::tile_suggestions_enabled(root, &key) {
                    Ok(enabled) => Value::Bool(enabled),
                    Err(_) => Value::Null,
                }
            };
            entry["pending_tile_suggestions"] =
                json!(pending_tiles_by_authority.get(&key).copied().unwrap_or(0));
        }
        connections.push(entry);
    }
    for grant in grants {
        let key = format!("oauth:{}", grant.id);
        let activity = activity_by_connection.get(&key);
        let door = grant_door(grant.resource.as_deref());
        let refresh_expires_at = oauth.grant_refresh_expires_at(&grant.id).ok().flatten();
        let (memory_source, paused, paused_attempts) =
            connection_projection_fields(root, &key, refresh_expires_at, side_store_fault, now);
        let suggestions_enabled = settings.enabled.get(&key).copied().unwrap_or(true);
        let pending_suggestions = pending_by_authority.get(&key).copied().unwrap_or(0);
        #[allow(unused_mut)]
        let mut entry = json!({
            "kind": "oauth", "id": grant.id, "key": key,
            "memory_source": memory_source,
            "paused": paused,
            "paused_attempts": paused_attempts,
            "name": grant.client_name.as_deref().unwrap_or(&grant.client_id),
            "client_id": grant.client_id, "auth_method": "OAuth",
            "created_at": solstone_core_time::utc_iso(grant.created_at), "access_expires_at": solstone_core_time::utc_iso(grant.access_expires_at),
            "permission": by_key.get(&key),
            "door": door,
            "requests_this_week": activity.map_or(0, |(count, _)| *count),
            "last_request_at": activity.and_then(|(_, last)| last.map(solstone_core_time::utc_iso)),
            "activity_complete": activity_complete,
            "suggestions_enabled": suggestions_enabled,
            "pending_suggestions": pending_suggestions,
        });
        #[cfg(feature = "tiles-dev")]
        {
            entry["tiles"] = if side_store_fault {
                Value::Null
            } else {
                match crate::agent_state::tile_suggestions_enabled(root, &key) {
                    Ok(enabled) => Value::Bool(enabled),
                    Err(_) => Value::Null,
                }
            };
            entry["pending_tile_suggestions"] =
                json!(pending_tiles_by_authority.get(&key).copied().unwrap_or(0));
        }
        connections.push(entry);
    }
    let facet_names =
        solstone_core_facets::list_declared_facet_names(root).map_err(|error| error.to_string())?;
    let journal_kinds = journal_kinds_json(root, &facet_names);
    let facets = facet_names
        .into_iter()
        .map(|name| {
            let declaration = solstone_core_facets::read_facet_declaration(root, &name)
                .map_err(|error| error.to_string())?
                .ok_or_else(|| format!("facet {name:?} has no declaration"))?;
            let icon = declaration.icon.as_deref().unwrap_or("");
            Ok(json!({
                "name": name,
                "title": if declaration.title.is_empty() { &name } else { &declaration.title },
                "color": declaration.color,
                "emoji": declaration.emoji,
                "icon": icon,
                "icon_svg": solstone_core_convey_http::icons::svg(declaration.icon.as_deref()),
                "id": declaration.value().get("id").and_then(Value::as_str),
            }))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let certificate = certificate_posture(root);
    let owner_state = crate::owner_state::read_owner_state_for_display(root, locale);
    let certificate_current = certificate.get("current").and_then(Value::as_bool) == Some(true);
    let renewal_due = certificate.get("renewal_due").and_then(Value::as_bool) == Some(true);
    let status = if !enabled {
        "off"
    } else if owner_state.as_ref().is_some_and(|state| {
        matches!(
            state.status.as_str(),
            "offline"
                | "failed"
                | "needs_subscription"
                | "not_accepted"
                | "update_required"
                | "account_changed"
                | "address_not_ready"
                | "address_refused"
        )
    }) {
        owner_state
            .as_ref()
            .map_or("turning_on", |state| state.status.as_str())
    } else if certificate_current && renewal_due {
        "renewal_overdue"
    } else if certificate_current {
        owner_state
            .as_ref()
            .map_or("on", |state| state.status.as_str())
    } else if owner_state
        .as_ref()
        .is_some_and(|state| state.status == "on")
    {
        "renewal_overdue"
    } else {
        owner_state
            .as_ref()
            .map_or("turning_on", |state| state.status.as_str())
    };
    let local_door_enabled_flag = solstone_core_journal_config::local_door_enabled(&config);
    let lan_door_cfg = solstone_core_journal_config::lan_door_config(&config);
    let lan_door_enabled_flag = matches!(
        lan_door_cfg,
        solstone_core_journal_config::LocalDoorConfig::On
    );
    let lan_door_invalid = matches!(
        lan_door_cfg,
        solstone_core_journal_config::LocalDoorConfig::Invalid
    );
    let lan_door_can_enable =
        can_enable_lan_door(root, config.config.as_ref(), basis, default_open);
    let (listening, reason) = match crate::local_door::read_local_door_state(root) {
        Some(state) => {
            let now = jiff::Timestamp::now();
            let age = now.duration_since(state.observed_at);
            #[cfg(test)]
            let window_valid = if let Some(custom) = *TEST_READER_WINDOW.lock().unwrap() {
                age >= custom.0 && age <= custom.1
            } else {
                age >= SignedDuration::from_secs(-5) && age <= SignedDuration::from_secs(35)
            };
            #[cfg(not(test))]
            let window_valid =
                age >= SignedDuration::from_secs(-5) && age <= SignedDuration::from_secs(35);

            if window_valid {
                if state.listening {
                    (true, None)
                } else {
                    (
                        false,
                        state.reason.or_else(|| Some("not_running".to_string())),
                    )
                }
            } else {
                (false, Some("not_running".to_string()))
            }
        }
        None => (false, Some("not_running".to_string())),
    };
    let mut local_door = json!({
        "address": solstone_core_journal_config::MCP_LOCAL_DOOR_RESOURCE,
        "enabled": local_door_enabled_flag,
        "listening": listening,
    });
    if let Some(reason) = reason {
        local_door["reason"] = Value::String(reason);
    }

    // Read CA fingerprint if lan-ca.pem is a valid single public cert
    let ca_pem_path = root.join(crate::lan_door::LAN_CA_PEM_PATH);
    let (ca_fingerprint, ca_cert_der) =
        if let Ok(ca_content) = std::fs::read_to_string(&ca_pem_path) {
            if !ca_content.is_empty()
                && !ca_content.contains("PRIVATE KEY")
                && let Ok(entries) = pem::parse_many(&ca_content)
                && entries.len() == 1
                && entries[0].tag() == "CERTIFICATE"
            {
                let der = entries[0].contents().to_vec();
                if parse_x509_certificate(&der).is_ok() {
                    let fp = crate::lan_door::compute_cert_fingerprint(&der);
                    (Some(fp), Some(der))
                } else {
                    (None, None)
                }
            } else {
                (None, None)
            }
        } else {
            (None, None)
        };

    let ca_x509_opt = ca_cert_der
        .as_ref()
        .and_then(|der| parse_x509_certificate(der).ok().map(|(_, x)| x));

    // Read Leaf fingerprint and SANs if door is enabled and leaf chains to CA
    let (leaf_fingerprint, leaf_sans) = if lan_door_enabled_flag && ca_x509_opt.is_some() {
        let leaf_pem_path = root.join(crate::lan_door::LAN_LEAF_PEM_PATH);
        if let Ok(leaf_content) = std::fs::read_to_string(&leaf_pem_path) {
            if let Ok(entries) = pem::parse_many(&leaf_content) {
                let cert_entry = entries.iter().find(|e| e.tag() == "CERTIFICATE");
                let key_entry = entries
                    .iter()
                    .find(|e| e.tag() == "PRIVATE KEY" || e.tag() == "EC PRIVATE KEY");
                if entries.len() == 2
                    && let (Some(cert), Some(_key)) = (cert_entry, key_entry)
                    && let Ok((_, leaf_x509)) = parse_x509_certificate(cert.contents())
                    && leaf_x509
                        .verify_signature(
                            ca_x509_opt
                                .as_ref()
                                .map(|ca| &ca.tbs_certificate.subject_pki),
                        )
                        .is_ok()
                {
                    let now = jiff::Timestamp::now().as_second();
                    let not_before = leaf_x509.validity().not_before.timestamp();
                    let not_after = leaf_x509.validity().not_after.timestamp();
                    if not_before <= now && now <= not_after {
                        let fp = crate::lan_door::compute_cert_fingerprint(cert.contents());
                        let sans = crate::lan_door::parse_cert_san_ips(&leaf_x509);
                        (Some(fp), Some(sans))
                    } else {
                        (None, None)
                    }
                } else {
                    (None, None)
                }
            } else {
                (None, None)
            }
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    let lan_door_state_res = crate::lan_door::read_lan_door_state(root);
    let (_lan_listening, lan_reason, fresh_state) = match lan_door_state_res {
        Some(state) => {
            let now = jiff::Timestamp::now();
            let age = now.duration_since(state.observed_at);
            #[cfg(test)]
            let window_valid = if let Some(custom) = *TEST_READER_WINDOW.lock().unwrap() {
                age >= custom.0 && age <= custom.1
            } else {
                age >= SignedDuration::from_secs(-5) && age <= SignedDuration::from_secs(35)
            };
            #[cfg(not(test))]
            let window_valid =
                age >= SignedDuration::from_secs(-5) && age <= SignedDuration::from_secs(35);

            if window_valid {
                if state.listening {
                    (true, None, Some(state))
                } else {
                    (
                        false,
                        state
                            .reason
                            .clone()
                            .or_else(|| Some("not_running".to_string())),
                        Some(state),
                    )
                }
            } else if lan_door_invalid {
                (false, Some("config_invalid".to_string()), None)
            } else if !lan_door_enabled_flag {
                (false, Some("disabled".to_string()), None)
            } else {
                (false, Some("not_running".to_string()), None)
            }
        }
        None => {
            if lan_door_invalid {
                (false, Some("config_invalid".to_string()), None)
            } else if !lan_door_enabled_flag {
                (false, Some("disabled".to_string()), None)
            } else {
                (false, Some("not_running".to_string()), None)
            }
        }
    };

    let (admitted_ips, enum_error) = match iface_source.enumerate() {
        Ok(raw) => {
            let endpoints =
                solstone_core_sol_link::pairing::addresses::classify_interface_addresses(&raw);
            let mut ips = Vec::new();
            for ep in endpoints {
                if crate::lan_door::is_admitted_lan_bind_endpoint(&ep) && !ips.contains(&ep.ip) {
                    ips.push(ep.ip);
                }
            }
            (ips, false)
        }
        Err(_) => (Vec::new(), true),
    };

    let mut lan_door = if enum_error {
        let mut obj = json!({
            "enabled": lan_door_enabled_flag,
            "listening": false,
            "reason": "enumeration_failed",
            "port": solstone_core_journal_config::MCP_LAN_DOOR_PORT,
            "addresses": [],
            "urls": [],
        });
        if let Some(ca_fp) = ca_fingerprint {
            obj["ca_fingerprint"] = Value::String(ca_fp);
        }
        obj
    } else {
        let mut addresses_json = Vec::new();
        let mut urls = Vec::new();
        for ip in admitted_ips {
            let addr_str = ip.to_string();
            let url_str = match ip {
                std::net::IpAddr::V4(v4) => {
                    format!(
                        "https://{v4}:{}/mcp",
                        solstone_core_journal_config::MCP_LAN_DOOR_PORT
                    )
                }
                std::net::IpAddr::V6(v6) => {
                    format!(
                        "https://[{v6}]:{}/mcp",
                        solstone_core_journal_config::MCP_LAN_DOOR_PORT
                    )
                }
            };
            let (addr_state_listening, addr_state_reason) = if let Some(fresh) = &fresh_state {
                if let Some(entry) = fresh
                    .addresses
                    .as_ref()
                    .and_then(|addrs| addrs.iter().find(|a| a.address == addr_str))
                {
                    (entry.listening, entry.reason.clone())
                } else {
                    (
                        false,
                        fresh
                            .reason
                            .clone()
                            .or_else(|| Some("not_running".to_string())),
                    )
                }
            } else {
                (false, lan_reason.clone())
            };

            let folded_ip = crate::lan_door::fold_ipv4_mapped(ip);
            let addr_listening = addr_state_listening
                && leaf_sans
                    .as_ref()
                    .is_some_and(|sans| sans.contains(&folded_ip));

            let mut addr_obj = json!({
                "address": addr_str,
                "url": url_str.clone(),
                "listening": addr_listening,
            });
            if !addr_listening {
                let reason = if addr_state_listening {
                    "tls_unavailable".to_string()
                } else {
                    addr_state_reason
                        .or_else(|| lan_reason.clone())
                        .unwrap_or_else(|| "not_running".to_string())
                };
                addr_obj["reason"] = Value::String(reason);
            }
            addresses_json.push(addr_obj);
            urls.push(url_str);
        }

        let any_listening = addresses_json.iter().any(|a| a["listening"] == true);
        let mut obj = json!({
            "enabled": lan_door_enabled_flag,
            "listening": any_listening,
            "port": solstone_core_journal_config::MCP_LAN_DOOR_PORT,
            "addresses": addresses_json,
            "urls": urls,
        });
        if any_listening {
            if let Some(fp) = leaf_fingerprint {
                obj["fingerprint"] = Value::String(fp);
            }
        } else {
            let top_reason = if lan_door_invalid {
                "config_invalid".to_string()
            } else if !lan_door_enabled_flag {
                "disabled".to_string()
            } else {
                lan_reason.unwrap_or_else(|| "not_running".to_string())
            };
            obj["reason"] = Value::String(top_reason);
        }
        if let Some(ca_fp) = ca_fingerprint {
            obj["ca_fingerprint"] = Value::String(ca_fp);
        }
        obj
    };
    lan_door["can_enable"] = Value::Bool(lan_door_can_enable);

    let byo_config = solstone_core_journal_config::byo_hostname_config(&config);
    let byo_state = crate::byo_door::read_byo_door_state(root);
    let socket_path = crate::byo_door::ingress_address(root);

    let byo_limits = json!([
        "owner_dns_control_required",
        "nameserver_ownership_unproven",
        "certificate_exclusivity_unproven",
        "forwarder_reads_plaintext",
        "dns_spoofing_outside_check"
    ]);

    let relay_config = solstone_core_journal_config::byo_relay_config(&config);

    let mut byo_json = match byo_config {
        solstone_core_journal_config::ByoHostnameConfigStatus::None => {
            let relay_obj = match &relay_config {
                solstone_core_journal_config::ByoRelayConfig::Valid { address, port } => {
                    json!({
                        "address": address.to_string(),
                        "port": port,
                        "state": "none",
                        "observed_at": Value::Null,
                    })
                }
                _ => Value::Null,
            };
            json!({
                "hostname": Value::Null,
                "enabled": false,
                "generation": Value::Null,
                "account_uri": Value::Null,
                "caa": {
                    "ca": "letsencrypt.org",
                    "account_uri": Value::Null,
                    "validation_method": "tls-alpn-01",
                },
                "caa_record": Value::Null,
                "dns_verdict": "unchecked",
                "dns_observed_at": Value::Null,
                "dns_addresses": [],
                "diagnostics": [],
                "relay": relay_obj,
                "socket_listening": false,
                "certificate_active": false,
                "socket_path": socket_path,
                "socket_blocker": Value::Null,
                "next_action": "set_hostname",
                "limits": byo_limits,
            })
        }
        solstone_core_journal_config::ByoHostnameConfigStatus::Invalid => {
            let relay_obj = match &relay_config {
                solstone_core_journal_config::ByoRelayConfig::Valid { address, port } => {
                    json!({
                        "address": address.to_string(),
                        "port": port,
                        "state": "none",
                        "observed_at": Value::Null,
                    })
                }
                _ => Value::Null,
            };
            json!({
                "hostname": Value::Null,
                "enabled": false,
                "generation": Value::Null,
                "account_uri": Value::Null,
                "caa": {
                    "ca": "letsencrypt.org",
                    "account_uri": Value::Null,
                    "validation_method": "tls-alpn-01",
                },
                "caa_record": Value::Null,
                "dns_verdict": "unchecked",
                "dns_observed_at": Value::Null,
                "dns_addresses": [],
                "diagnostics": [],
                "relay": relay_obj,
                "socket_listening": false,
                "certificate_active": false,
                "socket_path": socket_path,
                "socket_blocker": Value::Null,
                "next_action": "set_hostname",
                "limits": byo_limits,
            })
        }
        solstone_core_journal_config::ByoHostnameConfigStatus::Configured(cfg) => {
            let (account_uri, account_key_valid, certificate_active) = {
                if let Ok(root_jr) = solstone_core_journal_io::journal_root::JournalRoot::open(root)
                    && let Ok(byo_dir) = crate::unix::open_byo_directory(&root_jr)
                {
                    let (uri, key_valid) = if let Some(h) = &cfg.hostname
                        && let Ok(acc_dir) = crate::unix::open_byo_account_directory(&byo_dir, h)
                    {
                        let u = crate::unix::read_byo_account_uri(&acc_dir).ok().flatten();
                        let k = crate::unix::read_byo_account_key(&acc_dir).ok().flatten();
                        let kv = k.as_deref().is_some_and(|bytes| {
                            crate::tls::validate_acme_account_key(bytes).is_ok()
                        });
                        (u, kv)
                    } else {
                        (None, false)
                    };
                    let cert_active = if let Some(h) = &cfg.hostname
                        && let Ok(cert_dir) =
                            crate::unix::open_byo_cert_directory(&byo_dir, h, cfg.generation)
                        && let Ok(service) =
                            crate::tls::McpEndpointTlsService::for_byo_cert_directory(
                                cert_dir,
                                h.clone(),
                                cfg.generation,
                            ) {
                        service.ordinary_certificate_is_active()
                    } else {
                        false
                    };
                    (uri, key_valid, cert_active)
                } else {
                    (None, false, false)
                }
            };

            let (
                matches_current,
                dns_verdict_str,
                dns_observed_at,
                raw_socket_listening,
                socket_blocker,
            ) = if let Some(state) = &byo_state {
                let age = jiff::Timestamp::now().duration_since(state.observed_at);
                let current = state.hostname == cfg.hostname
                    && state.generation == cfg.generation
                    && state.enabled == cfg.enabled
                    && age >= SignedDuration::from_secs(-5)
                    && age <= SignedDuration::from_secs(5);
                (
                    current,
                    if current {
                        state.dns_verdict.as_deref().unwrap_or("unchecked")
                    } else {
                        "unchecked"
                    },
                    if current { state.dns_observed_at } else { None },
                    current && state.socket_listening,
                    if current {
                        state
                            .socket_blocker
                            .map(|b| serde_json::to_value(b).unwrap_or(Value::Null))
                    } else {
                        None
                    },
                )
            } else {
                (false, "unchecked", None, false, None)
            };

            let relay_obj = match &relay_config {
                solstone_core_journal_config::ByoRelayConfig::Valid { address, port } => {
                    let (r_state, r_obs) = if matches_current {
                        if let Some(state) = &byo_state {
                            (
                                state.relay_state.as_str(),
                                state
                                    .relay_observed_at
                                    .map(|t| json!(t))
                                    .unwrap_or(Value::Null),
                            )
                        } else {
                            ("none", Value::Null)
                        }
                    } else {
                        ("none", Value::Null)
                    };
                    json!({
                        "address": address.to_string(),
                        "port": port,
                        "state": r_state,
                        "observed_at": r_obs,
                    })
                }
                _ => Value::Null,
            };

            let dns_addresses_val = if matches_current {
                if let Some(state) = &byo_state {
                    json!(state.dns_addresses)
                } else {
                    json!([])
                }
            } else {
                json!([])
            };

            let diagnostics_val = if matches_current {
                if let Some(state) = &byo_state {
                    let verdict = state.dns_verdict.as_deref().unwrap_or("unchecked");
                    if verdict == "lookup_error" || verdict == "lookup_timeout" {
                        json!([])
                    } else {
                        let relay_ip = match &relay_config {
                            solstone_core_journal_config::ByoRelayConfig::Valid {
                                address, ..
                            } => Some(address),
                            _ => None,
                        };
                        let diags = crate::byo_dns::compute_byo_diagnostics(
                            relay_ip.copied(),
                            &state.dns_addresses,
                        );
                        json!(diags)
                    }
                } else {
                    json!([])
                }
            } else {
                json!([])
            };

            let caa_record = account_uri.as_ref().map(|uri| {
                format!(
                    "0 issue \"letsencrypt.org; accounturi={uri}; validationmethods=tls-alpn-01\""
                )
            });

            let dns_fresh = dns_observed_at.is_some_and(|obs| {
                (jiff::Timestamp::now() - obs) <= jiff::SignedDuration::from_secs(60)
            });
            let is_admitted = dns_fresh && dns_verdict_str == "admitted";
            let socket_listening = cfg.enabled && is_admitted && raw_socket_listening;

            let next_action = if cfg.hostname.is_none() {
                "set_hostname"
            } else if account_uri.is_none() && !account_key_valid {
                "register_account"
            } else if account_uri.is_some() && !account_key_valid {
                "account_key_lost"
            } else if !is_admitted {
                "publish_caa"
            } else if !cfg.enabled {
                "enable"
            } else if socket_blocker.is_some() {
                "socket_blocked"
            } else if !certificate_active {
                "issue_certificate"
            } else {
                "none"
            };

            let caa_obj = json!({
                "ca": "letsencrypt.org",
                "account_uri": account_uri,
                "validation_method": "tls-alpn-01",
            });

            json!({
                "hostname": cfg.hostname,
                "enabled": cfg.enabled,
                "generation": cfg.generation,
                "account_uri": account_uri,
                "caa": caa_obj,
                "caa_record": caa_record,
                "dns_verdict": dns_verdict_str,
                "dns_observed_at": dns_observed_at.map(solstone_core_time::utc_iso),
                "dns_addresses": dns_addresses_val,
                "diagnostics": diagnostics_val,
                "relay": relay_obj,
                "socket_listening": socket_listening,
                "certificate_active": certificate_active,
                "socket_path": socket_path,
                "socket_blocker": socket_blocker,
                "next_action": next_action,
                "limits": byo_limits,
            })
        }
    };

    let mut response = json!({
        "enabled": enabled,
        "status": status,
        "viewer_on_journal_computer": matches!(basis, Some(AccessBasis::Localhost)),
        "local_door": local_door,
        "lan_door": lan_door,
        "local_agent_helpers": !cfg!(any(target_os = "ios", target_os = "android")),
        "relay_available": true,
        "owner_state": owner_state,
        "certificate": certificate,
        "connections": connections,
        "replay_notices": replay_notices,
        "sme_account": {
            "replace_pending": status == "account_changed"
                && crate::sme_account_replace::pending_request(root, jiff::Timestamp::now()).is_some(),
            "replaced": crate::sme_account_replace::read_notice(root).map(|notice| json!({
                "address": notice.address,
                "replaced_at": solstone_core_time::utc_iso(notice.replaced_at),
            })),
        },
        "facets": facets,
        "journal_kinds": journal_kinds,
        "permission_kinds": solstone_core_format::content::kinds::permission_kinds()
            .map(|kind| {
                use solstone_core_convey_http::window_catalog::text;
                let copy = kind.permission_copy.expect("registered permissions have copy");
                json!({
                    "word": kind.stored_word,
                    "label": copy.render_label(|id| text(locale, id)),
                    "description": copy.render_description(|id| text(locale, id)),
                    "checked_by_default": kind.checked_by_default,
                    "group": kind.permission_group().as_str(),
                    "option_of": kind.option_of(),
                })
            })
            .collect::<Vec<_>>(),
        "places_precision_options": places_precision_options_json(locale),
        "pairing": pairing.map(pairing_json),
    });
    // App containers and Windows use the maintained TLS loopback ingress.
    byo_json["ingress"] = json!(
        if cfg!(any(windows, target_os = "ios", target_os = "android")) {
            "loopback"
        } else {
            "socket"
        }
    );
    response["byo"] = byo_json;
    #[cfg(feature = "tiles-dev")]
    {
        response["tiles_enabled"] = json!(true);
    }
    if side_store_fault {
        response["agent_state_unreadable"] = json!(true);
    }
    if status == "needs_subscription" {
        let language = config
            .config
            .as_ref()
            .and_then(solstone_core_journal_config::configured_language_from_config);
        let url = solstone_core_journal_config::portal_url_with_language(
            &format!("{}/services/solstone-me", portal_origin()),
            language,
        );
        response["subscribe_url"] = json!(url);
    }
    Ok(response)
}

/// Bounded-I/O summary of what kinds of material the journal currently holds,
/// used by `/app/agents/` to offer grounded example questions without scanning
/// or parsing the full journal on page load.
fn journal_kinds_json(root: &std::path::Path, facet_names: &[String]) -> Value {
    const MAX_DAYS_SCAN: usize = 400;
    let mut days: Vec<String> = solstone_core_journal_io::day_dirs(root)
        .map(|map| map.into_keys().collect())
        .unwrap_or_default();
    days.sort_unstable_by(|a, b| b.cmp(a));
    if days.len() > MAX_DAYS_SCAN {
        days.truncate(MAX_DAYS_SCAN);
    }

    let (has_transcripts, transcript_days_7_plus) = journal_transcript_day_flags(root, &days);

    json!({
        "has_transcripts": has_transcripts,
        "transcript_days_7_plus": transcript_days_7_plus,
        "has_summaries": journal_has_summaries(root, facet_names, &days),
        "has_entities": journal_has_entities(root, facet_names),
        "has_places": journal_has_places(root, &days),
        "has_photos": journal_has_photos(root, &days),
    })
}

fn journal_transcript_day_flags(root: &std::path::Path, days: &[String]) -> (bool, bool) {
    const MAX_SEGMENTS_SCAN: usize = 2_000;
    let transcript_only =
        BTreeSet::from([solstone_core_format::content::AdmittedCategory::Transcripts]);
    let mut transcript_days = 0usize;
    let mut segments_checked = 0usize;

    for day in days {
        // Only which example questions to offer: what reads is enough.
        let Ok(listed) = read_day_segments(root, PathOrDay::Day(day), |_| true) else {
            continue;
        };
        let mut day_matched = false;
        for segment in listed.segments {
            segments_checked += 1;
            if segments_checked > MAX_SEGMENTS_SCAN {
                return (transcript_days >= 1, false);
            }
            let Ok(identity) = segment.record_identity() else {
                continue;
            };
            if identity.stream.starts_with("agent-memory-")
                || matches!(
                    identity.stream,
                    "import.image"
                        | "import.document"
                        | "import.ics"
                        | "import.oura"
                        | "import.garmin"
                        | "import.strava"
                )
                || solstone_core_segment::is_calendar_stream(root, identity.stream)
                || solstone_core_segment::is_body_only_segment(&segment)
            {
                continue;
            }
            if crate::source_release::check_segment_transcript_release(
                root,
                day,
                identity.stream,
                identity.name,
            ) && solstone_core_transcripts::segment_has_permitted_files(
                &segment,
                &transcript_only,
            ) {
                day_matched = true;
                break;
            }
        }
        if day_matched {
            transcript_days += 1;
            if transcript_days >= 7 {
                return (true, true);
            }
        }
    }
    (transcript_days >= 1, false)
}

fn journal_has_summaries(root: &std::path::Path, facet_names: &[String], days: &[String]) -> bool {
    for facet_name in facet_names.iter().take(64) {
        let activities_dir = root.join("facets").join(facet_name).join("activities");
        let Ok(entries) = std::fs::read_dir(&activities_dir) else {
            continue;
        };
        let mut stems: Vec<String> = entries
            .take(512)
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|ft| ft.is_file()))
            .filter_map(|entry| {
                let name = entry.file_name();
                let stem = name.to_str()?.strip_suffix(".jsonl")?;
                solstone_core_journal_io::is_day_key(stem).then(|| stem.to_owned())
            })
            .collect();
        stems.sort_unstable_by(|a, b| b.cmp(a));
        for stem in stems.into_iter().take(8) {
            if let Ok(records) =
                solstone_core_facets::read_activity_records_readable(root, facet_name, &stem)
                && records.iter().any(|rec| {
                    rec.get("hidden") != Some(&Value::Bool(true))
                        && !solstone_core_facets::is_body_record(rec)
                        && !solstone_core_format::content::is_strava_reading(rec)
                })
            {
                return true;
            }
        }
    }

    let weekly_dir = root.join("reflections").join("weekly");
    if let Ok(entries) = std::fs::read_dir(&weekly_dir) {
        for entry in entries.take(64).filter_map(Result::ok) {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if name.ends_with(".md")
                && std::fs::symlink_metadata(entry.path())
                    .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
                && crate::source_release::check_indexed_source_release(
                    root,
                    &format!("reflections/weekly/{name}"),
                )
            {
                return true;
            }
        }
    }

    for day in days.iter().take(30) {
        let talents_dir = root.join("chronicle").join(day).join("talents");
        let Ok(entries) = std::fs::read_dir(&talents_dir) else {
            continue;
        };
        for entry in entries.take(32).filter_map(Result::ok) {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if name.ends_with(".md")
                && name != "screen.md"
                && name != "screen_text.md"
                && std::fs::symlink_metadata(entry.path())
                    .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
                && crate::source_release::check_indexed_source_release(
                    root,
                    &format!("chronicle/{day}/talents/{name}"),
                )
            {
                return true;
            }
        }
    }

    false
}

fn journal_has_entities(root: &std::path::Path, facet_names: &[String]) -> bool {
    let mut fallback_identities: Option<std::collections::HashMap<String, Value>> = None;

    for facet_name in facet_names.iter().take(64) {
        let entities_dir = root.join("facets").join(facet_name).join("entities");
        let Ok(entries) = std::fs::read_dir(&entities_dir) else {
            continue;
        };
        for entry in entries.take(128).filter_map(Result::ok) {
            if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
                continue;
            }
            let Some(rel_dir) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let Ok(Some(link)) =
                solstone_core_facets::read_facet_entity_link(root, facet_name, &rel_dir)
            else {
                continue;
            };
            if link.value().get("detached") == Some(&Value::Bool(true)) {
                continue;
            }
            let entity_id = link.entity_id();
            let direct = match solstone_core_entity::observe_entity_identity(root, entity_id) {
                Ok(solstone_core_entity::IdentityObservation::Present(snap))
                    if snap.entity_id() == entity_id =>
                {
                    Some(snap.value().clone())
                }
                _ => None,
            };
            let identity = direct.or_else(|| {
                let map = fallback_identities.get_or_insert_with(|| {
                    let mut scanned = std::collections::HashMap::new();
                    if let Ok(global_entries) = std::fs::read_dir(root.join("entities")) {
                        for item in global_entries.take(128).filter_map(Result::ok) {
                            if !item.file_type().is_ok_and(|ft| ft.is_dir()) {
                                continue;
                            }
                            let Some(dir_name) = item.file_name().to_str().map(str::to_owned)
                            else {
                                continue;
                            };
                            if let Ok(solstone_core_entity::IdentityObservation::Present(snap)) =
                                solstone_core_entity::observe_entity_identity(root, &dir_name)
                            {
                                scanned
                                    .entry(snap.entity_id().to_owned())
                                    .or_insert_with(|| snap.value().clone());
                            }
                        }
                    }
                    scanned
                });
                map.get(entity_id).cloned()
            });
            if let Some(identity) = identity
                && identity.get("blocked") != Some(&Value::Bool(true))
                && !solstone_core_entity::identity_is_principal(&identity)
            {
                return true;
            }
        }
    }

    false
}

fn journal_has_places(root: &std::path::Path, days: &[String]) -> bool {
    for (idx, day) in days.iter().enumerate() {
        let doc_path = solstone_core_location::projection::document_path(root, day);
        if std::fs::symlink_metadata(&doc_path).is_ok_and(|meta| meta.is_file() && meta.len() > 0)
            && crate::source_release::check_indexed_source_release(
                root,
                &format!("chronicle/{day}/location.md"),
            )
        {
            return true;
        }
        if idx < 14
            && let Ok(listed) = read_day_segments(root, PathOrDay::Day(day), |_| true)
        {
            for segment in listed.segments.into_iter().take(64) {
                let Ok(identity) = segment.record_identity() else {
                    continue;
                };
                if crate::source_release::check_segment_transcript_release(
                    root,
                    day,
                    identity.stream,
                    identity.name,
                ) && std::fs::symlink_metadata(segment.path().join("location.jsonl"))
                    .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
                {
                    return true;
                }
            }
        }
    }
    false
}

fn journal_has_photos(root: &std::path::Path, days: &[String]) -> bool {
    const MAX_IMAGE_SEGMENTS_SCAN: usize = 500;
    let mut candidate_days: Vec<String> = days.to_vec();
    if let Ok(root_entries) = std::fs::read_dir(root) {
        for entry in root_entries.take(128).filter_map(Result::ok) {
            if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
                continue;
            }
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if solstone_core_journal_io::is_day_key(&name) && !candidate_days.contains(&name) {
                candidate_days.push(name);
            }
        }
        candidate_days.sort_unstable_by(|a, b| b.cmp(a));
    }

    let mut image_segments_checked = 0usize;
    for day in candidate_days.iter().take(400) {
        for (stream_name, stream_dir) in [
            (
                "import.image",
                root.join("chronicle").join(day).join("import.image"),
            ),
            ("import.image", root.join(day).join("import.image")),
            ("photos", root.join("chronicle").join(day).join("photos")),
        ] {
            if !std::fs::symlink_metadata(&stream_dir).is_ok_and(|meta| meta.is_dir()) {
                continue;
            }
            let Ok(entries) = std::fs::read_dir(&stream_dir) else {
                continue;
            };
            for seg_entry in entries.take(256).filter_map(Result::ok) {
                if !seg_entry.file_type().is_ok_and(|ft| ft.is_dir()) {
                    continue;
                }
                image_segments_checked += 1;
                if image_segments_checked > MAX_IMAGE_SEGMENTS_SCAN {
                    return false;
                }
                let Some(seg_name) = seg_entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if !crate::source_release::check_segment_transcript_release(
                    root,
                    day,
                    stream_name,
                    &seg_name,
                ) {
                    continue;
                }
                let seg_path = seg_entry.path();
                let has_photo = std::fs::symlink_metadata(seg_path.join("image_transcript.md"))
                    .is_ok_and(|meta| meta.is_file());
                let has_screenshot =
                    std::fs::symlink_metadata(seg_path.join("screenshot_transcript.md"))
                        .is_ok_and(|meta| meta.is_file());
                if has_photo && !has_screenshot {
                    return true;
                }
            }
        }
    }

    false
}

/// Places precision tiers advertised to the owner Agents workspace.
fn places_precision_options_json(locale: &str) -> Vec<Value> {
    use solstone_core_convey_http::window_catalog::text;
    use solstone_core_format::content::kinds::PlacesPrecision;
    [
        (
            PlacesPrecision::Full,
            "journal.window.agents.permission.places.precision.full.label",
            "journal.window.agents.permission.places.precision.full.description",
            true,
        ),
        (
            PlacesPrecision::Approx,
            "journal.window.agents.permission.places.precision.approx.label",
            "journal.window.agents.permission.places.precision.approx.description",
            false,
        ),
        (
            PlacesPrecision::NamesOnly,
            "journal.window.agents.permission.places.precision.names.label",
            "journal.window.agents.permission.places.precision.names.description",
            false,
        ),
    ]
    .into_iter()
    .map(|(tier, label_id, desc_id, is_default)| {
        json!({
            "value": tier.wire_value(),
            "stored_word": tier.stored_word(),
            "label": text(locale, label_id),
            "description": text(locale, desc_id),
            "default": is_default,
        })
    })
    .collect()
}

/// The door a grant was made at, by the resource it is bound to.
fn grant_door(resource: Option<&str>) -> Value {
    match resource {
        Some(solstone_core_journal_config::MCP_LOCAL_DOOR_RESOURCE) => {
            Value::String("local".to_owned())
        }
        Some(solstone_core_journal_config::MCP_LAN_DOOR_RESOURCE) => {
            Value::String("lan".to_owned())
        }
        Some(r) if r.starts_with("https://") => Value::String("byo".to_owned()),
        None => Value::String("relay".to_owned()),
        _ => Value::Null,
    }
}

/// The open code's non-secret state. The code itself is shown once, when it is made.
fn pairing_json(value: crate::PairingCodeSummary) -> Value {
    let mut pairing_obj = json!({
        "expires_at": solstone_core_time::utc_iso(value.expires_at),
        "generation": value.generation,
        "locked": value.locked,
    });
    if let Some(door) = value.door {
        pairing_obj["door"] = Value::String(door);
    }
    pairing_obj
}

async fn pairing_watch(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    match pairing_watch_value(&journal) {
        Ok(value) => Json(value).into_response(),
        Err(detail) => refusal(
            "agents_state_unavailable",
            detail,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

fn connection_projection_fields(
    root: &std::path::Path,
    key: &str,
    refresh_expires_at: Option<jiff::Timestamp>,
    side_store_fault: bool,
    now: jiff::Timestamp,
) -> (Value, Value, Value) {
    if side_store_fault {
        return (Value::Null, Value::Null, Value::Null);
    }
    let memory_source = crate::agent_state::memory_source(root, key)
        .ok()
        .map(|s| Value::String(s.component().to_string()))
        .unwrap_or(Value::Null);
    let owner_pause = crate::agent_state::is_owner_paused(root, key)
        .ok()
        .flatten();
    let (paused, stamp) = if let Some(op) = owner_pause {
        (
            json!({
                "by": "owner",
                "since": op.since,
            }),
            Some(op.pause_id),
        )
    } else if let Some(expires_at) = refresh_expires_at {
        if expires_at <= now {
            (
                json!({
                    "by": "idle",
                    "since": solstone_core_time::utc_rfc3339(expires_at),
                }),
                Some(expires_at.as_second().to_string()),
            )
        } else {
            (Value::Null, None)
        }
    } else {
        (Value::Null, None)
    };
    let paused_attempts = if let Some(stamp) = stamp {
        crate::agent_state::get_attempts_for_stamp(root, key, Some(&stamp))
            .ok()
            .map(|attempts| {
                json!({
                    "count": attempts.count,
                    "last_at": attempts.last_at,
                })
            })
            .unwrap_or_else(|| {
                json!({
                    "count": 0,
                    "last_at": Value::Null,
                })
            })
    } else {
        json!({
            "count": 0,
            "last_at": Value::Null,
        })
    };
    (memory_source, paused, paused_attempts)
}

/// What the connect dialog watches while an owner connects an agent: the open
/// code and the agents paired in the browser. It reads only the OAuth ledger and
/// the permissions, never the week's activity, so the dialog can ask every few
/// seconds. `now` is the journal's clock, so the page can tell an expired code
/// from a used one without trusting the browser's.
pub(crate) fn pairing_watch_value(root: &std::path::Path) -> Result<Value, String> {
    let oauth = OAuthStore::open(root);
    let pairing = oauth
        .current_pairing_code()
        .map_err(|error| error.to_string())?;
    let grants = oauth.list_grants().map_err(|error| error.to_string())?;
    let permissions = PermissionStore::open(root)
        .read()
        .map_err(|error| error.to_string())?;
    let by_key: BTreeMap<_, _> = permissions
        .permissions
        .into_iter()
        .map(|permission| {
            let permission = sanitize_permission_for_ui(permission);
            (permission.connection.clone(), permission)
        })
        .collect();
    let _ = crate::agent_state::ensure_tile_permission_migrated(root, false);
    let side_store_fault = crate::agent_state::read_store(root).is_err();
    let now = crate::oauth::current_time();
    let connections: Vec<Value> = grants
        .into_iter()
        .map(|grant| {
            let key = format!("oauth:{}", grant.id);
            let refresh_expires_at = oauth.grant_refresh_expires_at(&grant.id).ok().flatten();
            let (memory_source, paused, paused_attempts) =
                connection_projection_fields(root, &key, refresh_expires_at, side_store_fault, now);
            #[allow(unused_mut)]
            let mut entry = json!({
                "kind": "oauth", "id": grant.id, "key": key,
                "memory_source": memory_source,
                "paused": paused,
                "paused_attempts": paused_attempts,
                "name": grant.client_name.as_deref().unwrap_or(&grant.client_id),
                "created_at": solstone_core_time::utc_iso(grant.created_at),
                "permission": by_key.get(&key),
                "door": grant_door(grant.resource.as_deref()),
            });
            #[cfg(feature = "tiles-dev")]
            {
                entry["tiles"] = if side_store_fault {
                    Value::Null
                } else {
                    match crate::agent_state::tile_suggestions_enabled(root, &key) {
                        Ok(enabled) => Value::Bool(enabled),
                        Err(_) => Value::Null,
                    }
                };
            }
            entry
        })
        .collect();
    let now = crate::oauth::current_time();
    let zone = solstone_core_journal_config::owner_zone(root);
    let today = now.to_zoned_datetime(zone).strftime("%Y%m%d").to_string();
    Ok(json!({
        "now": solstone_core_time::utc_iso(now),
        "today": today,
        "pairing": pairing.map(pairing_json),
        "connections": connections,
    }))
}

#[derive(Deserialize)]
struct SetByoRequest {
    #[serde(default)]
    hostname: Option<String>,
    enabled: bool,
}

async fn set_byo_hostname(
    Extension(journal): Extension<Arc<PathBuf>>,
    Json(payload): Json<SetByoRequest>,
) -> Response {
    let canonical = if let Some(ref raw_host) = payload.hostname {
        match solstone_core_journal_config::canonicalize_byo_hostname(raw_host) {
            Ok(c) => Some(c),
            Err(err) => {
                return refusal("invalid_hostname", err.to_string(), StatusCode::BAD_REQUEST);
            }
        }
    } else {
        None
    };

    let canonical_str = canonical;
    let enabled = payload.enabled;

    let mutation = mutate_journal_config(&journal, LockOptions::default(), move |config| {
        let status = solstone_core_journal_config::byo_hostname_config_from_map(config);
        let current = match &status {
            solstone_core_journal_config::ByoHostnameConfigStatus::Configured(c) => Some(c),
            _ => None,
        };
        let op = if let Some(ref h) = canonical_str {
            solstone_core_journal_config::ByoHostnameOp::SetHostname {
                hostname: h.as_str(),
                enabled,
            }
        } else {
            solstone_core_journal_config::ByoHostnameOp::SetEnabled { enabled }
        };
        let next = match solstone_core_journal_config::transition_byo_hostname(current, op) {
            Ok(n) => n,
            Err(e) => {
                return JournalConfigMutation {
                    changed: false,
                    value: Err(e.to_string()),
                };
            }
        };
        let endpoint = config
            .entry("mcp_endpoint".to_owned())
            .or_insert_with(|| json!({}));
        let Some(endpoint) = endpoint.as_object_mut() else {
            return JournalConfigMutation {
                changed: false,
                value: Err("mcp_endpoint setting is not an object".to_string()),
            };
        };
        let mut byo_obj = serde_json::Map::new();
        if let Some(h) = next.hostname {
            byo_obj.insert("hostname".to_string(), json!(h));
        }
        byo_obj.insert("enabled".to_string(), json!(next.enabled));
        byo_obj.insert("generation".to_string(), json!(next.generation));
        endpoint.insert("byo_hostname".to_string(), Value::Object(byo_obj));
        JournalConfigMutation {
            changed: true,
            value: Ok(next.generation),
        }
    });

    match mutation {
        Ok(trans) => match trans.value {
            Ok(generation) => {
                retire_byo_grants(&journal, generation);
                if trans.changed {
                    perform_byo_cutover(journal).await
                } else {
                    state(Extension(journal)).await
                }
            }
            Err(e) => refusal("byo_transition_failed", e, StatusCode::CONFLICT),
        },
        Err(err) => refusal(
            "byo_mutation_failed",
            err.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

/// A grant made at an earlier owner hostname generation can never verify
/// again, so it leaves the agents list as the hostname changes.
fn retire_byo_grants(journal: &std::path::Path, generation: u64) {
    if OAuthStore::open(journal)
        .retire_byo_grants_outside(Some(generation))
        .is_err()
    {
        log::warn!("agents: grants for an earlier hostname were not retired");
    }
}

async fn remove_byo_hostname(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let mutation = mutate_journal_config(&journal, LockOptions::default(), |config| {
        let status = solstone_core_journal_config::byo_hostname_config_from_map(config);
        let current = match &status {
            solstone_core_journal_config::ByoHostnameConfigStatus::Configured(c) => Some(c),
            _ => None,
        };
        let next = match solstone_core_journal_config::transition_byo_hostname(
            current,
            solstone_core_journal_config::ByoHostnameOp::RemoveHostname,
        ) {
            Ok(n) => n,
            Err(e) => {
                return JournalConfigMutation {
                    changed: false,
                    value: Err(e.to_string()),
                };
            }
        };
        let endpoint = config
            .entry("mcp_endpoint".to_owned())
            .or_insert_with(|| json!({}));
        let Some(endpoint) = endpoint.as_object_mut() else {
            return JournalConfigMutation {
                changed: false,
                value: Err("mcp_endpoint setting is not an object".to_string()),
            };
        };
        let mut byo_obj = serde_json::Map::new();
        if let Some(h) = next.hostname {
            byo_obj.insert("hostname".to_string(), json!(h));
        }
        byo_obj.insert("enabled".to_string(), json!(next.enabled));
        byo_obj.insert("generation".to_string(), json!(next.generation));
        endpoint.insert("byo_hostname".to_string(), Value::Object(byo_obj));
        endpoint.remove("byo_relay");
        JournalConfigMutation {
            changed: true,
            value: Ok(next.generation),
        }
    });

    match mutation {
        Ok(trans) => match trans.value {
            Ok(generation) => {
                retire_byo_grants(&journal, generation);
                let _ = crate::byo_relay::delete_known_host(&journal);
                if trans.changed {
                    perform_byo_cutover(journal).await
                } else {
                    state(Extension(journal)).await
                }
            }
            Err(e) => refusal("byo_transition_failed", e, StatusCode::CONFLICT),
        },
        Err(err) => refusal(
            "byo_mutation_failed",
            err.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

pub(crate) async fn set_byo_relay(
    Extension(journal): Extension<Arc<PathBuf>>,
    Json(body): Json<Value>,
) -> Response {
    let Some(obj) = body.as_object() else {
        return refusal(
            "relay_invalid",
            "payload must be an object",
            StatusCode::BAD_REQUEST,
        );
    };
    let Some(addr_val) = obj.get("address") else {
        return refusal(
            "relay_invalid",
            "address is required",
            StatusCode::BAD_REQUEST,
        );
    };
    let Some(addr_str) = addr_val.as_str() else {
        return refusal(
            "relay_invalid",
            "address must be a string",
            StatusCode::BAD_REQUEST,
        );
    };
    let Ok(addr) = addr_str.parse::<std::net::Ipv4Addr>() else {
        return refusal(
            "relay_invalid",
            "address must be a valid ipv4 address",
            StatusCode::BAD_REQUEST,
        );
    };
    if !solstone_core_journal_config::is_public_relay_address(addr) {
        return refusal(
            "relay_address_not_public",
            "relay address is not public",
            StatusCode::BAD_REQUEST,
        );
    }
    let port: u16 = match obj.get("port") {
        None | Some(Value::Null) => 22,
        Some(Value::Number(n)) => match n.as_u64() {
            Some(p) if (1..=65535).contains(&p) => p as u16,
            _ => {
                return refusal(
                    "relay_port_invalid",
                    "port must be between 1 and 65535",
                    StatusCode::BAD_REQUEST,
                );
            }
        },
        _ => {
            return refusal(
                "relay_port_invalid",
                "port must be an integer",
                StatusCode::BAD_REQUEST,
            );
        }
    };

    let mutation = mutate_journal_config(&journal, LockOptions::default(), move |config| {
        let existing = solstone_core_journal_config::byo_relay_config_from_map(config);
        let endpoint = config
            .entry("mcp_endpoint".to_owned())
            .or_insert_with(|| json!({}));
        let Some(endpoint) = endpoint.as_object_mut() else {
            return JournalConfigMutation {
                changed: false,
                value: Err("mcp_endpoint setting is not an object".to_string()),
            };
        };
        let mut relay_obj = serde_json::Map::new();
        relay_obj.insert("address".to_string(), json!(addr.to_string()));
        relay_obj.insert("port".to_string(), json!(port));
        endpoint.insert("byo_relay".to_string(), Value::Object(relay_obj));

        let changed_target = match existing {
            solstone_core_journal_config::ByoRelayConfig::Valid {
                address: a,
                port: p,
            } => a != addr || p != port,
            _ => true,
        };
        JournalConfigMutation {
            changed: true,
            value: Ok(changed_target),
        }
    });

    match mutation {
        Ok(trans) => match trans.value {
            Ok(changed_target) => {
                if changed_target {
                    let _ = crate::byo_relay::delete_known_host(&journal);
                }
                perform_byo_cutover(journal).await
            }
            Err(e) => refusal("byo_relay_mutation_failed", e, StatusCode::CONFLICT),
        },
        Err(err) => refusal(
            "byo_relay_mutation_failed",
            err.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

pub(crate) async fn remove_byo_relay(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let mutation = mutate_journal_config(&journal, LockOptions::default(), |config| {
        let endpoint = config
            .entry("mcp_endpoint".to_owned())
            .or_insert_with(|| json!({}));
        let Some(endpoint) = endpoint.as_object_mut() else {
            return JournalConfigMutation {
                changed: false,
                value: Err("mcp_endpoint setting is not an object".to_string()),
            };
        };
        let changed = endpoint.remove("byo_relay").is_some();
        JournalConfigMutation {
            changed,
            value: Ok(()),
        }
    });

    match mutation {
        Ok(trans) => match trans.value {
            Ok(()) => {
                let _ = crate::byo_relay::delete_known_host(&journal);
                if trans.changed {
                    perform_byo_cutover(journal).await
                } else {
                    state(Extension(journal)).await
                }
            }
            Err(e) => refusal("byo_relay_mutation_failed", e, StatusCode::CONFLICT),
        },
        Err(err) => refusal(
            "byo_relay_mutation_failed",
            err.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

async fn byo_relay_commands(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    match crate::byo_relay::ensure_or_read_client_key(&journal) {
        Ok((_, pub_key)) => {
            let root = std::path::Path::new("/");
            // Paste-ready: run as a script under sudo, so a refusal ends the script
            // rather than the admin's interactive shell.
            let setup = format!(
                "sudo sh -s <<'SETUP'\n{}SETUP\n",
                crate::byo_relay::generate_setup_script(root, &pub_key)
            );
            let remove = format!(
                "sudo sh -s <<'REMOVE'\n{}REMOVE\n",
                crate::byo_relay::generate_remove_script(root)
            );
            Json(json!({
                "setup": setup,
                "remove": remove,
            }))
            .into_response()
        }
        Err(_) => refusal(
            "client_key_failed",
            "client key could not be stored",
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

pub(crate) async fn byo_relay_check(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let config = read_journal_config(&journal).ok();
    let relay_cfg = config
        .as_ref()
        .map(solstone_core_journal_config::byo_relay_config)
        .unwrap_or(solstone_core_journal_config::ByoRelayConfig::Absent);
    let (relay_addr, relay_port) = match relay_cfg {
        solstone_core_journal_config::ByoRelayConfig::Valid { address, port } => (address, port),
        _ => return Json(json!({"code": "relay_not_configured"})).into_response(),
    };

    let byo_cfg = config
        .as_ref()
        .map(solstone_core_journal_config::byo_hostname_config);
    let byo_state = crate::byo_door::read_byo_door_state(&journal);

    let (_matches_current, bound) = if let (
        Some(state),
        Some(solstone_core_journal_config::ByoHostnameConfigStatus::Configured(cfg)),
    ) = (&byo_state, &byo_cfg)
    {
        let age = jiff::Timestamp::now().duration_since(state.observed_at);
        let cur = state.hostname == cfg.hostname
            && state.generation == cfg.generation
            && state.enabled == cfg.enabled
            && age >= SignedDuration::from_secs(-5)
            && age <= SignedDuration::from_secs(5);
        (cur, cur && state.socket_listening)
    } else {
        (false, false)
    };

    if bound && let Some(state) = &byo_state {
        match state.relay_state.as_str() {
            "connecting" => return Json(json!({"code": "relay_connecting"})).into_response(),
            "connected" => return Json(json!({"code": "relay_ok"})).into_response(),
            "unreachable" => return Json(json!({"code": "relay_unreachable"})).into_response(),
            "auth_refused" => return Json(json!({"code": "relay_auth_refused"})).into_response(),
            "forward_refused" => {
                return Json(json!({"code": "relay_forward_refused"})).into_response();
            }
            "host_key_changed" => {
                return Json(json!({"code": "relay_host_key_changed"})).into_response();
            }
            _ => {}
        }
    }

    let code =
        match crate::byo_relay::execute_byo_relay_check(&journal, relay_addr, relay_port).await {
            Ok(()) => "relay_ok",
            Err("host_key_changed") => "relay_host_key_changed",
            Err("unreachable") => "relay_unreachable",
            Err("auth_refused") => "relay_auth_refused",
            Err("forward_refused") => "relay_forward_refused",
            Err(e) => e,
        };
    Json(json!({"code": code})).into_response()
}

pub(crate) async fn byo_relay_trust_again(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let _ = crate::byo_relay::delete_known_host(&journal);
    Json(json!({"ok": true})).into_response()
}

async fn byo_dns_check(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let config = read_journal_config(&journal).ok();
    let byo_cfg = config
        .as_ref()
        .map(solstone_core_journal_config::byo_hostname_config);
    let hostname = match byo_cfg {
        Some(solstone_core_journal_config::ByoHostnameConfigStatus::Configured(ref c)) => {
            c.hostname.clone()
        }
        _ => None,
    };
    let Some(hostname) = hostname else {
        return refusal(
            "hostname_not_configured",
            "hostname not configured",
            StatusCode::BAD_REQUEST,
        );
    };

    let account_uri = {
        if let Ok(root_jr) = solstone_core_journal_io::journal_root::JournalRoot::open(&journal)
            && let Ok(byo_dir) = crate::unix::open_byo_directory(&root_jr)
            && let Ok(acc_dir) = crate::unix::open_byo_account_directory(&byo_dir, &hostname)
        {
            crate::unix::read_byo_account_uri(&acc_dir).ok().flatten()
        } else {
            None
        }
    };
    let uri_str = account_uri.as_deref().unwrap_or("");

    let (verdict, addresses) =
        crate::byo_dns::resolve_byo_dns(&hostname, uri_str, jiff::Timestamp::now()).await;
    let verdict_code = verdict.code.as_str();

    let diagnostics = if verdict.code == crate::byo_dns::DnsVerdictCode::LookupError
        || verdict.code == crate::byo_dns::DnsVerdictCode::LookupTimeout
    {
        Vec::new()
    } else {
        let relay_cfg = config
            .as_ref()
            .map(solstone_core_journal_config::byo_relay_config);
        let relay_ip = match relay_cfg {
            Some(solstone_core_journal_config::ByoRelayConfig::Valid { address, .. }) => {
                Some(address)
            }
            _ => None,
        };
        crate::byo_dns::compute_byo_diagnostics(relay_ip, &addresses)
    };

    Json(json!({
        "verdict": verdict_code,
        "addresses": addresses,
        "diagnostics": diagnostics,
    }))
    .into_response()
}

#[derive(Debug)]
struct OutsideCheckVerifier {
    expected_leaf_der: Vec<u8>,
    seen_different_leaf: Arc<std::sync::atomic::AtomicBool>,
}

impl rustls::client::danger::ServerCertVerifier for OutsideCheckVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp_response: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        if end_entity.as_ref() == self.expected_leaf_der.as_slice() {
            Ok(rustls::client::danger::ServerCertVerified::assertion())
        } else {
            self.seen_different_leaf
                .store(true, std::sync::atomic::Ordering::SeqCst);
            Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::ApplicationVerificationFailure,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General("tls 1.3 required".to_string()))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &rustls::crypto::aws_lc_rs::default_provider().signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        rustls::crypto::aws_lc_rs::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

pub(crate) async fn byo_outside_check(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let config = read_journal_config(&journal).ok();
    let byo_cfg = config
        .as_ref()
        .map(solstone_core_journal_config::byo_hostname_config);
    let (hostname, generation) = match byo_cfg {
        Some(solstone_core_journal_config::ByoHostnameConfigStatus::Configured(ref c)) => {
            (c.hostname.clone(), c.generation)
        }
        _ => (None, 0),
    };
    let Some(hostname) = hostname else {
        return Json(json!({"code": "outside_not_ready"})).into_response();
    };

    let (cert_active, held_leaf_der) = if let Ok(root_jr) =
        solstone_core_journal_io::journal_root::JournalRoot::open(&journal)
        && let Ok(byo_dir) = crate::unix::open_byo_directory(&root_jr)
        && let Ok(cert_dir) = crate::unix::open_byo_cert_directory(&byo_dir, &hostname, generation)
        && let Ok(service) = crate::tls::McpEndpointTlsService::for_byo_cert_directory(
            cert_dir,
            hostname.clone(),
            generation,
        ) {
        (
            service.ordinary_certificate_is_active(),
            service.active_ordinary_leaf_der(),
        )
    } else {
        (false, None)
    };

    if !cert_active || held_leaf_der.is_none() {
        return Json(json!({"code": "outside_not_ready"})).into_response();
    }
    let expected_leaf_der = held_leaf_der.unwrap();

    let dial_future = async {
        let dial_addrs: Vec<std::net::SocketAddr> = {
            #[cfg(all(test, feature = "test-hooks"))]
            {
                if let Some(override_addr) = *crate::byo_dns::BYO_TEST_SEAM
                    .outside_check_addr_override
                    .read()
                    .unwrap()
                {
                    vec![override_addr]
                } else {
                    tokio::net::lookup_host(format!("{hostname}:443"))
                        .await
                        .map(|iter| iter.collect())
                        .unwrap_or_default()
                }
            }
            #[cfg(not(all(test, feature = "test-hooks")))]
            {
                tokio::net::lookup_host(format!("{hostname}:443"))
                    .await
                    .map(|iter| iter.collect())
                    .unwrap_or_default()
            }
        };

        if dial_addrs.is_empty() {
            return "outside_unreachable";
        }

        let seen_different_leaf = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let verifier = Arc::new(OutsideCheckVerifier {
            expected_leaf_der,
            seen_different_leaf: seen_different_leaf.clone(),
        });

        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let client_config = match rustls::ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
        {
            Ok(b) => b
                .dangerous()
                .with_custom_certificate_verifier(verifier)
                .with_no_client_auth(),
            Err(_) => return "outside_unreachable",
        };

        let connector = tokio_rustls::TlsConnector::from(Arc::new(client_config));
        let server_name = match rustls::pki_types::ServerName::try_from(hostname.as_str()) {
            Ok(sn) => sn.to_owned(),
            Err(_) => return "outside_unreachable",
        };

        let tcp_stream = match tokio::net::TcpStream::connect(dial_addrs[0]).await {
            Ok(s) => s,
            Err(_) => return "outside_unreachable",
        };

        match connector.connect(server_name, tcp_stream).await {
            Ok(_tls_stream) => "outside_ok",
            Err(_) => {
                if seen_different_leaf.load(std::sync::atomic::Ordering::SeqCst) {
                    "outside_wrong_certificate"
                } else {
                    "outside_unreachable"
                }
            }
        }
    };

    let code = tokio::time::timeout(std::time::Duration::from_secs(10), dial_future)
        .await
        .unwrap_or("outside_unreachable");

    Json(json!({"code": code})).into_response()
}

/// Apply an owner-hostname change on a TCP ingress host and wait for the door
/// to confirm it. Without a cutover socket, the door re-reads the setting
/// every half second and writes its state only after it has applied it, so a
/// withdrawn ingress is closed before that state can say so. If the door does
/// not confirm in time, the change still stands; the page may report the
/// ingress off only when nothing answers on it.
#[cfg(any(windows, target_os = "ios", target_os = "android"))]
pub(crate) async fn perform_byo_cutover(journal: Arc<PathBuf>) -> Response {
    let requested_at = jiff::Timestamp::now();
    let expected = match read_journal_config(&journal)
        .ok()
        .map(|config| solstone_core_journal_config::byo_hostname_config(&config))
    {
        Some(solstone_core_journal_config::ByoHostnameConfigStatus::Configured(c)) => {
            (c.hostname, c.enabled, c.generation)
        }
        _ => (None, false, 0),
    };
    if wait_for_byo_cutover_confirmation(&journal, requested_at, &expected).await {
        return state(Extension(journal)).await;
    }

    // The door did not confirm. That is safe to report only if nothing
    // listens on the ingress, which is the case whenever the door is not
    // running.
    let address = crate::byo_door::ingress_address(&journal);
    let answering = tokio::time::timeout(
        std::time::Duration::from_millis(500),
        tokio::net::TcpStream::connect(address.as_str()),
    )
    .await
    .is_ok_and(|connected| connected.is_ok());
    if answering {
        return refusal(
            "byo_cutover_unconfirmed",
            "BYO door did not confirm cutover within 2 seconds",
            StatusCode::SERVICE_UNAVAILABLE,
        );
    }
    let (hostname, enabled, generation) = expected;
    let mut current_state =
        crate::byo_door::read_byo_door_state(&journal).unwrap_or(crate::byo_door::ByoDoorState {
            hostname,
            enabled,
            generation,
            account_uri: None,
            caa: None,
            dns_verdict: None,
            dns_observed_at: None,
            dns_addresses: Vec::new(),
            relay_state: "none".to_string(),
            relay_detail: None,
            relay_observed_at: None,
            socket_listening: false,
            certificate_active: false,
            socket_path: None,
            socket_blocker: None,
            next_action: None,
            observed_at: jiff::Timestamp::now(),
        });
    current_state.socket_listening = false;
    current_state.socket_blocker = None;
    current_state.relay_state = "none".to_string();
    current_state.relay_detail = None;
    current_state.relay_observed_at = None;
    current_state.dns_addresses = Vec::new();
    current_state.observed_at = jiff::Timestamp::now();
    crate::byo_door::write_byo_door_state(&journal, &current_state);
    state(Extension(journal)).await
}

pub(crate) async fn wait_for_byo_cutover_confirmation(
    journal: &std::path::Path,
    requested_at: jiff::Timestamp,
    expected: &(Option<String>, bool, u64),
) -> bool {
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        if let Some(current) = crate::byo_door::read_byo_door_state(journal)
            && current.observed_at >= requested_at
            && (current.hostname, current.enabled, current.generation) == *expected
        {
            return true;
        }
        if tokio::time::Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
}

#[cfg(all(unix, not(any(target_os = "ios", target_os = "android"))))]
pub(crate) async fn perform_byo_cutover(journal: Arc<PathBuf>) -> Response {
    let canonical_journal = solstone_core_journal_io::journal_root::JournalRoot::open(&journal)
        .map(|root| root.canonical_path().to_path_buf())
        .unwrap_or_else(|_| (*journal).clone());
    let cutover_path = canonical_journal
        .join("mcp-endpoint")
        .join(crate::unix::BYO_DIRECTORY)
        .join(crate::unix::BYO_CUTOVER_SOCKET);
    if crate::unix::socket_path_exceeds_limit(&cutover_path) {
        let requested_at = jiff::Timestamp::now();
        let expected = match read_journal_config(&canonical_journal)
            .ok()
            .as_ref()
            .map(solstone_core_journal_config::byo_hostname_config)
        {
            Some(solstone_core_journal_config::ByoHostnameConfigStatus::Configured(c)) => {
                (c.hostname, c.enabled, c.generation)
            }
            _ => (None, false, 0),
        };
        if wait_for_byo_cutover_confirmation(&canonical_journal, requested_at, &expected).await {
            return state(Extension(journal)).await;
        }
        return refusal(
            "byo_cutover_unconfirmed",
            "BYO door did not confirm cutover within 2 seconds",
            StatusCode::SERVICE_UNAVAILABLE,
        );
    }

    let cutover_result = tokio::task::spawn_blocking(move || {
        use std::os::fd::AsFd as _;
        match std::os::unix::net::UnixStream::connect(&cutover_path) {
            Ok(stream) => {
                if !solstone_core_journal_io::unix_peer::unix_peer_is_current_user(stream.as_fd()) {
                    return Err(false);
                }
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(2)));
                let sent = nix::unistd::write(&stream, b"apply\n");
                let mut buf = [0u8; 16];
                let recvd = nix::unistd::read(&stream, &mut buf);
                if matches!(sent, Ok(6))
                    && matches!(recvd, Ok(n) if n > 0 && std::str::from_utf8(&buf[..n]).unwrap_or("").trim() == "ok")
                {
                    Ok(())
                } else {
                    Err(false)
                }
            }
            Err(_) => Err(true),
        }
    })
    .await
    .unwrap_or(Err(true));

    match cutover_result {
        Ok(()) => state(Extension(journal)).await,
        Err(false) => refusal(
            "byo_cutover_unconfirmed",
            "BYO door did not confirm cutover within 2 seconds",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        Err(true) => {
            let reclaimed = solstone_core_journal_io::journal_root::JournalRoot::open(&journal)
                .ok()
                .and_then(|root| crate::unix::open_byo_directory(&root).ok())
                .is_some_and(|byo_dir| {
                    let ingress_path = canonical_journal
                        .join("mcp-endpoint")
                        .join("byo")
                        .join(crate::unix::BYO_INGRESS_SOCKET);
                    crate::unix::reclaim_stale_byo_socket_if_inactive(
                        &byo_dir,
                        crate::unix::BYO_INGRESS_SOCKET,
                        &ingress_path,
                    )
                    .is_ok()
                });
            if !reclaimed {
                return refusal(
                    "byo_cutover_unconfirmed",
                    "BYO ingress could not be proved inactive",
                    StatusCode::SERVICE_UNAVAILABLE,
                );
            }
            let mut current_state =
                crate::byo_door::read_byo_door_state(&journal).unwrap_or_else(|| {
                    let config = read_journal_config(&journal).ok();
                    let byo_cfg = config
                        .as_ref()
                        .map(solstone_core_journal_config::byo_hostname_config);
                    let (hostname, enabled, generation) = match byo_cfg {
                        Some(
                            solstone_core_journal_config::ByoHostnameConfigStatus::Configured(c),
                        ) => (c.hostname, c.enabled, c.generation),
                        _ => (None, false, 0),
                    };
                    crate::byo_door::ByoDoorState {
                        hostname,
                        enabled,
                        generation,
                        account_uri: None,
                        caa: None,
                        dns_verdict: None,
                        dns_observed_at: None,
                        dns_addresses: Vec::new(),
                        relay_state: "none".to_string(),
                        relay_detail: None,
                        relay_observed_at: None,
                        socket_listening: false,
                        certificate_active: false,
                        socket_path: None,
                        socket_blocker: None,
                        next_action: None,
                        observed_at: jiff::Timestamp::now(),
                    }
                });
            current_state.socket_listening = false;
            current_state.socket_blocker = None;
            current_state.relay_state = "none".to_string();
            current_state.relay_detail = None;
            current_state.relay_observed_at = None;
            current_state.dns_addresses = Vec::new();
            current_state.observed_at = jiff::Timestamp::now();
            crate::byo_door::write_byo_door_state(&journal, &current_state);
            state(Extension(journal)).await
        }
    }
}

#[cfg(test)]
pub type TestRegistrarFn = Arc<dyn Fn(&[u8]) -> Result<String, String> + Send + Sync>;
#[cfg(test)]
pub static TEST_REGISTRAR: std::sync::RwLock<Option<TestRegistrarFn>> =
    std::sync::RwLock::new(None);

pub async fn register_acme_account(key_der: &[u8]) -> Result<String, String> {
    #[cfg(test)]
    {
        if let Ok(guard) = TEST_REGISTRAR.read()
            && let Some(ref registrar) = *guard
        {
            return registrar(key_der);
        }
    }
    let client = crate::acme_http::McpEndpointHttpClient::new();
    let pkcs8_der = rustls::pki_types::PrivatePkcs8KeyDer::from(key_der.to_vec());
    let instant_key =
        instant_acme::Key::from_pkcs8_der(pkcs8_der.clone_key()).map_err(|e| e.to_string())?;
    let pki_key = rustls::pki_types::PrivateKeyDer::Pkcs8(pkcs8_der);
    let (account, _creds) = instant_acme::Account::builder_with_http(Box::new(client))
        .create_from_key(
            (instant_key, pki_key),
            instant_acme::LetsEncrypt::Production.url().to_string(),
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(account.id().to_owned())
}

async fn register_byo_account(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let config = match read_journal_config(&journal) {
        Ok(c) => c,
        Err(e) => {
            return refusal(
                "config_read_failed",
                e.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let byo_config = solstone_core_journal_config::byo_hostname_config(&config);
    let hostname = match byo_config {
        solstone_core_journal_config::ByoHostnameConfigStatus::Configured(cfg) => {
            match cfg.hostname {
                Some(h) => h,
                None => {
                    return refusal(
                        "no_byo_hostname",
                        "BYO hostname is not configured",
                        StatusCode::BAD_REQUEST,
                    );
                }
            }
        }
        _ => {
            return refusal(
                "no_byo_hostname",
                "BYO hostname is not configured",
                StatusCode::BAD_REQUEST,
            );
        }
    };

    let root = match solstone_core_journal_io::journal_root::JournalRoot::open(&journal) {
        Ok(r) => r,
        Err(e) => {
            return refusal(
                "journal_root_failed",
                e.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let byo_dir = match crate::unix::open_byo_directory(&root) {
        Ok(d) => d,
        Err(e) => {
            return refusal(
                "byo_dir_failed",
                e.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let account_dir = match crate::unix::open_byo_account_directory(&byo_dir, &hostname) {
        Ok(d) => d,
        Err(e) => {
            return refusal(
                "account_dir_failed",
                e.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };

    let existing_uri = crate::unix::read_byo_account_uri(&account_dir)
        .ok()
        .flatten();
    let existing_key = crate::unix::read_byo_account_key(&account_dir)
        .ok()
        .flatten();

    let is_key_valid = existing_key
        .as_deref()
        .is_some_and(|bytes| crate::tls::validate_acme_account_key(bytes).is_ok());

    match (existing_uri, is_key_valid) {
        (Some(_), true) => state(Extension(journal)).await,
        (Some(_), false) | (None, true) => refusal(
            "account_state_corrupt",
            "account key or URI is missing, call /replace",
            StatusCode::CONFLICT,
        ),
        (None, false) => {
            let keypair = match rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256) {
                Ok(kp) => kp,
                Err(_) => {
                    return refusal(
                        "key_generation_failed",
                        "P-256 generation failed",
                        StatusCode::INTERNAL_SERVER_ERROR,
                    );
                }
            };
            let key_der = keypair.serialize_der();
            let uri = match register_acme_account(&key_der).await {
                Ok(u) => u,
                Err(e) => {
                    return refusal(
                        "acme_registration_failed",
                        e,
                        StatusCode::INTERNAL_SERVER_ERROR,
                    );
                }
            };
            if let Err(e) = crate::unix::persist_byo_account_key(&account_dir, &key_der) {
                return refusal(
                    "persist_key_failed",
                    e.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
            if let Err(e) = crate::unix::persist_byo_account_uri(&account_dir, &uri) {
                return refusal(
                    "persist_uri_failed",
                    e.to_string(),
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
            state(Extension(journal)).await
        }
    }
}

async fn replace_byo_account(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let config = match read_journal_config(&journal) {
        Ok(c) => c,
        Err(e) => {
            return refusal(
                "config_read_failed",
                e.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let byo_config = solstone_core_journal_config::byo_hostname_config(&config);
    let hostname = match byo_config {
        solstone_core_journal_config::ByoHostnameConfigStatus::Configured(cfg) => {
            match cfg.hostname {
                Some(h) => h,
                None => {
                    return refusal(
                        "no_byo_hostname",
                        "BYO hostname is not configured",
                        StatusCode::BAD_REQUEST,
                    );
                }
            }
        }
        _ => {
            return refusal(
                "no_byo_hostname",
                "BYO hostname is not configured",
                StatusCode::BAD_REQUEST,
            );
        }
    };

    let root = match solstone_core_journal_io::journal_root::JournalRoot::open(&journal) {
        Ok(r) => r,
        Err(e) => {
            return refusal(
                "journal_root_failed",
                e.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let byo_dir = match crate::unix::open_byo_directory(&root) {
        Ok(d) => d,
        Err(e) => {
            return refusal(
                "byo_dir_failed",
                e.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let account_dir = match crate::unix::open_byo_account_directory(&byo_dir, &hostname) {
        Ok(d) => d,
        Err(e) => {
            return refusal(
                "account_dir_failed",
                e.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };

    // Replacement changes the CAA account authorization. Withdraw the public
    // ingress, including accepted streams, before touching either account
    // file. The owner must publish the new CAA pin and turn BYO on again.
    let cutover = set_byo_hostname(
        Extension(Arc::clone(&journal)),
        Json(SetByoRequest {
            hostname: None,
            enabled: false,
        }),
    )
    .await;
    if !cutover.status().is_success() {
        return cutover;
    }

    let _ = crate::unix::delete_byo_account_pair(&account_dir);
    let keypair = match rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256) {
        Ok(kp) => kp,
        Err(_) => {
            return refusal(
                "key_generation_failed",
                "P-256 generation failed",
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let key_der = keypair.serialize_der();
    let uri = match register_acme_account(&key_der).await {
        Ok(u) => u,
        Err(e) => {
            return refusal(
                "acme_registration_failed",
                e,
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    if let Err(e) = crate::unix::persist_byo_account_key(&account_dir, &key_der) {
        return refusal(
            "persist_key_failed",
            e.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }
    if let Err(e) = crate::unix::persist_byo_account_uri(&account_dir, &uri) {
        return refusal(
            "persist_uri_failed",
            e.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }
    state(Extension(journal)).await
}

#[cfg(test)]
pub(crate) static TEST_READER_WINDOW: std::sync::Mutex<Option<(SignedDuration, SignedDuration)>> =
    std::sync::Mutex::new(None);
#[cfg(test)]
pub(crate) static TEST_PUT_POLL_BOUNDS: std::sync::Mutex<
    Option<(std::time::Duration, std::time::Duration)>,
> = std::sync::Mutex::new(None);

fn portal_origin() -> String {
    std::env::var("SERVICES_PORTAL_URL")
        .unwrap_or_else(|_| "https://services.solstone.app".to_string())
        .trim_end_matches('/')
        .to_string()
}

type ConnectionActivity = BTreeMap<String, (usize, Option<jiff::Timestamp>)>;

fn activity_this_week(root: &std::path::Path) -> Result<(ConnectionActivity, bool), String> {
    activity_this_week_at(root, jiff::Timestamp::now())
}

fn activity_this_week_at(
    root: &std::path::Path,
    now: jiff::Timestamp,
) -> Result<(ConnectionActivity, bool), String> {
    let zone = solstone_core_journal_config::owner_zone(root);
    let today = now.to_zoned_datetime(zone).date();
    let start =
        solstone_core_time::week_start(today, solstone_core_journal_config::owner_week_start(root));
    let mut query = ActivityQuery {
        day_from: Some(solstone_core_time::day_key(start)),
        day_to: Some(solstone_core_time::day_key(today)),
        limit: usize::MAX,
        ..ActivityQuery::default()
    };
    let mut aggregate = BTreeMap::new();
    let mut complete = true;
    loop {
        let page = read_activity(root, &query).map_err(|error| error.to_string())?;
        complete &= page.unreadable == 0;
        for entry in page.entries {
            let Some(connection) = entry.connection else {
                continue;
            };
            let summary = aggregate.entry(connection).or_insert((0, None));
            summary.0 += 1;
            if summary.1.is_none_or(|last| entry.timestamp > last) {
                summary.1 = Some(entry.timestamp);
            }
        }
        let Some(next) = page.next else {
            break;
        };
        if query.start_after.as_ref() == Some(&next) {
            return Err("activity pagination did not advance".to_owned());
        }
        query.start_after = Some(next);
        if page.examination_complete {
            break;
        }
    }
    Ok((aggregate, complete))
}

fn certificate_posture(root: &std::path::Path) -> Value {
    let path = root.join("mcp-endpoint/tls/state.json");
    let Ok(bytes) = std::fs::read(path) else {
        return json!({"current": false});
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return json!({"current": false});
    };
    let hostname = value.get("hostname").and_then(Value::as_str);
    let not_before = value.get("not_before").and_then(Value::as_i64);
    let not_after = value.get("not_after").and_then(Value::as_i64);
    let now = jiff::Timestamp::now().as_second();
    let renewal_due = not_before
        .zip(not_after)
        .is_some_and(|(start, expiry)| now >= expiry - (expiry - start) / 3);
    json!({"current": not_after.is_some_and(|expiry| expiry > now), "renewal_due": renewal_due, "hostname": hostname, "not_before": not_before, "not_after": not_after})
}

#[derive(Deserialize)]
struct CapabilityBody {
    enabled: bool,
}

async fn set_capability(
    Extension(journal): Extension<Arc<PathBuf>>,
    cancel: Option<Extension<solstone_core_convey_http::request::PendingAgentsConsentCancel>>,
    Json(body): Json<CapabilityBody>,
) -> Response {
    if !body.enabled {
        if let Some(Extension(cancel)) = cancel {
            cancel.cancel();
        }
        crate::sme_account_replace::withdraw_request(&journal);
    }
    write_endpoint_switch(&journal, "enabled", body.enabled)
}

/// Turn the loopback agent door on or off. It is on unless the owner turns it off.
async fn set_local_door(
    Extension(journal): Extension<Arc<PathBuf>>,
    Json(body): Json<CapabilityBody>,
) -> Response {
    let start_utc = jiff::Timestamp::now();
    let result = mutate_journal_config(&journal, LockOptions::default(), |config| {
        let endpoint = config
            .entry("mcp_endpoint".to_owned())
            .or_insert_with(|| json!({}));
        let endpoint_obj = if let Some(obj) = endpoint.as_object_mut() {
            obj
        } else {
            *endpoint = json!({});
            endpoint.as_object_mut().unwrap()
        };
        let changed = endpoint_obj.get("local_door") != Some(&Value::Bool(body.enabled));
        endpoint_obj.insert("local_door".to_owned(), Value::Bool(body.enabled));
        JournalConfigMutation {
            changed,
            value: Ok::<(), &'static str>(()),
        }
    });

    match result {
        Ok(transaction) => match transaction.value {
            Ok(()) => {
                if !transaction.changed {
                    return Json(json!({"enabled": body.enabled, "changed": false}))
                        .into_response();
                }
                #[cfg(test)]
                let (bound, poll_interval) = TEST_PUT_POLL_BOUNDS.lock().unwrap().unwrap_or((
                    std::time::Duration::from_secs(3),
                    std::time::Duration::from_millis(50),
                ));
                #[cfg(not(test))]
                let (bound, poll_interval) = (
                    std::time::Duration::from_secs(3),
                    std::time::Duration::from_millis(50),
                );

                let deadline = tokio::time::Instant::now() + bound;
                while tokio::time::Instant::now() < deadline {
                    if let Some(state) = crate::local_door::read_local_door_state(&journal) {
                        if !body.enabled {
                            if !state.listening && state.reason.as_deref() == Some("disabled") {
                                break;
                            }
                        } else if state.observed_at >= start_utc {
                            let reason = state.reason.as_deref();
                            if reason != Some("disabled") && reason != Some("config_invalid") {
                                break;
                            }
                        }
                    }
                    tokio::time::sleep(poll_interval).await;
                }
                Json(json!({"enabled": body.enabled, "changed": transaction.changed}))
                    .into_response()
            }
            Err(detail) => refusal("agents_config_invalid", detail, StatusCode::CONFLICT),
        },
        Err(error) => refusal(
            "agents_config_write_failed",
            error,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

enum LanDoorMutationError {
    LocalNetworkClosed,
}

/// Turn the LAN agent door on or off. It is off unless the owner turns it on.
/// Turning it on from a paired device requires local network access to already be open.
async fn set_lan_door(
    Extension(journal): Extension<Arc<PathBuf>>,
    basis: Option<Extension<AccessBasis>>,
    Json(body): Json<CapabilityBody>,
) -> Response {
    set_lan_door_inner(
        &journal,
        basis.as_ref().map(|Extension(basis)| basis),
        body.enabled,
        solstone_core_sol_link::local_network::platform_default_open(),
        || {},
    )
    .await
}

async fn set_lan_door_inner(
    journal: &std::path::Path,
    basis: Option<&AccessBasis>,
    enabled: bool,
    default_open: bool,
    before_mutate: impl FnOnce(),
) -> Response {
    let local_network_closed = || {
        refusal(
            "local_network_closed",
            solstone_core_convey_http::window_catalog::text(
                owner_response_locale(),
                "journal.window.agents.error.local.network.closed",
            ),
            StatusCode::CONFLICT,
        )
    };
    let needs_open_local_network = enabled && !matches!(basis, Some(AccessBasis::Localhost));
    if needs_open_local_network {
        match read_journal_config(journal) {
            Ok(read) => {
                if !solstone_core_sol_link::local_network::resolve_choice_from_config(
                    journal,
                    read.config.as_ref(),
                    default_open,
                )
                .open
                {
                    return local_network_closed();
                }
            }
            Err(error) => {
                return refusal(
                    "agents_config_write_failed",
                    error,
                    StatusCode::INTERNAL_SERVER_ERROR,
                );
            }
        }
    }
    before_mutate();
    let start_utc = jiff::Timestamp::now();
    let result = mutate_journal_config(journal, LockOptions::default(), |config| {
        if needs_open_local_network
            && !solstone_core_sol_link::local_network::resolve_choice_from_config(
                journal,
                Some(config),
                default_open,
            )
            .open
        {
            return JournalConfigMutation {
                changed: false,
                value: Err(LanDoorMutationError::LocalNetworkClosed),
            };
        }
        let endpoint = config
            .entry("mcp_endpoint".to_owned())
            .or_insert_with(|| json!({}));
        let endpoint_obj = if let Some(obj) = endpoint.as_object_mut() {
            obj
        } else {
            *endpoint = json!({});
            endpoint.as_object_mut().unwrap()
        };
        let changed = endpoint_obj.get("lan_door") != Some(&Value::Bool(enabled));
        endpoint_obj.insert("lan_door".to_owned(), Value::Bool(enabled));
        JournalConfigMutation {
            changed,
            value: Ok::<(), LanDoorMutationError>(()),
        }
    });

    match result {
        Ok(transaction) => match transaction.value {
            Ok(()) => {
                if !transaction.changed {
                    return Json(json!({"enabled": enabled, "changed": false})).into_response();
                }
                #[cfg(test)]
                let (bound, poll_interval) = TEST_PUT_POLL_BOUNDS.lock().unwrap().unwrap_or((
                    std::time::Duration::from_secs(3),
                    std::time::Duration::from_millis(50),
                ));
                #[cfg(not(test))]
                let (bound, poll_interval) = (
                    std::time::Duration::from_secs(3),
                    std::time::Duration::from_millis(50),
                );

                let deadline = tokio::time::Instant::now() + bound;
                while tokio::time::Instant::now() < deadline {
                    if let Some(state) = crate::lan_door::read_lan_door_state(journal) {
                        if !enabled {
                            if !state.listening && state.reason.as_deref() == Some("disabled") {
                                break;
                            }
                        } else if state.observed_at >= start_utc {
                            let reason = state.reason.as_deref();
                            if reason != Some("disabled") && reason != Some("config_invalid") {
                                break;
                            }
                        }
                    }
                    tokio::time::sleep(poll_interval).await;
                }
                Json(json!({"enabled": enabled, "changed": transaction.changed})).into_response()
            }
            Err(LanDoorMutationError::LocalNetworkClosed) => local_network_closed(),
        },
        Err(error) => refusal(
            "agents_config_write_failed",
            error,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

async fn lan_door_ca_pem(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let path = journal.join(crate::lan_door::LAN_CA_PEM_PATH);
    let Ok(content) = std::fs::read_to_string(&path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if content.is_empty() || content.contains("PRIVATE KEY") {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Ok(entries) = pem::parse_many(&content) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if entries.len() != 1 || entries[0].tag() != "CERTIFICATE" {
        return StatusCode::NOT_FOUND.into_response();
    }
    if parse_x509_certificate(entries[0].contents()).is_err() {
        return StatusCode::NOT_FOUND.into_response();
    }

    Response::builder()
        .status(StatusCode::OK)
        .header(axum::http::header::CONTENT_TYPE, "application/x-pem-file")
        .header(
            axum::http::header::CONTENT_DISPOSITION,
            "attachment; filename=\"solstone-lan-ca.pem\"",
        )
        .body(Body::from(content))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn write_endpoint_switch(journal: &std::path::Path, key: &str, enabled: bool) -> Response {
    let result = mutate_journal_config(journal, LockOptions::default(), |config| {
        let endpoint = config
            .entry("mcp_endpoint".to_owned())
            .or_insert_with(|| json!({}));
        let Some(endpoint) = endpoint.as_object_mut() else {
            return JournalConfigMutation {
                changed: false,
                value: Err("mcp_endpoint setting is not an object"),
            };
        };
        let changed = endpoint.get(key) != Some(&Value::Bool(enabled));
        endpoint.insert(key.to_owned(), Value::Bool(enabled));
        JournalConfigMutation {
            changed,
            value: Ok(()),
        }
    });
    match result {
        Ok(transaction) => match transaction.value {
            Ok(()) => {
                Json(json!({"enabled": enabled, "changed": transaction.changed})).into_response()
            }
            Err(detail) => refusal("agents_config_invalid", detail, StatusCode::CONFLICT),
        },
        Err(error) => refusal(
            "agents_config_write_failed",
            error,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

async fn generate_pairing(
    Extension(journal): Extension<Arc<PathBuf>>,
    body: axum::body::Bytes,
) -> Response {
    let trimmed = body.trim_ascii();
    if trimmed.is_empty() {
        return refusal(
            "pairing_create_failed",
            "missing door",
            StatusCode::BAD_REQUEST,
        );
    }
    let val: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => {
            return refusal(
                "pairing_create_failed",
                "invalid request body",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let Value::Object(map) = val else {
        return refusal(
            "pairing_create_failed",
            "invalid request body",
            StatusCode::BAD_REQUEST,
        );
    };
    let Some(Value::String(door_str)) = map.get("door") else {
        return refusal(
            "pairing_create_failed",
            "invalid door field",
            StatusCode::BAD_REQUEST,
        );
    };
    if !matches!(door_str.as_str(), "local" | "relay" | "lan" | "byo") {
        return refusal(
            "pairing_create_failed",
            "unsupported door",
            StatusCode::BAD_REQUEST,
        );
    }
    let agent_param = map.get("agent");
    let reconnect_to = if let Some(agent_val) = agent_param {
        // Key present: side store must not be unreadable or locked
        if crate::agent_state::read_store(&journal).is_err() {
            return refusal(
                "agent_state_unavailable",
                "side store is unavailable",
                StatusCode::SERVICE_UNAVAILABLE,
            );
        }
        let Some(agent_str) = agent_val.as_str() else {
            return refusal(
                "pairing_create_failed",
                "invalid agent parameter",
                StatusCode::BAD_REQUEST,
            );
        };
        if let Some(oauth_id) = agent_str.strip_prefix("oauth:") {
            let oauth = OAuthStore::open(&journal);
            let grants = match oauth.list_grants() {
                Ok(g) => g,
                Err(_) => {
                    return refusal(
                        "agent_state_unavailable",
                        "could not read oauth grants",
                        StatusCode::SERVICE_UNAVAILABLE,
                    );
                }
            };
            if !grants.iter().any(|g| g.id == oauth_id) {
                return refusal(
                    "pairing_create_failed",
                    "unknown oauth grant id",
                    StatusCode::BAD_REQUEST,
                );
            }
            Some(agent_str.to_owned())
        } else if let Some(hex) = agent_str.strip_prefix("source:") {
            if hex.len() != 64
                || !hex
                    .chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            {
                return refusal(
                    "pairing_create_failed",
                    "invalid source hex",
                    StatusCode::BAD_REQUEST,
                );
            }
            let (count, _) = crate::owner_memories::source_memory_info(&journal, hex);
            if count == 0 {
                return refusal(
                    "pairing_create_failed",
                    "source has no memories",
                    StatusCode::BAD_REQUEST,
                );
            }
            // Check if held by any listed bearer token or listed grant
            let tokens = match TokenStore::open(&journal).list() {
                Ok(t) => t,
                Err(_) => {
                    return refusal(
                        "tokens_unavailable",
                        "could not list tokens",
                        StatusCode::SERVICE_UNAVAILABLE,
                    );
                }
            };
            for token in tokens {
                let conn = format!("bearer:{}", token.id);
                match crate::agent_state::memory_source(&journal, &conn) {
                    Ok(src) => {
                        if src.component() == hex {
                            return refusal(
                                "pairing_create_failed",
                                "source is held by live connection",
                                StatusCode::BAD_REQUEST,
                            );
                        }
                    }
                    Err(_) => {
                        return refusal(
                            "agent_state_unavailable",
                            "could not resolve memory source",
                            StatusCode::SERVICE_UNAVAILABLE,
                        );
                    }
                }
            }
            let grants = match OAuthStore::open(&journal).list_grants() {
                Ok(g) => g,
                Err(_) => {
                    return refusal(
                        "oauth_store_unavailable",
                        "could not list oauth grants",
                        StatusCode::SERVICE_UNAVAILABLE,
                    );
                }
            };
            for grant in grants {
                let conn = format!("oauth:{}", grant.id);
                match crate::agent_state::memory_source(&journal, &conn) {
                    Ok(src) => {
                        if src.component() == hex {
                            return refusal(
                                "pairing_create_failed",
                                "source is held by live connection",
                                StatusCode::BAD_REQUEST,
                            );
                        }
                    }
                    Err(_) => {
                        return refusal(
                            "agent_state_unavailable",
                            "could not resolve memory source",
                            StatusCode::SERVICE_UNAVAILABLE,
                        );
                    }
                }
            }
            Some(agent_str.to_owned())
        } else {
            // bearer:<id>, or any other string
            return refusal(
                "pairing_create_failed",
                "invalid agent reconnect target",
                StatusCode::BAD_REQUEST,
            );
        }
    } else {
        None
    };

    let result = if let Some(reconnect) = reconnect_to {
        OAuthStore::open(&journal)
            .generate_pairing_code_with_door_and_reconnect(door_str.as_str(), Some(reconnect))
    } else {
        OAuthStore::open(&journal).generate_pairing_code_with_door(door_str.as_str())
    };
    let now = crate::oauth::current_time();
    match result {
        Ok(created) => Json(json!({
            "code": created.code,
            "expires_at": solstone_core_time::utc_iso(created.expires_at),
            "now": solstone_core_time::utc_iso(now),
            "generation": created.generation,
            "door": created.door,
        }))
        .into_response(),
        Err(error) => refusal(
            "pairing_create_failed",
            error,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

async fn revoke_pairing(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    match OAuthStore::open(&journal).revoke_pairing_code() {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => refusal("pairing_revoke_failed", error, StatusCode::CONFLICT),
    }
}

async fn revoke_connection(
    Extension(journal): Extension<Arc<PathBuf>>,
    Path((kind, id)): Path<(String, String)>,
) -> Response {
    let result = match kind.as_str() {
        "bearer" => TokenStore::open(&journal)
            .revoke_by_id(&id)
            .map_err(|error| error.to_string()),
        "oauth" => OAuthStore::open(&journal)
            .revoke_grant_by_id(&id)
            .map_err(|error| error.to_string()),
        _ => {
            return refusal(
                "connection_kind_invalid",
                "unknown connection kind",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    match result {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => refusal(
            "connection_not_found",
            "connection was not found",
            StatusCode::NOT_FOUND,
        ),
        Err(detail) => refusal(
            "connection_revoke_failed",
            detail,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

async fn dismiss_replay_notice(
    Extension(journal): Extension<Arc<PathBuf>>,
    Path(id): Path<String>,
) -> Response {
    match OAuthStore::open(&journal).dismiss_replay_notice(&id) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => refusal(
            "replay_notice_not_found",
            "replay notice was not found",
            StatusCode::NOT_FOUND,
        ),
        Err(error) => refusal(
            "replay_notice_dismiss_failed",
            error,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

/// The owner's click to bring the solstone.me address back to this journal.
/// Accepted only while the address is refused for a changed certificate
/// account; the service process carries it on its next address request.
async fn replace_sme_account(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    let enabled = read_journal_config(&journal).is_ok_and(|config| {
        matches!(
            mcp_endpoint_capability(&config),
            Ok(McpEndpointCapability::Enabled)
        )
    });
    let account_changed = crate::read_mcp_owner_state(&journal)
        .is_some_and(|owner_state| owner_state.status == "account_changed");
    if !enabled || !account_changed {
        return refusal(
            "not_account_changed",
            "solstone.me is not refusing this journal for a changed certificate account",
            StatusCode::CONFLICT,
        );
    }
    if let Err(error) = crate::sme_account_replace::record_request(&journal, jiff::Timestamp::now())
    {
        return refusal(
            "account_replace_request_failed",
            error,
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }
    state(Extension(journal)).await
}

async fn dismiss_sme_account_notice(Extension(journal): Extension<Arc<PathBuf>>) -> Response {
    match crate::sme_account_replace::dismiss_notice(&journal) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => refusal(
            "account_notice_dismiss_failed",
            error,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

#[derive(Deserialize)]
struct RenameBody {
    name: String,
}

async fn rename_connection(
    Extension(journal): Extension<Arc<PathBuf>>,
    Path((kind, id)): Path<(String, String)>,
    Json(body): Json<RenameBody>,
) -> Response {
    if kind != "bearer" {
        return refusal(
            "connection_rename_unsupported",
            "OAuth names come from the connecting client",
            StatusCode::CONFLICT,
        );
    }
    match TokenStore::open(&journal).rename_by_id(&id, &body.name) {
        Ok(true) => {
            let authority_id = format!("{kind}:{id}");
            if let Ok(source) = crate::agent_state::memory_source(&journal, &authority_id) {
                let hex = source.component();
                if !hex.is_empty() {
                    let sanitized = crate::suggestions::submit::sanitize_label(&body.name);
                    let _ =
                        crate::suggestions::store::update_stored_label(&journal, hex, &sanitized);
                }
            }
            Json(json!({"name": body.name})).into_response()
        }
        Ok(false) => refusal(
            "connection_not_found",
            "connection was not found",
            StatusCode::NOT_FOUND,
        ),
        Err(error) => refusal("connection_rename_failed", error, StatusCode::BAD_REQUEST),
    }
}

#[derive(Deserialize)]
struct PermissionBody {
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    scope: String,
    #[serde(default)]
    facets: Vec<String>,
    #[serde(default)]
    places_precision: Option<String>,
    #[serde(default)]
    tiles: Option<bool>,
}

async fn set_permission(
    Extension(journal): Extension<Arc<PathBuf>>,
    Path((kind, id)): Path<(String, String)>,
    Json(body): Json<PermissionBody>,
) -> Response {
    if !matches!(kind.as_str(), "bearer" | "oauth") {
        return refusal(
            "connection_kind_invalid",
            "unknown connection kind",
            StatusCode::BAD_REQUEST,
        );
    }
    if !cfg!(feature = "tiles-dev") && body.tiles.is_some() {
        return refusal(
            "permission_tiles_unavailable",
            "tile permissions are not enabled in this build",
            StatusCode::BAD_REQUEST,
        );
    }
    if body.categories.is_empty() && body.tiles.is_none() {
        return refusal(
            "permission_categories_invalid",
            "choose at least one supported category",
            StatusCode::BAD_REQUEST,
        );
    }
    let allowed = solstone_core_format::content::kinds::permission_words().collect::<Vec<_>>();
    if body
        .categories
        .iter()
        .any(|category| !allowed.contains(&category.as_str()))
    {
        return refusal(
            "permission_categories_invalid",
            "choose at least one supported category",
            StatusCode::BAD_REQUEST,
        );
    }
    // Capture task-local response locale before crossing into spawn_blocking.
    let locale = owner_response_locale();
    let root = journal.as_ref().clone();
    let outcome = tokio::task::spawn_blocking(move || {
        let read_permission = if body.categories.is_empty() {
            None
        } else {
            let scope = match body.scope.as_str() {
                "whole_journal" => ReadScope::WholeJournal,
                "facets" if !body.facets.is_empty() => {
                    match resolve_permission_facet_names_for(locale, &root, &body.facets) {
                        Ok(ids) => ReadScope::Facets { ids },
                        Err(detail) => {
                            return Err((
                                StatusCode::BAD_REQUEST,
                                "permission_facets_invalid",
                                detail,
                            ));
                        }
                    }
                }
                _ => {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "permission_scope_invalid",
                        "choose the whole journal or at least one facet".to_owned(),
                    ));
                }
            };
            let places_precision = match body.places_precision.as_deref() {
                Some(raw) => {
                    match solstone_core_format::content::kinds::PlacesPrecision::from_wire_value(
                        raw,
                    ) {
                        Some(tier) => Some(tier),
                        None => {
                            return Err((
                                StatusCode::BAD_REQUEST,
                                "permission_places_precision_invalid",
                                "choose a supported places detail level".to_owned(),
                            ));
                        }
                    }
                }
                None => None,
            };
            let mut categories = body.categories;
            solstone_core_format::content::kinds::record_profile_pics_choice(&mut categories);
            solstone_core_format::content::kinds::record_places_precision_choice(
                &mut categories,
                places_precision,
            );
            Some(ReadPermission { categories, scope })
        };
        let key = format!("{kind}:{id}");
        if let Some(tiles) = body.tiles {
            let exists = if kind == "bearer" {
                TokenStore::open(&root)
                    .list()
                    .map(|tokens| tokens.iter().any(|token| token.id == id))
                    .map_err(|_| ())
            } else {
                OAuthStore::open(&root)
                    .list_grants()
                    .map(|grants| grants.iter().any(|grant| grant.id == id))
                    .map_err(|_| ())
            };
            match exists {
                Ok(true) => {}
                Ok(false) => {
                    return Err((
                        StatusCode::NOT_FOUND,
                        "connection_not_found",
                        "connection was not found".to_owned(),
                    ));
                }
                Err(()) => {
                    return Err((
                        StatusCode::SERVICE_UNAVAILABLE,
                        "connection_store_unavailable",
                        "could not read connections".to_owned(),
                    ));
                }
            }
            let updated = crate::replace_connection_permissions_with_tiles(
                &root,
                &key,
                read_permission,
                tiles,
            );
            match updated {
                Ok(record) => Ok(json!({"permission": record, "tiles": tiles})),
                Err(crate::agent_state::TileLockedUpdateError::Inner(error)) => Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "permission_write_failed",
                    error.to_string(),
                )),
                Err(crate::agent_state::TileLockedUpdateError::Migration(err)) => {
                    let (code, msg) = match err {
                        crate::agent_state::TileMigrationError::Unreadable(path) => {
                            let is_agent_state = path.file_name().and_then(|n| n.to_str())
                                == Some("agent-state.json");
                            if is_agent_state {
                                (
                                    "agent_state_unavailable",
                                    "MCP agent state store is unreadable".to_owned(),
                                )
                            } else {
                                (
                                    "connection_store_unavailable",
                                    "could not read connections".to_owned(),
                                )
                            }
                        }
                        other => (
                            "agent_state_unavailable",
                            crate::agent_state::AgentStateError::from(other).to_string(),
                        ),
                    };
                    Err((StatusCode::INTERNAL_SERVER_ERROR, code, msg))
                }
                Err(crate::agent_state::TileLockedUpdateError::State(error)) => Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "agent_state_unavailable",
                    error.to_string(),
                )),
                Err(crate::agent_state::TileLockedUpdateError::WriteAfterInner(error)) => Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "agent_state_unavailable",
                    error.to_string(),
                )),
                Err(crate::agent_state::TileLockedUpdateError::Conflict) => Err((
                    StatusCode::CONFLICT,
                    "permission_conflict",
                    "permission changed concurrently".to_owned(),
                )),
            }
        } else {
            let read = read_permission.expect("non-empty categories validated");
            PermissionStore::open(&root)
                .set_permission(&key, read)
                .map(|permission| json!({"permission": permission}))
                .map_err(|error| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "permission_write_failed",
                        error.to_string(),
                    )
                })
        }
    })
    .await;
    match outcome {
        Ok(Ok(body)) => Json(body).into_response(),
        Ok(Err((status, code, detail))) => refusal(code, detail, status),
        Err(_) => refusal(
            "permission_write_failed",
            "permission update task failed",
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

async fn set_pause(
    Extension(journal): Extension<Arc<PathBuf>>,
    Path((kind, id)): Path<(String, String)>,
    body: Result<Json<Value>, axum::extract::rejection::JsonRejection>,
) -> Response {
    if !matches!(kind.as_str(), "bearer" | "oauth") {
        return refusal(
            "connection_kind_invalid",
            "unknown connection kind",
            StatusCode::BAD_REQUEST,
        );
    }
    let Json(body) = match body {
        Ok(b) => b,
        Err(_) => {
            return refusal(
                "invalid_body",
                "json body required",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let Some(paused) = body.get("paused").and_then(Value::as_bool) else {
        return refusal(
            "paused_field_invalid",
            "paused must be a boolean",
            StatusCode::BAD_REQUEST,
        );
    };
    let exists = if kind == "bearer" {
        TokenStore::open(&journal)
            .list()
            .map(|tokens| tokens.iter().any(|token| token.id == id))
            .map_err(|_| ())
    } else {
        OAuthStore::open(&journal)
            .list_grants()
            .map(|grants| grants.iter().any(|grant| grant.id == id))
            .map_err(|_| ())
    };
    match exists {
        Ok(true) => {}
        Ok(false) => {
            return refusal(
                "connection_not_found",
                "connection was not found",
                StatusCode::NOT_FOUND,
            );
        }
        Err(()) => {
            return refusal(
                "connection_store_unavailable",
                "could not read connections",
                StatusCode::SERVICE_UNAVAILABLE,
            );
        }
    }
    let key = format!("{kind}:{id}");
    let existing_pause = match crate::agent_state::is_owner_paused(&journal, &key) {
        Ok(p) => p,
        Err(_) => {
            return refusal(
                "agent_state_unavailable",
                "side store is unavailable",
                StatusCode::SERVICE_UNAVAILABLE,
            );
        }
    };
    if paused {
        if PermissionStore::open(&journal)
            .set_evaluation_only(&key, "hold")
            .is_err()
        {
            return refusal(
                "permission_store_unavailable",
                "could not update permission evaluation",
                StatusCode::SERVICE_UNAVAILABLE,
            );
        }
        let now = crate::oauth::current_time();
        if crate::agent_state::set_owner_pause(
            &journal,
            &key,
            now,
            &crate::tokens::SystemRandomSource,
        )
        .is_err()
        {
            return refusal(
                "agent_state_unavailable",
                "could not write pause state",
                StatusCode::SERVICE_UNAVAILABLE,
            );
        }
        Json(json!({"ok": true})).into_response()
    } else {
        if kind == "oauth" {
            let store = OAuthStore::open(&journal);
            if store.resume_refresh_expiry(&id).is_err() {
                return refusal(
                    "connection_not_found",
                    "grant not found",
                    StatusCode::NOT_FOUND,
                );
            }
        }
        if existing_pause.is_some()
            && crate::agent_state::clear_owner_pause(&journal, &key).is_err()
        {
            return refusal(
                "agent_state_unavailable",
                "could not clear pause state",
                StatusCode::SERVICE_UNAVAILABLE,
            );
        }
        let perm_store = PermissionStore::open(&journal);
        let perm_record = match perm_store.get_permission(&key) {
            Ok(rec) => rec,
            Err(_) => {
                return refusal(
                    "permission_store_unavailable",
                    "could not read permission evaluation",
                    StatusCode::SERVICE_UNAVAILABLE,
                );
            }
        };
        if let Some(record) = perm_record
            && record.evaluation == "hold"
            && perm_store.set_evaluation_only(&key, "enforce").is_err()
        {
            return refusal(
                "permission_store_unavailable",
                "could not update permission evaluation",
                StatusCode::SERVICE_UNAVAILABLE,
            );
        }
        Json(json!({"ok": true})).into_response()
    }
}

#[derive(Default, Deserialize)]
struct ActivityParams {
    connection: Option<String>,
    tool: Option<String>,
    outcome: Option<String>,
    from: Option<String>,
    to: Option<String>,
    /// Where the page before this one stopped, from its `next`.
    after_day: Option<String>,
    after_segment: Option<String>,
}

async fn activity(
    Extension(journal): Extension<Arc<PathBuf>>,
    Query(params): Query<ActivityParams>,
) -> Response {
    if params
        .from
        .iter()
        .chain(params.to.iter())
        .any(|day| day.len() != 8 || !day.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return refusal(
            "activity_day_invalid",
            "days must use YYYYMMDD",
            StatusCode::BAD_REQUEST,
        );
    }
    let start_after = match (params.after_day, params.after_segment) {
        (None, None) => None,
        // Any name goes: the page before this one gave the segment as it found it.
        (Some(day), Some(segment)) if solstone_core_journal_io::is_day_key(&day) => {
            Some(crate::activity::ActivityAnchor { day, segment })
        }
        _ => {
            return refusal(
                "activity_cursor_invalid",
                "that isn't a place in this activity",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let tool = match params.tool.as_deref() {
        Some(value) => match AuditToolName::from_token(value) {
            Some(tool) => Some(tool),
            None => {
                return refusal(
                    "activity_tool_invalid",
                    "unknown tool",
                    StatusCode::BAD_REQUEST,
                );
            }
        },
        None => None,
    };
    let outcome = match params.outcome.as_deref() {
        Some(value) => match RecordedOutcome::from_token(value) {
            Some(outcome) => Some(outcome),
            None => {
                return refusal(
                    "activity_outcome_invalid",
                    "unknown outcome",
                    StatusCode::BAD_REQUEST,
                );
            }
        },
        None => None,
    };
    let query = ActivityQuery {
        connection: params.connection,
        tool,
        outcome,
        day_from: params.from,
        day_to: params.to,
        limit: 100,
        start_after,
    };
    let locale = owner_response_locale();
    match crate::activity::read_activity_for_locale(&journal, &query, locale) {
        Ok(page) => {
            let counts = tally(&page.entries);
            let side_store_fault = crate::agent_state::read_store(&journal).is_err();
            let live_tokens = TokenStore::open(&journal).list().unwrap_or_default();
            let live_grants = OAuthStore::open(&journal).list_grants().unwrap_or_default();
            let live_bearer_names: BTreeMap<String, String> = live_tokens
                .into_iter()
                .map(|t| (format!("bearer:{}", t.id), t.label))
                .collect();
            let live_oauth_names: BTreeMap<String, String> = live_grants
                .into_iter()
                .filter_map(|g| g.client_name.map(|name| (format!("oauth:{}", g.id), name)))
                .collect();
            let entries: Vec<_> = page
                .entries
                .into_iter()
                .map(|entry| {
                    let (name, memory_source, paused) = match entry.connection.as_deref() {
                        None => (Value::Null, Value::Null, Value::Bool(entry.paused)),
                        Some(conn) => {
                            if side_store_fault {
                                let name = live_bearer_names
                                    .get(conn)
                                    .or_else(|| live_oauth_names.get(conn))
                                    .map(|s| Value::String(s.clone()))
                                    .unwrap_or(Value::Null);
                                (name, Value::Null, Value::Null)
                            } else {
                                let paused = Value::Bool(entry.paused);
                                let resolved_source =
                                    crate::agent_state::memory_source(&journal, conn).ok();
                                let memory_source = resolved_source
                                    .as_ref()
                                    .map(|s| Value::String(s.component().to_string()))
                                    .unwrap_or(Value::Null);
                                let name = if let Some(live_name) = live_bearer_names.get(conn) {
                                    Value::String(live_name.clone())
                                } else if let Some(live_name) = live_oauth_names.get(conn) {
                                    Value::String(live_name.clone())
                                } else if let Some(source) = resolved_source {
                                    let (_count, label) = crate::owner_memories::source_memory_info(
                                        &journal,
                                        source.component(),
                                    );
                                    Value::String(label.unwrap_or_else(|| solstone_core_convey_http::window_catalog::text(locale, "journal.window.agents.status.text.an.earlier.agent")))
                                } else {
                                    Value::Null
                                };
                                (name, memory_source, paused)
                            }
                        }
                    };
                    json!({
                        "day": entry.day, "segment": entry.segment, "timestamp": solstone_core_time::utc_iso(entry.timestamp),
                        "connection": entry.connection, "agent_identity": entry.agent_identity,
                        "name": name,
                        "memory_source": memory_source,
                        "paused": paused,
                        "tool": entry.tool_name.token(), "request": entry.request,
                        "outcome": entry.outcome.token(), "reason": entry.reason, "result": entry.result,
                    })
                })
                .collect();
            ([(axum::http::header::VARY, "X-Solstone-Locale")], Json(json!({"entries": entries, "counts": counts, "examined": page.examined, "examination_complete": page.examination_complete, "unreadable": page.unreadable, "next": page.next.map(|next| json!({"day": next.day, "segment": next.segment}))}))).into_response()
        }
        Err(error) => refusal(
            "activity_read_failed",
            error,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    use rustls::client::danger::ServerCertVerifier;
    use sha2::{Digest, Sha256};
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
    use tempfile::TempDir;
    use tower::ServiceExt;

    #[test]
    fn state_defaults_off_and_keeps_connection_state_separate() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let value = state_value(temp.path()).unwrap();
        assert_eq!(value["enabled"], false);
        assert_eq!(value["status"], "off");
        assert_eq!(value["connections"], json!([]));
    }

    #[tokio::test]
    async fn an_activity_page_goes_on_from_where_the_last_one_stopped() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        for minute in 0..101 {
            solstone_core_mcp_audit::write_interaction_record(
                temp.path(),
                &jiff::civil::date(2026, 8, 31)
                    .at(10 + minute / 60, minute % 60, 0, 0)
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .unwrap(),
                &solstone_core_mcp_audit::Admission {
                    connection: "bearer:one",
                    agent_identity: "agent",
                    tool_name: AuditToolName::Search,
                    arguments: Default::default(),
                    permission: None,
                },
            )
            .unwrap();
        }
        let page = async |query: String| {
            let mut request = Request::builder()
                .uri(format!("/app/agents/api/activity{query}"))
                .body(Body::empty())
                .unwrap();
            request.extensions_mut().insert(AccessBasis::Localhost);
            let response = owner_routes(temp.path().to_path_buf())
                .oneshot(request)
                .await
                .unwrap();
            let status = response.status();
            let body = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            (status, serde_json::from_slice::<Value>(&body).unwrap())
        };
        let (status, first) = page(String::new()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(first["entries"].as_array().unwrap().len(), 100);
        let (day, segment) = (&first["next"]["day"], &first["next"]["segment"]);
        let (day, segment) = (day.as_str().unwrap(), segment.as_str().unwrap());
        let (_, rest) = page(format!("?after_day={day}&after_segment={segment}")).await;
        assert_eq!(rest["entries"].as_array().unwrap().len(), 1);
        assert!(rest["next"].is_null());
        assert!(
            !first["entries"]
                .as_array()
                .unwrap()
                .contains(&rest["entries"][0])
        );

        for half in [
            format!("?after_day={day}"),
            format!("?after_segment={segment}"),
        ] {
            let (status, refused) = page(half).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(refused["error"], "activity_cursor_invalid");
        }
    }

    #[test]
    fn pairing_watch_follows_a_code_to_its_connection_and_never_carries_the_code() {
        use crate::oauth::OAuthRuntime;

        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        let empty = pairing_watch_value(root).unwrap();
        assert!(empty["pairing"].is_null());
        assert_eq!(empty["connections"], json!([]));
        assert!(empty["now"].is_string());
        assert_eq!(empty["today"].as_str().map(str::len), Some(8));

        let relay = OAuthRuntime::new(root, "https://mcp.test".to_owned());
        let binding = relay.binding();
        let pairing = relay
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let open = pairing_watch_value(root).unwrap();
        assert_eq!(open["pairing"]["generation"], pairing.generation);
        assert_eq!(open["pairing"]["door"], "relay");
        assert_eq!(open["pairing"]["locked"], false);
        assert!(!open.to_string().contains(&pairing.code));

        let client = relay
            .store
            .register_client(
                "https://client.example/watch.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("Watching Agent".to_owned()),
                "192.0.2.1",
            )
            .unwrap();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(b"watch-verifier"));
        let transaction = relay
            .store
            .create_transaction_with_generation(
                &client.id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
                binding.stored_grant_generation(),
            )
            .unwrap();
        let authorization = relay
            .store
            .complete_pairing_with_permission(
                &transaction,
                &pairing.code,
                Some(ReadPermission {
                    categories: vec!["entities".to_owned()],
                    scope: ReadScope::WholeJournal,
                }),
                &binding,
            )
            .unwrap();
        // The code is spent as soon as it verifies, before the agent has its tokens.
        let spent = pairing_watch_value(root).unwrap();
        assert!(spent["pairing"].is_null());
        assert_eq!(spent["connections"], json!([]));
        let tokens = relay
            .store
            .redeem_authorization_code(
                &authorization.code,
                &client.client_id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "watch-verifier",
                &binding,
            )
            .unwrap();
        let connected = pairing_watch_value(root).unwrap();
        let connections = connected["connections"].as_array().unwrap();
        assert_eq!(connections.len(), 1);
        assert_eq!(connections[0]["key"], format!("oauth:{}", tokens.token_id));
        assert_eq!(connections[0]["name"], "Watching Agent");
        assert_eq!(connections[0]["door"], "relay");
        assert_eq!(
            connections[0]["permission"]["read"]["categories"],
            json!(["entities"])
        );
        assert_eq!(
            connections[0]["permission"]["read"]["scope"]["kind"],
            "whole_journal"
        );
        // The full state reports the same connection the same way.
        let state = state_value(root).unwrap();
        let listed = state["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|connection| connection["key"] == connections[0]["key"])
            .unwrap();
        assert_eq!(listed["door"], connections[0]["door"]);
        assert_eq!(listed["permission"], connections[0]["permission"]);
    }

    #[test]
    fn pairing_watch_today_matches_configured_owner_zone() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            json!({ "identity": { "timezone": "Asia/Tokyo" } }).to_string(),
        )
        .unwrap();

        let value = pairing_watch_value(root).unwrap();
        let expected_today = jiff::Timestamp::now()
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(root))
            .strftime("%Y%m%d")
            .to_string();
        assert_eq!(value["today"], expected_today);
    }

    #[test]
    fn activity_this_week_uses_the_country_in_the_owner_zone() {
        use solstone_core_journal_config::owner_zone;
        use solstone_core_mcp_audit::{Admission, ToolName, write_interaction_record};

        for tz_name in ["Pacific/Kiritimati", "Etc/GMT+12"] {
            let temp = TempDir::new_in(crate::test_scratch()).unwrap();
            let root = temp.path();
            std::fs::create_dir_all(root.join("config")).unwrap();
            std::fs::write(
                root.join("config/journal.json"),
                json!({ "identity": { "timezone": tz_name, "region":"US" } }).to_string(),
            )
            .unwrap();

            let zone = owner_zone(root);
            let sunday_civil = jiff::civil::date(2026, 8, 30).at(0, 0, 5, 0);
            let sunday_dt = solstone_core_time::from_local(&zone, sunday_civil)
                .single()
                .unwrap();
            let sunday_utc = sunday_dt.timestamp();

            let admission = Admission {
                connection: "operator",
                agent_identity: "operator",
                tool_name: ToolName::Search,
                arguments: serde_json::Map::new(),
                permission: None,
            };

            write_interaction_record(root, &sunday_dt, &admission)
                .expect("write interaction record");

            let query_utc = sunday_utc + SignedDuration::from_hours(2);
            let (activity, complete) =
                activity_this_week_at(root, query_utc).expect("activity this week");
            assert!(complete);
            assert!(
                activity
                    .get("operator")
                    .map(|(count, _)| *count)
                    .unwrap_or(0)
                    >= 1,
                "connection count for operator must be at least 1 in {tz_name}"
            );

            for hours in [24, 48] {
                let time = (sunday_utc + SignedDuration::from_hours(hours))
                    .to_zoned_datetime(zone.clone());
                write_interaction_record(root, &time, &admission).unwrap();
            }
            let monday = query_utc + SignedDuration::from_hours(24);
            let read = || activity_this_week_at(root, monday).unwrap().0["operator"];
            let (count, latest) = read();
            assert_eq!(count, 2);
            std::fs::write(
                root.join("config/journal.json"),
                json!({"identity":{"timezone":tz_name,"region":"ES"}}).to_string(),
            )
            .unwrap();
            assert_eq!(read(), (1, latest));
        }

        let temp_host = TempDir::new_in(crate::test_scratch()).unwrap();
        let root_host = temp_host.path();
        let zone = owner_zone(root_host);
        let sunday_civil = jiff::civil::date(2026, 8, 30).at(0, 0, 5, 0);
        let sunday_dt = solstone_core_time::from_local(&zone, sunday_civil)
            .single()
            .unwrap();
        let sunday_utc = sunday_dt.timestamp();

        let admission = Admission {
            connection: "operator",
            agent_identity: "operator",
            tool_name: ToolName::Search,
            arguments: serde_json::Map::new(),
            permission: None,
        };
        write_interaction_record(root_host, &sunday_dt, &admission)
            .expect("write interaction record");

        let query_utc = sunday_utc + SignedDuration::from_hours(2);
        let (activity, complete) =
            activity_this_week_at(root_host, query_utc).expect("activity this week");
        assert!(complete);
        assert!(
            activity
                .get("operator")
                .map(|(count, _)| *count)
                .unwrap_or(0)
                >= 1,
            "connection count for operator must be at least 1 in host zone"
        );
        // The same request belongs to last week once the next Sunday starts.
        let next_week = sunday_utc + SignedDuration::from_hours(7 * 24 + 2);
        let (activity, _) =
            activity_this_week_at(root_host, next_week).expect("activity this week");
        assert!(activity.is_empty());
    }

    #[test]
    fn replay_notice_is_snapshotted_dismissible_and_bounded() {
        use crate::oauth::OAuthRuntime;

        fn replay_one(
            runtime: &OAuthRuntime,
            client_record_id: &str,
            client_id: &str,
            door: &str,
            source: &str,
        ) -> String {
            let binding = runtime.binding();
            let pairing = runtime.store.generate_pairing_code_with_door(door).unwrap();
            let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(b"notice-verifier"));
            let transaction = runtime
                .store
                .create_transaction_with_generation(
                    client_record_id,
                    "http://127.0.0.1/callback",
                    binding.canonical(),
                    "https://mcp.test",
                    &challenge,
                    "S256",
                    None,
                    source,
                    binding.stored_grant_generation(),
                )
                .unwrap();
            let authorization = runtime
                .store
                .complete_pairing(&transaction, &pairing.code, &binding)
                .unwrap();
            let tokens = runtime
                .store
                .redeem_authorization_code(
                    &authorization.code,
                    client_id,
                    "http://127.0.0.1/callback",
                    binding.canonical(),
                    "notice-verifier",
                    &binding,
                )
                .unwrap();
            let rotated = runtime
                .store
                .refresh_grant(&tokens.refresh_token, client_id, &binding)
                .unwrap();
            runtime
                .store
                .refresh_grant(&rotated.refresh_token, client_id, &binding)
                .unwrap();
            assert!(matches!(
                runtime
                    .store
                    .refresh_grant(&tokens.refresh_token, client_id, &binding),
                Err(crate::oauth::store::OAuthStoreError::RefreshReused { .. })
            ));
            tokens.token_id
        }

        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        let relay = OAuthRuntime::new(root, "https://mcp.test".to_owned());
        let client = relay
            .store
            .register_client(
                "https://client.example/notices.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("Known Claude".to_owned()),
                "192.0.2.1",
            )
            .unwrap();
        let oldest = replay_one(&relay, &client.id, &client.client_id, "relay", "192.0.2.1");
        let state_after_replay = state_value(root).unwrap();
        let notice = state_after_replay["replay_notices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|notice| notice["id"] == oldest)
            .unwrap();
        assert_eq!(notice["name"], "Known Claude");
        assert_eq!(notice["door"], "solstone.me");
        assert!(
            state_after_replay["connections"]
                .as_array()
                .unwrap()
                .iter()
                .all(|connection| connection["id"] != oldest)
        );
        assert!(relay.store.dismiss_replay_notice(&oldest).unwrap());
        let dismissed_state = state_value(root).unwrap();
        let dismissed = dismissed_state["replay_notices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|notice| notice["id"] == oldest)
            .unwrap();
        assert_eq!(dismissed["dismissed"], true);

        std::fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&json!({
                "mcp_endpoint": {
                    "byo_hostname": {
                        "hostname": "journal.example",
                        "enabled": true,
                        "generation": 1,
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        let hostname = OAuthRuntime::new_byo(root, "journal.example", 1);
        let hostname_id = replay_one(&hostname, &client.id, &client.client_id, "byo", "192.0.2.1");
        let hostname_state = state_value(root).unwrap();
        let hostname_notice = hostname_state["replay_notices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|notice| notice["id"] == hostname_id)
            .unwrap();
        assert_eq!(hostname_notice["door"], "your own domain");

        for _ in 0..15 {
            replay_one(&relay, &client.id, &client.client_id, "relay", "192.0.2.1");
        }
        let bounded_state = state_value(root).unwrap();
        let notices = bounded_state["replay_notices"].as_array().unwrap();
        assert_eq!(notices.len(), 16);
        assert!(!notices.iter().any(|notice| notice["id"] == oldest));
        assert!(
            notices.iter().any(|notice| {
                notice["id"] == hostname_id && notice["door"] == "your own domain"
            })
        );
    }

    #[test]
    fn state_projects_needs_subscription_status_and_subscribe_url() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();
        std::fs::create_dir_all(journal_root.join("config")).unwrap();
        std::fs::create_dir_all(journal_root.join("mcp-endpoint")).unwrap();
        std::fs::write(
            journal_root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"enabled":true}}"#,
        )
        .unwrap();
        let next_attempt = jiff::Timestamp::now() + SignedDuration::from_secs(300);
        crate::owner_state::write_mcp_hold_state(
            journal_root,
            crate::bridge_carrier::RegistrationHold::NeedsSubscription,
            None,
            ("waiting", "waiting", "waiting"),
            next_attempt,
        );

        let value = state_value(journal_root).unwrap();
        assert_eq!(value["enabled"], true);
        assert_eq!(value["status"], "needs_subscription");
        assert_eq!(
            value["subscribe_url"],
            "https://services.solstone.app/services/solstone-me"
        );

        std::fs::write(
            journal_root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"enabled":true},"identity":{"language":"my"}}"#,
        )
        .unwrap();
        let burmese = state_value(journal_root).unwrap();
        assert_eq!(
            burmese["subscribe_url"],
            "https://services.solstone.app/services/solstone-me?lang=my"
        );
    }

    #[test]
    fn state_projects_each_certificate_account_hold_with_its_own_status_and_words() {
        use crate::bridge_carrier::RegistrationHold;
        for (hold, status) in [
            (RegistrationHold::UpdateRequired, "update_required"),
            (RegistrationHold::AccountChanged, "account_changed"),
            (RegistrationHold::AddressNotReady, "address_not_ready"),
            (RegistrationHold::AddressRefused, "address_refused"),
        ] {
            let temp = TempDir::new_in(crate::test_scratch()).unwrap();
            let journal_root = temp.path();
            std::fs::create_dir_all(journal_root.join("config")).unwrap();
            std::fs::create_dir_all(journal_root.join("mcp-endpoint")).unwrap();
            std::fs::write(
                journal_root.join("config/journal.json"),
                r#"{"mcp_endpoint":{"enabled":true}}"#,
            )
            .unwrap();
            crate::owner_state::write_mcp_hold_state(
                journal_root,
                hold,
                Some("aaaqeaye.solstone.me"),
                ("done", "done", "waiting"),
                jiff::Timestamp::now() + SignedDuration::from_secs(60),
            );
            let value = state_value(journal_root).unwrap();
            assert_eq!(value["status"], status, "{status}");
            let detail = value["owner_state"]["detail"].as_str().unwrap_or_default();
            assert!(!detail.is_empty(), "{status} carries owner words");
            assert!(value.get("subscribe_url").is_none(), "{status}");
        }
    }

    fn post_owner(uri: &str) -> Request<Body> {
        let mut request = Request::builder()
            .method(axum::http::Method::POST)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        request.extensions_mut().insert(AccessBasis::Localhost);
        request
    }

    #[tokio::test]
    async fn the_owner_can_ask_to_bring_the_address_back_only_while_the_account_changed() {
        use crate::bridge_carrier::RegistrationHold;
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();
        std::fs::create_dir_all(journal_root.join("config")).unwrap();
        std::fs::create_dir_all(journal_root.join("mcp-endpoint")).unwrap();
        std::fs::write(
            journal_root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"enabled":true}}"#,
        )
        .unwrap();
        let replace = || {
            owner_routes(journal_root.to_path_buf())
                .oneshot(post_owner("/app/agents/api/solstone-me/account/replace"))
        };

        // No refusal on record, then a different refusal: nothing to bring back.
        assert_eq!(replace().await.unwrap().status(), StatusCode::CONFLICT);
        crate::owner_state::write_mcp_hold_state(
            journal_root,
            RegistrationHold::AddressNotReady,
            None,
            ("waiting", "waiting", "waiting"),
            jiff::Timestamp::now() + SignedDuration::from_secs(60),
        );
        assert_eq!(replace().await.unwrap().status(), StatusCode::CONFLICT);
        assert!(
            crate::sme_account_replace::pending_request(journal_root, jiff::Timestamp::now())
                .is_none()
        );

        crate::owner_state::write_mcp_hold_state(
            journal_root,
            RegistrationHold::AccountChanged,
            None,
            ("waiting", "waiting", "waiting"),
            jiff::Timestamp::now() + SignedDuration::from_secs(300),
        );
        let before = state_value(journal_root).unwrap();
        assert_eq!(before["status"], "account_changed");
        assert_eq!(before["sme_account"]["replace_pending"], false);
        let response = replace().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let after: Value = serde_json::from_slice(
            &axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(after["sme_account"]["replace_pending"], true);
        assert!(
            crate::sme_account_replace::pending_request(journal_root, jiff::Timestamp::now())
                .is_some()
        );

        // Turning solstone.me off withdraws the waiting click, and while it is
        // off a click is refused even with the refusal still on record.
        let mut off = Request::builder()
            .method(axum::http::Method::PUT)
            .uri("/app/agents/api/capability")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"enabled":false}"#))
            .unwrap();
        off.extensions_mut().insert(AccessBasis::Localhost);
        let off = owner_routes(journal_root.to_path_buf())
            .oneshot(off)
            .await
            .unwrap();
        assert!(off.status().is_success(), "{}", off.status());
        assert!(
            crate::sme_account_replace::pending_request(journal_root, jiff::Timestamp::now())
                .is_none()
        );
        assert_eq!(replace().await.unwrap().status(), StatusCode::CONFLICT);
        assert!(
            crate::sme_account_replace::pending_request(journal_root, jiff::Timestamp::now())
                .is_none()
        );
    }

    #[tokio::test]
    async fn the_notice_that_the_address_came_back_shows_until_dismissed() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();
        std::fs::create_dir_all(journal_root.join("mcp-endpoint")).unwrap();
        assert_eq!(
            state_value(journal_root).unwrap()["sme_account"]["replaced"],
            Value::Null
        );
        let at = "2026-11-03T12:00:00.12Z"
            .parse::<jiff::Timestamp>()
            .unwrap();
        crate::sme_account_replace::observe_replacement(
            journal_root,
            "aaaqeaye.solstone.me",
            "reported",
            Some(at),
            at,
        );
        let value = state_value(journal_root).unwrap();
        assert_eq!(
            value["sme_account"]["replaced"]["address"],
            "aaaqeaye.solstone.me"
        );
        assert_eq!(
            value["sme_account"]["replaced"]["replaced_at"],
            "2026-11-03T12:00:00.120Z"
        );
        let response = owner_routes(journal_root.to_path_buf())
            .oneshot(post_owner(
                "/app/agents/api/solstone-me/account/notice/dismiss",
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            state_value(journal_root).unwrap()["sme_account"]["replaced"],
            Value::Null
        );
    }

    #[test]
    fn state_projects_not_accepted_status_and_no_subscribe_url() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();
        std::fs::create_dir_all(journal_root.join("config")).unwrap();
        std::fs::create_dir_all(journal_root.join("mcp-endpoint")).unwrap();
        std::fs::write(
            journal_root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"enabled":true}}"#,
        )
        .unwrap();
        crate::owner_state::write_mcp_hold_state(
            journal_root,
            crate::bridge_carrier::RegistrationHold::NotAccepted,
            None,
            ("waiting", "waiting", "waiting"),
            jiff::Timestamp::now() + SignedDuration::from_secs(300),
        );

        let value = state_value(journal_root).unwrap();
        assert_eq!(value["status"], "not_accepted");
        assert!(
            value.get("subscribe_url").is_none(),
            "a refusal that is not about a subscription must not offer one"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn local_door_switch_writes_its_own_key_and_repairs_an_invalid_value() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();
        std::fs::create_dir_all(journal_root.join("config")).unwrap();
        std::fs::write(
            journal_root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"enabled":true,"local_door":"yes"}}"#,
        )
        .unwrap();
        let put = |enabled: bool| {
            let mut request = Request::builder()
                .method(axum::http::Method::PUT)
                .uri("/app/agents/api/local-door")
                .header("content-type", "application/json")
                .body(Body::from(format!(r#"{{"enabled":{enabled}}}"#)))
                .unwrap();
            request.extensions_mut().insert(AccessBasis::Localhost);
            owner_routes(journal_root.to_path_buf()).oneshot(request)
        };
        let config = || {
            serde_json::from_slice::<Value>(
                &std::fs::read(journal_root.join("config/journal.json")).unwrap(),
            )
            .unwrap()
        };

        let off = put(false).await.unwrap();
        assert_eq!(off.status(), StatusCode::OK);
        assert_eq!(config()["mcp_endpoint"]["local_door"], false);
        assert_eq!(
            config()["mcp_endpoint"]["enabled"],
            true,
            "the local door switch must not touch the solstone.me capability"
        );

        let on = put(true).await.unwrap();
        assert_eq!(on.status(), StatusCode::OK);
        assert_eq!(config()["mcp_endpoint"]["local_door"], true);
    }

    #[tokio::test]
    async fn owner_routes_are_absent_without_owner_provenance() {
        use axum::http::Method;
        use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};

        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        for route in ["/app/agents/api/state", "/app/agents/api/pairing"] {
            let hidden = owner_routes(temp.path().to_path_buf())
                .oneshot(Request::builder().uri(route).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(hidden.status(), StatusCode::NOT_FOUND);

            let mut peer_req = Request::builder().uri(route).body(Body::empty()).unwrap();
            peer_req.extensions_mut().insert(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            });
            let peer_res = owner_routes(temp.path().to_path_buf())
                .oneshot(peer_req)
                .await
                .unwrap();
            assert_eq!(peer_res.status(), StatusCode::NOT_FOUND);

            let mut request = Request::builder().uri(route).body(Body::empty()).unwrap();
            request.extensions_mut().insert(AccessBasis::Localhost);
            let visible = owner_routes(temp.path().to_path_buf())
                .oneshot(request)
                .await
                .unwrap();
            assert_eq!(visible.status(), StatusCode::OK);

            let cid = LinkedDeviceCid::try_from(
                "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            )
            .unwrap();

            let mut linked_req = Request::builder().uri(route).body(Body::empty()).unwrap();
            linked_req
                .extensions_mut()
                .insert(AccessBasis::LinkedDevice {
                    cid: cid.clone(),
                    carrier: Carrier::Direct,
                    leaf_spki: vec![0x30, 0x00],
                });
            let linked_res = owner_routes(temp.path().to_path_buf())
                .oneshot(linked_req)
                .await
                .unwrap();
            assert_eq!(linked_res.status(), StatusCode::OK);
        }
        let cid = LinkedDeviceCid::try_from(
            "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        )
        .unwrap();

        let mut linked_put = Request::builder()
            .method(Method::PUT)
            .uri("/app/agents/api/capability")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"enabled":true}"#))
            .unwrap();
        linked_put
            .extensions_mut()
            .insert(AccessBasis::LinkedDevice {
                cid,
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            });
        let put_res = owner_routes(temp.path().to_path_buf())
            .oneshot(linked_put)
            .await
            .unwrap();
        assert_eq!(put_res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(put_res.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["enabled"], true);
    }

    #[tokio::test]
    async fn state_projects_local_door_posture_and_connection_door_origin() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();
        std::fs::create_dir_all(journal_root.join("config")).unwrap();
        std::fs::create_dir_all(journal_root.join("mcp-endpoint")).unwrap();

        // 1. Unset config -> default is on, but no local-door-state.json -> not_running
        let value = state_value(journal_root).unwrap();
        assert_eq!(
            value["local_door"]["address"],
            solstone_core_journal_config::MCP_LOCAL_DOOR_RESOURCE
        );
        assert_eq!(value["local_door"]["enabled"], true);
        assert_eq!(value["local_door"]["listening"], false);
        assert_eq!(value["local_door"]["reason"], "not_running");

        // 2. Explicitly disabled config -> disabled
        std::fs::write(
            journal_root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"local_door":false}}"#,
        )
        .unwrap();
        crate::local_door::write_local_door_state(journal_root, false, Some("disabled"));
        let value = state_value(journal_root).unwrap();
        assert_eq!(value["local_door"]["enabled"], false);
        assert_eq!(value["local_door"]["listening"], false);
        assert_eq!(value["local_door"]["reason"], "disabled");

        // 3. Write fresh local door state
        std::fs::write(
            journal_root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"local_door":true}}"#,
        )
        .unwrap();
        crate::local_door::write_local_door_state(journal_root, true, None);
        let value = state_value(journal_root).unwrap();
        assert_eq!(value["local_door"]["enabled"], true);
        assert_eq!(value["local_door"]["listening"], true);
        assert!(value["local_door"]["reason"].is_null());
    }

    #[tokio::test]
    async fn reader_window_and_reason_passthrough_and_bound_canonical() {
        use crate::oauth::OAuthRuntime;
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();
        std::fs::create_dir_all(journal_root.join("config")).unwrap();
        std::fs::create_dir_all(journal_root.join("mcp-endpoint")).unwrap();

        let runtime = OAuthRuntime::new_bound(
            journal_root,
            solstone_core_journal_config::MCP_LOCAL_DOOR_ORIGIN.to_string(),
        );
        let binding = runtime.binding();
        assert_eq!(
            binding.canonical(),
            solstone_core_journal_config::MCP_LOCAL_DOOR_RESOURCE
        );

        let value = state_value(journal_root).unwrap();
        assert_eq!(value["local_door"]["address"], binding.canonical());
        assert_eq!(value["local_door"]["listening"], false);
        assert_eq!(value["local_door"]["reason"], "not_running");

        // Helper to write arbitrary LocalDoorState
        let write_custom_state =
            |listening: bool, observed_at: jiff::Timestamp, reason: Option<&str>| {
                let state = crate::local_door::LocalDoorState {
                    listening,
                    observed_at,
                    reason: reason.map(str::to_owned),
                };
                let path = journal_root.join(crate::local_door::LOCAL_DOOR_STATE_PATH);
                std::fs::write(path, serde_json::to_vec_pretty(&state).unwrap()).unwrap();
            };

        // 36s old -> not_running
        write_custom_state(
            true,
            jiff::Timestamp::now() - SignedDuration::from_secs(36),
            None,
        );
        let val = state_value(journal_root).unwrap();
        assert_eq!(val["local_door"]["listening"], false);
        assert_eq!(val["local_door"]["reason"], "not_running");

        // 6s future -> not_running
        write_custom_state(
            true,
            jiff::Timestamp::now() + SignedDuration::from_secs(6),
            None,
        );
        let val = state_value(journal_root).unwrap();
        assert_eq!(val["local_door"]["listening"], false);
        assert_eq!(val["local_door"]["reason"], "not_running");

        // 34s old -> valid record
        write_custom_state(
            true,
            jiff::Timestamp::now() - SignedDuration::from_secs(34),
            None,
        );
        let val = state_value(journal_root).unwrap();
        assert_eq!(val["local_door"]["listening"], true);
        assert!(val["local_door"]["reason"].is_null());

        // 4s future -> valid record
        write_custom_state(
            true,
            jiff::Timestamp::now() + SignedDuration::from_secs(4),
            None,
        );
        let val = state_value(journal_root).unwrap();
        assert_eq!(val["local_door"]["listening"], true);
        assert!(val["local_door"]["reason"].is_null());

        // Test every reason pass-through
        for reason in [
            "disabled",
            "port_in_use",
            "config_invalid",
            "config_unreadable",
            "not_running",
        ] {
            write_custom_state(false, jiff::Timestamp::now(), Some(reason));
            let val = state_value(journal_root).unwrap();
            assert_eq!(val["local_door"]["listening"], false);
            assert_eq!(val["local_door"]["reason"], reason);
        }
    }

    struct MockRawInterfaceSource {
        addrs: Vec<solstone_core_sol_link::pairing::addresses::RawInterfaceAddress>,
    }

    impl solstone_core_sol_link::pairing::addresses::RawInterfaceSource for MockRawInterfaceSource {
        fn enumerate(
            &self,
        ) -> Result<
            Vec<solstone_core_sol_link::pairing::addresses::RawInterfaceAddress>,
            solstone_core_sol_link::pairing::addresses::AddressError,
        > {
            Ok(self.addrs.clone())
        }
    }

    #[tokio::test]
    async fn owner_route_lan_ca_pem_download_and_isolation() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();

        // No basis -> 404
        let req_anon = Request::builder()
            .uri("/app/agents/api/lan-door/ca.pem")
            .body(Body::empty())
            .unwrap();
        let res_anon = owner_routes(journal_root.to_path_buf())
            .oneshot(req_anon)
            .await
            .unwrap();
        assert_eq!(res_anon.status(), StatusCode::NOT_FOUND);
        let bytes_anon = axum::body::to_bytes(res_anon.into_body(), usize::MAX)
            .await
            .unwrap();
        let body_anon = String::from_utf8_lossy(&bytes_anon);
        assert!(!body_anon.contains("CERTIFICATE") && !body_anon.contains("PRIVATE KEY"));

        // PairingPeer -> 404
        let mut req_peer = Request::builder()
            .uri("/app/agents/api/lan-door/ca.pem")
            .body(Body::empty())
            .unwrap();
        req_peer.extensions_mut().insert(AccessBasis::PairingPeer {
            carrier: solstone_core_convey_http::identity::Carrier::Direct,
        });
        let res_peer = owner_routes(journal_root.to_path_buf())
            .oneshot(req_peer)
            .await
            .unwrap();
        assert_eq!(res_peer.status(), StatusCode::NOT_FOUND);

        // Owner with no CA file -> 404
        let mut req_no_ca = Request::builder()
            .uri("/app/agents/api/lan-door/ca.pem")
            .body(Body::empty())
            .unwrap();
        req_no_ca.extensions_mut().insert(AccessBasis::Localhost);
        let res_no_ca = owner_routes(journal_root.to_path_buf())
            .oneshot(req_no_ca)
            .await
            .unwrap();
        assert_eq!(res_no_ca.status(), StatusCode::NOT_FOUND);
        assert!(res_no_ca.headers().get("content-disposition").is_none());

        // Ready reconcile
        let ip_admitted = [IpAddr::V4(Ipv4Addr::new(192, 168, 1, 10))];
        let identity = crate::lan_door::reconcile_lan_identity(journal_root, &ip_admitted);
        assert!(identity.selected.is_some());

        // Owner request after ready reconcile
        let mut req_owner = Request::builder()
            .uri("/app/agents/api/lan-door/ca.pem")
            .body(Body::empty())
            .unwrap();
        req_owner.extensions_mut().insert(AccessBasis::Localhost);
        let res_owner = owner_routes(journal_root.to_path_buf())
            .oneshot(req_owner)
            .await
            .unwrap();
        assert_eq!(res_owner.status(), StatusCode::OK);
        assert_eq!(
            res_owner.headers().get("content-type").unwrap(),
            "application/x-pem-file"
        );
        assert_eq!(
            res_owner.headers().get("content-disposition").unwrap(),
            "attachment; filename=\"solstone-lan-ca.pem\""
        );

        let bytes_owner = axum::body::to_bytes(res_owner.into_body(), usize::MAX)
            .await
            .unwrap();
        let body_owner = String::from_utf8_lossy(&bytes_owner);
        assert!(!body_owner.contains("PRIVATE KEY"));
        let entries = pem::parse_many(body_owner.as_bytes()).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].tag(), "CERTIFICATE");

        let ca_fp = crate::lan_door::compute_cert_fingerprint(entries[0].contents());
        let val = state_value(journal_root).unwrap();
        assert_eq!(val["lan_door"]["ca_fingerprint"], ca_fp);

        // WebPkiServerVerifier with downloaded CA as root verifies active leaf
        let mut roots = rustls::RootCertStore::empty();
        roots
            .add(rustls::pki_types::CertificateDer::from(
                entries[0].contents().to_vec(),
            ))
            .unwrap();
        let verifier = rustls::client::WebPkiServerVerifier::builder_with_provider(
            Arc::new(roots),
            Arc::new(rustls::crypto::aws_lc_rs::default_provider()),
        )
        .build()
        .unwrap();

        let leaf_pem =
            std::fs::read_to_string(journal_root.join(crate::lan_door::LAN_LEAF_PEM_PATH)).unwrap();
        let leaf_entries = pem::parse_many(&leaf_pem).unwrap();
        let leaf_der = rustls::pki_types::CertificateDer::from(leaf_entries[0].contents().to_vec());
        let server_name = rustls::pki_types::ServerName::IpAddress(ip_admitted[0].into());
        let now = rustls::pki_types::UnixTime::now();
        assert!(
            verifier
                .verify_server_cert(&leaf_der, &[], &server_name, &[], now)
                .is_ok()
        );

        // Status JSON, state JSON, and downloaded PEM contain no private key
        let status_json_str = serde_json::to_string(&val).unwrap();
        assert!(!status_json_str.contains("PRIVATE KEY"));
        if let Ok(state_file_str) =
            std::fs::read_to_string(journal_root.join(crate::lan_door::LAN_DOOR_STATE_PATH))
        {
            assert!(!state_file_str.contains("PRIVATE KEY"));
        }
    }

    #[tokio::test]
    async fn state_projects_lan_door_posture_addresses_and_urls() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();
        std::fs::create_dir_all(journal_root.join("config")).unwrap();
        std::fs::create_dir_all(journal_root.join("mcp-endpoint")).unwrap();

        let mock_iface = MockRawInterfaceSource {
            addrs: vec![
                solstone_core_sol_link::pairing::addresses::RawInterfaceAddress {
                    interface: "eth0".to_string(),
                    address: "192.168.1.50".parse().unwrap(),
                },
                solstone_core_sol_link::pairing::addresses::RawInterfaceAddress {
                    interface: "eth0".to_string(),
                    address: "fd00::1".parse().unwrap(),
                },
                solstone_core_sol_link::pairing::addresses::RawInterfaceAddress {
                    interface: "tun0".to_string(),
                    address: "100.64.0.1".parse().unwrap(),
                },
                solstone_core_sol_link::pairing::addresses::RawInterfaceAddress {
                    interface: "eth0".to_string(),
                    address: "8.8.8.8".parse().unwrap(),
                },
                solstone_core_sol_link::pairing::addresses::RawInterfaceAddress {
                    interface: "tun0".to_string(),
                    address: "8.8.4.4".parse().unwrap(),
                },
            ],
        };

        // 1. Off/default with no CA: enabled: false, listening: false, reason: "disabled", no fingerprint, no ca_fingerprint.
        let val = state_value(journal_root).unwrap();
        assert_eq!(val["lan_door"]["enabled"], false);
        assert_eq!(val["lan_door"]["listening"], false);
        assert_eq!(val["lan_door"]["reason"], "disabled");
        assert_eq!(val["lan_door"]["port"], 7660);
        assert!(val["lan_door"].get("fingerprint").is_none());
        assert!(val["lan_door"].get("ca_fingerprint").is_none());

        // Phase 1: Turn on lan_door in config, forged state fingerprint sha256:0123456789abcdef and no leaf.
        std::fs::write(
            journal_root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"lan_door":true}}"#,
        )
        .unwrap();

        let addr_states = vec![
            crate::lan_door::LanAddressState {
                address: "192.168.1.50".to_string(),
                listening: true,
                reason: None,
            },
            crate::lan_door::LanAddressState {
                address: "fd00::1".to_string(),
                listening: false,
                reason: Some("port_in_use".to_string()),
            },
        ];
        crate::lan_door::write_lan_door_state(
            journal_root,
            true,
            None,
            Some("sha256:0123456789abcdef"),
            Some(addr_states.clone()),
        );

        let val1 = state_value_with_iface(
            journal_root,
            &mock_iface,
            solstone_core_convey_http::window_catalog::ENGLISH,
        )
        .unwrap();
        assert_eq!(val1["lan_door"]["enabled"], true);
        assert_eq!(val1["lan_door"]["listening"], false); // no leaf -> door not listening
        assert_eq!(val1["lan_door"]["addresses"][0]["address"], "192.168.1.50");
        assert_eq!(val1["lan_door"]["addresses"][0]["listening"], false); // 192.168.1.50 not listening without leaf
        assert!(val1["lan_door"].get("fingerprint").is_none()); // no forged fingerprint echoed

        // Phase 2: Reconcile leaf for the admitted set
        let admitted = vec![
            IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)),
            IpAddr::V6(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 1)),
            IpAddr::V4(Ipv4Addr::new(100, 64, 0, 1)),
        ];
        let identity = crate::lan_door::reconcile_lan_identity(journal_root, &admitted);
        assert!(identity.selected.is_some());
        let expected_leaf_fp = identity.selected.unwrap().leaf_fingerprint.clone();

        // Fresh state file marking only 192.168.1.50 listening, fd00::1 port_in_use
        crate::lan_door::write_lan_door_state(
            journal_root,
            true,
            None,
            Some(&expected_leaf_fp),
            Some(addr_states),
        );

        let val2 = state_value_with_iface(
            journal_root,
            &mock_iface,
            solstone_core_convey_http::window_catalog::ENGLISH,
        )
        .unwrap();
        assert_eq!(val2["lan_door"]["enabled"], true);
        assert_eq!(val2["lan_door"]["listening"], true);
        assert_eq!(val2["lan_door"]["fingerprint"], expected_leaf_fp);
        assert!(val2["lan_door"].get("ca_fingerprint").is_some());

        let addrs = val2["lan_door"]["addresses"].as_array().unwrap();
        assert_eq!(addrs.len(), 3);
        assert_eq!(addrs[0]["address"], "192.168.1.50");
        assert_eq!(addrs[0]["listening"], true);
        assert_eq!(addrs[1]["address"], "fd00::1");
        assert_eq!(addrs[1]["listening"], false);
        assert_eq!(addrs[1]["reason"], "port_in_use");
        assert_eq!(addrs[2]["address"], "100.64.0.1");
        assert_eq!(addrs[2]["listening"], false);

        let urls: Vec<&str> = val2["lan_door"]["urls"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(
            urls,
            vec![
                "https://192.168.1.50:7660/mcp",
                "https://[fd00::1]:7660/mcp",
                "https://100.64.0.1:7660/mcp",
            ]
        );
    }

    #[tokio::test]
    async fn state_projects_enumeration_error_without_state_mutation() {
        struct FailingInterfaceSource;
        impl solstone_core_sol_link::pairing::addresses::RawInterfaceSource for FailingInterfaceSource {
            fn enumerate(
                &self,
            ) -> Result<
                Vec<solstone_core_sol_link::pairing::addresses::RawInterfaceAddress>,
                solstone_core_sol_link::pairing::addresses::AddressError,
            > {
                Err(
                    solstone_core_sol_link::pairing::addresses::AddressError::Enumeration(
                        std::io::Error::other("simulated error"),
                    ),
                )
            }
        }

        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let journal_root = temp.path();
        std::fs::create_dir_all(journal_root.join("config")).unwrap();
        std::fs::create_dir_all(journal_root.join("mcp-endpoint")).unwrap();

        std::fs::write(
            journal_root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"lan_door":true}}"#,
        )
        .unwrap();

        // Write a ready reconcile first and initial state
        let admitted = vec![IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50))];
        let identity = crate::lan_door::reconcile_lan_identity(journal_root, &admitted);
        assert!(identity.selected.is_some());
        crate::lan_door::write_lan_door_state(journal_root, false, Some("retrying"), None, None);

        let state_bytes_before =
            std::fs::read(journal_root.join(crate::lan_door::LAN_DOOR_STATE_PATH)).unwrap();

        let val = state_value_with_iface(
            journal_root,
            &FailingInterfaceSource,
            solstone_core_convey_http::window_catalog::ENGLISH,
        )
        .unwrap();
        assert_eq!(val["lan_door"]["listening"], false);
        assert_eq!(val["lan_door"]["reason"], "enumeration_failed");
        assert_eq!(val["lan_door"]["addresses"], json!([]));
        assert!(val["lan_door"].get("fingerprint").is_none());
        assert!(val["lan_door"].get("ca_fingerprint").is_some());

        let state_bytes_after =
            std::fs::read(journal_root.join(crate::lan_door::LAN_DOOR_STATE_PATH)).unwrap();
        assert_eq!(state_bytes_before, state_bytes_after);
    }

    #[test]
    fn byo_state_json_disabled_limits() {
        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-byo-state-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        let config_dir = root.join("config");
        std::fs::create_dir_all(&config_dir).unwrap();
        std::fs::write(
            config_dir.join("journal.json"),
            serde_json::to_string(&serde_json::json!({
                "mcp_endpoint": {
                    "byo_hostname": {
                        "hostname": "mcp.example.com",
                        "enabled": false,
                        "generation": 1
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();

        // Write door state with socket_listening: true
        let state = crate::byo_door::ByoDoorState {
            hostname: Some("mcp.example.com".to_string()),
            enabled: true,
            generation: 1,
            account_uri: Some("https://acme-v02.api.letsencrypt.org/acme/acct/12345".to_string()),
            caa: Some("admitted".to_string()),
            dns_verdict: Some("admitted".to_string()),
            dns_observed_at: Some(jiff::Timestamp::now()),
            dns_addresses: Vec::new(),
            relay_state: "none".to_string(),
            relay_detail: None,
            relay_observed_at: None,
            socket_listening: true,
            certificate_active: true,
            socket_path: Some(
                root.join("mcp-endpoint/byo/ingress.sock")
                    .to_string_lossy()
                    .to_string(),
            ),
            socket_blocker: None,
            next_action: None,
            observed_at: jiff::Timestamp::now(),
        };
        crate::byo_door::write_byo_door_state(root, &state);

        let val = state_value(root).unwrap();
        assert_eq!(val["byo"]["hostname"], "mcp.example.com");
        assert_eq!(val["byo"]["enabled"], false);
        assert_eq!(val["byo"]["generation"], 1);
        assert_eq!(val["byo"]["socket_listening"], false);

        let limits: Vec<&str> = val["byo"]["limits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert!(limits.contains(&"forwarder_reads_plaintext"));
        assert!(limits.contains(&"owner_dns_control_required"));
        assert_eq!(
            val["byo"]["ingress"],
            if cfg!(any(windows, target_os = "ios", target_os = "android")) {
                "loopback"
            } else {
                "socket"
            }
        );
        assert_eq!(
            val["byo"]["socket_path"],
            crate::byo_door::ingress_address(root).as_str()
        );
    }

    #[test]
    fn byo_owner_state_does_not_report_a_stale_or_other_generation_socket() {
        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-byo-heartbeat-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"byo_hostname":{"hostname":"mcp.example.com","enabled":true,"generation":2}}}"#,
        )
        .unwrap();
        let mut state = crate::byo_door::ByoDoorState {
            hostname: Some("mcp.example.com".to_string()),
            enabled: true,
            generation: 1,
            account_uri: None,
            caa: Some("admitted".to_string()),
            dns_verdict: Some("admitted".to_string()),
            dns_observed_at: Some(jiff::Timestamp::now()),
            dns_addresses: Vec::new(),
            relay_state: "none".to_string(),
            relay_detail: None,
            relay_observed_at: None,
            socket_listening: true,
            certificate_active: false,
            socket_path: None,
            socket_blocker: None,
            next_action: None,
            observed_at: jiff::Timestamp::now(),
        };
        crate::byo_door::write_byo_door_state(root, &state);
        let other_generation = state_value(root).unwrap();
        assert_eq!(other_generation["byo"]["socket_listening"], false);
        assert_eq!(other_generation["byo"]["dns_verdict"], "unchecked");

        state.generation = 2;
        state.observed_at = jiff::Timestamp::now() - SignedDuration::from_secs(10);
        crate::byo_door::write_byo_door_state(root, &state);
        let stale = state_value(root).unwrap();
        assert_eq!(stale["byo"]["socket_listening"], false);
        assert_eq!(stale["byo"]["dns_verdict"], "unchecked");
    }

    #[tokio::test]
    async fn owner_api_pairing_generate_validates_door_and_preserves_oauth_file_on_refusal() {
        use axum::body::to_bytes;

        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-owner-pairing-test-")
            .tempdir_in("/var/tmp")
            .unwrap();
        let root = dir.path();
        let journal = Arc::new(root.to_path_buf());
        let oauth_path = root.join("mcp-endpoint/oauth.json");

        // 1. Empty body -> 400
        let resp = generate_pairing(Extension(journal.clone()), axum::body::Bytes::new()).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        assert!(!oauth_path.exists());

        // 2. Missing door field -> 400
        let resp =
            generate_pairing(Extension(journal.clone()), axum::body::Bytes::from(r#"{}"#)).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        assert!(!oauth_path.exists());

        // 3. Non-string door -> 400
        let resp = generate_pairing(
            Extension(journal.clone()),
            axum::body::Bytes::from(r#"{"door": 123}"#),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        assert!(!oauth_path.exists());

        // 4. Invalid door symbol -> 400
        let resp = generate_pairing(
            Extension(journal.clone()),
            axum::body::Bytes::from(r#"{"door": "unsupported"}"#),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        assert!(!oauth_path.exists());

        // 5. Raw LAN resource string -> 400
        let resp = generate_pairing(
            Extension(journal.clone()),
            axum::body::Bytes::from(r#"{"door": "urn:solstone:mcp-door:lan"}"#),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        assert!(!oauth_path.exists());

        // 6. Valid door "relay" -> 200
        let resp = generate_pairing(
            Extension(journal.clone()),
            axum::body::Bytes::from(r#"{"door": "relay"}"#),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
        assert!(oauth_path.exists());
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["door"], "relay");
        assert!(val.get("code").is_some());
        assert!(val.get("expires_at").is_some());
        assert!(val.get("generation").is_some());
        let now_ts: jiff::Timestamp = val["now"].as_str().unwrap().parse().unwrap();
        let exp_ts: jiff::Timestamp = val["expires_at"].as_str().unwrap().parse().unwrap();
        assert!(
            (598..=600).contains(&exp_ts.duration_since(now_ts).as_secs()),
            "expected ~600s TTL, got {}",
            exp_ts.duration_since(now_ts).as_secs()
        );

        let bytes_after_relay = std::fs::read(&oauth_path).unwrap();

        // 7. Invalid request when oauth.json already exists -> leaves file byte-identical
        let resp = generate_pairing(
            Extension(journal.clone()),
            axum::body::Bytes::from(r#"{"door": "invalid"}"#),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let bytes_after_refusal = std::fs::read(&oauth_path).unwrap();
        assert_eq!(bytes_after_relay, bytes_after_refusal);

        // 8. Valid door "local" -> 200
        let resp = generate_pairing(
            Extension(journal.clone()),
            axum::body::Bytes::from(r#"{"door": "local"}"#),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["door"], "local");

        // 9. Valid door "byo" when hostname is configured -> 200
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"byo_hostname":{"hostname":"mcp.example.com","enabled":true,"generation":1}}}"#,
        )
        .unwrap();
        let resp = generate_pairing(
            Extension(journal.clone()),
            axum::body::Bytes::from(r#"{"door": "byo"}"#),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["door"], "byo");
    }

    #[test]
    fn caa_record_format_and_policy_admission() {
        let account_uri = "https://acme-v02.api.letsencrypt.org/acme/acct/12345";
        let caa_record_str = format!(
            "0 issue \"letsencrypt.org; accounturi={account_uri}; validationmethods=tls-alpn-01\""
        );

        let parts: Vec<&str> = caa_record_str.splitn(3, ' ').collect();
        assert_eq!(parts.len(), 3);
        let flags: u8 = parts[0].parse().unwrap();
        assert_eq!(flags, 0);
        let tag = parts[1];
        assert_eq!(tag, "issue");
        let val_unquoted = parts[2].trim_matches('"');
        assert_eq!(
            val_unquoted,
            format!("letsencrypt.org; accounturi={account_uri}; validationmethods=tls-alpn-01")
        );

        let mut records_by_domain = std::collections::HashMap::new();
        records_by_domain.insert(
            "mcp.example.com".to_string(),
            crate::byo_dns::HostDnsRecords {
                a: vec![std::net::Ipv4Addr::new(203, 0, 113, 10)],
                aaaa: Vec::new(),
                cname: Vec::new(),
                caa: vec![crate::byo_dns::CaaRecord {
                    flags,
                    tag: tag.to_string(),
                    value: val_unquoted.to_string(),
                }],
            },
        );

        let verdict = crate::byo_dns::evaluate_byo_dns_policy(
            "mcp.example.com",
            account_uri,
            &records_by_domain,
            jiff::Timestamp::now(),
        );
        assert_eq!(verdict.code, crate::byo_dns::DnsVerdictCode::Admitted);
    }

    #[test]
    fn byo_owner_state_projection_diagnostics_and_relay_expiry() {
        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-byo-proj-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"byo_hostname":{"hostname":"mcp.example.com","enabled":true,"generation":1},"byo_relay":{"address":"203.0.113.10","port":22}}}"#,
        )
        .unwrap();

        // 1. Current lookup_error file with empty addresses -> empty diagnostics
        let mut door_state = crate::byo_door::ByoDoorState {
            hostname: Some("mcp.example.com".to_string()),
            enabled: true,
            generation: 1,
            account_uri: None,
            caa: None,
            dns_verdict: Some("lookup_error".to_string()),
            dns_observed_at: Some(jiff::Timestamp::now()),
            dns_addresses: Vec::new(),
            relay_state: "connected".to_string(),
            relay_detail: None,
            relay_observed_at: Some(jiff::Timestamp::now()),
            socket_listening: true,
            certificate_active: false,
            socket_path: None,
            socket_blocker: None,
            next_action: None,
            observed_at: jiff::Timestamp::now(),
        };
        crate::byo_door::write_byo_door_state(root, &door_state);
        let val = state_value(root).unwrap();
        assert_eq!(val["byo"]["diagnostics"], json!([]));
        assert_eq!(val["byo"]["relay"]["state"], "connected");

        // 2. Current admitted file whose dns_addresses do not match relay -> ["address_mismatch"]
        door_state.dns_verdict = Some("admitted".to_string());
        door_state.dns_addresses = vec!["198.51.100.5".to_string()];
        crate::byo_door::write_byo_door_state(root, &door_state);
        let val = state_value(root).unwrap();
        assert_eq!(val["byo"]["diagnostics"], json!(["address_mismatch"]));

        // 3. A connected file with observed_at older than 5 seconds projects relay.state "none"
        door_state.observed_at = jiff::Timestamp::now() - SignedDuration::from_secs(6);
        crate::byo_door::write_byo_door_state(root, &door_state);
        let val = state_value(root).unwrap();
        assert_eq!(val["byo"]["relay"]["state"], "none");
    }

    #[tokio::test]
    async fn byo_config_and_relay_mutations() {
        use axum::body::to_bytes;

        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-byo-mut-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        let journal = Arc::new(root.to_path_buf());
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"byo_hostname":{"hostname":"initial.example.com","enabled":false,"generation":1},"byo_relay":{"address":"203.0.113.10","port":22}}}"#,
        )
        .unwrap();

        // 1. Hostname save keeps byo_relay
        let resp = set_byo_hostname(
            Extension(journal.clone()),
            Json(SetByoRequest {
                hostname: Some("updated.example.com".to_string()),
                enabled: false,
            }),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
        let cfg = read_journal_config(root).unwrap();
        let relay = solstone_core_journal_config::byo_relay_config(&cfg);
        assert!(
            matches!(relay, solstone_core_journal_config::ByoRelayConfig::Valid { address, port } if address == "203.0.113.10".parse::<std::net::Ipv4Addr>().unwrap() && port == 22)
        );

        // 2. PUT private address returns relay_address_not_public and does not write
        let resp = set_byo_relay(
            Extension(journal.clone()),
            Json(json!({"address": "192.168.1.1", "port": 22})),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["code"], "relay_address_not_public");
        let cfg = read_journal_config(root).unwrap();
        let relay = solstone_core_journal_config::byo_relay_config(&cfg);
        assert!(
            matches!(relay, solstone_core_journal_config::ByoRelayConfig::Valid { address, .. } if address == "203.0.113.10".parse::<std::net::Ipv4Addr>().unwrap())
        );

        // 3. Bad port returns relay_port_invalid
        let resp = set_byo_relay(
            Extension(journal.clone()),
            Json(json!({"address": "203.0.113.20", "port": 70000})),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["code"], "relay_port_invalid");

        // 4. Hostname removal deletes byo_relay
        let resp = remove_byo_hostname(Extension(journal.clone())).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let cfg = read_journal_config(root).unwrap();
        let relay = solstone_core_journal_config::byo_relay_config(&cfg);
        assert!(matches!(
            relay,
            solstone_core_journal_config::ByoRelayConfig::Absent
        ));
    }

    #[tokio::test]
    async fn byo_dns_check_writes_no_door_file_and_uses_override() {
        let _serial = crate::byo_dns::BYO_TEST_SERIAL.lock().await;
        struct ResetDnsOverride;
        impl Drop for ResetDnsOverride {
            fn drop(&mut self) {
                if let Ok(mut value) = crate::byo_dns::TEST_VERDICT_OVERRIDE.write() {
                    *value = None;
                }
            }
        }
        let _reset = ResetDnsOverride;
        use axum::body::to_bytes;

        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-byo-dns-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        let journal = Arc::new(root.to_path_buf());
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"byo_hostname":{"hostname":"mcp.example.com","enabled":true,"generation":1},"byo_relay":{"address":"203.0.113.10","port":22}}}"#,
        )
        .unwrap();

        *crate::byo_dns::TEST_VERDICT_OVERRIDE.write().unwrap() = Some((
            crate::byo_dns::DnsVerdict::new(
                crate::byo_dns::DnsVerdictCode::Admitted,
                jiff::Timestamp::now(),
            ),
            vec!["203.0.113.10".to_string()],
        ));

        let door_path = root.join(crate::byo_door::BYO_DOOR_STATE_PATH);
        assert!(!door_path.exists());

        let resp = byo_dns_check(Extension(journal.clone())).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["verdict"], "admitted");
        assert_eq!(val["addresses"], json!(["203.0.113.10"]));
        assert_eq!(val["diagnostics"], json!([]));

        assert!(!door_path.exists());
    }

    #[tokio::test]
    async fn byo_relay_check_codes() {
        use axum::body::to_bytes;

        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-byo-check-test-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        let journal = Arc::new(root.to_path_buf());

        // 1. Relay not configured
        let resp = byo_relay_check(Extension(journal.clone())).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["code"], "relay_not_configured");

        // 2. Configured and bound in state:
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"mcp_endpoint":{"byo_hostname":{"hostname":"mcp.example.com","enabled":true,"generation":1},"byo_relay":{"address":"203.0.113.10","port":22}}}"#,
        )
        .unwrap();
        let mut state = crate::byo_door::ByoDoorState {
            hostname: Some("mcp.example.com".to_string()),
            enabled: true,
            generation: 1,
            account_uri: None,
            caa: None,
            dns_verdict: None,
            dns_observed_at: None,
            dns_addresses: Vec::new(),
            relay_state: "connecting".to_string(),
            relay_detail: None,
            relay_observed_at: Some(jiff::Timestamp::now()),
            socket_listening: true,
            certificate_active: false,
            socket_path: None,
            socket_blocker: None,
            next_action: None,
            observed_at: jiff::Timestamp::now(),
        };
        crate::byo_door::write_byo_door_state(root, &state);

        let resp = byo_relay_check(Extension(journal.clone())).await;
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["code"], "relay_connecting");

        state.relay_state = "connected".to_string();
        crate::byo_door::write_byo_door_state(root, &state);
        let resp = byo_relay_check(Extension(journal.clone())).await;
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["code"], "relay_ok");

        state.relay_state = "unreachable".to_string();
        crate::byo_door::write_byo_door_state(root, &state);
        let resp = byo_relay_check(Extension(journal.clone())).await;
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["code"], "relay_unreachable");

        state.relay_state = "auth_refused".to_string();
        crate::byo_door::write_byo_door_state(root, &state);
        let resp = byo_relay_check(Extension(journal.clone())).await;
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["code"], "relay_auth_refused");

        state.relay_state = "forward_refused".to_string();
        crate::byo_door::write_byo_door_state(root, &state);
        let resp = byo_relay_check(Extension(journal.clone())).await;
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["code"], "relay_forward_refused");

        state.relay_state = "host_key_changed".to_string();
        crate::byo_door::write_byo_door_state(root, &state);
        let resp = byo_relay_check(Extension(journal.clone())).await;
        let body = to_bytes(resp.into_body(), 1024).await.unwrap();
        let val: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(val["code"], "relay_host_key_changed");
    }

    #[tokio::test]
    async fn owner_pause_and_resume_for_oauth_and_bearer() {
        use std::fs;

        struct ClockResetGuard;
        impl Drop for ClockResetGuard {
            fn drop(&mut self) {
                crate::oauth::store::set_routine_now(None);
            }
        }
        let _guard = ClockResetGuard;

        let base_now = 1_800_000_000_i64;
        crate::oauth::store::set_routine_now(Some(base_now));

        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = temp.path();
        let journal = Arc::new(root.to_path_buf());

        // Setup OAuth grant
        let relay = crate::oauth::OAuthRuntime::new(root, "https://mcp.test".to_owned());
        let binding = relay.binding();
        let client = relay
            .store
            .register_client(
                "https://client.example/oauth_agent.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("Test Agent".to_owned()),
                &relay.source_cohort(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1))),
            )
            .unwrap();
        let pairing = relay
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(b"verifier-123"));
        let transaction = relay
            .store
            .create_transaction_with_generation(
                &client.id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
                binding.stored_grant_generation(),
            )
            .unwrap();
        let authorization = relay
            .store
            .complete_pairing_with_permission(
                &transaction,
                &pairing.code,
                Some(ReadPermission {
                    categories: vec!["facets".to_owned()],
                    scope: ReadScope::Facets {
                        ids: vec!["facet-1".to_owned()],
                    },
                }),
                &binding,
            )
            .unwrap();
        let tokens = relay
            .store
            .redeem_authorization_code(
                &authorization.code,
                &client.client_id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "verifier-123",
                &binding,
            )
            .unwrap();
        let oauth_id = tokens.token_id;

        // Setup bearer token
        let token_store = TokenStore::open(root);
        let _bearer = token_store.create("Test Bearer").unwrap();
        let bearer_id = token_store
            .list()
            .unwrap()
            .into_iter()
            .find(|t| t.label == "Test Bearer")
            .unwrap()
            .id;
        PermissionStore::open(root)
            .set_permission(
                &format!("bearer:{}", bearer_id),
                ReadPermission {
                    categories: vec!["entities".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();

        // 1. Missing or non-bool `paused` is 400 and does not change agent-state.json
        let state_before_invalid = std::fs::read(root.join("mcp-endpoint/agent-state.json")).ok();
        let resp_missing = set_pause(
            Extension(journal.clone()),
            Path(("oauth".to_string(), oauth_id.clone())),
            Ok(Json(json!({}))),
        )
        .await;
        assert_eq!(resp_missing.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            std::fs::read(root.join("mcp-endpoint/agent-state.json")).ok(),
            state_before_invalid
        );

        let resp_nonbool = set_pause(
            Extension(journal.clone()),
            Path(("oauth".to_string(), oauth_id.clone())),
            Ok(Json(json!({"paused": "true"}))),
        )
        .await;
        assert_eq!(resp_nonbool.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            std::fs::read(root.join("mcp-endpoint/agent-state.json")).ok(),
            state_before_invalid
        );

        // 2. `paused: true` on `oauth/<id>` writes evaluation `hold` without changing `generation`,
        // then an `owner_pause` row. `state_value` for that connection is `{"by":"owner","since":...}`
        // and `paused_attempts` is `{"count":0,"last_at":null}`. `created_at` is unchanged.
        // There is no `paired_at` key.
        let perm_before = PermissionStore::open(root)
            .read()
            .unwrap()
            .permissions
            .into_iter()
            .find(|p| p.connection == format!("oauth:{}", oauth_id))
            .unwrap();
        let gen_before = perm_before.generation;
        let oauth_created_at = state_value(root).unwrap()["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["key"] == format!("oauth:{}", oauth_id))
            .unwrap()["created_at"]
            .clone();

        let resp_pause_oauth = set_pause(
            Extension(journal.clone()),
            Path(("oauth".to_string(), oauth_id.clone())),
            Ok(Json(json!({"paused": true}))),
        )
        .await;
        assert_eq!(resp_pause_oauth.status(), StatusCode::OK);

        let perm_after = PermissionStore::open(root)
            .read()
            .unwrap()
            .permissions
            .into_iter()
            .find(|p| p.connection == format!("oauth:{}", oauth_id))
            .unwrap();
        assert_eq!(perm_after.generation, gen_before);
        assert_eq!(perm_after.evaluation, "hold");

        let state = state_value(root).unwrap();
        let conn = state["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["key"] == format!("oauth:{}", oauth_id))
            .unwrap()
            .clone();
        assert_eq!(conn["paused"]["by"], "owner");
        let owner_since = conn["paused"]["since"].as_str().unwrap().to_string();
        assert_eq!(
            conn["paused_attempts"],
            json!({"count": 0, "last_at": Value::Null})
        );
        assert_eq!(conn["created_at"], oauth_created_at);
        assert!(conn.get("paired_at").is_none());

        // 3. Snapshot `mcp-endpoint/tokens.json` before and after a bearer pause.
        // The bytes match. The bearer row is `by: owner`. Bearer `refresh` does not exist;
        // do not invent an idle pause. With the clock moved past 30 days, `state_value` for the bearer
        // is still `by: owner`, not `idle`.
        let tokens_path = root.join("mcp-endpoint/tokens.json");
        let tokens_bytes_before = fs::read(&tokens_path).unwrap();

        let resp_pause_bearer = set_pause(
            Extension(journal.clone()),
            Path(("bearer".to_string(), bearer_id.clone())),
            Ok(Json(json!({"paused": true}))),
        )
        .await;
        assert_eq!(resp_pause_bearer.status(), StatusCode::OK);
        let tokens_bytes_after = fs::read(&tokens_path).unwrap();
        assert_eq!(tokens_bytes_before, tokens_bytes_after);

        let state = state_value(root).unwrap();
        let bearer_conn = state["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["key"] == format!("bearer:{}", bearer_id))
            .unwrap();
        assert_eq!(bearer_conn["paused"]["by"], "owner");

        crate::oauth::store::set_routine_now(Some(base_now + 31 * 86400));
        let state_31d = state_value(root).unwrap();
        let bearer_conn_31d = state_31d["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["key"] == format!("bearer:{}", bearer_id))
            .unwrap();
        assert_eq!(bearer_conn_31d["paused"]["by"], "owner");

        // 4. Move the clock past the oauth grant's `refresh_expires_at` while the owner pause remains.
        // `state_value` is still `by: owner` with the owner's `since`, not `idle`.
        let oauth_expiry = relay
            .store
            .grant_refresh_expires_at(&oauth_id)
            .unwrap()
            .unwrap();
        crate::oauth::store::set_routine_now(Some(oauth_expiry.as_second() + 10));
        let state_post_expiry = state_value(root).unwrap();
        let oauth_conn_post_expiry = state_post_expiry["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["key"] == format!("oauth:{}", oauth_id))
            .unwrap();
        assert_eq!(oauth_conn_post_expiry["paused"]["by"], "owner");
        assert_eq!(oauth_conn_post_expiry["paused"]["since"], owner_since);

        // 5. `paused: false` on that oauth id sets `refresh_expires_at` to the pinned now + `REFRESH_TTL_SECS`
        // (read it back with `grant_refresh_expires_at`), removes the owner-pause row, and sets evaluation
        // back to `enforce`. Generation is still the pre-pause value unless a permission save happened.
        // `state_value` `paused` is null and `paused_attempts` is count 0.
        let resp_resume_oauth = set_pause(
            Extension(journal.clone()),
            Path(("oauth".to_string(), oauth_id.clone())),
            Ok(Json(json!({"paused": false}))),
        )
        .await;
        assert_eq!(resp_resume_oauth.status(), StatusCode::OK);

        let new_expiry = relay
            .store
            .grant_refresh_expires_at(&oauth_id)
            .unwrap()
            .unwrap();
        let expected_expiry = (oauth_expiry.as_second() + 10) + 30 * 86400;
        assert_eq!(new_expiry.as_second(), expected_expiry);
        assert!(
            crate::agent_state::is_owner_paused(root, &format!("oauth:{}", oauth_id))
                .unwrap()
                .is_none()
        );

        let perm_resumed = PermissionStore::open(root)
            .read()
            .unwrap()
            .permissions
            .into_iter()
            .find(|p| p.connection == format!("oauth:{}", oauth_id))
            .unwrap();
        assert_eq!(perm_resumed.evaluation, "enforce");
        assert_eq!(perm_resumed.generation, gen_before);

        let state_resumed = state_value(root).unwrap();
        let oauth_conn_resumed = state_resumed["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["key"] == format!("oauth:{}", oauth_id))
            .unwrap();
        assert!(oauth_conn_resumed["paused"].is_null());
        assert_eq!(oauth_conn_resumed["paused_attempts"]["count"], 0);

        // 6. Bearer resume clears the owner-pause row and sets evaluation to `enforce`.
        // `tokens.json` bytes stay the same as after create.
        let resp_resume_bearer = set_pause(
            Extension(journal.clone()),
            Path(("bearer".to_string(), bearer_id.clone())),
            Ok(Json(json!({"paused": false}))),
        )
        .await;
        assert_eq!(resp_resume_bearer.status(), StatusCode::OK);
        assert!(
            crate::agent_state::is_owner_paused(root, &format!("bearer:{}", bearer_id))
                .unwrap()
                .is_none()
        );
        let perm_bearer_resumed = PermissionStore::open(root)
            .read()
            .unwrap()
            .permissions
            .into_iter()
            .find(|p| p.connection == format!("bearer:{}", bearer_id))
            .unwrap();
        assert_eq!(perm_bearer_resumed.evaluation, "enforce");
        assert_eq!(fs::read(&tokens_path).unwrap(), tokens_bytes_before);

        // 7. `set_permission` while owner-paused leaves evaluation `hold` and bumps generation.
        // `clear_permission` leaves evaluation `hold` and `read` null.
        // A side-store file that is not JSON makes `set_permission` on an existing record
        // keep that record's evaluation string, and makes `set_permission` with no record
        // create one carrying the downgrade guard, so a new connection is never refused.
        let _ = set_pause(
            Extension(journal.clone()),
            Path(("oauth".to_string(), oauth_id.clone())),
            Ok(Json(json!({"paused": true}))),
        )
        .await;
        let p_store = PermissionStore::open(root);
        let updated_perm = p_store
            .set_permission(
                &format!("oauth:{}", oauth_id),
                ReadPermission {
                    categories: vec!["entities".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();
        assert_eq!(updated_perm.evaluation, "hold");
        assert_eq!(updated_perm.generation, gen_before + 1);

        let cleared = p_store
            .clear_permission(&format!("oauth:{}", oauth_id))
            .unwrap();
        assert!(cleared);
        let rec = p_store
            .read()
            .unwrap()
            .permissions
            .into_iter()
            .find(|p| p.connection == format!("oauth:{}", oauth_id))
            .unwrap();
        assert_eq!(rec.evaluation, "hold");
        assert!(rec.read.is_none());

        // Invalid JSON side-store:
        fs::write(root.join("mcp-endpoint/agent-state.json"), b"invalid json").unwrap();
        let eval_before_fault = rec.evaluation.clone();
        let updated_fault = p_store
            .set_permission(
                &format!("oauth:{}", oauth_id),
                ReadPermission {
                    categories: vec!["entities".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();
        assert_eq!(updated_fault.evaluation, eval_before_fault);

        let new_under_fault = p_store
            .set_permission(
                "oauth:nonexistent",
                ReadPermission {
                    categories: vec!["entities".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();
        assert_eq!(new_under_fault.evaluation, "hold");
        assert_eq!(new_under_fault.generation, 1);

        // 8. A pairing POST with `{"door":"relay","agent":"bearer:<id>"}` is 400 and creates no pairing code.
        fs::remove_file(root.join("mcp-endpoint/agent-state.json")).unwrap();
        let bad_pairing_body = axum::body::Bytes::from(format!(
            r#"{{"door":"relay","agent":"bearer:{}"}}"#,
            bearer_id
        ));
        let bad_pairing_resp = generate_pairing(Extension(journal.clone()), bad_pairing_body).await;
        assert_eq!(bad_pairing_resp.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn pausing_a_connection_that_does_not_exist_is_refused_and_writes_nothing() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = temp.path();
        let journal = Arc::new(root.to_path_buf());
        for kind in ["oauth", "bearer"] {
            let response = set_pause(
                Extension(journal.clone()),
                Path((kind.to_string(), "no-such-connection".to_string())),
                Ok(Json(json!({"paused": true}))),
            )
            .await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND);
        }
        assert!(!root.join("mcp-endpoint/agent-state.json").exists());
    }

    #[tokio::test]
    async fn resume_clears_a_leftover_hold_for_oauth_and_bearer() {
        use std::fs;

        struct ClockResetGuard;
        impl Drop for ClockResetGuard {
            fn drop(&mut self) {
                crate::oauth::store::set_routine_now(None);
            }
        }
        let _guard = ClockResetGuard;

        let base_now = 1_800_000_000_i64;
        crate::oauth::store::set_routine_now(Some(base_now));

        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = temp.path();
        let journal = Arc::new(root.to_path_buf());

        // Setup OAuth grant
        let relay = crate::oauth::OAuthRuntime::new(root, "https://mcp.test".to_owned());
        let binding = relay.binding();
        let client = relay
            .store
            .register_client(
                "https://client.example/oauth_agent.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("Test Agent".to_owned()),
                &relay.source_cohort(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1))),
            )
            .unwrap();
        let pairing = relay
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(b"verifier-123"));
        let transaction = relay
            .store
            .create_transaction_with_generation(
                &client.id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
                binding.stored_grant_generation(),
            )
            .unwrap();
        let authorization = relay
            .store
            .complete_pairing_with_permission(
                &transaction,
                &pairing.code,
                Some(ReadPermission {
                    categories: vec!["facets".to_owned()],
                    scope: ReadScope::WholeJournal,
                }),
                &binding,
            )
            .unwrap();
        let tokens = relay
            .store
            .redeem_authorization_code(
                &authorization.code,
                &client.client_id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "verifier-123",
                &binding,
            )
            .unwrap();
        let oauth_id = tokens.token_id;

        // Setup bearer token
        let token_store = TokenStore::open(root);
        let _bearer = token_store.create("Test Bearer").unwrap();
        let bearer_id = token_store
            .list()
            .unwrap()
            .into_iter()
            .find(|t| t.label == "Test Bearer")
            .unwrap()
            .id;
        PermissionStore::open(root)
            .set_permission(
                &format!("bearer:{}", bearer_id),
                ReadPermission {
                    categories: vec!["entities".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();

        // 1. Resume of a never-paused oauth grant whose evaluation is "enforce" returns 200 and leaves mcp-endpoint/permissions.json byte-identical.
        let permissions_path = root.join("mcp-endpoint/permissions.json");
        let perm_bytes_before = fs::read(&permissions_path).unwrap();

        let resp_never_paused = set_pause(
            Extension(journal.clone()),
            Path(("oauth".to_string(), oauth_id.clone())),
            Ok(Json(json!({"paused": false}))),
        )
        .await;
        assert_eq!(resp_never_paused.status(), StatusCode::OK);
        assert_eq!(fs::read(&permissions_path).unwrap(), perm_bytes_before);

        // 2. After owner pause, clear_owner_pause directly (not via HTTP). Evaluation is still "hold", generation unchanged, and is_owner_paused is Ok(None).
        let perm_before_pause = PermissionStore::open(root)
            .get_permission(&format!("oauth:{}", oauth_id))
            .unwrap()
            .unwrap();
        let gen_before = perm_before_pause.generation;
        assert_eq!(perm_before_pause.evaluation, "enforce");

        let pause_resp = set_pause(
            Extension(journal.clone()),
            Path(("oauth".to_string(), oauth_id.clone())),
            Ok(Json(json!({"paused": true}))),
        )
        .await;
        assert_eq!(pause_resp.status(), StatusCode::OK);

        let cleared_oauth =
            crate::agent_state::clear_owner_pause(root, &format!("oauth:{}", oauth_id)).unwrap();
        assert!(cleared_oauth);

        let perm_after_clear = PermissionStore::open(root)
            .get_permission(&format!("oauth:{}", oauth_id))
            .unwrap()
            .unwrap();
        assert_eq!(perm_after_clear.evaluation, "hold");
        assert_eq!(perm_after_clear.generation, gen_before);
        assert_eq!(
            crate::agent_state::is_owner_paused(root, &format!("oauth:{}", oauth_id)).unwrap(),
            None
        );

        // 3. HTTP resume then returns 200, evaluation is "enforce", generation unchanged, still not owner-paused. The oauth grant's refresh_expires_at is current_time() + REFRESH_TTL_SECS.
        let resume_resp = set_pause(
            Extension(journal.clone()),
            Path(("oauth".to_string(), oauth_id.clone())),
            Ok(Json(json!({"paused": false}))),
        )
        .await;
        assert_eq!(resume_resp.status(), StatusCode::OK);

        let perm_resumed = PermissionStore::open(root)
            .get_permission(&format!("oauth:{}", oauth_id))
            .unwrap()
            .unwrap();
        assert_eq!(perm_resumed.evaluation, "enforce");
        assert_eq!(perm_resumed.generation, gen_before);
        assert_eq!(
            crate::agent_state::is_owner_paused(root, &format!("oauth:{}", oauth_id)).unwrap(),
            None
        );

        let grant_expiry = relay
            .store
            .grant_refresh_expires_at(&oauth_id)
            .unwrap()
            .unwrap();
        let expected_expiry = crate::oauth::current_time().as_second() + 30 * 86400;
        assert_eq!(grant_expiry.as_second(), expected_expiry);

        // 4. The same leftover-hold resume for the bearer key. mcp-endpoint/tokens.json bytes are unchanged by that resume.
        let tokens_path = root.join("mcp-endpoint/tokens.json");
        let tokens_bytes_before = fs::read(&tokens_path).unwrap();

        let perm_bearer_before_pause = PermissionStore::open(root)
            .get_permission(&format!("bearer:{}", bearer_id))
            .unwrap()
            .unwrap();
        let bearer_gen_before = perm_bearer_before_pause.generation;
        assert_eq!(perm_bearer_before_pause.evaluation, "enforce");

        let pause_resp_bearer = set_pause(
            Extension(journal.clone()),
            Path(("bearer".to_string(), bearer_id.clone())),
            Ok(Json(json!({"paused": true}))),
        )
        .await;
        assert_eq!(pause_resp_bearer.status(), StatusCode::OK);

        let cleared_bearer =
            crate::agent_state::clear_owner_pause(root, &format!("bearer:{}", bearer_id)).unwrap();
        assert!(cleared_bearer);

        let perm_bearer_after_clear = PermissionStore::open(root)
            .get_permission(&format!("bearer:{}", bearer_id))
            .unwrap()
            .unwrap();
        assert_eq!(perm_bearer_after_clear.evaluation, "hold");
        assert_eq!(perm_bearer_after_clear.generation, bearer_gen_before);
        assert_eq!(
            crate::agent_state::is_owner_paused(root, &format!("bearer:{}", bearer_id)).unwrap(),
            None
        );

        let resume_resp_bearer = set_pause(
            Extension(journal.clone()),
            Path(("bearer".to_string(), bearer_id.clone())),
            Ok(Json(json!({"paused": false}))),
        )
        .await;
        assert_eq!(resume_resp_bearer.status(), StatusCode::OK);

        let perm_bearer_resumed = PermissionStore::open(root)
            .get_permission(&format!("bearer:{}", bearer_id))
            .unwrap()
            .unwrap();
        assert_eq!(perm_bearer_resumed.evaluation, "enforce");
        assert_eq!(perm_bearer_resumed.generation, bearer_gen_before);
        assert_eq!(
            crate::agent_state::is_owner_paused(root, &format!("bearer:{}", bearer_id)).unwrap(),
            None
        );
        assert_eq!(fs::read(&tokens_path).unwrap(), tokens_bytes_before);
    }

    #[tokio::test]
    async fn reconnected_activity_names_the_client_not_the_client_id() {
        use crate::oauth::OAuthRuntime;

        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = temp.path();

        let relay = OAuthRuntime::new(root, "https://mcp.test".to_owned());
        let binding = relay.binding();
        let client = relay
            .store
            .register_client(
                "https://south.example/cimd.json",
                vec!["http://127.0.0.1/callback".to_owned()],
                Some("South Agent".to_owned()),
                &relay.source_cohort(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1))),
            )
            .unwrap();
        let pairing = relay
            .store
            .generate_pairing_code_with_door("relay")
            .unwrap();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(b"verifier-activity"));
        let tx = relay
            .store
            .create_transaction_with_generation(
                &client.id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "https://mcp.test",
                &challenge,
                "S256",
                None,
                "192.0.2.1",
                binding.stored_grant_generation(),
            )
            .unwrap();
        let auth = relay
            .store
            .complete_pairing_with_permission(
                &tx,
                &pairing.code,
                Some(crate::permissions::ReadPermission::default_whole_journal()),
                &binding,
            )
            .unwrap();
        let tokens = relay
            .store
            .redeem_authorization_code(
                &auth.code,
                &client.client_id,
                "http://127.0.0.1/callback",
                binding.canonical(),
                "verifier-activity",
                &binding,
            )
            .unwrap();
        let grant_id = tokens.token_id;

        let hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        crate::agent_state::set_memory_source(root, &format!("oauth:{grant_id}"), hex).unwrap();

        let now = jiff::Timestamp::now();
        let coords = crate::audit::write_admitted_interaction(
            root,
            now,
            &solstone_core_mcp_audit::Admission {
                connection: &format!("oauth:{grant_id}"),
                agent_identity: &client.client_id,
                tool_name: solstone_core_mcp_audit::ToolName::Search,
                arguments: serde_json::Map::new(),
                permission: None,
            },
        )
        .unwrap();
        crate::audit::write_outcome(
            root,
            &coords,
            now,
            solstone_core_mcp_audit::Outcome::Served,
            None,
            None,
        )
        .unwrap();

        let resp = activity(
            Extension(Arc::new(root.to_path_buf())),
            Query(ActivityParams::default()),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let val: Value = serde_json::from_slice(&bytes).unwrap();
        let entry = &val["entries"][0];
        assert_eq!(entry["name"], "South Agent");
        assert_eq!(entry["memory_source"], hex);
        assert_ne!(entry["name"], client.client_id);
        assert_ne!(entry["memory_source"], client.client_id);
        assert!(!entry["name"].as_str().unwrap().starts_with("sha256:"));
        assert!(
            !entry["memory_source"]
                .as_str()
                .unwrap()
                .starts_with("sha256:")
        );
    }

    #[tokio::test]
    async fn set_permission_records_places_precision_and_rejects_unknown_levels() {
        let dir = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = Arc::new(dir.path().to_path_buf());
        let state_resp = state(Extension(Arc::clone(&root))).await;
        assert_eq!(state_resp.status(), StatusCode::OK);
        let state_bytes = axum::body::to_bytes(state_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let state: Value = serde_json::from_slice(&state_bytes).unwrap();
        let opts = state["places_precision_options"].as_array().unwrap();
        assert_eq!(opts.len(), 3);
        assert_eq!(opts[0]["value"], "full");
        assert_eq!(opts[0]["default"], true);
        assert_eq!(opts[1]["value"], "approx");
        assert_eq!(opts[2]["value"], "names");

        // Omitting places_precision when enabling places defaults to Full.
        let resp = set_permission(
            Extension(Arc::clone(&root)),
            Path(("bearer".to_owned(), "tok1".to_owned())),
            Json(PermissionBody {
                categories: vec!["places".to_owned()],
                scope: "whole_journal".to_owned(),
                facets: Vec::new(),
                places_precision: None,
                tiles: None,
            }),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
        let rec = PermissionStore::open(&root)
            .get_permission("bearer:tok1")
            .unwrap()
            .unwrap();
        assert_eq!(
            solstone_core_format::content::kinds::places_precision_admitted(
                &rec.read.unwrap().categories
            ),
            Some(solstone_core_format::content::kinds::PlacesPrecision::Full)
        );

        // Explicit approx and names are persisted cleanly.
        for (wire, expected) in [
            (
                "approx",
                solstone_core_format::content::kinds::PlacesPrecision::Approx,
            ),
            (
                "names",
                solstone_core_format::content::kinds::PlacesPrecision::NamesOnly,
            ),
        ] {
            let resp = set_permission(
                Extension(Arc::clone(&root)),
                Path(("bearer".to_owned(), "tok1".to_owned())),
                Json(PermissionBody {
                    categories: vec!["places".to_owned()],
                    scope: "whole_journal".to_owned(),
                    facets: Vec::new(),
                    places_precision: Some(wire.to_owned()),
                    tiles: None,
                }),
            )
            .await;
            assert_eq!(resp.status(), StatusCode::OK);
            let rec = PermissionStore::open(&root)
                .get_permission("bearer:tok1")
                .unwrap()
                .unwrap();
            assert_eq!(
                solstone_core_format::content::kinds::places_precision_admitted(
                    &rec.read.unwrap().categories
                ),
                Some(expected)
            );
        }

        // Invalid precision value is refused with 400.
        let bad = set_permission(
            Extension(Arc::clone(&root)),
            Path(("bearer".to_owned(), "tok1".to_owned())),
            Json(PermissionBody {
                categories: vec!["places".to_owned()],
                scope: "whole_journal".to_owned(),
                facets: Vec::new(),
                places_precision: Some("exact".to_owned()),
                tiles: None,
            }),
        )
        .await;
        assert_eq!(bad.status(), StatusCode::BAD_REQUEST);
    }

    async fn read_state_json(root: &Arc<PathBuf>) -> Value {
        let resp = state(Extension(Arc::clone(root))).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn state_journal_kinds_reflects_transcripts_summaries_entities_and_places() {
        use std::fs;
        let dir = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = Arc::new(dir.path().to_path_buf());

        let initial = read_state_json(&root).await;
        let shared = initial["permission_kinds"]
            .as_array()
            .unwrap()
            .iter()
            .find(|kind| kind["word"] == "shared");
        assert_eq!(shared.is_some(), cfg!(feature = "social-memory-dev"));
        if let Some(shared) = shared {
            assert_eq!(shared["label"], "shared memories");
            assert_eq!(shared["checked_by_default"], false);
        }
        assert_eq!(
            initial["journal_kinds"],
            json!({
                "has_transcripts": false,
                "transcript_days_7_plus": false,
                "has_summaries": false,
                "has_entities": false,
                "has_places": false,
                "has_photos": false,
            })
        );

        let facet_dir = root.join("facets").join("personal");
        fs::create_dir_all(&facet_dir).unwrap();
        fs::write(
            facet_dir.join("facet.json"),
            r#"{"id":"facet-personal","title":"Personal"}"#,
        )
        .unwrap();

        // Six transcript days plus an image-import day stay below the 7-day threshold.
        for day in [
            "20261101", "20261102", "20261103", "20261104", "20261105", "20261106",
        ] {
            let seg = root.join("chronicle").join(day).join("090000_60");
            fs::create_dir_all(&seg).unwrap();
            fs::write(
                seg.join("audio.jsonl"),
                "{\"_solstone_processing\":{\"handler\":\"transcribe\"}}\n{\"text\":\"hello\"}\n",
            )
            .unwrap();
        }
        let non_transcript_seg = root
            .join("chronicle")
            .join("20261107")
            .join("import.ics")
            .join("100000_60");
        fs::create_dir_all(&non_transcript_seg).unwrap();
        fs::write(
            non_transcript_seg.join("event_transcript.md"),
            "# Calendar\n",
        )
        .unwrap();

        let six_days = read_state_json(&root).await;
        assert_eq!(six_days["journal_kinds"]["has_transcripts"], true);
        assert_eq!(six_days["journal_kinds"]["transcript_days_7_plus"], false);

        // Seventh spoken transcript day crosses the threshold.
        let seventh = root.join("chronicle").join("20261108").join("090000_60");
        fs::create_dir_all(&seventh).unwrap();
        fs::write(
            seventh.join("audio.jsonl"),
            "{\"_solstone_processing\":{\"handler\":\"transcribe\"}}\n{\"text\":\"seventh\"}\n",
        )
        .unwrap();
        let seven_days = read_state_json(&root).await;
        assert_eq!(seven_days["journal_kinds"]["transcript_days_7_plus"], true);

        // Hidden activity does not set has_summaries; visible activity does.
        let activities_dir = facet_dir.join("activities");
        fs::create_dir_all(&activities_dir).unwrap();
        fs::write(
            activities_dir.join("20261108.jsonl"),
            "{\"id\":\"act-hidden\",\"title\":\"Hidden\",\"hidden\":true}\n",
        )
        .unwrap();
        assert_eq!(
            read_state_json(&root).await["journal_kinds"]["has_summaries"],
            false
        );
        fs::write(
            activities_dir.join("20261108.jsonl"),
            "{\"id\":\"act-1\",\"title\":\"Morning walk\"}\n",
        )
        .unwrap();
        assert_eq!(
            read_state_json(&root).await["journal_kinds"]["has_summaries"],
            true
        );

        // Principal owner entity and blocked entity do not set has_entities; live non-principal does.
        fs::create_dir_all(root.join("entities").join("ent-owner")).unwrap();
        fs::write(
            root.join("entities").join("ent-owner").join("entity.json"),
            r#"{"id":"ent-owner","name":"Owner","type":"Person","is_principal":true}"#,
        )
        .unwrap();
        fs::create_dir_all(facet_dir.join("entities").join("ent-owner")).unwrap();
        fs::write(
            facet_dir
                .join("entities")
                .join("ent-owner")
                .join("entity.json"),
            r#"{"id":"ent-owner"}"#,
        )
        .unwrap();
        fs::create_dir_all(root.join("entities").join("ent-blocked")).unwrap();
        fs::write(
            root.join("entities")
                .join("ent-blocked")
                .join("entity.json"),
            r#"{"id":"ent-blocked","name":"Blocked","type":"Person","blocked":true}"#,
        )
        .unwrap();
        fs::create_dir_all(facet_dir.join("entities").join("ent-blocked")).unwrap();
        fs::write(
            facet_dir
                .join("entities")
                .join("ent-blocked")
                .join("entity.json"),
            r#"{"id":"ent-blocked"}"#,
        )
        .unwrap();
        assert_eq!(
            read_state_json(&root).await["journal_kinds"]["has_entities"],
            false
        );

        fs::create_dir_all(root.join("entities").join("ent-friend")).unwrap();
        fs::write(
            root.join("entities").join("ent-friend").join("entity.json"),
            r#"{"id":"ent-friend","name":"Sam","type":"Person"}"#,
        )
        .unwrap();
        fs::create_dir_all(facet_dir.join("entities").join("ent-friend")).unwrap();
        fs::write(
            facet_dir
                .join("entities")
                .join("ent-friend")
                .join("entity.json"),
            r#"{"id":"ent-friend"}"#,
        )
        .unwrap();
        assert_eq!(
            read_state_json(&root).await["journal_kinds"]["has_entities"],
            true
        );

        // Day location document sets has_places.
        fs::write(
            root.join("chronicle").join("20261108").join("location.md"),
            "# Location\n- Golden, Colorado\n",
        )
        .unwrap();
        assert_eq!(
            read_state_json(&root).await["journal_kinds"]["has_places"],
            true
        );
    }

    #[tokio::test]
    async fn state_journal_kinds_has_photos_excludes_screenshots() {
        use std::fs;
        let dir = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = Arc::new(dir.path().to_path_buf());

        let screenshot_seg = root
            .join("chronicle")
            .join("20261110")
            .join("import.image")
            .join("100000_0_screen");
        fs::create_dir_all(&screenshot_seg).unwrap();
        fs::write(
            screenshot_seg.join("screenshot_transcript.md"),
            "# Screenshot\n",
        )
        .unwrap();
        assert_eq!(
            read_state_json(&root).await["journal_kinds"]["has_photos"],
            false
        );

        // A segment containing screenshot_transcript.md stays classified as screenshot even if image_transcript.md is present.
        let mixed_seg = root
            .join("chronicle")
            .join("20261110")
            .join("import.image")
            .join("100100_0_mixed");
        fs::create_dir_all(&mixed_seg).unwrap();
        fs::write(mixed_seg.join("image_transcript.md"), "# Mixed\n").unwrap();
        fs::write(mixed_seg.join("screenshot_transcript.md"), "# Screen\n").unwrap();
        assert_eq!(
            read_state_json(&root).await["journal_kinds"]["has_photos"],
            false
        );

        // A real photo segment (image_transcript.md without screenshot_transcript.md) sets has_photos.
        let photo_seg = root
            .join("chronicle")
            .join("20261110")
            .join("import.image")
            .join("100200_0_photo");
        fs::create_dir_all(&photo_seg).unwrap();
        fs::write(photo_seg.join("image_transcript.md"), "# Photo\n").unwrap();
        assert_eq!(
            read_state_json(&root).await["journal_kinds"]["has_photos"],
            true
        );
    }

    #[cfg(not(feature = "tiles-dev"))]
    #[tokio::test]
    async fn default_build_omits_agent_tile_suggestions_fields_and_route() {
        let dir = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = Arc::new(dir.path().to_path_buf());
        let state = read_state_json(&root).await;
        assert!(state.get("tiles_enabled").is_none());

        let app = owner_routes(root.as_ref().clone());
        let resp = app
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/app/agents/api/connections/bearer/missing/tile-suggestions")
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(r#"{"enabled":false}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[cfg(feature = "tiles-dev")]
    #[tokio::test]
    async fn tiles_dev_exposes_and_persists_per_connection_tile_suggestions() {
        let dir = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = Arc::new(dir.path().to_path_buf());
        let store = crate::tokens::TokenStore::open(&root);
        let _ = store.create("Claude").unwrap();
        let created = store.list().unwrap().remove(0);

        let initial = read_state_json(&root).await;
        assert_eq!(initial["tiles_enabled"], json!(true));
        let conn = initial["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == created.id)
            .expect("created connection");
        // Post-upgrade key starts with tiles off until chosen.
        assert_eq!(conn["tiles"], json!(false));
        assert!(conn.get("tile_suggestions_enabled").is_none());
        assert_eq!(conn["pending_tile_suggestions"], json!(0));

        let app = owner_routes(root.as_ref().clone());
        // The legacy separate /tile-suggestions route is removed.
        let removed_route = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/bearer/{}/tile-suggestions",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(r#"{"enabled":true}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(removed_route.status(), StatusCode::NOT_FOUND);

        // Enable tiles-only via PUT /permission.
        let tiles_only = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/bearer/{}/permission",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(
                        r#"{"categories":[],"scope":"whole_journal","tiles":true}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(tiles_only.status(), StatusCode::OK);
        let tiles_only_body: Value = serde_json::from_slice(
            &axum::body::to_bytes(tiles_only.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(tiles_only_body, json!({"permission": null, "tiles": true}));

        let updated = read_state_json(&root).await;
        let conn = updated["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == created.id)
            .unwrap();
        assert_eq!(conn["tiles"], json!(true));
        assert!(conn["permission"].is_null());

        // Turn tiles off via PUT /permission (categories empty, tiles false).
        let clear_both = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/bearer/{}/permission",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(
                        r#"{"categories":[],"scope":"whole_journal","tiles":false}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(clear_both.status(), StatusCode::OK);
        let cleared = read_state_json(&root).await;
        let conn = cleared["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == created.id)
            .unwrap();
        assert_eq!(conn["tiles"], json!(false));

        // Unknown connection with tiles returns 404.
        let missing = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/app/agents/api/connections/bearer/nope/permission")
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(
                        r#"{"categories":[],"scope":"whole_journal","tiles":true}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);

        // Invalid categories with tiles: true returns 400 and leaves agent-state.json untouched.
        let state_path = crate::agent_state::agent_state_path(&root);
        let before_bad = std::fs::read(&state_path).unwrap();
        let bad_cat = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/bearer/{}/permission",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(
                        r#"{"categories":["nope"],"scope":"whole_journal","tiles":true}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_cat.status(), StatusCode::BAD_REQUEST);
        assert_eq!(std::fs::read(&state_path).unwrap(), before_bad);

        let bad_kind = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/other/{}/permission",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(
                        r#"{"categories":[],"scope":"whole_journal","tiles":true}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_kind.status(), StatusCode::BAD_REQUEST);

        // Corrupt agent-state.json fails closed to null, while editing read-only (tiles omitted) still succeeds.
        std::fs::create_dir_all(state_path.parent().unwrap()).unwrap();
        std::fs::write(&state_path, b"{bad").unwrap();
        let corrupt = read_state_json(&root).await;
        assert_eq!(corrupt["agent_state_unreadable"], json!(true));
        let conn = corrupt["connections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == created.id)
            .unwrap();
        assert!(conn["tiles"].is_null());

        let read_only_ok = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/bearer/{}/permission",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(
                        r#"{"categories":["notes"],"scope":"whole_journal"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(read_only_ok.status(), StatusCode::OK);
        assert_eq!(std::fs::read(&state_path).unwrap(), b"{bad");

        // Attempting to change tiles while agent-state.json is corrupt returns 500 without touching permissions.json.
        let perm_path = root.join("mcp-endpoint/permissions.json");
        let perm_before = std::fs::read(&perm_path).unwrap();
        let tiles_fail = app
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/bearer/{}/permission",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(
                        r#"{"categories":["transcripts"],"scope":"whole_journal","tiles":true}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(tiles_fail.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(std::fs::read(&perm_path).unwrap(), perm_before);
    }

    fn linked_device_basis() -> AccessBasis {
        use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
        let cid = LinkedDeviceCid::try_from(
            "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        )
        .unwrap();
        AccessBasis::LinkedDevice {
            cid,
            carrier: Carrier::Direct,
            leaf_spki: vec![0x30, 0x00],
        }
    }

    struct FailingInterfaceSource;
    impl solstone_core_sol_link::pairing::addresses::RawInterfaceSource for FailingInterfaceSource {
        fn enumerate(
            &self,
        ) -> Result<
            Vec<solstone_core_sol_link::pairing::addresses::RawInterfaceAddress>,
            solstone_core_sol_link::pairing::addresses::AddressError,
        > {
            Err(
                solstone_core_sol_link::pairing::addresses::AddressError::Enumeration(
                    std::io::Error::other("enum failed"),
                ),
            )
        }
    }

    struct EmptyInterfaceSource;
    impl solstone_core_sol_link::pairing::addresses::RawInterfaceSource for EmptyInterfaceSource {
        fn enumerate(
            &self,
        ) -> Result<
            Vec<solstone_core_sol_link::pairing::addresses::RawInterfaceAddress>,
            solstone_core_sol_link::pairing::addresses::AddressError,
        > {
            Ok(Vec::new())
        }
    }

    #[tokio::test]
    async fn state_projects_lan_door_can_enable_and_config_invalid_across_bases_and_enum_error() {
        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        let linked = linked_device_basis();
        let en = solstone_core_convey_http::window_catalog::ENGLISH;

        // Closed saved choice: Localhost can enable, LinkedDevice and absent basis cannot (even on enum error).
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"pairing":{"local_network":false},"mcp_endpoint":{"lan_door":"yes"}}"#,
        )
        .unwrap();
        let local_val = state_value_with_iface_and_basis(
            root,
            &EmptyInterfaceSource,
            en,
            Some(&AccessBasis::Localhost),
            true,
        )
        .unwrap();
        assert_eq!(local_val["viewer_on_journal_computer"], true);
        assert_eq!(local_val["lan_door"]["can_enable"], true);
        assert_eq!(local_val["lan_door"]["enabled"], false);
        assert_eq!(local_val["lan_door"]["reason"], "config_invalid");

        let linked_closed =
            state_value_with_iface_and_basis(root, &EmptyInterfaceSource, en, Some(&linked), true)
                .unwrap();
        assert_eq!(linked_closed["viewer_on_journal_computer"], false);
        assert_eq!(linked_closed["lan_door"]["can_enable"], false);
        assert_eq!(linked_closed["lan_door"]["reason"], "config_invalid");

        let absent_closed =
            state_value_with_iface_and_basis(root, &EmptyInterfaceSource, en, None, true).unwrap();
        assert_eq!(absent_closed["viewer_on_journal_computer"], false);
        assert_eq!(absent_closed["lan_door"]["can_enable"], false);

        let linked_enum_err = state_value_with_iface_and_basis(
            root,
            &FailingInterfaceSource,
            en,
            Some(&linked),
            true,
        )
        .unwrap();
        assert_eq!(linked_enum_err["lan_door"]["reason"], "enumeration_failed");
        assert_eq!(linked_enum_err["lan_door"]["can_enable"], false);

        // Windows default (default_open = false, unset choice): Localhost true, LinkedDevice false.
        std::fs::remove_file(root.join("config/journal.json")).unwrap();
        let win_local = state_value_with_iface_and_basis(
            root,
            &EmptyInterfaceSource,
            en,
            Some(&AccessBasis::Localhost),
            false,
        )
        .unwrap();
        assert_eq!(win_local["lan_door"]["can_enable"], true);
        let win_linked =
            state_value_with_iface_and_basis(root, &EmptyInterfaceSource, en, Some(&linked), false)
                .unwrap();
        assert_eq!(win_linked["lan_door"]["can_enable"], false);

        // Unix default (default_open = true, unset choice): LinkedDevice true.
        let unix_linked =
            state_value_with_iface_and_basis(root, &EmptyInterfaceSource, en, Some(&linked), true)
                .unwrap();
        assert_eq!(unix_linked["lan_door"]["can_enable"], true);

        // Saved open beats default_open = false for LinkedDevice.
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"pairing":{"local_network":true}}"#,
        )
        .unwrap();
        let win_open_linked =
            state_value_with_iface_and_basis(root, &EmptyInterfaceSource, en, Some(&linked), false)
                .unwrap();
        assert_eq!(win_open_linked["lan_door"]["can_enable"], true);

        // End-to-end HTTP GET /app/agents/api/state honors AccessBasis extension.
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"pairing":{"local_network":false}}"#,
        )
        .unwrap();
        let linked_http = owner_routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .uri("/app/agents/api/state")
                    .extension(linked)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(linked_http.status(), StatusCode::OK);
        let linked_bytes = axum::body::to_bytes(linked_http.into_body(), usize::MAX)
            .await
            .unwrap();
        let linked_json: Value = serde_json::from_slice(&linked_bytes).unwrap();
        assert_eq!(linked_json["lan_door"]["can_enable"], false);

        let local_http = owner_routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .uri("/app/agents/api/state")
                    .extension(AccessBasis::Localhost)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(local_http.status(), StatusCode::OK);
        let local_bytes = axum::body::to_bytes(local_http.into_body(), usize::MAX)
            .await
            .unwrap();
        let local_json: Value = serde_json::from_slice(&local_bytes).unwrap();
        assert_eq!(local_json["lan_door"]["can_enable"], true);
    }

    // No door service runs in this fixture. Advance its status polls on the test clock.
    #[tokio::test(start_paused = true)]
    async fn lan_door_remote_enable_is_gated_on_open_local_network_and_local_door_stays_writable() {
        use axum::http::Method;
        use solstone_core_convey_http::identity::Carrier;

        let temp = TempDir::new_in(crate::test_scratch()).unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        let config_path = root.join("config/journal.json");
        let linked = linked_device_basis();
        let expected_detail = solstone_core_convey_http::window_catalog::text(
            solstone_core_convey_http::window_catalog::ENGLISH,
            "journal.window.agents.error.local.network.closed",
        );
        assert_ne!(expected_detail, "local_network_closed");

        // Absent AccessBasis and PairingPeer get 404 without mutating config.
        let initial = br#"{"pairing":{"local_network":true},"mcp_endpoint":{"lan_door":false}}"#;
        std::fs::write(&config_path, initial).unwrap();
        let anon_res = owner_routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .method(Method::PUT)
                    .uri("/app/agents/api/lan-door")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"enabled":true}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(anon_res.status(), StatusCode::NOT_FOUND);
        let peer_res = owner_routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .method(Method::PUT)
                    .uri("/app/agents/api/lan-door")
                    .header("content-type", "application/json")
                    .extension(AccessBasis::PairingPeer {
                        carrier: Carrier::Direct,
                    })
                    .body(Body::from(r#"{"enabled":true}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(peer_res.status(), StatusCode::NOT_FOUND);
        assert_eq!(std::fs::read(&config_path).unwrap(), initial);

        // LinkedDevice + closed local_network + enabled:true -> 409 local_network_closed, byte-identical config.
        for raw in [
            r#"{"pairing":{"local_network":false},"mcp_endpoint":{"lan_door":false}}"#,
            r#"{"pairing":{"local_network":false},"mcp_endpoint":{"lan_door":"yes"}}"#,
        ] {
            std::fs::write(&config_path, raw).unwrap();
            let res = owner_routes(root.to_path_buf())
                .oneshot(
                    Request::builder()
                        .method(Method::PUT)
                        .uri("/app/agents/api/lan-door")
                        .header("content-type", "application/json")
                        .extension(linked.clone())
                        .body(Body::from(r#"{"enabled":true}"#))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::CONFLICT);
            let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(body["code"], "local_network_closed");
            assert_eq!(body["reason_code"], "local_network_closed");
            assert_eq!(body["detail"], expected_detail);
            assert_eq!(std::fs::read_to_string(&config_path).unwrap(), raw);
        }

        // Fresh Windows default (default_open = false, missing config) -> 409 and no file materialized.
        std::fs::remove_file(&config_path).unwrap();
        let win_res = set_lan_door_inner(root, Some(&linked), true, false, || {}).await;
        assert_eq!(win_res.status(), StatusCode::CONFLICT);
        let win_bytes = axum::body::to_bytes(win_res.into_body(), usize::MAX)
            .await
            .unwrap();
        let win_body: Value = serde_json::from_slice(&win_bytes).unwrap();
        assert_eq!(win_body["reason_code"], "local_network_closed");
        assert!(
            !config_path.exists(),
            "refused remote enable must not materialize an absent config/journal.json"
        );

        // Corrupt config fails closed with 500 even when default_open = true and leaves file untouched.
        std::fs::write(&config_path, b"{corrupt").unwrap();
        let corrupt_res = set_lan_door_inner(root, Some(&linked), true, true, || {}).await;
        assert_eq!(corrupt_res.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let corrupt_bytes = axum::body::to_bytes(corrupt_res.into_body(), usize::MAX)
            .await
            .unwrap();
        let corrupt_body: Value = serde_json::from_slice(&corrupt_bytes).unwrap();
        assert_eq!(corrupt_body["reason_code"], "agents_config_write_failed");
        assert_eq!(std::fs::read(&config_path).unwrap(), b"{corrupt");

        // In-lock TOCTOU race: pre-check sees local_network=true, flips to false before lock -> 409, no lan_door mutation.
        std::fs::write(&config_path, r#"{"pairing":{"local_network":true}}"#).unwrap();
        let toctou_res = set_lan_door_inner(root, Some(&linked), true, true, || {
            std::fs::write(&config_path, r#"{"pairing":{"local_network":false}}"#).unwrap();
        })
        .await;
        assert_eq!(toctou_res.status(), StatusCode::CONFLICT);
        let toctou_bytes = axum::body::to_bytes(toctou_res.into_body(), usize::MAX)
            .await
            .unwrap();
        let toctou_body: Value = serde_json::from_slice(&toctou_bytes).unwrap();
        assert_eq!(toctou_body["reason_code"], "local_network_closed");
        let after_toctou: Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(after_toctou["pairing"]["local_network"], false);
        assert!(after_toctou.get("mcp_endpoint").is_none());

        // LinkedDevice + closed local_network + lan_door:true + enabled:false -> 200, turns off while keeping local_network:false.
        std::fs::write(
            &config_path,
            r#"{"pairing":{"local_network":false},"mcp_endpoint":{"lan_door":true}}"#,
        )
        .unwrap();
        crate::lan_door::write_lan_door_state(root, false, Some("disabled"), None, None);
        let off_res = owner_routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .method(Method::PUT)
                    .uri("/app/agents/api/lan-door")
                    .header("content-type", "application/json")
                    .extension(linked.clone())
                    .body(Body::from(r#"{"enabled":false}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(off_res.status(), StatusCode::OK);
        let after_off: Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(after_off["mcp_endpoint"]["lan_door"], false);
        assert_eq!(after_off["pairing"]["local_network"], false);

        // Sibling PUT /app/agents/api/local-door stays writable from LinkedDevice even while local_network:false.
        crate::local_door::write_local_door_state(root, false, Some("disabled"));
        let local_off = owner_routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .method(Method::PUT)
                    .uri("/app/agents/api/local-door")
                    .header("content-type", "application/json")
                    .extension(linked.clone())
                    .body(Body::from(r#"{"enabled":false}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(local_off.status(), StatusCode::OK);
        let after_local_off: Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(after_local_off["mcp_endpoint"]["local_door"], false);

        let local_on = owner_routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .method(Method::PUT)
                    .uri("/app/agents/api/local-door")
                    .header("content-type", "application/json")
                    .extension(linked.clone())
                    .body(Body::from(r#"{"enabled":true}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(local_on.status(), StatusCode::OK);
        let after_local_on: Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(after_local_on["mcp_endpoint"]["local_door"], true);

        // Localhost + closed local_network + enabled:true -> 200, sets lan_door:true and leaves local_network:false.
        std::fs::write(
            &config_path,
            r#"{"pairing":{"local_network":false},"mcp_endpoint":{"lan_door":false}}"#,
        )
        .unwrap();
        let localhost_on = owner_routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .method(Method::PUT)
                    .uri("/app/agents/api/lan-door")
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(r#"{"enabled":true}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(localhost_on.status(), StatusCode::OK);
        let after_localhost_on: Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(after_localhost_on["mcp_endpoint"]["lan_door"], true);
        assert_eq!(after_localhost_on["pairing"]["local_network"], false);

        // LinkedDevice + saved open local_network + enabled:true -> 200.
        std::fs::write(
            &config_path,
            r#"{"pairing":{"local_network":true},"mcp_endpoint":{"lan_door":false}}"#,
        )
        .unwrap();
        let linked_open_on = set_lan_door_inner(root, Some(&linked), true, false, || {}).await;
        assert_eq!(linked_open_on.status(), StatusCode::OK);
        let after_linked_open: Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(after_linked_open["mcp_endpoint"]["lan_door"], true);

        // LinkedDevice + unset choice + default_open=true (macOS/Linux default) + enabled:true -> 200.
        std::fs::remove_file(&config_path).unwrap();
        let linked_unix_on = set_lan_door_inner(root, Some(&linked), true, true, || {}).await;
        assert_eq!(linked_unix_on.status(), StatusCode::OK);
        let after_linked_unix: Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(after_linked_unix["mcp_endpoint"]["lan_door"], true);
    }

    #[tokio::test]
    async fn agents_access_highlight_enforces_optional_basis_and_no_store_on_all_statuses() {
        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-highlight-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        let recorded = solstone_core_journal_io::access_facts::record_agent(
            root,
            "grant-1",
            "https://agent.example/cimd.json",
            "Agent",
        )
        .unwrap();
        let occ = recorded.occurrence;
        let _ = solstone_core_push::owner_notice::raise(
            root,
            "https://portal.test",
            &format!("access:{occ}"),
            &solstone_core_push::owner_notice::NoticeText {
                title: "Agent".to_owned(),
                body: "Connected".to_owned(),
                open: Some("/app/agents".to_owned()),
                history_target: Some(format!("/app/agents?highlight={occ}")),
                record_as_event: true,
            },
            time::OffsetDateTime::now_utc(),
        );
        let app = owner_routes(root.to_path_buf());

        // Missing AccessBasis -> 403 with Cache-Control: no-store (never 500).
        let no_basis = app
            .clone()
            .oneshot(
                Request::get(format!("/app/agents/api/access-highlight/{occ}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(no_basis.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            no_basis.headers().get(axum::http::header::CACHE_CONTROL),
            Some(&axum::http::HeaderValue::from_static("no-store"))
        );

        // Malformed percent-encoding in query -> 404 plain text with Cache-Control: no-store.
        let malformed = app
            .clone()
            .oneshot(
                Request::get(format!("/app/agents/api/access-highlight/{occ}?%ZZ"))
                    .extension(AccessBasis::Localhost)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(malformed.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            malformed.headers().get(axum::http::header::CACHE_CONTROL),
            Some(&axum::http::HeaderValue::from_static("no-store"))
        );

        // Bare trailing `?` and clean path -> 200 with Cache-Control: no-store.
        for uri in [
            format!("/app/agents/api/access-highlight/{occ}"),
            format!("/app/agents/api/access-highlight/{occ}?"),
        ] {
            let ok = app
                .clone()
                .oneshot(
                    Request::get(uri)
                        .extension(AccessBasis::Localhost)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(ok.status(), StatusCode::OK);
            assert_eq!(
                ok.headers().get(axum::http::header::CACHE_CONTROL),
                Some(&axum::http::HeaderValue::from_static("no-store"))
            );
        }
    }

    #[tokio::test]
    async fn tiles_permission_edge_cases_watch_locale_and_feature_gate() {
        let dir = TempDir::new_in(crate::test_scratch()).unwrap();
        let root_arc = Arc::new(dir.path().to_path_buf());
        let root = dir.path();
        let tokens = crate::tokens::TokenStore::open(root);
        let _ = tokens.create("Edge").unwrap();
        let created = tokens.list().unwrap().remove(0);
        let key = format!("bearer:{}", created.id);
        let app = owner_routes(root.to_path_buf());

        // categories: [] with tiles omitted returns 400 (no silent clear).
        let empty_no_tiles = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/bearer/{}/permission",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .body(Body::from(r#"{"categories":[],"scope":"whole_journal"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(empty_no_tiles.status(), StatusCode::BAD_REQUEST);

        // Non-English locale is preserved across spawn_blocking on permission validation errors.
        let de_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/bearer/{}/permission",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .extension(solstone_core_convey_http::coalesce::ResponseLocale("de"))
                    .body(Body::from(
                        r#"{"categories":["transcripts"],"scope":"facets","facets":["missing"]}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let en_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "/app/agents/api/connections/bearer/{}/permission",
                        created.id
                    ))
                    .header("content-type", "application/json")
                    .extension(AccessBasis::Localhost)
                    .extension(solstone_core_convey_http::coalesce::ResponseLocale("en-US"))
                    .body(Body::from(
                        r#"{"categories":["transcripts"],"scope":"facets","facets":["missing"]}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(de_resp.status(), StatusCode::BAD_REQUEST);
        assert_eq!(en_resp.status(), StatusCode::BAD_REQUEST);
        let de_bytes = axum::body::to_bytes(de_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let en_bytes = axum::body::to_bytes(en_resp.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_ne!(
            de_bytes, en_bytes,
            "German error should not fall back to English"
        );

        if cfg!(feature = "tiles-dev") {
            // Corrupt permissions.json returns 500 and leaves agent-state.json untouched
            // on both unmigrated (absent agent-state.json) and already-migrated journals.
            let state_path = crate::agent_state::agent_state_path(root);
            let perm_path = root.join("mcp-endpoint/permissions.json");
            let _ = std::fs::remove_file(&state_path);
            std::fs::write(&perm_path, b"{corrupt").unwrap();
            let fail_unmigrated = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("PUT")
                        .uri(format!(
                            "/app/agents/api/connections/bearer/{}/permission",
                            created.id
                        ))
                        .header("content-type", "application/json")
                        .extension(AccessBasis::Localhost)
                        .body(Body::from(
                            r#"{"categories":[],"scope":"whole_journal","tiles":true}"#,
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(fail_unmigrated.status(), StatusCode::INTERNAL_SERVER_ERROR);
            assert!(
                !state_path.exists(),
                "unmigrated journal must not create agent-state.json when permissions.json is corrupt"
            );
            std::fs::remove_file(&perm_path).unwrap();

            crate::agent_state::set_tile_suggestions_enabled(root, &key, false).unwrap();
            let state_before = std::fs::read(&state_path).unwrap();
            std::fs::write(&perm_path, b"{corrupt").unwrap();
            let fail = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("PUT")
                        .uri(format!(
                            "/app/agents/api/connections/bearer/{}/permission",
                            created.id
                        ))
                        .header("content-type", "application/json")
                        .extension(AccessBasis::Localhost)
                        .body(Body::from(
                            r#"{"categories":[],"scope":"whole_journal","tiles":true}"#,
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(fail.status(), StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(std::fs::read(&state_path).unwrap(), state_before);
            std::fs::remove_file(&perm_path).unwrap();

            // pairing_watch_value projects `tiles` for OAuth connections and preserves paused/memory_source
            // when tokens.json is corrupt (side_store_fault stays false).
            let oauth = crate::oauth::store::OAuthStore::open(root);
            let client = oauth
                .register_client(
                    "https://watch.example/cimd.json",
                    vec!["http://127.0.0.1/cb".to_owned()],
                    Some("WatchAgent".to_owned()),
                    "127.0.0.1",
                )
                .unwrap();
            let pairing = oauth.generate_pairing_code_with_door("relay").unwrap();
            let binding =
                crate::oauth::OAuthRuntime::new(root, "http://127.0.0.1".to_owned()).binding();
            let challenge = {
                use base64::Engine as _;
                use sha2::Digest as _;
                base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .encode(sha2::Sha256::digest(b"watch-verifier"))
            };
            let tx = oauth
                .create_transaction_with_generation(
                    &client.id,
                    "http://127.0.0.1/cb",
                    binding.canonical(),
                    "http://127.0.0.1",
                    &challenge,
                    "S256",
                    None,
                    "127.0.0.1",
                    binding.stored_grant_generation(),
                )
                .unwrap();
            let verified = oauth.verify_pairing(&tx, &pairing.code, &binding).unwrap();
            let auth = oauth
                .complete_verified_pairing(&verified, None, Some(true), &binding)
                .unwrap();
            let tok = oauth
                .redeem_authorization_code(
                    &auth.code,
                    &client.client_id,
                    "http://127.0.0.1/cb",
                    binding.canonical(),
                    "watch-verifier",
                    &binding,
                )
                .unwrap();
            let oauth_key = format!("oauth:{}", tok.token_id);
            let now = "2026-11-01T00:00:00Z".parse().unwrap();
            crate::agent_state::set_owner_pause(
                root,
                &oauth_key,
                now,
                &crate::tokens::SystemRandomSource,
            )
            .unwrap();
            // While both stores are readable, agent_state_unreadable is omitted.
            let healthy_state = read_state_json(&root_arc).await;
            assert!(healthy_state.get("agent_state_unreadable").is_none());

            // Also create an OAuth grant with NO explicit tile_suggestions entry, then strip
            // tile_permission_migrated from agent-state.json and corrupt tokens.json so migration
            // genuinely fails while the explicit entry and owner_pause remain intact.
            let pairing2 = oauth.generate_pairing_code_with_door("relay").unwrap();
            let tx2 = oauth
                .create_transaction_with_generation(
                    &client.id,
                    "http://127.0.0.1/cb",
                    binding.canonical(),
                    "http://127.0.0.1",
                    &challenge,
                    "S256",
                    None,
                    "127.0.0.1",
                    binding.stored_grant_generation(),
                )
                .unwrap();
            let verified2 = oauth
                .verify_pairing(&tx2, &pairing2.code, &binding)
                .unwrap();
            let auth2 = oauth
                .complete_verified_pairing(&verified2, None, None, &binding)
                .unwrap();
            let tok2 = oauth
                .redeem_authorization_code(
                    &auth2.code,
                    &client.client_id,
                    "http://127.0.0.1/cb",
                    binding.canonical(),
                    "watch-verifier",
                    &binding,
                )
                .unwrap();
            let oauth_unmigrated_key = format!("oauth:{}", tok2.token_id);

            let mut doc: Value =
                serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
            doc["entries"].as_array_mut().unwrap().retain(|e| {
                e.get("kind").and_then(Value::as_str) != Some("tile_permission_migrated")
            });
            std::fs::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
            std::fs::write(root.join("mcp-endpoint/tokens.json"), b"{corrupt").unwrap();

            let watched = pairing_watch_value(root).unwrap();
            let entry = watched["connections"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["key"] == oauth_key)
                .expect("oauth connection in watch");
            assert_eq!(entry["tiles"], json!(true));
            let unmig_entry = watched["connections"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["key"] == oauth_unmigrated_key)
                .expect("unmigrated oauth connection in watch");
            assert!(unmig_entry["tiles"].is_null());
            assert!(
                crate::agent_state::is_owner_paused(root, &oauth_key)
                    .unwrap()
                    .is_some(),
                "owner pause remains intact when migration fails"
            );

            // GET /app/agents/api/state fails with 500 when tokens.json is corrupt.
            let state_err = app
                .clone()
                .oneshot(
                    Request::get("/app/agents/api/state")
                        .extension(AccessBasis::Localhost)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(state_err.status(), StatusCode::INTERNAL_SERVER_ERROR);

            // Unreadable connection store returns 503 on PUT /permission for bearer.
            let unavail = app
                .oneshot(
                    Request::builder()
                        .method("PUT")
                        .uri(format!(
                            "/app/agents/api/connections/bearer/{}/permission",
                            created.id
                        ))
                        .header("content-type", "application/json")
                        .extension(AccessBasis::Localhost)
                        .body(Body::from(
                            r#"{"categories":[],"scope":"whole_journal","tiles":true}"#,
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(unavail.status(), StatusCode::SERVICE_UNAVAILABLE);
        } else {
            // Without tiles-dev, supplying `tiles` is rejected with 400 and tiles_enabled is omitted.
            let state = read_state_json(&root_arc).await;
            assert!(state.get("tiles_enabled").is_none());
            let rej = app
                .oneshot(
                    Request::builder()
                        .method("PUT")
                        .uri(format!("/app/agents/api/connections/bearer/{}/permission", created.id))
                        .header("content-type", "application/json")
                        .extension(AccessBasis::Localhost)
                        .body(Body::from(r#"{"categories":["transcripts"],"scope":"whole_journal","tiles":true}"#))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(rej.status(), StatusCode::BAD_REQUEST);
        }
    }
}
