// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Certificate-authorized paired-client routes, mounted on Network.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Extension, Path};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_journal_config::read_direct_door_port;
use solstone_core_sol_link::client_description::{
    JournalIdentityMeta, PatchClientLabelRequest, PutSelfDescriptionRequest,
    StoredClientDescription, current_display_label, disambiguated_labels,
};
use solstone_core_sol_link::client_description_store::{
    DescriptionMutationError, get_description_response, patch_owner_label, put_self_description,
    read_descriptions,
};
use solstone_core_sol_link::client_status::{
    ClientActivityState, ClientAssessment, ClientCaptureState, ClientInspection,
    ClientLedgerUnavailable, ClientReach, ConnectionFreshness, ConnectionGroup, ConnectionState,
    SourceDelivery, inspect_clients_at,
};
use solstone_core_sol_link::device_migration::{
    MigrationError, MigrationIssuanceContext, migration_state,
};
use solstone_core_sol_link::pairing::RelayAccessSnapshot;
use solstone_core_sol_link::pairing::addresses::{
    PairingSnapshot, SystemInterfaceSource, SystemRouteIpv4Source, snapshot_from_sources,
};

use crate::JournalRoot;
use crate::pair_window_manager::PairWindowManager;

const CLIENT_ENTRY_FIELDS: [&str; 33] = [
    "cid",
    "cid_short",
    "device_label",
    "client_label",
    "label_ordinal",
    "display_label",
    "disambiguated_label",
    "paired_at",
    "role",
    "network",
    "kind",
    "last_seen_at",
    "last_accepted_ingest_at",
    "last_accepted_segment",
    "state",
    "group",
    "elapsed_ms",
    "clock_skew",
    "label",
    "reach",
    "capture_state",
    "capture_elapsed_ms",
    "unassessed_reason",
    "failing",
    "ingest_rejection",
    "source_delivery",
    "reported",
    "owner_label",
    "description_revision",
    "description_updated_at",
    "security_advisory",
    "can_forget",
    "declared_quiet",
];

pub(crate) fn router(prefix: &str, pair_windows: Arc<PairWindowManager>) -> Router {
    crate::shared_sources::router(prefix)
        .route(&format!("{prefix}/api/clients"), get(list))
        .route(
            &format!("{prefix}/api/clients/self"),
            get(get_self)
                .put(put_self)
                .layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .route(
            &format!("{prefix}/api/clients/self/rekey"),
            axum::routing::post(rekey_device).layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .route(
            &format!("{prefix}/api/clients/self/migration"),
            get(get_migration)
                .put(put_migration)
                .layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .route(
            &format!("{prefix}/api/clients/{{cid}}"),
            axum::routing::delete(delete_client),
        )
        .route(
            &format!("{prefix}/api/clients/{{cid}}/label"),
            axum::routing::patch(patch_label).layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .layer(Extension(pair_windows))
}

async fn rekey_device(
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    context: Option<Extension<crate::door::RekeyContext>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(pair_windows): Extension<Arc<PairWindowManager>>,
    basis: Option<Extension<AccessBasis>>,
    snapshot: Option<Extension<PairingSnapshot>>,
    relay_access: Option<Extension<RelayAccessSnapshot>>,
    body: Result<Bytes, axum::extract::rejection::BytesRejection>,
) -> Response {
    // Only legacy mTLS supplies a client leaf. A generation proof
    // retains source choices but transfers its identity through MOVE.
    let Some((cid, leaf_spki)) = migration_caller(basis).filter(|(_, spki)| !spki.is_empty())
    else {
        return migration_forbidden();
    };
    let body = match body {
        Ok(body) => body,
        Err(_) => return migration_error(MigrationError {
            reason: solstone_core_sol_link::device_migration::MigrationReasonCode::MigrationRequestInvalid,
        }),
    };
    let snapshot = match snapshot {
        Some(Extension(snapshot)) => snapshot,
        None => match snapshot_from_sources(&SystemInterfaceSource, &SystemRouteIpv4Source) {
            Ok(snapshot) => snapshot,
            Err(_) => return migration_state_unavailable(),
        },
    };
    let port = match read_direct_door_port(&root.0) {
        Ok(port) => port,
        Err(_) => return migration_state_unavailable(),
    };
    let local_endpoints = crate::network::response_local_endpoints(&root.0, &snapshot, port);
    let relay_access = relay_access
        .map(|Extension(snapshot)| snapshot)
        .or_else(|| {
            pair_windows
                .relay_access()
                .try_current(&root.0, crate::network::now())
        });
    let issuance = MigrationIssuanceContext {
        local_endpoints,
        relay_access,
    };
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let result = match context {
        Some(Extension(context)) => context.run(&root.0, &cid, &leaf_spki, &body, &issuance),
        None => return migration_state_unavailable(),
    };
    #[cfg(not(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    )))]
    let result = solstone_core_sol_link::device_migration::rekey(
        &root.0, &cid, &leaf_spki, &body, &issuance,
    );
    match result {
        Ok(outcome) => {
            let status = if outcome.created {
                StatusCode::CREATED
            } else {
                StatusCode::OK
            };
            (status, Json(outcome.response)).into_response()
        }
        Err(error) => migration_error(error),
    }
}

fn migration_state_unavailable() -> Response {
    migration_error(MigrationError {
        reason:
            solstone_core_sol_link::device_migration::MigrationReasonCode::MigrationStateUnavailable,
    })
}

async fn get_migration(
    Extension(root): Extension<Arc<JournalRoot>>,
    basis: Option<Extension<AccessBasis>>,
) -> Response {
    let Some((cid, _)) = migration_caller(basis) else {
        return migration_forbidden();
    };
    match migration_state(&root.0, &cid) {
        Ok(view) => Json(view).into_response(),
        Err(error) => migration_error(error),
    }
}

async fn put_migration(
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    context: Option<Extension<crate::door::RekeyContext>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    basis: Option<Extension<AccessBasis>>,
    body: Result<Bytes, axum::extract::rejection::BytesRejection>,
) -> Response {
    let Some((cid, _leaf)) = migration_caller(basis) else {
        return migration_forbidden();
    };
    let body = match body {
        Ok(body) => body,
        Err(_) => return migration_error(MigrationError {
            reason: solstone_core_sol_link::device_migration::MigrationReasonCode::MigrationRequestInvalid,
        }),
    };
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let result = match context {
        Some(Extension(context)) => context.choose(&root.0, &cid, _leaf.is_empty(), &body).await,
        None => return migration_state_unavailable(),
    };
    #[cfg(not(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    )))]
    let result = crate::device_migration::decide_and_resume(&root.0, &cid, &body);
    match result {
        Ok(view) => Json(view).into_response(),
        Err(error) => migration_error(error),
    }
}

fn migration_caller(basis: Option<Extension<AccessBasis>>) -> Option<(String, Vec<u8>)> {
    match basis.map(|Extension(basis)| basis) {
        Some(AccessBasis::LinkedDevice { cid, leaf_spki, .. }) => {
            Some((cid.as_str().to_owned(), leaf_spki))
        }
        Some(AccessBasis::Localhost | AccessBasis::PairingPeer { .. }) | None => None,
    }
}

fn migration_forbidden() -> Response {
    error_envelope(
        "migration_forbidden",
        "migration_forbidden",
        "migration_forbidden",
        StatusCode::FORBIDDEN,
    )
    .into_response()
}

pub(crate) fn migration_error(error: MigrationError) -> Response {
    let code = error.reason_code();
    let status =
        StatusCode::from_u16(error.status_code()).unwrap_or(StatusCode::SERVICE_UNAVAILABLE);
    error_envelope(code, code, code, status).into_response()
}

pub(crate) async fn redirect_app() -> Redirect {
    Redirect::permanent("/app/network/")
}

pub(crate) async fn redirect_workspace() -> Redirect {
    Redirect::permanent("/app/network/workspace")
}

#[allow(clippy::result_large_err)]
fn journal_identity_meta(journal_root: &std::path::Path) -> Result<JournalIdentityMeta, Response> {
    let name = match solstone_core_spl::load_link_state(journal_root) {
        solstone_core_spl::LinkStateRead::Present(state) => {
            match solstone_core_sol_link::mark::mark_words_from_jid(&state.instance_id) {
                Ok(words) => Some(words),
                Err(_) => {
                    return Err(crate::network::refusal(
                        "journal_identity_unavailable",
                        "journal identity could not be read",
                        StatusCode::INTERNAL_SERVER_ERROR,
                    ));
                }
            }
        }
        _ => None,
    };
    Ok(JournalIdentityMeta {
        name,
        version: env!("CARGO_PKG_VERSION").to_owned(),
    })
}

async fn get_self(
    Extension(root): Extension<Arc<JournalRoot>>,
    basis: Option<Extension<AccessBasis>>,
) -> Response {
    let Some(Extension(basis)) = basis else {
        return crate::network::refusal(
            "client_description_forbidden",
            "access basis required",
            StatusCode::FORBIDDEN,
        );
    };
    let cid = match basis {
        AccessBasis::LinkedDevice { cid, .. } => cid.as_str().to_owned(),
        AccessBasis::Localhost | AccessBasis::PairingPeer { .. } => {
            return crate::network::refusal(
                "client_description_forbidden",
                "linked device access required",
                StatusCode::FORBIDDEN,
            );
        }
    };
    let meta = match journal_identity_meta(&root.0) {
        Ok(meta) => meta,
        Err(response) => return response,
    };
    match get_description_response(&root.0, &cid, false, meta) {
        Ok(resp) => Json(resp).into_response(),
        Err(DescriptionMutationError::NotAuthorized) => crate::network::refusal(
            "client_description_forbidden",
            "client is not authorized",
            StatusCode::FORBIDDEN,
        ),
        Err(DescriptionMutationError::UnreadableStore(_)) => crate::network::refusal(
            "client_description_unreadable",
            "client description store could not be read",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        Err(DescriptionMutationError::UnreadableLedger(_)) => crate::network::refusal(
            "authorization_ledger_unreadable",
            "authorized-client ledger could not be read",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        Err(_) => crate::network::refusal(
            "client_description_unreadable",
            "client description could not be read",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

async fn put_self(
    Extension(root): Extension<Arc<JournalRoot>>,
    basis: Option<Extension<AccessBasis>>,
    body: Result<Json<PutSelfDescriptionRequest>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Some(Extension(basis)) = basis else {
        return crate::network::refusal(
            "client_description_forbidden",
            "access basis required",
            StatusCode::FORBIDDEN,
        );
    };
    let cid = match basis {
        AccessBasis::LinkedDevice { cid, .. } => cid.as_str().to_owned(),
        AccessBasis::Localhost | AccessBasis::PairingPeer { .. } => {
            return crate::network::refusal(
                "client_description_forbidden",
                "linked device access required",
                StatusCode::FORBIDDEN,
            );
        }
    };
    let Json(request) = match body {
        Ok(json) => json,
        Err(_) => {
            return crate::network::refusal(
                "client_description_invalid",
                "invalid client description payload",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let meta = match journal_identity_meta(&root.0) {
        Ok(meta) => meta,
        Err(response) => return response,
    };
    let now = time::OffsetDateTime::now_utc();
    match put_self_description(&root.0, &cid, request, now, meta) {
        Ok(resp) => {
            #[cfg(feature = "host")]
            crate::security_advisory::refresh_paired_devices_async(root.0.clone()).await;
            Json(resp).into_response()
        }
        Err(DescriptionMutationError::NotAuthorized) => crate::network::refusal(
            "client_description_forbidden",
            "client is not authorized",
            StatusCode::FORBIDDEN,
        ),
        Err(DescriptionMutationError::RevisionConflict) => crate::network::refusal(
            "revision_conflict",
            "revision conflict",
            StatusCode::CONFLICT,
        ),
        Err(DescriptionMutationError::Invalid(detail)) => crate::network::refusal(
            "client_description_invalid",
            detail,
            StatusCode::BAD_REQUEST,
        ),
        Err(DescriptionMutationError::UnreadableStore(_)) => crate::network::refusal(
            "client_description_unreadable",
            "client description store could not be read",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        Err(DescriptionMutationError::UnreadableLedger(_)) => crate::network::refusal(
            "authorization_ledger_unreadable",
            "authorized-client ledger could not be read",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        Err(_) => crate::network::refusal(
            "client_description_unreadable",
            "failed to update client description",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

async fn patch_label(
    Extension(root): Extension<Arc<JournalRoot>>,
    basis: Option<Extension<AccessBasis>>,
    Path(cid): Path<String>,
    body: Result<Json<PatchClientLabelRequest>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Some(Extension(basis)) = basis else {
        return crate::network::refusal(
            "client_description_forbidden",
            "access basis required",
            StatusCode::FORBIDDEN,
        );
    };
    if !require_access(&basis) {
        return crate::network::refusal(
            "client_description_forbidden",
            "owner access is required",
            StatusCode::FORBIDDEN,
        );
    }
    let Json(request) = match body {
        Ok(json) => json,
        Err(_) => {
            return crate::network::refusal(
                "client_description_invalid",
                "invalid client label payload",
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let meta = match journal_identity_meta(&root.0) {
        Ok(meta) => meta,
        Err(response) => return response,
    };
    let now = time::OffsetDateTime::now_utc();
    match patch_owner_label(&root.0, &cid, request.label, now, meta) {
        Ok(resp) => {
            #[cfg(feature = "host")]
            crate::security_advisory::refresh_paired_devices_async(root.0.clone()).await;
            Json(resp).into_response()
        }
        Err(DescriptionMutationError::NotFound) => crate::network::refusal(
            "not_found",
            "paired device not found",
            StatusCode::NOT_FOUND,
        ),
        Err(DescriptionMutationError::Invalid(detail)) => crate::network::refusal(
            "client_description_invalid",
            detail,
            StatusCode::BAD_REQUEST,
        ),
        Err(DescriptionMutationError::UnreadableStore(_)) => crate::network::refusal(
            "client_description_unreadable",
            "client description store could not be read",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        Err(DescriptionMutationError::UnreadableLedger(_)) => crate::network::refusal(
            "authorization_ledger_unreadable",
            "authorized-client ledger could not be read",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        Err(_) => crate::network::refusal(
            "client_description_unreadable",
            "failed to update client label",
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

async fn list(
    Extension(root): Extension<Arc<JournalRoot>>,
    fixed_clock: Option<Extension<crate::FixedClock>>,
    locale: Option<Extension<ResponseLocale>>,
    #[cfg(feature = "host")] context: Option<Extension<crate::door::RemovalContext>>,
    #[cfg(feature = "host")] host_label_ext: Option<Extension<crate::network_writes::HostLabel>>,
    #[cfg(feature = "host")] host_override: Option<
        Extension<crate::network_writes::HostLabelOverride>,
    >,
) -> Response {
    let journal_root = root.0.clone();
    let locale = crate::window_catalog::response_locale(locale);
    #[cfg(feature = "host")]
    let explicit_host_label = host_override
        .map(|Extension(value)| value.0)
        .or_else(|| host_label_ext.map(|Extension(value)| value.0));
    #[cfg(feature = "host")]
    let guarded = {
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        {
            context.as_ref().is_none_or(|ctx| ctx.0.guarded())
        }
        #[cfg(not(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        )))]
        {
            let _ = &context;
            false
        }
    };
    // A read-only journal served at a fixed clock judges device freshness
    // at that clock, like every other age on its pages.
    let now = fixed_clock
        .and_then(|Extension(clock)| clock.0)
        .map_or_else(now_ms, |at| at.as_millisecond());
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::NetworkClients,
        move || {
            let descriptions = match read_descriptions(&journal_root) {
                Ok(descriptions) => descriptions,
                Err(_) => {
                    return crate::network::refusal(
                        "client_description_unreadable",
                        "client description store could not be read",
                        StatusCode::SERVICE_UNAVAILABLE,
                    );
                }
            };
            let unnamed_fallback = crate::window_catalog::text(
                locale,
                "journal.window.health.status.an.unnamed.device",
            );
            #[cfg(feature = "host")]
            let advisory_flags = crate::security_advisory::active_device_flags(&journal_root);
            #[cfg(not(feature = "host"))]
            let advisory_flags: BTreeMap<String, Value> = BTreeMap::new();
            #[cfg(feature = "host")]
            let host_label = explicit_host_label
                .unwrap_or_else(crate::network_writes::local_host_label);
            #[cfg(feature = "host")]
            let forget_evidence =
                crate::network_writes::load_forget_activity(&journal_root, guarded);
            #[cfg(feature = "host")]
            let declarations =
                solstone_core_sol_link::source_declarations::read(&journal_root)
                    .unwrap_or_default();
            let carried_lookup = std::cell::OnceCell::new();
            match inspect_clients_at(&journal_root, now) {
                ClientInspection::Empty { clients, activity }
                | ClientInspection::Ready { clients, activity } => {
                    let entries: Vec<_> = clients
                        .iter()
                        .map(|client| client.client_entry.clone())
                        .collect();
                    let canonical_labels =
                        disambiguated_labels(&entries, &descriptions, &unnamed_fallback);
                    Json(json!({
                        "clients": clients
                            .iter()
                            .map(|client| {
                                let disambiguated = canonical_labels
                                    .get(&client.cid)
                                    .cloned()
                                    .unwrap_or_else(|| unnamed_fallback.clone());
                                let advisory = advisory_flags.get(&client.cid).cloned();
                                #[cfg(feature = "host")]
                                let can_forget =
                                    crate::network_writes::check_forget_with_activity(
                                        &client.client_entry,
                                        &host_label,
                                        &forget_evidence,
                                    )
                                    .is_ok();
                                #[cfg(not(feature = "host"))]
                                let can_forget = false;
                                #[cfg(feature = "host")]
                                let declared_quiet = client.capture_state
                                    == ClientCaptureState::NoCapture
                                    && declarations.get(&client.cid).is_some_and(|decl| {
                                        decl.sources.iter().any(|source| {
                                            matches!(
                                                source.state,
                                                solstone_core_sol_link::source_declarations::State::On
                                                    | solstone_core_sol_link::source_declarations::State::Paused
                                            )
                                        })
                                    });
                                #[cfg(not(feature = "host"))]
                                let declared_quiet = false;
                                client_json(
                                    &journal_root,
                                    &carried_lookup,
                                    client,
                                    activity,
                                    descriptions.get(&client.cid),
                                    &disambiguated,
                                    advisory,
                                    can_forget,
                                    declared_quiet,
                                )
                            })
                            .collect::<Vec<_>>(),
                    }))
                    .into_response()
                }
                ClientInspection::LedgerUnavailable { reason, .. } => {
                    let (reason_code, detail) = match reason {
                        ClientLedgerUnavailable::Unreadable => (
                            "authorization_ledger_unreadable",
                            "authorized-client ledger could not be read",
                        ),
                        ClientLedgerUnavailable::Malformed => (
                            "authorization_ledger_malformed",
                            "authorized-client ledger is invalid",
                        ),
                        ClientLedgerUnavailable::DuplicateCid => (
                            "authorization_ledger_duplicate_cid",
                            "authorized-client ledger contains a duplicate client identifier",
                        ),
                    };
                    log::warn!(
                        "network clients could not read the authorization ledger: {reason_code}"
                    );
                    crate::network::refusal(reason_code, detail, StatusCode::SERVICE_UNAVAILABLE)
                }
            }
        },
    )
    .await
}

async fn delete_client(
    context: Option<Extension<crate::door::RemovalContext>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    Path(cid): Path<String>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = crate::window_catalog::response_locale(locale);
    match crate::door::RemovalContext::remove(
        context,
        &root.0,
        &cid,
        false,
        locale,
        |_, _, _, _| None,
    )
    .await
    {
        Ok(true) => {
            #[cfg(feature = "host")]
            crate::security_advisory::refresh_paired_devices_async(root.0.clone()).await;
            Json(json!({"unpaired": cid})).into_response()
        }
        Ok(_) => crate::network::refusal(
            "paired_device_not_found",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.paired.device.not.found.paired.device.not.found",
            ),
            StatusCode::NOT_FOUND,
        ),
        Err(response) => response,
    }
}

#[allow(clippy::too_many_arguments)]
fn client_json(
    journal: &std::path::Path,
    carried_lookup: &std::cell::OnceCell<solstone_core_ingest::CarriedLookup>,
    client: &ClientAssessment,
    activity: ClientActivityState,
    stored_desc: Option<&StoredClientDescription>,
    disambiguated_label: &str,
    security_advisory: Option<Value>,
    can_forget: bool,
    declared_quiet: bool,
) -> Value {
    let entry = &client.client_entry;
    let (state, group, elapsed_ms, clock_skew, label, reach) = connection_fields(client);
    let (capture_state, unassessed_reason) = capture_fields(client, activity);
    let display_label = current_display_label(entry, stored_desc);
    let value = Map::from_iter([
        ("cid".to_owned(), json!(client.cid)),
        ("cid_short".to_owned(), json!(cid_short(&client.cid))),
        ("device_label".to_owned(), json!(entry.device_label)),
        ("client_label".to_owned(), json!(entry.client_label)),
        ("label_ordinal".to_owned(), json!(entry.label_ordinal)),
        ("display_label".to_owned(), json!(display_label)),
        ("disambiguated_label".to_owned(), json!(disambiguated_label)),
        (
            "reported".to_owned(),
            json!(stored_desc.and_then(|s| s.reported.as_ref())),
        ),
        (
            "owner_label".to_owned(),
            json!(stored_desc.and_then(|s| s.owner_label.as_ref())),
        ),
        (
            "description_revision".to_owned(),
            json!(stored_desc.map_or(0, |s| s.revision)),
        ),
        (
            "description_updated_at".to_owned(),
            json!(stored_desc.and_then(|s| s.updated_at.as_ref())),
        ),
        ("paired_at".to_owned(), json!(entry.paired_at)),
        ("role".to_owned(), json!(entry.role.as_wire())),
        ("network".to_owned(), json!(entry.network)),
        ("kind".to_owned(), json!(entry.kind)),
        (
            "last_seen_at".to_owned(),
            client.last_seen_at.clone().map_or(Value::Null, Value::from),
        ),
        (
            "last_accepted_ingest_at".to_owned(),
            client
                .last_accepted_ingest_at
                .clone()
                .map_or(Value::Null, Value::from),
        ),
        (
            "last_accepted_segment".to_owned(),
            client
                .last_accepted_segment
                .as_ref()
                .map_or(Value::Null, |segment| json!(segment)),
        ),
        ("state".to_owned(), state),
        ("group".to_owned(), group),
        ("elapsed_ms".to_owned(), elapsed_ms),
        ("clock_skew".to_owned(), clock_skew),
        ("label".to_owned(), label),
        ("reach".to_owned(), reach),
        ("capture_state".to_owned(), json!(capture_state)),
        (
            "capture_elapsed_ms".to_owned(),
            client.capture_elapsed_ms.map_or(Value::Null, Value::from),
        ),
        ("unassessed_reason".to_owned(), unassessed_reason),
        (
            "failing".to_owned(),
            json!(matches!(client.capture_state, ClientCaptureState::Degraded)),
        ),
        (
            "ingest_rejection".to_owned(),
            client
                .ingest_rejection
                .as_ref()
                .map_or(Value::Null, |rejection| json!(rejection)),
        ),
        (
            "source_delivery".to_owned(),
            source_delivery_json(journal, carried_lookup, client),
        ),
        (
            "security_advisory".to_owned(),
            security_advisory.unwrap_or(Value::Null),
        ),
        ("can_forget".to_owned(), json!(can_forget)),
        ("declared_quiet".to_owned(), json!(declared_quiet)),
    ]);
    debug_assert_eq!(value.len(), CLIENT_ENTRY_FIELDS.len());
    Value::Object(value)
}

/// Uploads that are the device's own capture and name no single kind: a
/// computer's unnamed screen and audio, and a phone's segment upload.
const OWN_CAPTURE_SOURCES: [&str; 3] = ["", "mobile", "mobile-segment"];

fn source_delivery_json(
    journal: &std::path::Path,
    carried_lookup: &std::cell::OnceCell<solstone_core_ingest::CarriedLookup>,
    client: &ClientAssessment,
) -> Value {
    if client.source_delivery.is_empty() {
        return Value::Null;
    }
    Value::Object(
        client
            .source_delivery
            .iter()
            .filter(|(source, _)| {
                cfg!(feature = "glow-dev") || !matches!(source.as_str(), "glow" | "watch-glow")
            })
            .map(|(source, row)| {
                let mut value = json!({
                    "state": source_delivery_state(row.state),
                    "elapsed_ms": row.elapsed_ms,
                    "last_accepted_ingest_at": row.last_accepted_ingest_at,
                    "ingest_rejection": row
                        .ingest_rejection
                        .as_ref()
                        .map_or(Value::Null, |rejection| json!(rejection)),
                });
                if OWN_CAPTURE_SOURCES.contains(&source.as_str()) {
                    value["carried"] =
                        carried_json(journal, carried_lookup, &client.cid, source, row);
                    value["carried_recently"] =
                        carried_recently_json(journal, carried_lookup, &client.cid, source, row);
                }
                (source.clone(), value)
            })
            .collect(),
    )
}

/// What the latest accepted upload under this own-capture source carried.
fn carried_json(
    journal: &std::path::Path,
    carried_lookup: &std::cell::OnceCell<solstone_core_ingest::CarriedLookup>,
    cid: &str,
    source: &str,
    row: &solstone_core_sol_link::client_status::SourceDeliveryRow,
) -> Value {
    let Some(segment) = row.last_accepted_segment.as_ref() else {
        return json!([]);
    };
    let lookup = carried_lookup.get_or_init(|| solstone_core_ingest::CarriedLookup::load(journal));
    let kinds = solstone_core_ingest::carried_kinds_with(
        journal,
        lookup,
        cid,
        source,
        &segment.day,
        &segment.name,
    );
    Value::Array(kinds.into_iter().map(|kind| json!(kind.as_str())).collect())
}

/// Each kind the device itself sent under this own-capture source lately, with
/// when it was accepted, or null for one whose time was never logged. Null as a
/// whole when it can't be read.
fn carried_recently_json(
    journal: &std::path::Path,
    carried_lookup: &std::cell::OnceCell<solstone_core_ingest::CarriedLookup>,
    cid: &str,
    source: &str,
    row: &solstone_core_sol_link::client_status::SourceDeliveryRow,
) -> Value {
    let Some(segment) = row.last_accepted_segment.as_ref() else {
        return json!({});
    };
    let lookup = carried_lookup.get_or_init(|| solstone_core_ingest::CarriedLookup::load(journal));
    solstone_core_ingest::recent_kinds(
        journal,
        lookup,
        cid,
        source,
        &segment.day,
        &segment.name,
        row.last_accepted_ingest_at.as_deref().unwrap_or_default(),
    )
    .map_or(Value::Null, |kinds| {
        kinds
            .into_iter()
            .map(|(kind, at)| {
                let at = at.and_then(|at| jiff::Timestamp::from_millisecond(at).ok());
                (
                    kind.as_str(),
                    json!(at.map(solstone_core_time::utc_rfc3339)),
                )
            })
            .collect()
    })
}

fn source_delivery_state(state: SourceDelivery) -> &'static str {
    match state {
        SourceDelivery::Current => "current",
        SourceDelivery::NeedsAttention => "needs_attention",
        SourceDelivery::Unknown => "unknown",
    }
}

fn cid_short(cid: &str) -> String {
    cid.strip_prefix("sha256:")
        .unwrap_or(cid)
        .chars()
        .take(16)
        .collect()
}

fn connection_fields(client: &ClientAssessment) -> (Value, Value, Value, Value, Value, Value) {
    match &client.connection {
        ConnectionFreshness::Unknown => (
            json!("unknown"),
            json!("unknown"),
            Value::Null,
            Value::Null,
            json!("unknown"),
            json!("unknown"),
        ),
        ConnectionFreshness::Known {
            state,
            group,
            elapsed_ms,
            clock_skew,
            label,
            reach,
        } => (
            json!(connection_state(*state)),
            json!(connection_group(*group)),
            elapsed_ms.map_or(Value::Null, Value::from),
            json!(clock_skew),
            json!(label),
            json!(client_reach(*reach)),
        ),
    }
}

fn capture_fields(
    client: &ClientAssessment,
    activity: ClientActivityState,
) -> (&'static str, Value) {
    match client.capture_state {
        ClientCaptureState::Unknown => (
            "unknown",
            match activity {
                ClientActivityState::Unreadable => json!("activity_unreadable"),
                ClientActivityState::Malformed => json!("activity_malformed"),
                ClientActivityState::Present | ClientActivityState::Missing => {
                    json!("capture_activity_unknown")
                }
            },
        ),
        ClientCaptureState::NoCapture => ("no_capture", Value::Null),
        ClientCaptureState::Degraded => ("degraded", Value::Null),
        ClientCaptureState::Active => ("active", Value::Null),
        ClientCaptureState::Stale => ("stale", Value::Null),
        ClientCaptureState::Offline => ("offline", Value::Null),
    }
}

fn connection_state(state: ConnectionState) -> &'static str {
    match state {
        ConnectionState::Connected => "connected",
        ConnectionState::Stale => "stale",
        ConnectionState::Disconnected => "disconnected",
    }
}

fn connection_group(group: ConnectionGroup) -> &'static str {
    match group {
        ConnectionGroup::Active => "active",
        ConnectionGroup::Stale => "stale",
        ConnectionGroup::Inactive => "inactive",
    }
}

fn client_reach(reach: ClientReach) -> &'static str {
    match reach {
        ClientReach::Active => "active",
        ClientReach::Stale => "stale",
        ClientReach::Offline => "offline",
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is after the Unix epoch")
        .as_millis()
        .try_into()
        .expect("Unix timestamp fits i64")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use rcgen::{CertificateParams, KeyPair, PKCS_ECDSA_P256_SHA256};
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};

    use super::*;
    use crate::network::{NETWORK_DEVICE_FIELDS, NETWORK_ROUTE_PREFIXES};

    struct EstablishedJournal(tempfile::TempDir);

    impl EstablishedJournal {
        fn new() -> Self {
            let parent = fs::canonicalize(std::env::temp_dir()).expect("temporary directory");
            let dir = tempfile::TempDir::new_in(parent).expect("journal root");
            fs::create_dir(dir.path().join("config")).expect("config directory");
            fs::write(
                dir.path().join("config/journal.json"),
                br#"{"setup":{"completed_at":1767225600}}"#,
            )
            .expect("journal config");
            Self(dir)
        }

        fn write_ledger(&self, entries: Value) {
            let link = self.0.path().join("link");
            fs::create_dir_all(&link).expect("link directory");
            fs::write(link.join("authorized_clients.json"), entries.to_string())
                .expect("authorization ledger");
        }

        fn write_activity(&self, activity: Value) {
            let link = self.0.path().join("link");
            fs::create_dir_all(&link).expect("link directory");
            fs::write(link.join("devices.json"), activity.to_string()).expect("activity metadata");
        }
    }

    fn migration_identity(journal: &std::path::Path) -> (String, Vec<u8>, String) {
        use solstone_core_sol_link::ca::{generate_ca, jid_from_spki, sign_csr};
        use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};

        let ca = generate_ca().expect("test CA");
        let instance_id = jid_from_spki(ca.spki_der()).expect("instance ID");
        let ca_dir = journal.join("link/ca");
        fs::create_dir_all(&ca_dir).expect("CA directory");
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).expect("CA certificate");
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).expect("CA key");
        fs::write(
            journal.join("link/state.json"),
            serde_json::to_vec(&json!({"instance_id": instance_id, "home_label": "Test Home"}))
                .unwrap(),
        )
        .expect("link state");

        let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("client key");
        let csr = CertificateParams::default()
            .serialize_request(&key)
            .expect("client CSR")
            .pem()
            .expect("CSR PEM");
        let cert = sign_csr(&ca, &csr, "Old phone").expect("client certificate");
        let cid = cert.cid().to_owned();
        let (_, pem) = x509_parser::pem::parse_x509_pem(cert.pem().as_bytes()).unwrap();
        let (_, leaf) = x509_parser::parse_x509_certificate(&pem.contents).unwrap();
        let leaf_spki = leaf.tbs_certificate.subject_pki.raw.to_vec();
        AuthorizationLedger::new(journal)
            .add(ClientEntry::new(
                &cid,
                "Old phone",
                "2026-09-01T00:00:00Z",
                &instance_id,
                ClientRole::Roleless,
            ))
            .expect("authorized client");
        let new_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("new client key");
        let new_csr = CertificateParams::default()
            .serialize_request(&new_key)
            .expect("new client CSR")
            .pem()
            .expect("new CSR PEM");
        (cid, leaf_spki, new_csr)
    }

    fn client(cid: &str, label: &str) -> Value {
        json!({
            "fingerprint": cid,
            "device_label": label,
            "paired_at": "2026-08-13T00:00:00Z",
            "instance_id": "device-instance",
            "role": "observer",
            "network": "home",
            "client_label": "Phone",
            "label_ordinal": 2,
            "kind": "cert",
        })
    }

    async fn request(app: axum::Router, request: Request<Body>) -> (StatusCode, Value) {
        let response = app.oneshot(request).await.expect("router responds");
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body reads");
        let value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        (status, value)
    }

    #[tokio::test]
    async fn client_list_omits_can_edit_labels_for_every_basis() {
        let journal = EstablishedJournal::new();
        let app = crate::router(journal.0.path().to_path_buf());
        let cid = LinkedDeviceCid::try_from(
            "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        )
        .unwrap();
        for basis in [
            None,
            Some(AccessBasis::Localhost),
            Some(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            }),
            Some(AccessBasis::LinkedDevice {
                cid,
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            }),
        ] {
            let mut req = Request::get("/app/network/api/clients")
                .body(Body::empty())
                .unwrap();
            if let Some(basis) = basis {
                req.extensions_mut().insert(basis);
            }
            let (status, body) = request(app.clone(), req).await;
            assert_eq!(status, StatusCode::OK);
            assert!(body.get("can_edit_labels").is_none());
        }
    }

    #[tokio::test]
    async fn api_clients_projects_the_full_client_vocabulary_on_both_prefixes() {
        let cid = "sha256:0123456789abcdef0123456789abcdef";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid, "phone")]));
        journal.write_activity(json!({
            cid: {
                "last_seen_at": "2026-08-13T00:01:00Z",
                "last_accepted_ingest_at": "2026-08-13T00:02:00Z",
                "last_accepted_segment": {"day": "20260813", "name": "120000"},
                "ingest_rejection": {
                    "reason_code": "event_append_failed",
                    "first": "2026-08-13T00:03:00Z",
                    "latest": "2026-08-13T00:04:00Z",
                    "active_count": 2
                }
            }
        }));
        let app = crate::router(journal.0.path().to_path_buf());

        for prefix in NETWORK_ROUTE_PREFIXES {
            let (status, body) = request(
                app.clone(),
                Request::get(format!("{prefix}/api/clients"))
                    .body(Body::empty())
                    .expect("request"),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{prefix}");
            let row = &body["clients"][0];
            let fields = row
                .as_object()
                .expect("client row")
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>();
            assert_eq!(
                fields,
                CLIENT_ENTRY_FIELDS.into_iter().collect::<BTreeSet<_>>(),
                "{prefix}"
            );
            assert_eq!(row["cid"], cid);
            assert_eq!(row["cid_short"], "0123456789abcdef");
            assert_eq!(
                row["last_accepted_segment"],
                json!({"day": "20260813", "name": "120000"})
            );
            assert_eq!(row["capture_state"], "degraded");
            assert!(row["failing"].as_bool().expect("failing boolean"));
            assert!(row["source_delivery"].is_null());
        }
    }

    #[tokio::test]
    async fn migration_get_is_mounted_on_both_network_prefixes() {
        let cid = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid, "phone")]));
        let app = crate::router(journal.0.path().to_path_buf());

        for prefix in NETWORK_ROUTE_PREFIXES {
            let mut req = Request::get(format!("{prefix}/api/clients/self/migration"))
                .body(Body::empty())
                .expect("request");
            req.extensions_mut().insert(AccessBasis::LinkedDevice {
                carrier: Carrier::Direct,
                cid: LinkedDeviceCid::try_from(cid).expect("fixture cid"),
                leaf_spki: vec![0x30, 0x00],
            });
            let (status, body) = request(app.clone(), req).await;
            assert_eq!(status, StatusCode::OK, "{prefix}");
            assert_eq!(body["protocol_version"], 1);
            assert_eq!(body["state"], "none");
            assert!(body["rekey_operation_id"].is_null());
            assert!(body["previous_cid"].is_null());
            assert!(body["replaced_cid"].is_null());
        }
    }

    #[tokio::test]
    async fn migration_generation_can_choose_a_source_but_cannot_rekey() {
        for prefix in NETWORK_ROUTE_PREFIXES {
            for carrier in [Carrier::Direct, Carrier::ViaSpl] {
                let journal = EstablishedJournal::new();
                let (cid, _, csr) = migration_identity(journal.0.path());
                let app = crate::router(journal.0.path().to_path_buf());
                #[cfg(all(
                    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
                    any(target_os = "linux", target_os = "macos", windows)
                ))]
                let app = app.layer(Extension(crate::door::RekeyContext::uninstalled()));
                let identity = AccessBasis::LinkedDevice {
                    cid: LinkedDeviceCid::try_from(cid.as_str()).unwrap(),
                    carrier,
                    leaf_spki: Vec::new(),
                };
                let op = "123e4567-e89b-42d3-a456-426614174110";
                let mut req = Request::post(format!("{prefix}/api/clients/self/rekey"))
                    .header("Content-Type", "application/json")
                    .body(Body::from(
                        json!({
                            "protocol_version":1,"operation_id":op,"csr":csr,
                            "device_label":"Phone","client_label":"Fresh","platform":"android"
                        })
                        .to_string(),
                    ))
                    .unwrap();
                req.extensions_mut().insert(identity.clone());
                let (status, body) = request(app.clone(), req).await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{prefix} {carrier:?}");
                assert_eq!(body["reason_code"], "migration_forbidden");
                assert!(
                    !journal
                        .0
                        .path()
                        .join("link/device-migrations/operations")
                        .exists()
                );
                for put in [true, false] {
                    let url = format!("{prefix}/api/clients/self/migration");
                    let mut req = if put {
                        Request::put(url)
                            .header("Content-Type", "application/json")
                            .body(Body::from(
                                json!({
                                    "protocol_version":1,"operation_id":op,"choice":"new_device"
                                })
                                .to_string(),
                            ))
                            .unwrap()
                    } else {
                        Request::get(url).body(Body::empty()).unwrap()
                    };
                    req.extensions_mut().insert(identity.clone());
                    let (status, body) = request(app.clone(), req).await;
                    assert_eq!(status, StatusCode::OK, "{prefix} {carrier:?} {body}");
                    assert_eq!(body["state"], "new_device");
                }
            }
        }
    }

    #[tokio::test]
    async fn migration_rekey_handlers_use_injected_issuance_context_for_both_carriers_and_prefixes()
    {
        use solstone_core_sol_link::pairing::RelayAccessSnapshot;
        use solstone_core_sol_link::pairing::addresses::{
            EndpointScope, LocalEndpoint, PairingSnapshot,
        };

        let journal = EstablishedJournal::new();
        let (cid, leaf_spki, csr) = migration_identity(journal.0.path());
        let app = crate::router(journal.0.path().to_path_buf());
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        let app = app.layer(Extension(crate::door::RekeyContext::uninstalled()));
        let snapshot = PairingSnapshot {
            endpoints: vec![LocalEndpoint {
                ip: "192.0.2.44".parse().unwrap(),
                scope: EndpointScope::Lan,
            }],
            route_ipv4: None,
        };
        let relay = RelayAccessSnapshot {
            protocol_version: 2,
            status: "ready".to_owned(),
            relay_origin: "https://relay.example.invalid".to_owned(),
            instance_id: "fixture-instance".to_owned(),
            device_token: "injected-token".to_owned(),
            expires_at: "2026-09-02T00:00:00Z".to_owned(),
        };
        let expected_endpoints = json!([{"ip": "192.0.2.44", "port": 7657, "scope": "lan"}]);

        let cases = [
            (
                "/app/network",
                Carrier::Direct,
                "123e4567-e89b-42d3-a456-426614174100",
            ),
            (
                "/app/network",
                Carrier::ViaSpl,
                "123e4567-e89b-42d3-a456-426614174101",
            ),
            (
                "/app/link",
                Carrier::Direct,
                "123e4567-e89b-42d3-a456-426614174102",
            ),
            (
                "/app/link",
                Carrier::ViaSpl,
                "123e4567-e89b-42d3-a456-426614174103",
            ),
        ];
        for (prefix, carrier, operation_id) in cases {
            let mut req = Request::post(format!("{prefix}/api/clients/self/rekey"))
                .header("Content-Type", "application/json")
                .body(Body::from(
                    json!({
                        "protocol_version": 1,
                        "operation_id": operation_id,
                        "csr": csr.clone(),
                        "device_label": "New phone",
                        "client_label": "Request client label",
                        "platform": "android"
                    })
                    .to_string(),
                ))
                .unwrap();
            req.extensions_mut().insert(AccessBasis::LinkedDevice {
                carrier,
                cid: LinkedDeviceCid::try_from(cid.as_str()).unwrap(),
                leaf_spki: leaf_spki.clone(),
            });
            req.extensions_mut().insert(snapshot.clone());
            req.extensions_mut().insert(relay.clone());

            let (status, body) = request(app.clone(), req).await;
            assert_eq!(status, StatusCode::CREATED, "{prefix} {carrier:?}");
            assert_eq!(body["protocol_version"], 1);
            assert_eq!(body["state"], "pending");
            assert_eq!(body["pairing"]["fingerprint"], body["cid"]);
            assert_eq!(body["pairing"]["local_endpoints"], expected_endpoints);
            assert_eq!(
                body["pairing"]["relay_access"]["device_token"],
                "injected-token"
            );

            let operation_path = journal
                .0
                .path()
                .join("link/device-migrations/operations")
                .join(format!("{operation_id}.json"));
            let record: Value = serde_json::from_slice(&fs::read(operation_path).unwrap()).unwrap();
            assert_eq!(record["pairing"]["local_endpoints"], expected_endpoints);
            assert_eq!(
                record["pairing"]["relay_access"],
                serde_json::to_value(&relay).unwrap()
            );
        }

        for prefix in NETWORK_ROUTE_PREFIXES {
            for basis in [
                AccessBasis::Localhost,
                AccessBasis::PairingPeer {
                    carrier: Carrier::Direct,
                },
            ] {
                let mut req = Request::post(format!("{prefix}/api/clients/self/rekey"))
                    .header("Content-Type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap();
                req.extensions_mut().insert(basis);
                req.extensions_mut().insert(snapshot.clone());
                req.extensions_mut().insert(relay.clone());
                let (status, body) = request(app.clone(), req).await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{prefix}");
                assert_eq!(body["reason_code"], "migration_forbidden");
            }
        }
    }

    #[tokio::test]
    async fn api_clients_single_source_keeps_existing_fields_and_adds_source_delivery() {
        let cid = "sha256:0123456789abcdef0123456789abcdef";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid, "phone")]));
        journal.write_activity(json!({
            cid: {
                "last_seen_at": "2026-08-13T00:01:00Z",
                "last_accepted_ingest_at": "2026-08-13T00:02:00Z",
                "sources": {
                    "audio": {"last_accepted_ingest_at": "2026-08-13T00:02:00Z"}
                }
            }
        }));
        let (status, body) = request(
            crate::router(journal.0.path().to_path_buf()),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let row = &body["clients"][0];
        assert_eq!(row["last_accepted_ingest_at"], "2026-08-13T00:02:00Z");
        assert!(row["source_delivery"]["audio"].is_object());
        assert_eq!(row["source_delivery"].as_object().unwrap().len(), 1);
        assert_eq!(
            row.as_object()
                .expect("client row")
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>(),
            CLIENT_ENTRY_FIELDS.into_iter().collect::<BTreeSet<_>>()
        );
    }

    #[tokio::test]
    async fn api_clients_projects_source_delivery_for_multi_source_activity() {
        let cid = "sha256:0123456789abcdef0123456789abcdef";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid, "phone")]));
        journal.write_activity(json!({
            cid: {
                "last_seen_at": "2026-08-13T00:01:00Z",
                "last_accepted_ingest_at": "2026-08-13T00:02:00Z",
                "sources": {
                    "audio": {"last_accepted_ingest_at": "2026-08-13T00:02:00Z"},
                    "location": {"last_accepted_ingest_at": "2026-08-13T00:00:00Z"}
                }
            }
        }));
        let (status, body) = request(
            crate::router(journal.0.path().to_path_buf()),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let row = &body["clients"][0];
        assert!(row["source_delivery"].is_object());
        assert!(row["source_delivery"]["audio"]["state"].is_string());
        assert!(row["source_delivery"]["location"]["state"].is_string());
        assert!(row["source_delivery"]["audio"]["ingest_rejection"].is_null());
        assert_eq!(
            row["source_delivery"]["audio"]["last_accepted_ingest_at"],
            "2026-08-13T00:02:00Z"
        );
        assert_eq!(
            row["source_delivery"]["location"]["last_accepted_ingest_at"],
            "2026-08-13T00:00:00Z"
        );
    }

    #[tokio::test]
    async fn api_clients_says_what_only_the_own_capture_carried() {
        let cid = "sha256:0123456789abcdef0123456789abcdef";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid, "mac")]));
        journal.write_activity(json!({
            cid: {
                "last_seen_at": "2026-08-13T00:01:00Z",
                "last_accepted_ingest_at": "2026-08-13T00:02:00Z",
                "sources": {
                    "": {
                        "last_accepted_ingest_at": "2026-08-13T00:02:00Z",
                        "last_accepted_segment": {"day": "20260813", "name": "000000_300"}
                    },
                    "browser": {"last_accepted_ingest_at": "2026-08-13T00:00:00Z"}
                }
            }
        }));
        let (status, body) = request(
            crate::router(journal.0.path().to_path_buf()),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let delivery = &body["clients"][0]["source_delivery"];
        // No receipt for that segment on disk: nothing is claimed.
        assert_eq!(delivery[""]["carried"], json!([]));
        assert_eq!(delivery[""]["carried_recently"], json!({}));
        assert!(delivery["browser"].get("carried").is_none());
        assert!(delivery["browser"].get("carried_recently").is_none());
    }

    fn journal_with_a_device_seen_before(at: &str) -> EstablishedJournal {
        let cid = "sha256:cccccccccccccccccccccccccccccccc";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid, "phone")]));
        journal.write_activity(json!({
            cid: {"last_seen_at": at, "last_accepted_ingest_at": at}
        }));
        journal
    }

    async fn read_only_get(
        journal: &EstablishedJournal,
        fixed_now: Option<jiff::Timestamp>,
        uri: &str,
    ) -> Value {
        let app = crate::read_only_router(journal.0.path().to_path_buf(), fixed_now, vec![]);
        let (status, body) = request(
            app,
            Request::get(uri)
                .header(header::HOST, "localhost")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }

    #[tokio::test]
    async fn read_only_fixed_clock_judges_device_freshness_at_that_clock() {
        // Five minutes before the reader's clock, and long before the wall clock.
        let journal = journal_with_a_device_seen_before("2025-12-31T21:55:00Z");
        let fixed: jiff::Timestamp = "2025-12-31T22:00:00Z".parse().unwrap();

        let at_fixed = read_only_get(&journal, Some(fixed), "/app/network/api/clients").await;
        let row = &at_fixed["clients"][0];
        assert_eq!(row["capture_state"], "active", "{row}");
        assert_eq!(row["capture_elapsed_ms"], 300_000, "{row}");

        // FixedClock(None), the owner's path, still judges at the wall clock.
        let at_wall = read_only_get(&journal, None, "/app/network/api/clients").await;
        assert_eq!(at_wall["clients"][0]["capture_state"], "offline");
    }

    #[tokio::test]
    async fn read_only_fixed_clock_judges_the_status_capture_rollup_at_that_clock() {
        let journal = journal_with_a_device_seen_before("2025-12-31T21:55:00Z");
        let fixed: jiff::Timestamp = "2025-12-31T22:00:00Z".parse().unwrap();
        let at_fixed = read_only_get(&journal, Some(fixed), "/api/system/status").await;
        let at_wall = read_only_get(&journal, None, "/api/system/status").await;
        assert_ne!(
            at_fixed["capture"], at_wall["capture"],
            "{}",
            at_fixed["capture"]
        );
        assert_eq!(
            at_fixed["capture"]["status"], "active",
            "{}",
            at_fixed["capture"]
        );
    }

    #[tokio::test]
    async fn read_only_fixed_clock_ages_the_brain_evidence_from_that_clock() {
        let journal = EstablishedJournal::new();
        let observed: jiff::Timestamp = "2025-12-31T21:55:00Z".parse().unwrap();
        solstone_core_brain::begin_refresh(journal.0.path(), observed, None, None, false, None)
            .expect("brain record");
        let fixed: jiff::Timestamp = "2025-12-31T22:00:00Z".parse().unwrap();
        for uri in ["/app/health/api/info", "/app/thinking/api/providers"] {
            let at_fixed = read_only_get(&journal, Some(fixed), uri).await;
            assert_eq!(
                at_fixed["brain"]["evidence"]["age_seconds"], 300,
                "{uri}: {at_fixed}"
            );
            let at_wall = read_only_get(&journal, None, uri).await;
            assert!(
                at_wall["brain"]["evidence"]["age_seconds"]
                    .as_i64()
                    .unwrap()
                    > 300,
                "{uri}: {at_wall}"
            );
        }
    }

    #[tokio::test]
    async fn api_clients_projects_each_source_time_separately_from_the_device_time() {
        let named = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let empty = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(named, "studio"), client(empty, "spare")]));
        let rejection = json!({
            "reason_code": "event_append_failed",
            "first": "2026-08-13T00:04:00Z",
            "latest": "2026-08-13T00:05:00Z",
            "active_count": 2
        });
        journal.write_activity(json!({
            empty: { "last_seen_at": "2026-08-13T00:01:00Z" },
            named: {
                "last_seen_at": "2026-08-13T00:01:00Z",
                "last_accepted_ingest_at": "2026-08-13T00:02:00Z",
                "sources": {
                    "": {"last_accepted_ingest_at": "2026-08-13T00:02:00Z"},
                    "browser": {"last_accepted_ingest_at": "2026-08-13T00:01:00Z"},
                    "calendar": {"last_accepted_ingest_at": "2026-08-13T00:03:00Z"},
                    "audio": {"ingest_rejection": rejection},
                    "location": {
                        "last_accepted_ingest_at": "2026-08-13T00:01:00Z",
                        "ingest_rejection": rejection
                    }
                }
            }
        }));
        let (status, body) = request(
            crate::router(journal.0.path().to_path_buf()),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let rows = body["clients"].as_array().expect("clients");
        assert_eq!(rows.len(), 2);
        assert!(rows[0]["source_delivery"].is_null());
        let row = &rows[1];
        assert_eq!(row["last_accepted_ingest_at"], "2026-08-13T00:02:00Z");
        assert_eq!(
            row.as_object()
                .expect("client row")
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>(),
            CLIENT_ENTRY_FIELDS.into_iter().collect::<BTreeSet<_>>()
        );
        let delivery = row["source_delivery"].as_object().expect("sources");
        assert!(delivery.get("screen").is_none());
        assert!(delivery.get("audio").is_some());
        let keys = [
            "state",
            "elapsed_ms",
            "last_accepted_ingest_at",
            "ingest_rejection",
        ];
        for source in ["", "browser", "calendar", "audio", "location"] {
            let object = delivery[source].as_object().expect(source);
            // The device's own capture also says what its latest upload and its
            // recent ones carried.
            let own = ["carried", "carried_recently"];
            let expected = keys
                .into_iter()
                .chain(own.into_iter().filter(|_| source.is_empty()))
                .collect::<BTreeSet<_>>();
            assert_eq!(
                object.keys().map(String::as_str).collect::<BTreeSet<_>>(),
                expected
            );
        }
        assert_eq!(
            delivery[""]["last_accepted_ingest_at"],
            "2026-08-13T00:02:00Z"
        );
        assert_eq!(
            delivery["browser"]["last_accepted_ingest_at"],
            "2026-08-13T00:01:00Z"
        );
        assert_eq!(
            delivery["calendar"]["last_accepted_ingest_at"],
            "2026-08-13T00:03:00Z"
        );
        assert!(delivery["audio"]["last_accepted_ingest_at"].is_null());
        assert_eq!(
            delivery["audio"]["ingest_rejection"]["reason_code"],
            "event_append_failed"
        );
        assert!(delivery["audio"]["state"].is_string());
        assert!(delivery["audio"]["elapsed_ms"].is_null());
        assert_eq!(
            delivery["location"]["last_accepted_ingest_at"],
            "2026-08-13T00:01:00Z"
        );
        assert_eq!(
            delivery["location"]["ingest_rejection"]["reason_code"],
            "event_append_failed"
        );
        assert!(delivery["browser"]["ingest_rejection"].is_null());
        assert!(
            delivery["browser"]["elapsed_ms"].is_number()
                || delivery["browser"]["elapsed_ms"].is_null()
        );
    }

    #[tokio::test]
    async fn api_clients_missing_ledger_is_empty_but_unavailable_ledger_is_visible() {
        let journal = EstablishedJournal::new();
        let app = crate::router(journal.0.path().to_path_buf());
        let (status, body) = request(
            app.clone(),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"clients": []}));

        fs::create_dir_all(journal.0.path().join("link/authorized_clients.json"))
            .expect("unreadable ledger");
        let (status, body) = request(
            app.clone(),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "authorization_ledger_unreadable");

        fs::remove_dir_all(journal.0.path().join("link/authorized_clients.json"))
            .expect("remove unreadable ledger");
        fs::write(journal.0.path().join("link/authorized_clients.json"), "{")
            .expect("malformed ledger");
        let (status, body) = request(
            app,
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "authorization_ledger_malformed");

        fs::write(
            journal.0.path().join("link/authorized_clients.json"),
            json!([
                client("sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "one"),
                client("sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "two"),
            ])
            .to_string(),
        )
        .expect("duplicate ledger");
        let (status, body) = request(
            crate::router(journal.0.path().to_path_buf()),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "authorization_ledger_duplicate_cid");
        assert_ne!(body.get("clients"), Some(&json!([])));
    }

    #[tokio::test]
    async fn api_clients_distinguishes_missing_activity_from_activity_failure() {
        let cid = "sha256:0123456789abcdef0123456789abcdef";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid, "phone")]));
        let app = crate::router(journal.0.path().to_path_buf());

        let (status, body) = request(
            app.clone(),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["clients"][0]["capture_state"], "no_capture");
        assert!(body["clients"][0]["unassessed_reason"].is_null());

        fs::create_dir_all(journal.0.path().join("link/devices.json"))
            .expect("unreadable activity");
        let (status, body) = request(
            app.clone(),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["clients"][0]["capture_state"], "unknown");
        assert_eq!(
            body["clients"][0]["unassessed_reason"],
            "activity_unreadable"
        );

        fs::remove_dir_all(journal.0.path().join("link/devices.json"))
            .expect("remove unreadable activity");
        fs::write(journal.0.path().join("link/devices.json"), "{").expect("malformed activity");
        let (status, body) = request(
            app,
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["clients"][0]["capture_state"], "unknown");
        assert_eq!(
            body["clients"][0]["unassessed_reason"],
            "activity_malformed"
        );
    }

    #[tokio::test]
    async fn api_clients_deletes_by_cid_and_observer_routes_are_gone_on_both_prefixes() {
        let network_cid = "sha256:0123456789abcdef0123456789abcdef";
        let link_cid = "sha256:abcdef0123456789abcdef0123456789";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([
            client(network_cid, "phone"),
            client(link_cid, "laptop"),
        ]));
        let app = crate::uninstalled_network_test_router(journal.0.path().to_path_buf());

        for prefix in NETWORK_ROUTE_PREFIXES {
            for request in [
                Request::get(format!("{prefix}/api/observers"))
                    .body(Body::empty())
                    .expect("observer list request"),
                Request::delete(format!("{prefix}/api/observers/missing"))
                    .body(Body::empty())
                    .expect("observer delete request"),
                Request::get(format!("{prefix}/api/observers/missing/key"))
                    .body(Body::empty())
                    .expect("observer key request"),
                Request::post(format!("{prefix}/api/observers/create"))
                    .body(Body::empty())
                    .expect("observer create request"),
            ] {
                let response = app
                    .clone()
                    .oneshot(request)
                    .await
                    .expect("observer response");
                assert_eq!(response.status(), StatusCode::NOT_FOUND, "{prefix}");
            }
        }

        let (status, body) = request(
            app.clone(),
            Request::delete(format!("/app/network/api/clients/{network_cid}"))
                .body(Body::empty())
                .expect("delete request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"unpaired": network_cid}));

        let (status, body) = request(
            app.clone(),
            Request::delete(format!("/app/link/api/clients/{link_cid}"))
                .body(Body::empty())
                .expect("link delete request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"unpaired": link_cid}));

        let (status, body) = request(
            app,
            Request::delete(format!("/app/link/api/clients/{link_cid}"))
                .body(Body::empty())
                .expect("unknown delete request"),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["reason_code"], "paired_device_not_found");
    }

    #[tokio::test]
    async fn devices_redirects_remain_and_the_raw_device_projection_has_no_observer_handle() {
        let cid = "sha256:0123456789abcdef0123456789abcdef";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid, "phone")]));
        journal.write_activity(json!({cid: {"last_seen_at": "2026-08-13T00:01:00Z"}}));
        let app = crate::router(journal.0.path().to_path_buf());

        for (path, location) in [
            ("/app/devices", "/app/network/"),
            ("/app/devices/", "/app/network/"),
            ("/app/devices/workspace", "/app/network/workspace"),
        ] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).expect("request"))
                .await
                .expect("redirect response");
            assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT, "{path}");
            assert_eq!(response.headers()[header::LOCATION], location, "{path}");
        }

        let (status, body) = request(
            app,
            Request::get("/app/network/api/devices")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let row = body["devices"][0].as_object().expect("raw device row");
        assert_eq!(row.len(), 14);
        assert!(!row.contains_key("observer_handle"));
        assert_eq!(
            row.keys().map(String::as_str).collect::<BTreeSet<_>>(),
            NETWORK_DEVICE_FIELDS.into_iter().collect::<BTreeSet<_>>()
        );
    }

    #[tokio::test]
    async fn clients_projection_ignores_pairing_identity_reader_states() {
        let cid = "sha256:0123456789abcdef0123456789abcdef";
        let expected_keys = CLIENT_ENTRY_FIELDS.into_iter().collect::<BTreeSet<_>>();
        for (client_label, expected) in [
            (None, json!("")),
            (Some(json!("")), json!("")),
            (Some(json!("Phone")), json!("Phone")),
            (Some(json!(1)), json!("")),
        ] {
            let journal = EstablishedJournal::new();
            let mut entry = client(cid, "phone");
            match client_label {
                None => {
                    entry
                        .as_object_mut()
                        .expect("object")
                        .remove("client_label");
                }
                Some(value) => {
                    entry
                        .as_object_mut()
                        .expect("object")
                        .insert("client_label".to_owned(), value);
                }
            }
            entry
                .as_object_mut()
                .expect("object")
                .insert("platform".to_owned(), json!("linux"));
            journal.write_ledger(json!([entry]));
            let (status, body) = request(
                crate::router(journal.0.path().to_path_buf()),
                Request::get("/app/network/api/clients")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let row = body["clients"][0].as_object().expect("client row");
            assert_eq!(
                row.keys().map(String::as_str).collect::<BTreeSet<_>>(),
                expected_keys
            );
            assert_eq!(row["client_label"], expected);
            assert!(!row.contains_key("platform"));
        }
    }

    #[tokio::test]
    async fn api_clients_self_admits_linked_device_and_refuses_localhost_and_pairing_peer() {
        let cid_str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let cid = LinkedDeviceCid::try_from(cid_str).expect("parse cid");
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid_str, "phone")]));
        let app = crate::router(journal.0.path().to_path_buf());

        // 1. GET self with LinkedDevice (Direct) -> 200 OK
        let mut req_direct = Request::get("/app/network/api/clients/self")
            .body(Body::empty())
            .expect("request");
        req_direct
            .extensions_mut()
            .insert(AccessBasis::LinkedDevice {
                cid: cid.clone(),
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            });
        let (status, body) = request(app.clone(), req_direct).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["revision"], 0);
        assert!(body["reported"].is_null());
        assert!(body["owner_label"].is_null());
        assert!(body["journal"]["version"].is_string());

        // Verify link/client-descriptions.json was NOT created by GET
        assert!(
            !journal
                .0
                .path()
                .join("link/client-descriptions.json")
                .exists()
        );

        // 2. GET self with LinkedDevice (ViaSpl) on /app/link -> 200 OK
        let mut req_viaspl = Request::get("/app/link/api/clients/self")
            .body(Body::empty())
            .expect("request");
        req_viaspl
            .extensions_mut()
            .insert(AccessBasis::LinkedDevice {
                cid: cid.clone(),
                carrier: Carrier::ViaSpl,
                leaf_spki: vec![0x30, 0x00],
            });
        let (status, body) = request(app.clone(), req_viaspl).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["revision"], 0);

        // 3. Refuses Localhost -> 403 Forbidden
        let mut req_local = Request::get("/app/network/api/clients/self")
            .body(Body::empty())
            .expect("request");
        req_local.extensions_mut().insert(AccessBasis::Localhost);
        let (status, body) = request(app.clone(), req_local).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "client_description_forbidden");

        // 4. Refuses PairingPeer -> 403 Forbidden
        let mut req_peer = Request::get("/app/network/api/clients/self")
            .body(Body::empty())
            .expect("request");
        req_peer.extensions_mut().insert(AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        });
        let (status, body) = request(app.clone(), req_peer).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "client_description_forbidden");

        // 5. Refuses Missing AccessBasis -> 403 Forbidden
        let req_none = Request::get("/app/network/api/clients/self")
            .body(Body::empty())
            .expect("request");
        let (status, body) = request(app.clone(), req_none).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "client_description_forbidden");
    }

    #[tokio::test]
    async fn api_clients_self_put_validation_and_cas_and_persistence() {
        let cid_str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let cid = LinkedDeviceCid::try_from(cid_str).expect("parse cid");
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid_str, "phone")]));
        let app = crate::router(journal.0.path().to_path_buf());

        // 1. A known field of the wrong type -> 400 client_description_invalid
        let mut req_invalid = Request::put("/app/network/api/clients/self")
            .header("Content-Type", "application/json")
            .body(Body::from(
                json!({
                    "protocol_version": 1,
                    "expected_revision": "0",
                    "reported": {"name": "Test", "platform": null, "device_type": null, "app_id": null, "app_version": null}
                })
                .to_string(),
            ))
            .expect("request");
        req_invalid
            .extensions_mut()
            .insert(AccessBasis::LinkedDevice {
                cid: cid.clone(),
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            });
        let (status, body) = request(app.clone(), req_invalid).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "client_description_invalid");

        // 2. Stale expected_revision -> 409 revision_conflict, no store change
        let mut req_conflict = Request::put("/app/network/api/clients/self")
            .header("Content-Type", "application/json")
            .body(Body::from(
                json!({
                    "protocol_version": 1,
                    "expected_revision": 5,
                    "reported": {"name": "Test", "platform": null, "device_type": null, "app_id": null, "app_version": null}
                })
                .to_string(),
            ))
            .expect("request");
        req_conflict
            .extensions_mut()
            .insert(AccessBasis::LinkedDevice {
                cid: cid.clone(),
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            });
        let (status, body) = request(app.clone(), req_conflict).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "revision_conflict");
        assert!(
            !journal
                .0
                .path()
                .join("link/client-descriptions.json")
                .exists()
        );

        // 3. Valid PUT -> 200 OK with revision: 1
        let mut req_valid = Request::put("/app/network/api/clients/self")
            .header("Content-Type", "application/json")
            .body(Body::from(
                json!({
                    "protocol_version": 1,
                    "expected_revision": 0,
                    "reported": {
                        "name": "Alex's Laptop",
                        "platform": "linux",
                        "device_type": null,
                        "app_id": "solstone",
                        "app_version": "2026.07.26"
                    }
                })
                .to_string(),
            ))
            .expect("request");
        req_valid
            .extensions_mut()
            .insert(AccessBasis::LinkedDevice {
                cid: cid.clone(),
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            });
        let (status, body) = request(app.clone(), req_valid).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["revision"], 1);
        assert_eq!(body["reported"]["name"], "Alex's Laptop");
        assert_eq!(body["reported"]["platform"], "linux");

        // Verify file exists and GET returns revision 1
        assert!(
            journal
                .0
                .path()
                .join("link/client-descriptions.json")
                .exists()
        );
        let mut req_get = Request::get("/app/network/api/clients/self")
            .body(Body::empty())
            .expect("request");
        req_get.extensions_mut().insert(AccessBasis::LinkedDevice {
            cid: cid.clone(),
            carrier: Carrier::Direct,
            leaf_spki: vec![0x30, 0x00],
        });
        let (status, body) = request(app.clone(), req_get).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["revision"], 1);
        assert_eq!(body["reported"]["name"], "Alex's Laptop");

        // 4. Keys this version does not know, as a newer app may send, are
        // read past: the known fields apply to the caller's own record and
        // the unknown ones are neither acted on nor stored.
        let other_cid = "sha256:fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
        let mut req_newer = Request::put("/app/network/api/clients/self")
            .header("Content-Type", "application/json")
            .body(Body::from(
                json!({
                    "protocol_version": 1,
                    "expected_revision": 1,
                    "cid": other_cid,
                    "owner_label": "Set by the device",
                    "reported": {
                        "name": "Alex's Laptop",
                        "platform": "linux",
                        "device_type": "laptop",
                        "app_id": "solstone",
                        "app_version": "2026.07.26",
                        "later": {"field": true}
                    }
                })
                .to_string(),
            ))
            .expect("request");
        req_newer
            .extensions_mut()
            .insert(AccessBasis::LinkedDevice {
                cid: cid.clone(),
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            });
        let (status, body) = request(app.clone(), req_newer).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["revision"], 2);
        assert_eq!(body["reported"]["device_type"], "laptop");
        assert_eq!(body["owner_label"], Value::Null);
        let stored: Value = serde_json::from_slice(
            &std::fs::read(journal.0.path().join("link/client-descriptions.json"))
                .expect("stored descriptions"),
        )
        .expect("stored descriptions parse");
        assert_eq!(
            stored,
            json!({
                cid_str: {
                    "protocol_version": 1,
                    "revision": 2,
                    "reported": {
                        "name": "Alex's Laptop",
                        "platform": "linux",
                        "device_type": "laptop",
                        "app_id": "solstone",
                        "app_version": "2026.07.26"
                    },
                    "owner_label": null,
                    "updated_at": stored[cid_str]["updated_at"].clone()
                }
            })
        );
    }

    #[tokio::test]
    async fn api_clients_patch_label_and_display_label_precedence() {
        let cid_str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let cid = LinkedDeviceCid::try_from(cid_str).expect("parse cid");
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid_str, "phone")]));
        let app = crate::router(journal.0.path().to_path_buf());

        // 1. PATCH from linked device -> 200 OK on both prefixes using a separate journal
        let sep_journal = EstablishedJournal::new();
        sep_journal.write_ledger(json!([client(cid_str, "phone")]));
        let sep_app = crate::router(sep_journal.0.path().to_path_buf());
        for prefix in NETWORK_ROUTE_PREFIXES {
            let mut req_patch_remote =
                Request::patch(format!("{prefix}/api/clients/{cid_str}/label"))
                    .header("Content-Type", "application/json")
                    .body(Body::from(json!({"label": "Remote Label"}).to_string()))
                    .expect("request");
            req_patch_remote
                .extensions_mut()
                .insert(AccessBasis::LinkedDevice {
                    cid: cid.clone(),
                    carrier: Carrier::Direct,
                    leaf_spki: vec![0x30, 0x00],
                });
            let (status, body) = request(sep_app.clone(), req_patch_remote).await;
            assert_eq!(status, StatusCode::OK, "{prefix}");
            assert_eq!(body["display_label"], "Remote Label", "{prefix}");
        }

        // 1b. PATCH from pairing peer -> 403 Forbidden ("owner access is required")
        let mut req_patch_peer =
            Request::patch(format!("/app/network/api/clients/{cid_str}/label"))
                .header("Content-Type", "application/json")
                .body(Body::from(json!({"label": "Peer Label"}).to_string()))
                .expect("request");
        req_patch_peer
            .extensions_mut()
            .insert(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            });
        let (status, body) = request(app.clone(), req_patch_peer).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "client_description_forbidden");
        assert_eq!(body["detail"], "owner access is required");

        // 1c. PATCH with missing basis -> 403 Forbidden ("access basis required")
        let req_patch_nobasis = Request::patch(format!("/app/network/api/clients/{cid_str}/label"))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"label": "No Basis Label"}).to_string()))
            .expect("request");
        let (status, body) = request(app.clone(), req_patch_nobasis).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "client_description_forbidden");
        assert_eq!(body["detail"], "access basis required");

        // 2. PATCH unknown CID with Localhost -> 404 Not Found
        let mut req_patch_unknown = Request::patch(
            "/app/network/api/clients/sha256:unknown0000000000000000000000000/label",
        )
        .header("Content-Type", "application/json")
        .body(Body::from(json!({"label": "New Name"}).to_string()))
        .expect("request");
        req_patch_unknown
            .extensions_mut()
            .insert(AccessBasis::Localhost);
        let (status, body) = request(app.clone(), req_patch_unknown).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["reason_code"], "not_found");

        // 3. PATCH with Localhost sets owner_label
        let mut req_patch_ok = Request::patch(format!("/app/network/api/clients/{cid_str}/label"))
            .header("Content-Type", "application/json")
            .body(Body::from(
                json!({"label": "Owner Custom Label"}).to_string(),
            ))
            .expect("request");
        req_patch_ok.extensions_mut().insert(AccessBasis::Localhost);
        let (status, body) = request(app.clone(), req_patch_ok).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["display_label"], "Owner Custom Label");

        // 4. Linked device PUTs reported name "Reported Name"
        let mut req_put = Request::put("/app/network/api/clients/self")
            .header("Content-Type", "application/json")
            .body(Body::from(
                json!({
                    "protocol_version": 1,
                    "expected_revision": 1,
                    "reported": {"name": "Reported Name", "platform": null, "device_type": null, "app_id": null, "app_version": null}
                })
                .to_string(),
            ))
            .expect("request");
        req_put.extensions_mut().insert(AccessBasis::LinkedDevice {
            cid: cid.clone(),
            carrier: Carrier::Direct,
            leaf_spki: vec![0x30, 0x00],
        });
        let (status, body) = request(app.clone(), req_put).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["owner_label"], "Owner Custom Label");
        assert_eq!(body["reported"]["name"], "Reported Name");

        // 5. List endpoint: display_label remains owner_label ("Owner Custom Label")
        let (status, body) = request(
            app.clone(),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["clients"][0]["display_label"], "Owner Custom Label");

        // 6. PATCH with label: null clears owner_label -> reveals reported name
        let mut req_clear = Request::patch(format!("/app/network/api/clients/{cid_str}/label"))
            .header("Content-Type", "application/json")
            .body(Body::from(json!({"label": null}).to_string()))
            .expect("request");
        req_clear.extensions_mut().insert(AccessBasis::Localhost);
        let (status, body) = request(app.clone(), req_clear).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["display_label"], "Reported Name");

        // List endpoint now shows "Reported Name"
        let (status, body) = request(
            app.clone(),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["clients"][0]["display_label"], "Reported Name");
    }
    fn description_validator() -> jsonschema::Validator {
        let authority: Value = serde_json::from_str(include_str!("../../solstone-core-repository-contracts/src/contracts/client_description_contract_authority.json")).expect("authority");
        jsonschema::validator_for(&json!({
            "$ref": "#/components/schemas/ClientDescriptionResponse",
            "components": authority["components"].clone()
        }))
        .expect("schema")
    }

    #[tokio::test]
    async fn metadata_wire_contract_matches_mounted_routes_and_requires_complete_snapshots() {
        let cid_str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let cid = LinkedDeviceCid::try_from(cid_str).expect("cid");
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid_str, "phone")]));
        let app = crate::router(journal.0.path().to_path_buf());
        let schema = description_validator();
        let route = "/app/network/api/clients/self";
        let send = |method: &str, value: Value| {
            let mut req = Request::builder()
                .method(method)
                .uri(route)
                .header("Content-Type", "application/json")
                .body(Body::from(value.to_string()))
                .expect("request");
            req.extensions_mut().insert(AccessBasis::LinkedDevice {
                cid: cid.clone(),
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            });
            req
        };
        let (status, initial) = request(app.clone(), send("GET", Value::Null)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(schema.is_valid(&initial), "{initial}");
        let reported = json!({"name":"é".repeat(40),"platform":"future-platform","device_type":null,"app_id":"solstone","app_version":"1"});
        let complete = json!({"protocol_version":1,"expected_revision":0,"reported":reported});
        let mut invalid = vec![
            json!({"protocol_version":1,"expected_revision":0}),
            json!({"protocol_version":1,"expected_revision":0,"reported":null}),
        ];
        for field in ["name", "platform", "device_type", "app_id", "app_version"] {
            let mut partial = complete.clone();
            partial["reported"]
                .as_object_mut()
                .expect("object")
                .remove(field);
            invalid.push(partial);
        }
        let mut too_long = complete.clone();
        too_long["reported"]["name"] = json!("é".repeat(41));
        invalid.push(too_long);
        for payload in invalid {
            let (status, _) = request(app.clone(), send("PUT", payload)).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
        }
        assert!(
            !journal
                .0
                .path()
                .join("link/client-descriptions.json")
                .exists()
        );
        let (status, published) = request(app.clone(), send("PUT", complete)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(schema.is_valid(&published), "{published}");
        assert_eq!(published["revision"], 1);
        let label_route = format!("/app/network/api/clients/{cid_str}/label");
        for (payload, expected) in [
            (json!({}), StatusCode::BAD_REQUEST),
            (json!({"label":"Desk"}), StatusCode::OK),
            (json!({"label":null}), StatusCode::OK),
        ] {
            let mut req = Request::patch(&label_route)
                .header("Content-Type", "application/json")
                .body(Body::from(payload.to_string()))
                .expect("request");
            req.extensions_mut().insert(AccessBasis::Localhost);
            let (status, response) = request(app.clone(), req).await;
            assert_eq!(status, expected);
            if status == StatusCode::OK {
                assert!(schema.is_valid(&response), "{response}");
            }
        }
        for (route, key) in [
            ("/app/network/api/clients", "clients"),
            ("/app/network/api/devices", "devices"),
        ] {
            let (status, response) = request(
                app.clone(),
                Request::get(route).body(Body::empty()).expect("request"),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(response[key][0]["reported"]["platform"], "future-platform");
            assert_eq!(response[key][0]["description_revision"], 3);
            std::fs::write(
                journal.0.path().join("link/client-descriptions.json"),
                "broken",
            )
            .expect("corrupt store");
            let (status, _) = request(
                app.clone(),
                Request::get(route).body(Body::empty()).expect("request"),
            )
            .await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
            // Restore this test's known current description for the second projection.
            let stored = json!({cid_str:{"protocol_version":1,"revision":3,"reported":reported,"owner_label":null,"updated_at":"2026-09-07T00:00:00Z"}});
            std::fs::write(
                journal.0.path().join("link/client-descriptions.json"),
                stored.to_string(),
            )
            .expect("test store");
        }
    }

    struct TestLogger;
    static LOGGER: TestLogger = TestLogger;
    static LOGGER_INIT: std::sync::Once = std::sync::Once::new();
    // Each record keeps the thread that logged it, so a test reads only its
    // own: other tests in the process log errors at the same time.
    static LOGS: std::sync::OnceLock<std::sync::Mutex<Vec<(std::thread::ThreadId, String)>>> =
        std::sync::OnceLock::new();

    impl log::Log for TestLogger {
        fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
            metadata.level() <= log::Level::Error
        }

        fn log(&self, record: &log::Record<'_>) {
            if self.enabled(record.metadata()) {
                LOGS.get_or_init(|| std::sync::Mutex::new(Vec::new()))
                    .lock()
                    .expect("logs lock")
                    .push((std::thread::current().id(), record.args().to_string()));
            }
        }

        fn flush(&self) {}
    }

    fn install_logger() {
        LOGGER_INIT.call_once(|| {
            let _ = log::set_logger(&LOGGER);
            log::set_max_level(log::LevelFilter::Error);
        });
        let thread = std::thread::current().id();
        if let Some(logs) = LOGS.get() {
            logs.lock().expect("lock").retain(|(id, _)| *id != thread);
        }
    }

    fn error_logs() -> Vec<String> {
        let thread = std::thread::current().id();
        LOGS.get_or_init(|| std::sync::Mutex::new(Vec::new()))
            .lock()
            .expect("lock")
            .iter()
            .filter(|(id, _)| *id == thread)
            .map(|(_, message)| message.clone())
            .collect()
    }

    #[tokio::test]
    async fn delete_client_removes_paired_device_push_tokens_and_preserves_other_devices() {
        let cid_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let cid_b = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid_a, "phone"), client(cid_b, "laptop"),]));
        fs::write(
            journal.0.path().join("config/push-registry.json"),
            json!({
                "version": 2,
                "devices": [
                    {
                        "platform": "ios",
                        "cid": cid_a,
                        "device_token": "0000000000000001",
                        "bundle_id": "org.example.app",
                        "environment": "development",
                        "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                        "registered_at": "2026-08-13T00:00:00Z"
                    },
                    {
                        "platform": "ios",
                        "cid": cid_b,
                        "device_token": "0000000000000002",
                        "bundle_id": "org.example.app",
                        "environment": "development",
                        "push_key": "S2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2k",
                        "registered_at": "2026-08-13T00:00:00Z"
                    },
                    {
                        "platform": "ios",
                        "cid": cid_a,
                        "device_token": "0000000000000003",
                        "bundle_id": "org.example.app",
                        "environment": "development",
                        "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                        "registered_at": "2026-08-13T00:00:00Z"
                    }
                ]
            })
            .to_string(),
        )
        .expect("push registry");

        let app = crate::uninstalled_network_test_router(journal.0.path().to_path_buf());
        let (status, body) = request(
            app,
            Request::delete(format!("/app/network/api/clients/{cid_a}"))
                .body(Body::empty())
                .expect("delete request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"unpaired": cid_a}));

        let registry: Value = serde_json::from_slice(
            &fs::read(journal.0.path().join("config/push-registry.json")).expect("registry file"),
        )
        .expect("registry json");
        let devices = registry["devices"].as_array().expect("devices array");
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0]["cid"], cid_b);
        assert_eq!(devices[0]["device_token"], "0000000000000002");
        assert_eq!(
            devices[0]["push_key"],
            "S2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2k"
        );
    }

    #[tokio::test]
    async fn delete_client_with_corrupt_push_registry_removes_ledger_and_logs_error() {
        install_logger();
        let cid_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([client(cid_a, "phone")]));
        let registry_path = journal.0.path().join("config/push-registry.json");
        let corrupt_canary = b"{\"corrupt_canary_push_secret\":\"CANARY_12345\"";
        fs::write(&registry_path, corrupt_canary).expect("corrupt registry");

        let app = crate::uninstalled_network_test_router(journal.0.path().to_path_buf());
        let (status, body) = request(
            app,
            Request::delete(format!("/app/network/api/clients/{cid_a}"))
                .body(Body::empty())
                .expect("delete request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"unpaired": cid_a}));

        // Ledger row is gone
        let ledger: Value = serde_json::from_slice(
            &fs::read(journal.0.path().join("link/authorized_clients.json")).expect("ledger"),
        )
        .expect("ledger json");
        assert_eq!(ledger.as_array().unwrap().len(), 0);

        // Raw registry bytes unchanged
        assert_eq!(fs::read(&registry_path).expect("read"), corrupt_canary);

        // Exactly one error line and it is "push registrations for an unpaired device could not be removed"
        let logs = error_logs();
        assert_eq!(logs.len(), 1);
        assert_eq!(
            logs[0],
            "push registrations for an unpaired device could not be removed"
        );
        assert!(!logs[0].contains("CANARY_12345"));
    }

    #[tokio::test]
    async fn delete_client_with_malformed_ledger_returns_error_and_preserves_registry() {
        let cid_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let journal = EstablishedJournal::new();
        let registry_path = journal.0.path().join("config/push-registry.json");
        let initial_registry = json!({
            "version": 2,
            "devices": [{
                "platform": "ios",
                "cid": cid_a,
                "device_token": "0000000000000001",
                "bundle_id": "org.example.app",
                "environment": "development",
                "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                "registered_at": "2026-08-13T00:00:00Z"
            }]
        })
        .to_string();
        fs::write(&registry_path, &initial_registry).expect("registry write");
        fs::create_dir_all(journal.0.path().join("link")).expect("link directory");
        fs::write(journal.0.path().join("link/authorized_clients.json"), b"{")
            .expect("malformed ledger");

        let app = crate::uninstalled_network_test_router(journal.0.path().to_path_buf());
        let (status, body) = request(
            app,
            Request::delete(format!("/app/network/api/clients/{cid_a}"))
                .body(Body::empty())
                .expect("delete request"),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "authorization_ledger_malformed");
        assert_eq!(
            fs::read_to_string(&registry_path).expect("registry read"),
            initial_registry
        );
    }

    #[tokio::test]
    async fn delete_client_removes_leftover_push_rows_when_cid_absent_from_ledger() {
        let cid_unknown = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
        let journal = EstablishedJournal::new();
        let registry_path = journal.0.path().join("config/push-registry.json");
        fs::write(
            &registry_path,
            json!({
                "version": 2,
                "devices": [
                    {
                        "platform": "ios",
                        "cid": cid_unknown,
                        "device_token": "0000000000000001",
                        "bundle_id": "org.example.app",
                        "environment": "development",
                        "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                        "registered_at": "2026-08-13T00:00:00Z"
                    }
                ]
            })
            .to_string(),
        )
        .expect("push registry");

        let app = crate::uninstalled_network_test_router(journal.0.path().to_path_buf());
        let (status, body) = request(
            app,
            Request::delete(format!("/app/network/api/clients/{cid_unknown}"))
                .body(Body::empty())
                .expect("delete req"),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["reason_code"], "paired_device_not_found");

        let registry: Value =
            serde_json::from_slice(&fs::read(&registry_path).expect("read")).expect("json");
        let devices = registry["devices"].as_array().expect("devices");
        assert_eq!(devices.len(), 0);
    }

    #[tokio::test]
    async fn api_clients_suppresses_rejection_for_omitted_source_and_keeps_declared_source_degraded()
     {
        use solstone_core_sol_link::source_declarations::{self, Source, State};

        let cid = "sha256:6666666666666666666666666666666666666666666666666666666666666666";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([{
            "fingerprint": cid,
            "device_label": "workstation",
            "paired_at": "2026-08-13T00:00:00Z",
            "instance_id": "instance"
        }]));
        let rejection = json!({
            "reason_code": "journal_write_failed",
            "first": "2026-08-13T00:04:00Z",
            "latest": "2026-08-13T00:05:00Z",
            "active_count": 1
        });
        journal.write_activity(json!({
            cid: {
                "last_seen_at": "2026-08-13T00:10:00Z",
                "last_accepted_ingest_at": "2026-08-13T00:02:00Z",
                "ingest_rejection": rejection,
                "sources": {
                    "": {
                        "last_accepted_ingest_at": "2026-08-13T00:02:00Z",
                        "ingest_rejection": rejection
                    }
                }
            }
        }));

        // Negative twin: screen declared on -> degraded / failing / needs_attention.
        source_declarations::replace(
            journal.0.path(),
            cid,
            vec![Source {
                source: "screen".to_owned(),
                detail: None,
                state: State::On,
            }],
            "2026-08-13T00:09:00Z".to_owned(),
        )
        .expect("declare screen on");
        let app = crate::router(journal.0.path().to_path_buf());
        let (status, body) = request(
            app.clone(),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let row = &body["clients"][0];
        assert_eq!(row["capture_state"], "degraded");
        assert_eq!(row["failing"], true);
        assert_eq!(
            row["ingest_rejection"]["reason_code"],
            "journal_write_failed"
        );
        assert_eq!(row["source_delivery"][""]["state"], "needs_attention");
        assert_eq!(
            row["source_delivery"][""]["ingest_rejection"]["reason_code"],
            "journal_write_failed"
        );

        // Positive case: screen omitted after rejection.latest -> offline / not failing / null rejection.
        source_declarations::replace(
            journal.0.path(),
            cid,
            vec![],
            "2026-08-13T00:10:00Z".to_owned(),
        )
        .expect("declare empty sources");
        let (status, body) = request(
            app,
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let row = &body["clients"][0];
        assert_eq!(row["capture_state"], "offline");
        assert_eq!(row["failing"], false);
        assert!(row["ingest_rejection"].is_null());
        assert_eq!(row["source_delivery"][""]["state"], "unknown");
        assert!(row["source_delivery"][""]["ingest_rejection"].is_null());
    }

    #[tokio::test]
    async fn api_clients_gates_watch_glow_source_delivery_on_glow_dev() {
        let cid = "sha256:7777777777777777777777777777777777777777777777777777777777777777";
        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([{
            "fingerprint": cid,
            "device_label": "my iphone",
            "paired_at": "2026-08-13T00:00:00Z",
            "instance_id": "ios-inst"
        }]));
        journal.write_activity(json!({
            cid: {
                "last_seen_at": "2026-08-13T00:10:00Z",
                "last_accepted_ingest_at": "2026-08-13T00:09:00Z",
                "sources": {
                    "audio": { "last_accepted_ingest_at": "2026-08-13T00:08:00Z" },
                    "watch-glow": { "last_accepted_ingest_at": "2026-08-13T00:09:00Z" }
                }
            }
        }));
        let app = crate::router(journal.0.path().to_path_buf());
        let (status, body) = request(
            app,
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let delivery = body["clients"][0]["source_delivery"].as_object().unwrap();
        assert!(delivery.contains_key("audio"));
        assert_eq!(
            delivery.contains_key("watch-glow"),
            cfg!(feature = "glow-dev"),
            "{delivery:?}"
        );
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn api_clients_projects_disambiguated_label_advisory_can_forget_and_declared_quiet() {
        use solstone_core_sol_link::source_declarations::{self, Source, State};
        use std::collections::BTreeMap;

        let cid_eligible =
            "sha256:aaaa111111111111111111111111111111111111111111111111111111111111";
        let cid_delivered =
            "sha256:bbbb222222222222222222222222222222222222222222222222222222222222";
        let cid_host = "sha256:cccc333333333333333333333333333333333333333333333333333333333333";
        let cid_malformed =
            "sha256:dddd444444444444444444444444444444444444444444444444444444444444";

        let journal = EstablishedJournal::new();
        journal.write_ledger(json!([
            {
                "fingerprint": cid_eligible,
                "device_label": "Studio",
                "paired_at": "2026-08-13T00:00:00Z",
                "instance_id": "inst-a"
            },
            {
                "fingerprint": cid_delivered,
                "device_label": "studio",
                "paired_at": "2026-08-13T00:01:00Z",
                "instance_id": "inst-b"
            },
            {
                "fingerprint": cid_host,
                "device_label": "this-test-host",
                "paired_at": "2026-08-13T00:02:00Z",
                "instance_id": "inst-c"
            },
            {
                "fingerprint": cid_malformed,
                "device_label": "Broken",
                "paired_at": "2026-08-13T00:03:00Z",
                "instance_id": "inst-d"
            }
        ]));
        // Give cid_eligible and cid_delivered identical case-insensitive owner labels.
        let meta = JournalIdentityMeta {
            name: None,
            version: "2.0.116".to_owned(),
        };
        patch_owner_label(
            journal.0.path(),
            cid_eligible,
            Some("Studio".to_owned()),
            time::OffsetDateTime::UNIX_EPOCH,
            meta.clone(),
        )
        .unwrap();
        patch_owner_label(
            journal.0.path(),
            cid_delivered,
            Some("studio".to_owned()),
            time::OffsetDateTime::UNIX_EPOCH,
            meta.clone(),
        )
        .unwrap();
        // Activity: cid_delivered has an accepted ingest; cid_malformed has malformed source record.
        journal.write_activity(json!({
            cid_delivered: {
                "last_seen_at": "2026-08-13T00:10:00Z",
                "last_accepted_ingest_at": "2026-08-13T00:09:00Z"
            },
            cid_malformed: {
                "last_seen_at": "2026-08-13T00:10:00Z",
                "sources": { "screen": "not-an-object" }
            }
        }));
        // Declare a source On on cid_eligible (which has NoCapture) -> declared_quiet = true.
        source_declarations::replace(
            journal.0.path(),
            cid_eligible,
            vec![Source {
                source: "screen".to_owned(),
                detail: None,
                state: State::On,
            }],
            "2026-08-13T00:05:00Z".to_owned(),
        )
        .unwrap();

        // Seed a device security advisory flag for cid_eligible.
        let mut adv = solstone_core_update::advisory::Advisory {
            schema_version: 1,
            sequence: 1,
            issued_unix: 1,
            expires_unix: 2,
            journal: BTreeMap::new(),
            clients: BTreeMap::new(),
        };
        adv.clients.insert(
            "solstone-linux".to_owned(),
            solstone_core_update::advisory::Floor {
                fixed_in: "2.0.75".to_owned(),
                notes: "https://solstone.app/security/linux".to_owned(),
            },
        );
        solstone_core_sol_link::client_description_store::put_self_description(
            journal.0.path(),
            cid_eligible,
            PutSelfDescriptionRequest {
                protocol_version: 1,
                expected_revision: 1,
                reported: Some(
                    solstone_core_sol_link::client_description::ReportedDescription {
                        name: Some("Studio".to_owned()),
                        platform: Some("linux".to_owned()),
                        device_type: Some("desktop".to_owned()),
                        app_id: Some("solstone-linux".to_owned()),
                        app_version: Some("2.0.38".to_owned()),
                    },
                ),
            },
            time::OffsetDateTime::UNIX_EPOCH,
            meta,
        )
        .unwrap();
        crate::security_advisory::set_test_advisory(journal.0.path(), Some(adv));
        crate::security_advisory::refresh_paired_devices(journal.0.path());

        let app = crate::uninstalled_network_test_router(journal.0.path().to_path_buf()).layer(
            Extension(crate::network_writes::HostLabelOverride(
                "this-test-host".to_owned(),
            )),
        );
        let (status, body) = request(
            app.clone(),
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .expect("request"),
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        let (link_status, link_body) = request(
            app.clone(),
            Request::get("/app/link/api/clients")
                .body(Body::empty())
                .expect("link request"),
        )
        .await;
        assert_eq!(link_status, StatusCode::OK);
        let scrub_wall_elapsed = |mut v: serde_json::Value| {
            if let Some(arr) = v
                .get_mut("clients")
                .and_then(serde_json::Value::as_array_mut)
            {
                for row in arr {
                    for key in ["elapsed_ms", "capture_elapsed_ms"] {
                        if let Some(slot) = row.get_mut(key)
                            && slot.is_number()
                        {
                            *slot = serde_json::json!("non_null_elapsed");
                        }
                    }
                }
            }
            v
        };
        assert_eq!(
            scrub_wall_elapsed(link_body),
            scrub_wall_elapsed(body.clone()),
            "/app/link/api/clients must match /app/network/api/clients across HostLabelOverride and security_advisory"
        );
        let clients = body["clients"].as_array().unwrap();
        let by_cid = |cid: &str| clients.iter().find(|c| c["cid"] == cid).unwrap();

        let eligible = by_cid(cid_eligible);
        assert_eq!(eligible["disambiguated_label"], "Studio (aaaa11)");
        assert_eq!(eligible["can_forget"], true);
        assert_eq!(eligible["declared_quiet"], true);
        assert_eq!(eligible["security_advisory"]["version"], "2.0.38");
        assert_eq!(eligible["security_advisory"]["fixed_in"], "2.0.75");
        assert_eq!(
            eligible["security_advisory"]["notes"],
            "https://solstone.app/security/linux"
        );

        let delivered = by_cid(cid_delivered);
        assert_eq!(delivered["disambiguated_label"], "studio (bbbb22)");
        assert_eq!(delivered["can_forget"], false);
        assert_eq!(delivered["declared_quiet"], false);
        assert!(delivered["security_advisory"].is_null());

        let host = by_cid(cid_host);
        assert_eq!(host["disambiguated_label"], "this-test-host");
        assert_eq!(host["can_forget"], false);

        let malformed = by_cid(cid_malformed);
        assert_eq!(malformed["can_forget"], false);

        // Read-after-write consistency: PATCH /label refreshes REPORT before 200 OK returns.
        let mut patch_req = Request::builder()
            .method("PATCH")
            .uri(format!(
                "/app/network/api/clients/{}/label",
                cid_eligible.replace(':', "%3A")
            ))
            .header("content-type", "application/json")
            .body(Body::from(r#"{"label":"Bench Linux"}"#))
            .expect("patch request");
        patch_req.extensions_mut().insert(AccessBasis::Localhost);
        let (patch_status, _) = request(app.clone(), patch_req).await;
        assert_eq!(patch_status, StatusCode::OK);
        let st_after_rename = crate::security_advisory::status(journal.0.path()).unwrap();
        let renamed_flag = st_after_rename["flags"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["cid"].as_str() == Some(cid_eligible))
            .expect("flag still present after rename");
        assert_eq!(
            renamed_flag["device"].as_str(),
            Some("Bench Linux"),
            "HTTP PATCH /label updates security advisory REPORT before returning 200 OK"
        );

        // Read-after-write consistency: PUT /app/network/api/clients/self updating app_version to the fixed version clears the advisory before 200 OK returns.
        let linked_cid = LinkedDeviceCid::try_from(cid_eligible).unwrap();
        let mut self_req = Request::builder()
            .method("PUT")
            .uri("/app/network/api/clients/self")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"protocol_version":1,"expected_revision":3,"reported":{"name":"Bench Linux","platform":"linux","device_type":"desktop","app_id":"solstone-linux","app_version":"2.0.75"}}"#,
            ))
            .expect("put self request");
        self_req.extensions_mut().insert(AccessBasis::LinkedDevice {
            cid: linked_cid.clone(),
            carrier: Carrier::Direct,
            leaf_spki: vec![0x30, 0x00],
        });
        let (self_status, _) = request(app.clone(), self_req).await;
        assert_eq!(self_status, StatusCode::OK);
        let st_after_upgrade = crate::security_advisory::status(journal.0.path()).unwrap();
        assert!(
            !st_after_upgrade["flags"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["cid"].as_str() == Some(cid_eligible)),
            "HTTP PUT /app/network/api/clients/self with fixed version clears security advisory REPORT before returning 200 OK"
        );

        // Downgrade back so DELETE read-after-write test also observes removal of an active flag.
        let mut downgrade_req = Request::builder()
            .method("PUT")
            .uri("/app/network/api/clients/self")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"protocol_version":1,"expected_revision":4,"reported":{"name":"Bench Linux","platform":"linux","device_type":"desktop","app_id":"solstone-linux","app_version":"2.0.38"}}"#,
            ))
            .expect("downgrade request");
        downgrade_req
            .extensions_mut()
            .insert(AccessBasis::LinkedDevice {
                cid: linked_cid,
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            });
        let (down_status, _) = request(app.clone(), downgrade_req).await;
        assert_eq!(down_status, StatusCode::OK);
        assert!(
            crate::security_advisory::status(journal.0.path()).unwrap()["flags"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["cid"].as_str() == Some(cid_eligible))
        );

        // Read-after-write consistency: DELETE removes the flagged device from REPORT before 200 OK returns.
        let mut del_req = Request::builder()
            .method("DELETE")
            .uri(format!(
                "/app/network/api/clients/{}",
                cid_eligible.replace(':', "%3A")
            ))
            .body(Body::empty())
            .expect("delete request");
        del_req.extensions_mut().insert(AccessBasis::Localhost);
        let (del_status, _) = request(app, del_req).await;
        assert_eq!(del_status, StatusCode::OK);
        let st_after_delete = crate::security_advisory::status(journal.0.path()).unwrap();
        assert!(
            !st_after_delete["flags"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["cid"].as_str() == Some(cid_eligible)),
            "HTTP DELETE updates security advisory REPORT before returning 200 OK"
        );

        crate::security_advisory::set_test_advisory(journal.0.path(), None);
    }
}
