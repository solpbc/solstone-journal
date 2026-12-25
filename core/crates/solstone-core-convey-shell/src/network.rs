// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native network read routes and direct device-pairing handlers.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{Extension, Path, Query, RawQuery};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_callosum::{CallosumEnvelope, CallosumOneShotSender};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_sol_link::ledger::{
    AuthorizationLedger, AuthorizedClientsLoadError, AuthorizedClientsMutationError,
    AuthorizedClientsRead, ClientActivity, ClientEntry, DeviceActivityRead,
    read_authorized_clients, read_device_activity,
};
use solstone_core_sol_link::pairing::addresses::{
    PairingSnapshot, SystemInterfaceSource, SystemRouteIpv4Source, snapshot_from_sources,
};
use solstone_core_sol_link::pairing::nonces::{NonceStore, relay_pairing_nonce_open};
use solstone_core_sol_link::pairing::{
    CeremonyRequest, MintRequest, PairingError, PairingRequestRefusal, complete_pairing,
    mint_pairing, pair_response_json, read_configured_home,
};

use crate::door::PairingAdmission;
use crate::network_status::{identity, local_endpoints, private_link, status};
use crate::network_writes;
use crate::pair_window_manager::PairWindowManager;
use solstone_core_journal_config::read_direct_door_port;
use solstone_core_thinking::confidential::OperationRegistry;

use crate::{JournalRoot, asset_response, assets};

#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
mod invitations;

/// Exact network-device response vocabulary retained from the retired Python
/// `_entry_to_json` route.
pub(crate) const NETWORK_DEVICE_FIELDS: [&str; 14] = [
    "fingerprint",
    "fingerprint_short",
    "device_label",
    "display_label",
    "client_label",
    "paired_at",
    "last_seen_at",
    "role",
    "network",
    "kind",
    "reported",
    "owner_label",
    "description_revision",
    "description_updated_at",
];

#[derive(Deserialize)]
pub(crate) struct NonceQuery {
    nonce: String,
}

#[derive(Deserialize)]
pub(crate) struct PairTokenQuery {
    token: Option<String>,
}

pub(crate) const NETWORK_ROUTE_PREFIXES: &[&str] = &["/app/network", "/app/link"];

pub(crate) fn direct_routes(prefix: &str, pair_windows: Arc<PairWindowManager>) -> Router {
    Router::new()
        .route(&format!("{prefix}/pair-start"), post(pair_start))
        .route(
            &format!("{prefix}/api/pair/nonce-status"),
            get(nonce_status),
        )
        .route(&format!("{prefix}/pair"), post(pair))
        .route(&format!("{prefix}/api/devices"), get(devices))
        .route(
            &format!("{prefix}/api/relay/access"),
            get(crate::relay_access::get_relay_access),
        )
        .layer(Extension(pair_windows))
}

pub fn router(
    journal: Arc<JournalRoot>,
    prefix: &str,
    registry: Arc<OperationRegistry>,
    pair_windows: Arc<PairWindowManager>,
) -> Router {
    let base = Router::new()
        .route(&format!("{prefix}/"), get(shell))
        .route(&format!("{prefix}/workspace"), get(workspace))
        .route(&format!("{prefix}/static/network.js"), get(script))
        .route(&format!("{prefix}/api/state"), get(state))
        .route(&format!("{prefix}/api/status"), get(status))
        .route(&format!("{prefix}/api/identity"), get(identity))
        .route(&format!("{prefix}/api/private-link"), get(private_link))
        .route(&format!("{prefix}/local-endpoints"), get(local_endpoints))
        .route(&format!("{prefix}/unpair"), post(unpair))
        .merge(network_writes::router(prefix));
    let with_devices = if prefix == "/app/link" {
        base.route(
            &format!("{prefix}/devices/{{cid}}"),
            get(redirect_link_device),
        )
        .route(
            &format!("{prefix}/devices/{{cid}}/"),
            get(redirect_link_device),
        )
    } else {
        base.route(&format!("{prefix}/devices/{{cid}}"), get(shell))
            .route(&format!("{prefix}/devices/{{cid}}/"), get(shell))
    };
    with_devices
        .layer(Extension(journal))
        .layer(Extension(registry))
        .layer(Extension(pair_windows))
}

fn is_safe_device_slug(cid: &str) -> bool {
    !cid.is_empty()
        && cid.len() <= 128
        && cid
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b':' || b == b'-' || b == b'_')
}

async fn redirect_link_device(Path(cid): Path<String>, RawQuery(query): RawQuery) -> Response {
    if !is_safe_device_slug(&cid) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let mut target = format!("/app/network/devices/{cid}");
    if let Some(q) = query.filter(|q| !q.is_empty())
        && axum::http::HeaderValue::from_str(&format!("{target}?{q}")).is_ok()
    {
        target.push('?');
        target.push_str(&q);
    }
    Redirect::permanent(&target).into_response()
}

async fn shell() -> Response {
    asset_response("/static/shell.html")
}

async fn workspace() -> Response {
    asset_response("/app/network/workspace")
}

async fn script() -> Response {
    asset_response("/app/network/static/network.js")
}

async fn state(
    Extension(journal): Extension<Arc<JournalRoot>>,
    free_override: Option<Extension<network_writes::FreePrivateNetworkOverride>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = crate::window_catalog::response_locale(locale);
    let link_copy = serde_json::from_str::<Value>(assets::copy_tables(locale).network)
        .expect("generated network copy JSON parses");
    let mut body = Map::new();
    body.insert("link_copy".to_owned(), link_copy);
    body.insert(
        "posture".to_owned(),
        Value::String(read_posture(&journal.0).to_owned()),
    );
    if network_writes::resolve_free_private_network(free_override.map(|Extension(value)| value)) {
        body.insert("free_private_network".to_owned(), Value::Bool(true));
    }
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    body.insert("keyed_pairing".into(), Value::Bool(true));
    Json(Value::Object(body)).into_response()
}

pub(crate) fn read_posture(journal_root: &std::path::Path) -> &'static str {
    let posture = std::fs::read(journal_root.join("config/journal.json"))
        .ok()
        .and_then(|contents| serde_json::from_slice::<Value>(&contents).ok())
        .and_then(|config| {
            config
                .get("link")?
                .get("posture")?
                .as_str()
                .map(str::to_owned)
        });
    if posture.as_deref() == Some("spl") {
        "spl"
    } else {
        "direct"
    }
}

/// Pair-start admits any owner (`Localhost` or `LinkedDevice`); a same_machine
/// mint still requires a hardened loopback inside the mint.
pub(crate) async fn pair_start(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    pair_windows: Option<Extension<Arc<PairWindowManager>>>,
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    door: Option<Extension<std::sync::Weak<crate::door::DoorLifecycle>>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let locale = crate::window_catalog::request_locale(&headers);
    if !require_access(&basis) {
        return refusal(
            "pairing_request_invalid",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.pairing.request.invalid.owner.access.is.required",
            ),
            StatusCode::FORBIDDEN,
        );
    }
    let Some(object) = body.as_object() else {
        return refusal(
            "pairing_request_invalid",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.pairing.request.invalid.pairing.request.must.be.an",
            ),
            StatusCode::BAD_REQUEST,
        );
    };
    let invitation = object.get("invitation");
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let door = door
        .and_then(|Extension(weak)| weak.upgrade())
        .filter(|door| door.journal_root() == root.0);
    if let Some(action) = invitation {
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        if let Some(door) = &door
            && matches!(action.as_str(), Some("check" | "close"))
            && let Some(id) = object.get("window").and_then(Value::as_str)
        {
            return invitations::status(door, id, action == "close");
        }
        if action != "open"
            || object.len() != 1
            || !cfg!(all(
                any(
                    all(test, feature = "full-tests"),
                    all(not(test), feature = "spl2")
                ),
                any(target_os = "linux", target_os = "macos", windows)
            ))
        {
            return pairing_refusal(PairingError::OperationNoLongerAvailable, locale);
        }
    }
    // Python treats a missing or blank label as empty and still mints. The
    // owner workspace posts `{}`; requiring the field made that path a 400.
    let device_label = object
        .get("device_label")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let role = object
        .get("role")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let same_machine = match object.get("same_machine") {
        None => Some(false),
        Some(Value::Bool(value)) => Some(*value),
        Some(_) => None,
    };
    if same_machine == Some(true)
        && !solstone_core_system::owner_host::capabilities().same_computer_pairing
    {
        return refusal(
            "same_computer_pairing_unavailable",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.same.computer.pairing.unavailable.same.computer.pairing.isn.t",
            ),
            StatusCode::CONFLICT,
        );
    }
    let request = MintRequest {
        device_label: device_label.to_owned(),
        role: role.to_owned(),
        same_machine,
        hardened_loopback: hardened_loopback(&basis, &headers),
        configured_home: read_configured_home(&root.0),
    };
    // A direct link for another device needs the door on the network. On a
    // journal listening on this computer alone, say so rather than mint a link
    // no other device can reach; the relay and same-computer pairing still work.
    let relay = uses_relay_pairing(&root.0, &request);
    if request.same_machine == Some(false) && !relay && !crate::local_network::resolve(&root.0).open
    {
        return refusal(
            "local_network_closed",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.local.network.closed.your.journal.is.closed.to",
            ),
            StatusCode::CONFLICT,
        );
    }
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    if invitation.is_some() {
        let Some(door) = door else {
            return pairing_refusal(PairingError::OperationNoLongerAvailable, locale);
        };
        return match invitations::open(&door, &request, relay).await {
            Ok(material) => (
                [(axum::http::header::CACHE_CONTROL, "no-store")],
                Json(material),
            )
                .into_response(),
            Err(error) => pairing_refusal(error, locale),
        };
    }
    let minted = if relay {
        let Some(Extension(pair_windows)) = pair_windows else {
            return pairing_refusal(PairingError::RelayPairingUnavailable, locale);
        };
        pair_windows
            .mint_and_register(&root.0, &request, now())
            .await
    } else {
        mint_pairing(&root.0, &request, now())
    };
    match minted {
        Ok(response) => Json(json!({
            "nonce": response.nonce,
            "pair_link": response.pair_link,
            "expires_in": response.expires_in,
            "device_label": response.device_label,
            "ca_fingerprint": response.ca_fingerprint,
            "home_address_is_public": request.configured_home.address.is_some_and(is_public_ipv4),
            "relay": relay,
            "link_addresses": pair_link_addresses(&response.pair_link),
        }))
        .into_response(),
        Err(error) => pairing_refusal(error, locale),
    }
}

/// The `host:port` addresses a direct pair link encodes, read back from the
/// link itself so the list is exactly what the device stores. A relay link
/// carries no address, so its list is empty.
fn pair_link_addresses(pair_link: &str) -> Vec<String> {
    match spl_core::pairlink::parse(pair_link) {
        Ok(spl_core::pairlink::ParsedPairLink::Direct(link)) => link
            .candidates
            .iter()
            .map(
                |candidate| match candidate.host.parse::<std::net::IpAddr>() {
                    Ok(ip) => std::net::SocketAddr::new(ip, candidate.port).to_string(),
                    Err(_) => format!("{}:{}", candidate.host, candidate.port),
                },
            )
            .collect(),
        Ok(_) | Err(_) => Vec::new(),
    }
}

/// Whether an admitted direct-pairing IPv4 address is a public literal.
///
/// This mirrors the literal-only branch used by the mobile pairing clients.
/// The configured home path is IPv4-only, so an absent or non-mintable address
/// remains on the private-network guidance; this function never verifies
/// reachability or performs DNS.
fn is_public_ipv4(address: std::net::Ipv4Addr) -> bool {
    let [first, second, third, _] = address.octets();
    !matches!(
        (first, second, third),
        (0, _, _)
            | (10, _, _)
            | (100, 64..=127, _)
            | (127, _, _)
            | (169, 254, _)
            | (172, 16..=31, _)
            | (192, 0, _)
            | (192, 2, _)
            | (192, 88, 99)
            | (192, 168, _)
            | (198, 18..=19, _)
            | (198, 51, 100)
            | (203, 0, 113)
            | (224..=255, _, _)
    )
}

pub(crate) async fn nonce_status(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    Query(query): Query<NonceQuery>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = crate::window_catalog::response_locale(locale);
    if !require_access(&basis) {
        return refusal(
            "pairing_request_invalid",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.pairing.request.invalid.owner.access.is.required",
            ),
            StatusCode::FORBIDDEN,
        );
    }
    let nonce = NonceStore::new(&root.0).peek(&query.nonce);
    let mut body =
        json!({"present": nonce.is_some(), "used": nonce.as_ref().is_some_and(|entry| entry.used)});
    if let Some(device) = nonce
        .and_then(|entry| entry.paired_cid)
        .and_then(|cid| paired_device_summary(&root.0, &cid))
    {
        body["device"] = device;
    }
    Json(body).into_response()
}

/// The device a pairing just added, as the owner's dialog names it. Absent when
/// the ledger no longer holds it (it was removed) or cannot be read.
fn paired_device_summary(journal_root: &std::path::Path, cid: &str) -> Option<Value> {
    let AuthorizedClientsRead::Present(entries) =
        read_authorized_clients(&journal_root.join("link/authorized_clients.json"))
    else {
        return None;
    };
    let entry = entries.into_iter().find(|entry| entry.fingerprint == cid)?;
    let descriptions =
        solstone_core_sol_link::client_description_store::read_descriptions(journal_root).ok();
    let display_label = solstone_core_sol_link::client_description::current_display_label(
        &entry,
        descriptions.as_ref().and_then(|stored| stored.get(cid)),
    );
    Some(json!({"cid": entry.fingerprint, "display_label": display_label}))
}

pub(crate) async fn devices(
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let journal_root = root.0.clone();
    let locale = crate::window_catalog::response_locale(locale);
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::NetworkDevices,
        move || {
            let authorized_path = journal_root.join("link/authorized_clients.json");
            let entries = match read_authorized_clients(&authorized_path) {
                AuthorizedClientsRead::Present(entries) => entries,
                AuthorizedClientsRead::Missing => Vec::new(),
                AuthorizedClientsRead::Unreadable => {
                    log::warn!(
                        "network devices could not read the authorization ledger: authorization_ledger_unreadable"
                    );
                    return refusal(
                        "authorization_ledger_unreadable",
                        &crate::window_catalog::text(
                            locale,
                            "journal.window.network.error.authorization.ledger.unreadable.authorized.client.ledger.could.not",
                        ),
                        StatusCode::SERVICE_UNAVAILABLE,
                    );
                }
                AuthorizedClientsRead::Malformed => {
                    log::warn!(
                        "network devices could not read the authorization ledger: authorization_ledger_malformed"
                    );
                    return refusal(
                        "authorization_ledger_malformed",
                        &crate::window_catalog::text(
                            locale,
                            "journal.window.network.error.authorization.ledger.malformed.authorized.client.ledger.is.invalid",
                        ),
                        StatusCode::SERVICE_UNAVAILABLE,
                    );
                }
                AuthorizedClientsRead::DuplicateCid => {
                    log::warn!(
                        "network devices could not read the authorization ledger: authorization_ledger_duplicate_cid"
                    );
                    return refusal(
                        "authorization_ledger_duplicate_cid",
                        &crate::window_catalog::text(
                            locale,
                            "journal.window.network.error.authorization.ledger.duplicate.cid.authorized.client.ledger.contains.a",
                        ),
                        StatusCode::SERVICE_UNAVAILABLE,
                    );
                }
            };
            let (activity, live_seen) =
                match read_device_activity(&journal_root.join("link/devices.json")) {
                    DeviceActivityRead::Present(activity) => (
                        Some(activity),
                        Some(solstone_core_sol_link::live_seen_for(&journal_root)),
                    ),
                    DeviceActivityRead::Missing => (
                        None,
                        Some(solstone_core_sol_link::live_seen_for(&journal_root)),
                    ),
                    DeviceActivityRead::Unreadable | DeviceActivityRead::Malformed => {
                        log::warn!("network devices could not read device activity metadata");
                        (None, None)
                    }
                };
            let descriptions =
                match solstone_core_sol_link::client_description_store::read_descriptions(
                    &journal_root,
                ) {
                    Ok(descriptions) => descriptions,
                    Err(_) => {
                        return refusal(
                            "client_description_unreadable",
                            &crate::window_catalog::text(
                                locale,
                                "journal.window.network.error.client.description.unreadable.client.description.store.could.not",
                            ),
                            StatusCode::SERVICE_UNAVAILABLE,
                        );
                    }
                };
            let devices = entries
                .iter()
                .map(|entry| {
                    let live = live_seen
                        .as_ref()
                        .and_then(|seen| seen.get(&entry.fingerprint))
                        .map(String::as_str);
                    network_device_json(
                        entry,
                        activity.as_ref(),
                        live,
                        descriptions.get(&entry.fingerprint),
                    )
                })
                .collect::<Vec<_>>();
            Json(json!({"devices": devices})).into_response()
        },
    )
    .await
}

pub(crate) async fn unpair(
    context: Option<Extension<crate::door::RemovalContext>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = crate::window_catalog::response_locale(locale);
    let object = serde_json::from_slice::<Value>(&body)
        .ok()
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    let fingerprint = object
        .get("fingerprint")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let device_label = object
        .get("device_label")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let target = match (fingerprint, device_label) {
        (Some(fingerprint), _) => fingerprint.to_owned(),
        (None, Some(label)) => match resolve_unpair_label(&root.0, label) {
            Ok(Some(fingerprint)) => fingerprint,
            Ok(None) => {
                return refusal(
                    "paired_device_not_found",
                    &crate::window_catalog::text(
                        locale,
                        "journal.window.network.error.paired.device.not.found.paired.device.not.found",
                    ),
                    StatusCode::BAD_REQUEST,
                );
            }
            Err(error) => return unpair_label_refusal(error, locale),
        },
        (None, None) => {
            return refusal(
                "missing_required_field",
                &crate::window_catalog::text(
                    locale,
                    "journal.window.network.error.missing.required.field.fingerprint.or.device.label.is",
                ),
                StatusCode::BAD_REQUEST,
            );
        }
    };
    let label = device_label
        .filter(|_| fingerprint.is_none())
        .map(str::to_owned);
    let check = move |journal: &std::path::Path,
                      selected: &str,
                      locale: &str,
                      _: &[ClientEntry]| {
        let label = label.as_deref()?;
        match resolve_unpair_label(journal, label) {
            Ok(Some(found)) if found == selected => None,
            Ok(_) => Some(refusal(
                "paired_device_not_found",
                &crate::window_catalog::text(
                    locale,
                    "journal.window.network.error.paired.device.not.found.paired.device.not.found",
                ),
                StatusCode::BAD_REQUEST,
            )),
            Err(error) => Some(unpair_label_refusal(error, locale)),
        }
    };
    match crate::door::RemovalContext::remove(
        context,
        &root.0,
        &target,
        fingerprint.is_none(),
        locale,
        check,
    )
    .await
    {
        Ok(true) => {
            crate::security_advisory::refresh_paired_devices_async(root.0.clone()).await;
            Json(json!({"unpaired": target})).into_response()
        }
        Ok(_) => refusal(
            "paired_device_not_found",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.paired.device.not.found.paired.device.not.found",
            ),
            StatusCode::BAD_REQUEST,
        ),
        Err(response) => response,
    }
}

enum UnpairLabelError {
    DescriptionUnreadable,
    Unreadable,
    Malformed,
    DuplicateCid,
    Ambiguous,
}

fn resolve_unpair_label(
    journal_root: &std::path::Path,
    label: &str,
) -> Result<Option<String>, UnpairLabelError> {
    match read_authorized_clients(&journal_root.join("link/authorized_clients.json")) {
        AuthorizedClientsRead::Present(entries) => {
            let descriptions =
                solstone_core_sol_link::client_description_store::read_descriptions(journal_root)
                    .map_err(|_| UnpairLabelError::DescriptionUnreadable)?;
            let matches = entries
                .into_iter()
                .filter(|entry| {
                    solstone_core_sol_link::client_description::current_display_label(
                        entry,
                        descriptions.get(&entry.fingerprint),
                    ) == label
                })
                .collect::<Vec<_>>();
            match matches.as_slice() {
                [] => Ok(None),
                [entry] => Ok(Some(entry.fingerprint.clone())),
                _ => Err(UnpairLabelError::Ambiguous),
            }
        }
        AuthorizedClientsRead::Missing => Ok(None),
        AuthorizedClientsRead::Unreadable => Err(UnpairLabelError::Unreadable),
        AuthorizedClientsRead::Malformed => Err(UnpairLabelError::Malformed),
        AuthorizedClientsRead::DuplicateCid => Err(UnpairLabelError::DuplicateCid),
    }
}

fn unpair_label_refusal(error: UnpairLabelError, locale: &str) -> Response {
    match error {
        UnpairLabelError::DescriptionUnreadable => refusal(
            "client_description_unreadable",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.client.description.unreadable.client.description.store.could.not",
            ),
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        UnpairLabelError::Unreadable => refusal(
            "authorization_ledger_unreadable",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.authorization.ledger.unreadable.authorized.client.ledger.could.not",
            ),
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        UnpairLabelError::Malformed => refusal(
            "authorization_ledger_malformed",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.authorization.ledger.malformed.authorized.client.ledger.is.invalid",
            ),
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        UnpairLabelError::DuplicateCid => refusal(
            "authorization_ledger_duplicate_cid",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.authorization.ledger.duplicate.cid.authorized.client.ledger.contains.a",
            ),
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        UnpairLabelError::Ambiguous => refusal(
            "invalid_operation_for_state",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.invalid.operation.for.state.device.label.matches.more.than",
            ),
            StatusCode::BAD_REQUEST,
        ),
    }
}

pub(crate) fn unpair_mutation_refusal(
    error: AuthorizedClientsMutationError,
    locale: &str,
) -> Response {
    match error {
        AuthorizedClientsMutationError::Load(AuthorizedClientsLoadError::Unreadable { .. })
        | AuthorizedClientsMutationError::Lock(_) => refusal(
            "authorization_ledger_unreadable",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.authorization.ledger.unreadable.authorized.client.ledger.could.not",
            ),
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        AuthorizedClientsMutationError::Load(AuthorizedClientsLoadError::Malformed { .. }) => {
            refusal(
                "authorization_ledger_malformed",
                &crate::window_catalog::text(
                    locale,
                    "journal.window.network.error.authorization.ledger.malformed.authorized.client.ledger.is.invalid",
                ),
                StatusCode::SERVICE_UNAVAILABLE,
            )
        }
        AuthorizedClientsMutationError::Load(AuthorizedClientsLoadError::DuplicateCid {
            ..
        }) => refusal(
            "authorization_ledger_duplicate_cid",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.authorization.ledger.duplicate.cid.authorized.client.ledger.contains.a",
            ),
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        AuthorizedClientsMutationError::Write(_)
        | AuthorizedClientsMutationError::Device(_)
        | AuthorizedClientsMutationError::InvalidLabel(_)
        | AuthorizedClientsMutationError::InvalidLastSeenAt
        | AuthorizedClientsMutationError::InvalidActivityTimestamp(_) => refusal(
            "internal_error",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.internal.error.couldn.t.unpair.this.device",
            ),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

pub(crate) fn network_device_json(
    entry: &solstone_core_sol_link::ledger::ClientEntry,
    activity: Option<&std::collections::BTreeMap<String, ClientActivity>>,
    live_seen_at: Option<&str>,
    stored_desc: Option<&solstone_core_sol_link::client_description::StoredClientDescription>,
) -> Value {
    let disk_last_seen_at = activity
        .and_then(|devices| devices.get(&entry.fingerprint))
        .map(|device| device.last_seen_at.as_str());
    let last_seen_at = solstone_core_sol_link::newer_last_seen_at(disk_last_seen_at, live_seen_at)
        .map_or(Value::Null, Value::from);
    let display_label =
        solstone_core_sol_link::client_description::current_display_label(entry, stored_desc);
    let value = Map::from_iter([
        ("fingerprint".to_owned(), json!(entry.fingerprint)),
        (
            "fingerprint_short".to_owned(),
            json!(
                entry
                    .fingerprint
                    .strip_prefix("sha256:")
                    .unwrap_or(&entry.fingerprint)
                    .chars()
                    .take(16)
                    .collect::<String>()
            ),
        ),
        ("device_label".to_owned(), json!(entry.device_label)),
        ("display_label".to_owned(), json!(display_label)),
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
        ("client_label".to_owned(), json!(entry.client_label)),
        ("paired_at".to_owned(), json!(entry.paired_at)),
        ("last_seen_at".to_owned(), last_seen_at),
        ("role".to_owned(), json!(entry.role.as_wire())),
        ("network".to_owned(), json!(entry.network)),
        ("kind".to_owned(), json!(entry.kind)),
    ]);
    debug_assert_eq!(value.len(), NETWORK_DEVICE_FIELDS.len());
    Value::Object(value)
}

pub(crate) async fn pair(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    pairing_admission: Option<Extension<PairingAdmission>>,
    (pair_windows, snapshot): (
        Option<Extension<Arc<PairWindowManager>>>,
        Option<Extension<PairingSnapshot>>,
    ),
    Query(query): Query<PairTokenQuery>,
    locale: Option<Extension<ResponseLocale>>,
    Json(request): Json<spl_core::PairRequest>,
) -> Response {
    let locale = crate::window_catalog::response_locale(locale);
    // The owner cannot drive the ceremony through loopback: a direct pairing
    // request is accepted only from the cert-less door carrier.
    if !matches!(basis, AccessBasis::PairingPeer { .. }) {
        return refusal(
            "pairing_request_invalid",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.pairing.request.invalid.pairing.requires.a.pairing.carrier",
            ),
            StatusCode::FORBIDDEN,
        );
    }
    let Some(nonce) = query.token.as_deref().or_else(|| {
        request
            .additional_fields
            .get("nonce")
            .and_then(Value::as_str)
    }) else {
        return refusal(
            "missing_required_field",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.missing.required.field.nonce.is.required",
            ),
            StatusCode::BAD_REQUEST,
        );
    };
    let submitted_relay_nonce = relay_pairing_nonce_open(&NonceStore::new(&root.0), nonce, now());
    let relay_nonce_mismatch = match pairing_admission.as_ref() {
        Some(Extension(PairingAdmission::Relay(identity))) => !identity.matches(nonce),
        Some(Extension(PairingAdmission::Direct)) | None => submitted_relay_nonce,
    };
    if relay_nonce_mismatch {
        return refusal(
            "pairing_request_invalid",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.pairing.request.invalid.pairing.nonce.does.not.match",
            ),
            StatusCode::FORBIDDEN,
        );
    }
    let snapshot = match snapshot {
        Some(Extension(snapshot)) => snapshot,
        None => match snapshot_from_sources(&SystemInterfaceSource, &SystemRouteIpv4Source) {
            Ok(snapshot) => snapshot,
            Err(error) => return pairing_refusal(PairingError::Address(error), locale),
        },
    };
    let direct_port = match read_direct_door_port(&root.0) {
        Ok(port) => port,
        Err(_) => {
            return refusal(
                "internal_error",
                &crate::window_catalog::text(
                    locale,
                    "journal.window.network.error.internal.error.couldn.t.read.journal.config",
                ),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };

    let is_relay_pairing = matches!(
        pairing_admission.as_ref(),
        Some(Extension(PairingAdmission::Relay(_)))
    );

    if is_relay_pairing {
        let Some(Extension(ref pw)) = pair_windows else {
            return pairing_refusal(PairingError::RelayPairingUnavailable, locale);
        };
        let Some(relay_entry) = pw.get_relay_entry(nonce) else {
            return pairing_refusal(PairingError::RelayPairingUnavailable, locale);
        };

        #[cfg(test)]
        pw.run_pair_commit_hook(false);
        let ceremony_now = now();
        let pair_outcome = solstone_core_spl::relay_access::while_service_posture_current(
            &root.0,
            &relay_entry.posture,
            || {
                pw.relay_admissions().while_current(
                    relay_entry.door,
                    relay_entry.service_epoch,
                    || {
                        #[cfg(test)]
                        pw.run_pair_commit_hook(true);
                        let ceremony_now = now();
                        let expires = time::OffsetDateTime::parse(
                            &relay_entry.snapshot.expires_at,
                            &time::format_description::well_known::Rfc3339,
                        )
                        .ok();
                        if expires.is_none_or(|expiry| {
                            expiry.unix_timestamp() <= ceremony_now.saturating_add(60)
                        }) {
                            return Err(PairingError::RelayPairingUnavailable);
                        }
                        complete_pairing(
                            &root.0,
                            CeremonyRequest {
                                request: &request,
                                nonce,
                                relay_access: Some(relay_entry.snapshot.clone()),
                                local_endpoints: response_local_endpoints(
                                    &root.0,
                                    &snapshot,
                                    direct_port,
                                ),
                            },
                            ceremony_now,
                        )
                    },
                )
            },
        )
        .flatten();

        let response = match pair_outcome {
            Some(Ok(resp)) => resp,
            Some(Err(err)) => return pairing_refusal(err, locale),
            None => return pairing_refusal(PairingError::RelayPairingUnavailable, locale),
        };

        pw.remove_relay_entry(nonce);
        let _ = pw.retire(&root.0, nonce, ceremony_now).await;
        match pair_response_json(&response, Some(&relay_entry.snapshot)) {
            Ok(value) => {
                emit_pair_complete(&root.0, &response.fingerprint);
                Json(value).into_response()
            }
            Err(error) => pairing_refusal(error, locale),
        }
    } else {
        let ceremony_now = now();
        match complete_pairing(
            &root.0,
            CeremonyRequest {
                request: &request,
                nonce,
                relay_access: None,
                local_endpoints: response_local_endpoints(&root.0, &snapshot, direct_port),
            },
            ceremony_now,
        ) {
            Ok(response) => {
                if let Some(Extension(pair_windows)) = pair_windows.as_ref() {
                    let _ = pair_windows.retire(&root.0, nonce, ceremony_now).await;
                }
                let relay_access = pair_windows
                    .as_ref()
                    .and_then(|Extension(pw)| pw.relay_access().try_current(&root.0, now()));
                match pair_response_json(&response, relay_access.as_ref()) {
                    Ok(value) => {
                        emit_pair_complete(&root.0, &response.fingerprint);
                        Json(value).into_response()
                    }
                    Err(error) => pairing_refusal(error, locale),
                }
            }
            Err(error) => pairing_refusal(error, locale),
        }
    }
}

pub(crate) fn uses_relay_pairing(journal_root: &std::path::Path, request: &MintRequest) -> bool {
    read_posture(journal_root) == "spl" && request.same_machine == Some(false)
}

pub(crate) fn response_local_endpoints(
    journal_root: &std::path::Path,
    snapshot: &PairingSnapshot,
    port: u16,
) -> Option<Value> {
    let endpoints: Vec<_> =
        crate::network_status::device_direct_endpoints(journal_root, snapshot, port)
            .into_iter()
            .map(|(ip, scope)| {
                json!({
                    "ip": ip.to_string(),
                    "port": port,
                    "scope": scope,
                })
            })
            .collect();
    (!endpoints.is_empty()).then(|| Value::Array(endpoints))
}

/// Pair-complete is an owner-facing notification only: losing the local
/// Callosum socket must never undo an already persisted ceremony.
fn emit_pair_complete(journal_root: &std::path::Path, fingerprint: &str) {
    emit_device_event(journal_root, fingerprint, false);
}

#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
pub(crate) fn emit_move(journal_root: &std::path::Path, fingerprint: &str) {
    emit_device_event(journal_root, fingerprint, true);
}

fn emit_device_event(journal_root: &std::path::Path, fingerprint: &str, moved: bool) {
    use solstone_core_journal_io::access_facts::{record_device, record_device_move};
    let record = if moved {
        record_device_move
    } else {
        record_device
    };
    let mut ledger = AuthorizationLedger::new(journal_root);
    let read = ledger.read_state();
    let entry = match read {
        AuthorizedClientsRead::Present(rows) => {
            rows.into_iter().find(|row| row.fingerprint == fingerprint)
        }
        AuthorizedClientsRead::Missing => None,
        AuthorizedClientsRead::Unreadable
        | AuthorizedClientsRead::Malformed
        | AuthorizedClientsRead::DuplicateCid => {
            // The ceremony fingerprint is the grant. Record it without a label
            // and leave the lines unsent until a later recover can read a row.
            let _ = record(journal_root, fingerprint, "");
            return;
        }
    };
    let Some(entry) = entry else {
        log::debug!("paired-device entry was absent while emitting pair completion");
        return;
    };
    let display = entry.display_label();
    let recorded = match record(journal_root, fingerprint, entry.base_label()) {
        Ok(recorded) => recorded,
        Err(_) => {
            send_pair_complete(journal_root, &entry);
            return;
        }
    };
    send_pair_complete(journal_root, &entry);
    let event = if moved {
        moved_notice(&recorded.occurrence, &display)
    } else {
        device_access_notice(&recorded.occurrence, &display)
    };
    let notice = format!("{event}\n");
    let sender = CallosumOneShotSender::new(
        journal_root.join("health/callosum.sock"),
        Duration::from_secs(1),
    );
    if sender.send_line(&notice).is_err() {
        log::debug!("paired-device owner notice unavailable");
    }
}

fn send_pair_complete(
    journal_root: &std::path::Path,
    entry: &solstone_core_sol_link::ledger::ClientEntry,
) {
    let fingerprint = entry.fingerprint.as_str();
    let mut extra = Map::new();
    extra.insert("device_label".to_owned(), json!(entry.display_label()));
    extra.insert("fingerprint".to_owned(), json!(entry.fingerprint));
    extra.insert(
        "fingerprint_short".to_owned(),
        json!(fingerprint.strip_prefix("sha256:").unwrap_or(fingerprint)[..16]),
    );
    extra.insert("paired_at".to_owned(), json!(entry.paired_at));
    extra.insert(
        "network".to_owned(),
        json!(entry.network.as_deref().unwrap_or("network")),
    );
    let envelope = CallosumEnvelope {
        tract: "link".to_owned(),
        event: "pair_complete".to_owned(),
        ts: None,
        extra,
    };
    let Ok(mut line) = serde_json::to_string(&envelope) else {
        return;
    };
    line.push('\n');
    let sender = CallosumOneShotSender::new(
        journal_root.join("health/callosum.sock"),
        Duration::from_secs(1),
    );
    if sender.send_line(&line).is_err() {
        log::debug!("paired-device Callosum pair-complete notification unavailable");
    }
}

/// The owner notice for a device that can now reach the journal. Every
/// pairing issues a new certificate, so its occurrence is new: a device
/// unpaired and paired again is announced again.
fn device_access_notice(occurrence: &str, label: &str) -> Value {
    use crate::window_catalog::{ENGLISH, strings, text};

    let title = match notice_name(label) {
        Some(label) => strings(
            ENGLISH,
            "journal.window.network.pair.success.named.device",
            [("device_name", label)],
        ),
        None => text(ENGLISH, "journal.window.network.success.heading.unnamed"),
    };
    json!({
        "tract": "owner_notice",
        "event": "raise",
        "key": format!("access:{occurrence}"),
        "title": title,
        "message": text(ENGLISH, "journal.window.network.notice.pair.body"),
        "action": "/app/network",
        "history_target": format!("/app/network?highlight={occurrence}"),
        "record": "event",
    })
}

fn moved_notice(occurrence: &str, label: &str) -> Value {
    let mut notice = device_access_notice(occurrence, label);
    let (title, message) = moved_copy(label);
    notice["title"] = json!(title);
    notice["message"] = json!(message);
    notice
}

pub(crate) fn moved_copy(label: &str) -> (String, String) {
    use crate::window_catalog::{ENGLISH, strings, text};
    let fallback = text(
        ENGLISH,
        "journal.window.network.window.state.text.this.device",
    );
    let device = notice_name(label).unwrap_or(&fallback);
    let title = text(ENGLISH, "journal.window.network.pair.moved");
    let body = strings(
        ENGLISH,
        "journal.window.network.pair.movedbody",
        [("device", device)],
    );
    let help = text(ENGLISH, "journal.window.network.pair.movehelp");
    (title, format!("{body} {help}"))
}

/// A device names itself, so a name too long or odd to read as a name is
/// left out of the notice rather than shown as if the journal said it.
fn notice_name(label: &str) -> Option<&str> {
    let label = label.trim();
    (!label.is_empty() && label.chars().count() <= 48 && !label.chars().any(char::is_control))
        .then_some(label)
}

pub(crate) fn hardened_loopback(basis: &AccessBasis, headers: &HeaderMap) -> bool {
    matches!(basis, AccessBasis::Localhost)
        && ["x-forwarded-for", "x-real-ip", "x-forwarded-host"]
            .iter()
            .all(|name| !headers.contains_key(*name))
}

fn pairing_refusal(error: PairingError, locale: &str) -> Response {
    let (reason, status) = match &error {
        PairingError::Certificate(_) => ("pairing_key_invalid", StatusCode::BAD_REQUEST),
        _ => (
            error.reason(),
            StatusCode::from_u16(error.status()).expect("pairing status is valid"),
        ),
    };
    let refusal_code = match &error {
        PairingError::PairingRequestInvalid(PairingRequestRefusal::NoLocalAddress) => {
            Some("no_local_address")
        }
        _ => None,
    };
    let detail = error.detail_for(locale).unwrap_or_else(|| {
        crate::window_catalog::text(
            locale,
            "journal.window.network.error.pairing.request.invalid.pairing.request.could.not.be",
        )
    });
    match refusal_code {
        Some(code) => (
            status,
            Json(json!({
                "reason_code": reason,
                "reason": reason,
                "refusal_code": code,
                "error": detail,
                "detail": detail,
            })),
        )
            .into_response(),
        None => refusal(reason, &detail, status),
    }
}

pub(crate) fn refusal(reason_code: &str, detail: &str, status: StatusCode) -> Response {
    (
        status,
        Json(json!({
            "reason_code": reason_code,
            "reason": reason_code,
            "error": detail,
            "detail": detail,
        })),
    )
        .into_response()
}

pub(crate) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is after the Unix epoch")
        .as_secs()
        .try_into()
        .expect("Unix timestamp fits i64")
}

#[cfg(test)]
#[path = "pairing_contract_vectors.rs"]
mod pairing_contract_vectors;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::net::Ipv4Addr;
    use std::path::Path;

    use crate::authorization_gate::DoorRouter;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, header};
    use axum::routing::get;
    use axum::{Extension, Router};
    use solstone_core_convey_http::identity::{AccessBasis, Carrier};
    use solstone_core_sol_link::ca::{generate_ca, jid_from_spki};
    use solstone_core_sol_link::pairing::ConfiguredHomeDecision;
    use tower::ServiceExt;

    use super::*;

    #[test]
    fn pairing_endpoints_match_the_ipv4_door() {
        use solstone_core_sol_link::pairing::addresses::{EndpointScope, LocalEndpoint};
        let temporary = TempDir::new();
        let root = temporary.path();
        fs::create_dir_all(root.join("config")).expect("config directory");
        fs::write(
            root.join("config/journal.json"),
            br#"{"pairing":{"local_network":true}}"#,
        )
        .expect("config");
        let mut snapshot = PairingSnapshot {
            endpoints: vec![LocalEndpoint {
                ip: "fd00::1".parse().expect("ULA"),
                scope: EndpointScope::Ula,
            }],
            route_ipv4: None,
        };
        assert_eq!(response_local_endpoints(root, &snapshot, 7657), None);
        snapshot.endpoints.push(LocalEndpoint {
            ip: "10.8.0.2".parse().expect("IPv4"),
            scope: EndpointScope::Vpn,
        });
        assert_eq!(
            response_local_endpoints(root, &snapshot, 7657),
            Some(json!([{"ip":"10.8.0.2","port":7657,"scope":"vpn"}]))
        );
    }

    struct TempDir(tempfile::TempDir);

    impl TempDir {
        fn new() -> Self {
            Self(tempfile::TempDir::new_in("/var/tmp").expect("temporary root"))
        }

        fn path(&self) -> &Path {
            self.0.path()
        }
    }

    fn committed_identity(root: &Path) {
        let ca = generate_ca().expect("CA");
        fs::create_dir_all(root.join("link/ca")).expect("CA directory");
        fs::write(root.join("link/ca/cert.pem"), ca.certificate_pem()).expect("CA certificate");
        fs::write(root.join("link/ca/private.pem"), ca.private_key_pem()).expect("CA key");
        fs::write(
            root.join("link/state.json"),
            json!({"instance_id": jid_from_spki(ca.spki_der()).expect("JID"), "home_label": "Home"}).to_string(),
        ).expect("state");
        fs::create_dir_all(root.join("config")).expect("config directory");
        fs::write(
            root.join("config/journal.json"),
            r#"{"pairing":{"home_address":"10.0.0.2:7657"}}"#,
        )
        .expect("config");
    }

    fn established_journal(root: &Path) {
        fs::create_dir_all(root.join("config")).expect("config directory");
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1}}"#,
        )
        .expect("established config");
    }

    async fn get_response(app: Router, path: &str) -> Response {
        app.oneshot(
            Request::get(path)
                .body(Body::empty())
                .expect("request builds"),
        )
        .await
        .expect("router responds")
    }

    #[tokio::test]
    async fn nonce_status_reports_missing_live_and_used_values_without_mutation() {
        let temporary = TempDir::new();
        let root = Arc::new(JournalRoot(temporary.path().to_path_buf()));
        let app = Router::new()
            .route("/status", get(nonce_status))
            .layer(Extension(AccessBasis::Localhost))
            .layer(Extension(root.clone()));
        async fn status(app: Router, nonce: &str) -> Value {
            let response = app
                .oneshot(
                    Request::get(format!("/status?nonce={nonce}"))
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            serde_json::from_slice(
                &to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body"),
            )
            .expect("JSON")
        }
        assert_eq!(
            status(app.clone(), "nonce").await,
            json!({"present":false,"used":false})
        );
        let store = NonceStore::new(temporary.path());
        store
            .add("nonce".into(), "phone".into(), "".into(), false, now())
            .expect("mint");
        assert_eq!(
            status(app.clone(), "nonce").await,
            json!({"present":true,"used":false})
        );
        store.consume("nonce", now()).expect("consume");
        assert_eq!(
            status(app.clone(), "nonce").await,
            json!({"present":true,"used":true})
        );
        // Once pairing records the client, the owner's dialog can name and
        // remove it; a removed client is no longer described.
        AuthorizationLedger::new(temporary.path())
            .add(solstone_core_sol_link::ledger::ClientEntry::new(
                "sha256:client",
                "studio-mac",
                "2026-10-17T00:00:00Z",
                "instance",
                solstone_core_sol_link::ledger::ClientRole::Roleless,
            ))
            .expect("ledger add");
        assert!(
            store
                .record_paired_client("nonce", "sha256:client")
                .expect("record")
        );
        assert_eq!(
            status(app.clone(), "nonce").await,
            json!({"present":true,"used":true,"device":{"cid":"sha256:client","display_label":"studio-mac"}})
        );
        AuthorizationLedger::new(temporary.path())
            .remove("sha256:client")
            .expect("ledger remove");
        assert_eq!(
            status(app, "nonce").await,
            json!({"present":true,"used":true})
        );
    }

    #[tokio::test]
    async fn owner_routes_refuse_pairing_peers_while_pair_route_refuses_the_owner() {
        let temporary = TempDir::new();
        let root = Arc::new(JournalRoot(temporary.path().to_path_buf()));
        let owner = Router::new()
            .route("/status", get(nonce_status))
            .layer(Extension(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            }))
            .layer(Extension(root.clone()));
        let response = owner
            .oneshot(
                Request::get("/status?nonce=x")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        let pair_route = Router::new()
            .route("/pair", axum::routing::post(pair))
            .layer(Extension(AccessBasis::Localhost))
            .layer(Extension(root));
        let response = pair_route
            .oneshot(
                Request::post("/pair?token=x")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"csr":"x","device_label":"phone"}"#))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn unconfined_pair_route_rejects_an_untyped_live_relay_nonce() {
        let temporary = TempDir::new();
        committed_identity(temporary.path());
        let store = NonceStore::new(temporary.path());
        let nonce = "relay-a";
        store
            .add_relay(nonce.into(), "phone".into(), "".into(), now())
            .expect("relay window");
        let app = DoorRouter::unconfined(
            Router::new()
                .route("/pair", axum::routing::post(pair))
                .layer(Extension(Arc::new(JournalRoot(
                    temporary.path().to_path_buf(),
                )))),
        )
        .into_inner();
        let mut request = Request::post(format!("/pair?token={nonce}"))
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"csr":"not reached","device_label":"phone"}"#,
            ))
            .expect("request");
        request.extensions_mut().insert(AccessBasis::PairingPeer {
            carrier: Carrier::ViaSpl,
        });

        let response = app.oneshot(request).await.expect("response");

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(
            relay_pairing_nonce_open(&store, nonce, now()),
            "untyped rejection does not consume the live relay nonce"
        );
        assert!(
            AuthorizationLedger::new(temporary.path())
                .snapshot()
                .is_empty(),
            "untyped rejection does not issue a certificate or mutate the ledger"
        );
    }

    #[tokio::test]
    async fn no_usable_pairing_address_uses_the_declared_wire_reason_code() {
        let response = pairing_refusal(
            PairingError::PairingRequestInvalid(
                solstone_core_sol_link::pairing::PairingRequestRefusal::NoLocalAddress,
            ),
            crate::window_catalog::ENGLISH,
        );
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("refusal body");
        let value: Value = serde_json::from_slice(&body).expect("refusal JSON");
        assert_eq!(value["reason_code"], "pairing_request_invalid");
        assert_eq!(value["refusal_code"], "no_local_address");
        assert_eq!(
            value["detail"],
            "no usable local address is available for pairing"
        );
    }

    #[tokio::test]
    async fn pairing_certificate_refusal_keeps_private_diagnostics_out_of_both_display_fields() {
        let error = PairingError::Certificate(solstone_core_sol_link::ca::CaError::InvalidCa(
            "synthetic internal diagnostic",
        ));
        let response = pairing_refusal(error, crate::window_catalog::ENGLISH);
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap(),
            json!({
                "reason_code": "pairing_key_invalid",
                "reason": "pairing_key_invalid",
                "error": "pairing request could not be completed",
                "detail": "pairing request could not be completed",
            })
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn direct_link_for_another_device_waits_for_the_local_network() {
        let temporary = TempDir::new();
        committed_identity(temporary.path());
        let app = Router::new()
            .route("/start", axum::routing::post(pair_start))
            .layer(Extension(AccessBasis::Localhost))
            .layer(Extension(Arc::new(JournalRoot(
                temporary.path().to_path_buf(),
            ))));
        let start = |app: Router| async move {
            app.oneshot(
                Request::post("/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        br#"{"device_label":"phone","same_machine":false}"#.as_slice(),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response")
        };
        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"pairing":{"home_address":"10.0.0.2:7657","local_network":false}}"#,
        )
        .expect("closed config");
        let response = start(app.clone()).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let refusal: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("refusal body"),
        )
        .expect("refusal JSON");
        assert_eq!(refusal["reason_code"], "local_network_closed");
        assert!(!temporary.path().join("link/nonces.json").exists());

        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"pairing":{"home_address":"10.0.0.2:7657","local_network":true}}"#,
        )
        .expect("open config");
        assert_eq!(start(app).await.status(), StatusCode::OK);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn same_machine_mint_rejects_each_forwarded_header_without_persisting_then_succeeds() {
        let temporary = TempDir::new();
        committed_identity(temporary.path());
        fs::write(temporary.path().join("config").join("journal.json"), r#"{"setup":{"completed_at":1},"pairing":{"home_address":"10.0.0.2:7657","local_network":true}}"#).expect("open fixture network");
        let root = Arc::new(JournalRoot(temporary.path().to_path_buf()));
        let app = Router::new()
            .route("/start", axum::routing::post(pair_start))
            .layer(Extension(AccessBasis::Localhost))
            .layer(Extension(root));
        let payload = br#"{"device_label":"phone","same_machine":true}"#;
        let non_loopback = Router::new()
            .route("/start", axum::routing::post(pair_start))
            .layer(Extension(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            }))
            .layer(Extension(Arc::new(JournalRoot(
                temporary.path().to_path_buf(),
            ))));
        let response = non_loopback
            .oneshot(
                Request::post("/start")
                    .header("content-type", "application/json")
                    .body(Body::from(payload.as_slice()))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(!temporary.path().join("link/nonces.json").exists());
        for invalid in [
            br#"{"device_label":"phone","role":"unknown"}"#.as_slice(),
            br#"{"device_label":"phone","same_machine":"true"}"#.as_slice(),
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::post("/start")
                        .header("content-type", "application/json")
                        .body(Body::from(invalid))
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
            assert!(!temporary.path().join("link/nonces.json").exists());
        }
        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"link":{"posture":"spl"},"pairing":{"home_address":"10.0.0.2:7657"}}"#,
        )
        .expect("SPL posture");
        let response = app
            .clone()
            .oneshot(
                Request::post("/start")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        br#"{"device_label":"phone","same_machine":false}"#.as_slice(),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let refusal: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("posture refusal body"),
        )
        .expect("posture refusal JSON");
        assert_eq!(refusal["reason_code"], "relay_pairing_unavailable");
        assert!(!temporary.path().join("link/nonces.json").exists());
        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"pairing":{"home_address":"10.0.0.2:7657","local_network":true}}"#,
        )
        .expect("direct posture");
        for header in ["x-forwarded-for", "x-real-ip", "x-forwarded-host"] {
            let response = app
                .clone()
                .oneshot(
                    Request::post("/start")
                        .header("content-type", "application/json")
                        .header(header, "spoofed")
                        .body(Body::from(payload.as_slice()))
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{header}");
            assert!(
                !temporary.path().join("link/nonces.json").exists(),
                "{header} persisted no nonce"
            );
        }
        let response = app
            .clone()
            .oneshot(
                Request::post("/start")
                    .header("content-type", "application/json")
                    .body(Body::from(payload.as_slice()))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let omitted = app
            .clone()
            .oneshot(
                Request::post("/start")
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(omitted.status(), StatusCode::OK);
        let omitted: Value = serde_json::from_slice(
            &to_bytes(omitted.into_body(), usize::MAX)
                .await
                .expect("omitted-label body"),
        )
        .expect("omitted-label JSON");
        assert!(
            omitted["nonce"]
                .as_str()
                .is_some_and(|nonce| !nonce.is_empty()),
            "omitted device_label must still mint: {omitted}"
        );
        assert_eq!(omitted["device_label"], "");
        let value: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(
            value
                .as_object()
                .expect("mint object")
                .keys()
                .collect::<Vec<_>>(),
            [
                "nonce",
                "pair_link",
                "expires_in",
                "device_label",
                "ca_fingerprint",
                "home_address_is_public",
                "relay",
                "link_addresses"
            ]
        );
        assert_eq!(value["expires_in"], 300);
        assert_eq!(value["device_label"], "phone");
        assert_eq!(value["home_address_is_public"], false);
        assert_eq!(value["relay"], false);
        assert_eq!(value["link_addresses"], json!(["127.0.0.1:7657"]));
        assert!(
            NonceStore::new(temporary.path())
                .peek(value["nonce"].as_str().expect("nonce"))
                .expect("stored nonce")
                .same_machine
        );

        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"pairing":{"home_address":"8.8.8.8:7657"}}"#,
        )
        .expect("public config");
        let public_response = app
            .oneshot(
                Request::post("/start")
                    .header("content-type", "application/json")
                    .body(Body::from(payload.as_slice()))
                    .expect("request"),
            )
            .await
            .expect("public response");
        assert_eq!(public_response.status(), StatusCode::OK);
        let public_body: Value = serde_json::from_slice(
            &to_bytes(public_response.into_body(), usize::MAX)
                .await
                .expect("public body"),
        )
        .expect("public JSON");
        assert_eq!(public_body["home_address_is_public"], true);
    }

    #[test]
    fn pair_link_addresses_are_exactly_the_encoded_direct_candidates() {
        use solstone_core_sol_link::pairing::addresses::{
            encode_pair_link, encode_relay_pair_link,
        };
        let direct = encode_pair_link(
            &[Ipv4Addr::new(192, 168, 1, 20), Ipv4Addr::new(10, 8, 0, 2)],
            [1; 16],
            [2; 16],
            7657,
        )
        .expect("direct link");
        assert_eq!(
            pair_link_addresses(&direct),
            ["192.168.1.20:7657", "10.8.0.2:7657"]
        );
        let relay =
            encode_relay_pair_link([3; 8], [4; 16], "https://relay.example").expect("relay link");
        assert!(pair_link_addresses(&relay).is_empty());
    }

    #[test]
    fn relay_mode_is_only_spl_and_off_machine() {
        let temporary = TempDir::new();
        fs::create_dir_all(temporary.path().join("config")).expect("config directory");
        let mut request = MintRequest {
            device_label: "phone".to_owned(),
            role: "observer".to_owned(),
            same_machine: Some(false),
            hardened_loopback: false,
            configured_home: ConfiguredHomeDecision::NONE,
        };

        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"link":{"posture":"spl"}}"#,
        )
        .expect("SPL posture");
        assert!(uses_relay_pairing(temporary.path(), &request));
        request.same_machine = Some(true);
        assert!(!uses_relay_pairing(temporary.path(), &request));

        request.same_machine = Some(false);
        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"link":{"posture":"direct"}}"#,
        )
        .expect("direct posture");
        assert!(!uses_relay_pairing(temporary.path(), &request));
    }

    #[test]
    fn configured_home_requires_the_journal_direct_port() {
        let temporary = TempDir::new();
        fs::create_dir_all(temporary.path().join("config")).expect("config directory");
        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"pairing":{"home_address":"10.0.0.2:9000","direct_port":9000}}"#,
        )
        .expect("custom port config");
        assert_eq!(
            read_configured_home(temporary.path()).address,
            Some(Ipv4Addr::new(10, 0, 0, 2))
        );
        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"pairing":{"home_address":"10.0.0.2:7657","direct_port":9000}}"#,
        )
        .expect("mismatched port config");
        assert_eq!(read_configured_home(temporary.path()).address, None);
    }

    #[tokio::test]
    async fn devices_route_projects_the_exact_network_device_vocabulary() {
        let temporary = TempDir::new();
        fs::create_dir_all(temporary.path().join("config")).expect("config directory");
        fs::write(
            temporary.path().join("config/journal.json"),
            r#"{"setup":{"completed_at":1}}"#,
        )
        .expect("established journal");
        fs::create_dir_all(temporary.path().join("link")).expect("link directory");
        fs::write(
            temporary.path().join("link/authorized_clients.json"),
            json!([{
                "fingerprint": "sha256:0123456789abcdef0123456789abcdef",
                "device_label": "phone",
                "paired_at": "2026-08-13T00:00:00Z",
                "instance_id": "device-instance",
                "role": "owner",
                "network": "home",
                "client_label": "Phone",
                "kind": "cert",
            }])
            .to_string(),
        )
        .expect("authorization ledger");
        fs::write(
            temporary.path().join("link/devices.json"),
            json!({
                "sha256:0123456789abcdef0123456789abcdef": {
                    "last_seen_at": "2026-08-13T00:01:00Z"
                }
            })
            .to_string(),
        )
        .expect("activity metadata");

        for prefix in NETWORK_ROUTE_PREFIXES {
            let response = crate::router(temporary.path().to_path_buf())
                .oneshot(
                    Request::get(format!("{prefix}/api/devices"))
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::OK, "{prefix}");
            let body: Value = serde_json::from_slice(
                &to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body"),
            )
            .expect("JSON");
            let device = &body["devices"][0];
            let actual = device
                .as_object()
                .expect("device object")
                .keys()
                .map(String::as_str)
                .collect::<std::collections::BTreeSet<_>>();
            let expected = NETWORK_DEVICE_FIELDS
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(
                actual, expected,
                "{prefix}: the projection neither widens nor narrows"
            );
            assert_eq!(device["last_seen_at"], "2026-08-13T00:01:00Z", "{prefix}");
            assert!(
                device.get("observer_handle").is_none(),
                "{prefix}: legacy handles are no longer exposed"
            );
        }
    }

    #[tokio::test]
    async fn devices_unavailable_ledgers_are_service_unavailable_not_empty_lists() {
        let temporary = TempDir::new();
        established_journal(temporary.path());
        fs::create_dir_all(temporary.path().join("link")).expect("link directory");
        let app = crate::router(temporary.path().to_path_buf());

        fs::create_dir_all(temporary.path().join("link/authorized_clients.json"))
            .expect("unreadable ledger");
        for prefix in NETWORK_ROUTE_PREFIXES {
            let (status, body) = request_json(app.clone(), &format!("{prefix}/api/devices")).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{prefix}");
            assert_eq!(body["reason_code"], "authorization_ledger_unreadable");
            assert!(body.get("devices").is_none(), "{prefix}");
        }

        fs::remove_dir_all(temporary.path().join("link/authorized_clients.json"))
            .expect("remove unreadable");
        fs::write(temporary.path().join("link/authorized_clients.json"), "{")
            .expect("malformed ledger");
        for prefix in NETWORK_ROUTE_PREFIXES {
            let (status, body) = request_json(app.clone(), &format!("{prefix}/api/devices")).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{prefix}");
            assert_eq!(body["reason_code"], "authorization_ledger_malformed");
            assert!(body.get("devices").is_none(), "{prefix}");
        }

        fs::write(
            temporary.path().join("link/authorized_clients.json"),
            json!([
                {"fingerprint":"a","device_label":"one","paired_at":"1","instance_id":"i"},
                {"fingerprint":"a","device_label":"two","paired_at":"2","instance_id":"i"}
            ])
            .to_string(),
        )
        .expect("duplicate ledger");
        for prefix in NETWORK_ROUTE_PREFIXES {
            let (status, body) = request_json(app.clone(), &format!("{prefix}/api/devices")).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{prefix}");
            assert_eq!(body["reason_code"], "authorization_ledger_duplicate_cid");
            assert!(body.get("devices").is_none(), "{prefix}");
        }
    }

    #[tokio::test]
    async fn devices_projection_ignores_pairing_identity_reader_states() {
        let cid = "sha256:0123456789abcdef0123456789abcdef";
        let expected_keys = NETWORK_DEVICE_FIELDS
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
        for (client_label, expected) in [
            (None, json!("")),
            (Some(json!("")), json!("")),
            (Some(json!("Phone")), json!("Phone")),
            (Some(json!(1)), json!("")),
        ] {
            let temporary = TempDir::new();
            established_journal(temporary.path());
            fs::create_dir_all(temporary.path().join("link")).expect("link directory");
            let mut entry = json!({
                "fingerprint": cid,
                "device_label": "phone",
                "paired_at": "2026-08-13T00:00:00Z",
                "instance_id": "device-instance",
                "role": "owner",
                "kind": "cert",
                "platform": "linux",
            });
            match client_label {
                None => {}
                Some(value) => {
                    entry
                        .as_object_mut()
                        .expect("object")
                        .insert("client_label".to_owned(), value);
                }
            }
            fs::write(
                temporary.path().join("link/authorized_clients.json"),
                json!([entry]).to_string(),
            )
            .expect("ledger");
            let (status, body) = request_json(
                crate::router(temporary.path().to_path_buf()),
                "/app/network/api/devices",
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let row = body["devices"][0].as_object().expect("device row");
            assert_eq!(
                row.keys()
                    .map(String::as_str)
                    .collect::<std::collections::BTreeSet<_>>(),
                expected_keys
            );
            assert_eq!(row["client_label"], expected);
            assert!(!row.contains_key("platform"));
        }
    }

    async fn request_json(app: Router, path: &str) -> (StatusCode, Value) {
        let response = app
            .oneshot(
                Request::get(path)
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
    }

    #[tokio::test]
    async fn network_native_read_routes_serve_established_assets_and_state() {
        let temporary = TempDir::new();
        established_journal(temporary.path());
        let app = crate::router(temporary.path().to_path_buf());
        for prefix in NETWORK_ROUTE_PREFIXES {
            for (suffix, content_type) in [
                (
                    "/",
                    "text/html; charset=utf-8; solstone-continuity=1; solstone-window=1",
                ),
                ("/workspace", "text/html; charset=utf-8"),
                ("/static/network.js", "text/javascript; charset=utf-8"),
                ("/api/state", "application/json"),
            ] {
                let path = format!("{prefix}{suffix}");
                let response = get_response(app.clone(), &path).await;
                assert_eq!(response.status(), StatusCode::OK, "{path}");
                assert_eq!(
                    response.headers()[header::CONTENT_TYPE],
                    content_type,
                    "{path}"
                );
                if suffix == "/api/state" {
                    let body: Value = serde_json::from_slice(
                        &to_bytes(response.into_body(), usize::MAX)
                            .await
                            .expect("state body reads"),
                    )
                    .expect("state is JSON");
                    assert_eq!(body["posture"], "direct");
                    assert!(
                        body["link_copy"]
                            .as_object()
                            .is_some_and(|copy| !copy.is_empty()),
                        "state has the generated copy payload"
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn network_state_reports_spl_posture_from_established_journal() {
        let temporary = TempDir::new();
        established_journal(temporary.path());
        fs::write(
            temporary.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1},"link":{"posture":"spl"}}"#,
        )
        .expect("SPL established config");

        let response = get_response(
            crate::router(temporary.path().to_path_buf()),
            "/app/link/api/state",
        )
        .await;
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("state body reads"),
        )
        .expect("state is JSON");

        assert_eq!(body["posture"], "spl");
    }

    #[tokio::test]
    async fn network_workspace_and_script_obey_the_session_gate_in_all_phases() {
        for phase in ["unestablished", "established", "corrupt"] {
            let temporary = TempDir::new();
            match phase {
                "unestablished" => {}
                "established" => established_journal(temporary.path()),
                "corrupt" => {
                    fs::create_dir_all(temporary.path().join("config")).expect("config directory");
                    fs::write(
                        temporary.path().join("config/journal.json"),
                        br#"{"setup":{"completed_at":1"#,
                    )
                    .expect("corrupt config");
                }
                _ => unreachable!("known phase"),
            }
            for path in [
                "/app/network/workspace",
                "/app/network/static/network.js",
                "/app/link/workspace",
                "/app/link/static/network.js",
            ] {
                let response =
                    get_response(crate::router(temporary.path().to_path_buf()), path).await;
                match phase {
                    "unestablished" => {
                        assert_eq!(response.status(), StatusCode::FOUND, "{path}");
                        assert_eq!(response.headers()[header::LOCATION], "/init", "{path}");
                    }
                    "established" => assert_eq!(response.status(), StatusCode::OK, "{path}"),
                    "corrupt" => {
                        assert_eq!(
                            response.status(),
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "{path}"
                        )
                    }
                    _ => unreachable!("known phase"),
                }
            }
        }
    }

    #[test]
    fn network_router_is_fallback_free_and_shell_constructs() {
        let temporary = TempDir::new();
        let root = Arc::new(JournalRoot(temporary.path().to_path_buf()));
        let _merged = Router::new()
            .route("/x", get(|| async { StatusCode::OK }))
            .fallback(|| async { StatusCode::NOT_FOUND })
            .merge(super::router(
                root,
                "/app/network",
                Arc::new(OperationRegistry::default()),
                Arc::new(PairWindowManager::new(
                    Arc::new(crate::relay_admission::RelayAdmissionRegistry::new()),
                    Arc::new(solstone_core_spl::relay_access::RelayAccessCache::new()),
                )),
            ));
        let _shell = crate::router(temporary.path().to_path_buf());
    }

    async fn post_json(app: Router, path: &str, body: Value) -> (StatusCode, Value) {
        let response = app
            .oneshot(
                Request::post(path)
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status();
        let parsed = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .unwrap_or(Value::Null);
        (status, parsed)
    }

    fn write_authorized_clients(root: &Path, entries: Value) {
        fs::create_dir_all(root.join("link")).expect("link directory");
        fs::write(
            root.join("link/authorized_clients.json"),
            entries.to_string(),
        )
        .expect("authorization ledger");
    }

    fn one_client() -> Value {
        json!([{
            "fingerprint": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "device_label": "phone",
            "paired_at": "2026-08-13T00:00:00Z",
            "instance_id": "device-instance",
            "role": "observer",
            "kind": "cert",
        }])
    }

    #[tokio::test]
    async fn aliased_network_routes_are_registered_on_both_prefixes() {
        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(temporary.path(), one_client());
        committed_identity(temporary.path());
        let app = crate::uninstalled_network_test_router(temporary.path().to_path_buf());
        for prefix in NETWORK_ROUTE_PREFIXES {
            for path in [
                format!("{prefix}/"),
                format!("{prefix}/workspace"),
                format!("{prefix}/static/network.js"),
                format!("{prefix}/api/state"),
                format!("{prefix}/api/status"),
                format!("{prefix}/api/identity"),
                format!("{prefix}/api/private-link"),
                format!("{prefix}/api/devices"),
                format!("{prefix}/api/clients"),
            ] {
                let response = get_response(app.clone(), &path).await;
                assert_ne!(response.status(), StatusCode::NOT_FOUND, "{path}");
            }
            let mut local = Request::get(format!("{prefix}/local-endpoints"))
                .body(Body::empty())
                .expect("request");
            local.extensions_mut().insert(AccessBasis::Localhost);
            let response = app.clone().oneshot(local).await.expect("response");
            assert_ne!(
                response.status(),
                StatusCode::NOT_FOUND,
                "{prefix}/local-endpoints"
            );
            for (path, body) in [
                (
                    format!("{prefix}/pair-start"),
                    json!({"device_label": "phone"}),
                ),
                (format!("{prefix}/unpair"), json!({})),
                (format!("{prefix}/host-address"), json!({})),
                (format!("{prefix}/private-link/enable"), json!({})),
                (format!("{prefix}/private-link/disable"), json!({})),
            ] {
                let mut request = Request::post(&path)
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .expect("request");
                request.extensions_mut().insert(AccessBasis::Localhost);
                let response = app.clone().oneshot(request).await.expect("response");
                assert_ne!(response.status(), StatusCode::NOT_FOUND, "{path}");
            }
            let mut nonce = Request::get(format!("{prefix}/api/pair/nonce-status?nonce=x"))
                .body(Body::empty())
                .expect("request");
            nonce.extensions_mut().insert(AccessBasis::Localhost);
            let response = app.clone().oneshot(nonce).await.expect("response");
            assert_ne!(
                response.status(),
                StatusCode::NOT_FOUND,
                "{prefix}/api/pair/nonce-status"
            );
            let mut pair = Request::post(format!("{prefix}/pair"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{"csr":"x","device_label":"phone"}"#))
                .expect("request");
            pair.extensions_mut().insert(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            });
            let response = app.clone().oneshot(pair).await.expect("response");
            assert_ne!(response.status(), StatusCode::NOT_FOUND, "{prefix}/pair");
        }
    }

    #[tokio::test]
    async fn unpair_follows_the_fingerprint_and_label_decision_table() {
        let fingerprint = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(temporary.path(), one_client());
        let app = crate::uninstalled_network_test_router(temporary.path().to_path_buf());

        let (status, body) = post_json(app.clone(), "/app/network/unpair", json!({})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "missing_required_field");

        let (status, body) = post_json(
            app.clone(),
            "/app/link/unpair",
            json!({"fingerprint": "sha256:missing"}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "paired_device_not_found");

        let (status, body) = post_json(
            app.clone(),
            "/app/network/unpair",
            json!({"device_label": "nope"}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "paired_device_not_found");
        assert_eq!(
            fs::read_to_string(temporary.path().join("link/authorized_clients.json")).unwrap(),
            one_client().to_string()
        );

        let (status, body) =
            post_json(app, "/app/link/unpair", json!({"device_label": "phone"})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"unpaired": fingerprint}));

        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(temporary.path(), one_client());
        let (status, body) = post_json(
            crate::uninstalled_network_test_router(temporary.path().to_path_buf()),
            "/app/network/unpair",
            json!({"fingerprint": fingerprint, "device_label": "ignored"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["unpaired"], fingerprint);
        assert!(body.get("revoked_observers").is_none());

        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(
            temporary.path(),
            json!([
                {
                    "fingerprint": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                    "device_label": "phone",
                    "paired_at": "2026-08-13T00:00:00Z",
                    "instance_id": "a",
                    "kind": "cert",
                },
                {
                    "fingerprint": "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                    "device_label": "phone",
                    "paired_at": "2026-08-13T00:00:01Z",
                    "instance_id": "b",
                    "kind": "cert",
                }
            ]),
        );
        let before = fs::read(temporary.path().join("link/authorized_clients.json")).unwrap();
        let (status, body) = post_json(
            crate::uninstalled_network_test_router(temporary.path().to_path_buf()),
            "/app/network/unpair",
            json!({"device_label": "phone"}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "invalid_operation_for_state");
        assert_eq!(
            fs::read(temporary.path().join("link/authorized_clients.json")).unwrap(),
            before
        );

        let unreadable = TempDir::new();
        established_journal(unreadable.path());
        fs::create_dir_all(unreadable.path().join("link/authorized_clients.json"))
            .expect("unreadable ledger");
        let (status, body) = post_json(
            crate::router(unreadable.path().to_path_buf()),
            "/app/link/unpair",
            json!({"device_label": "phone"}),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "authorization_ledger_unreadable");

        let malformed = TempDir::new();
        established_journal(malformed.path());
        fs::create_dir_all(malformed.path().join("link")).expect("link directory");
        fs::write(
            malformed.path().join("link/authorized_clients.json"),
            "{not json",
        )
        .expect("malformed ledger");
        let (status, body) = post_json(
            crate::uninstalled_network_test_router(malformed.path().to_path_buf()),
            "/app/network/unpair",
            json!({"fingerprint": fingerprint}),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "authorization_ledger_malformed");
    }

    fn ledger_path(root: &Path) -> std::path::PathBuf {
        root.join("link/authorized_clients.json")
    }

    fn ledger_fingerprints(root: &Path) -> Vec<String> {
        serde_json::from_slice::<Value>(&fs::read(ledger_path(root)).expect("ledger reads"))
            .expect("ledger JSON")
            .as_array()
            .expect("ledger array")
            .iter()
            .map(|entry| {
                entry["fingerprint"]
                    .as_str()
                    .expect("fingerprint")
                    .to_owned()
            })
            .collect()
    }

    #[tokio::test]
    async fn unpair_removes_only_the_targeted_client_and_refuses_a_second_unpair() {
        let client_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let client_b = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(
            temporary.path(),
            json!([
                {
                    "fingerprint": client_a,
                    "device_label": "phone",
                    "paired_at": "2026-08-13T00:00:00Z",
                    "instance_id": "a",
                    "kind": "cert",
                },
                {
                    "fingerprint": client_b,
                    "device_label": "laptop",
                    "paired_at": "2026-08-13T00:00:01Z",
                    "instance_id": "b",
                    "kind": "cert",
                }
            ]),
        );
        let app = crate::uninstalled_network_test_router(temporary.path().to_path_buf());

        let (status, body) = post_json(
            app.clone(),
            "/app/network/unpair",
            json!({"fingerprint": client_a}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"unpaired": client_a}));
        assert_eq!(ledger_fingerprints(temporary.path()), [client_b]);

        let after_first = fs::read(ledger_path(temporary.path())).expect("ledger after first");
        let (status, body) =
            post_json(app, "/app/network/unpair", json!({"fingerprint": client_a})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_ne!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["reason_code"], "paired_device_not_found");
        assert_eq!(
            fs::read(ledger_path(temporary.path())).expect("ledger after second"),
            after_first
        );
        assert_eq!(ledger_fingerprints(temporary.path()), [client_b]);
    }

    #[tokio::test]
    async fn unpair_matches_computed_display_label_not_the_raw_field() {
        let ordinal = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(
            temporary.path(),
            json!([{
                "fingerprint": ordinal,
                "device_label": "iPhone",
                "label_ordinal": 2,
                "paired_at": "2026-08-13T00:00:00Z",
                "instance_id": "c",
                "kind": "cert",
            }]),
        );
        let (status, body) = post_json(
            crate::uninstalled_network_test_router(temporary.path().to_path_buf()),
            "/app/link/unpair",
            json!({"device_label": "iPhone (2)"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"unpaired": ordinal}));
        assert!(ledger_fingerprints(temporary.path()).is_empty());

        let raw = "sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
        let computed = "sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(
            temporary.path(),
            json!([
                {
                    "fingerprint": raw,
                    "device_label": "iPhone (2)",
                    "label_ordinal": 1,
                    "paired_at": "2026-08-13T00:00:00Z",
                    "instance_id": "d",
                    "kind": "cert",
                },
                {
                    "fingerprint": computed,
                    "device_label": "iPhone",
                    "label_ordinal": 2,
                    "paired_at": "2026-08-13T00:00:01Z",
                    "instance_id": "e",
                    "kind": "cert",
                }
            ]),
        );
        let before = fs::read(ledger_path(temporary.path())).expect("ledger before collision");
        let (status, body) = post_json(
            crate::uninstalled_network_test_router(temporary.path().to_path_buf()),
            "/app/network/unpair",
            json!({"device_label": "iPhone (2)"}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "invalid_operation_for_state");
        assert_eq!(
            fs::read(ledger_path(temporary.path())).expect("ledger after collision"),
            before
        );
    }

    #[tokio::test]
    async fn unpair_missing_ledger_file_is_not_found_and_does_not_create_one() {
        let temporary = TempDir::new();
        established_journal(temporary.path());
        let path = ledger_path(temporary.path());
        assert!(!path.exists());
        let (status, body) = post_json(
            crate::uninstalled_network_test_router(temporary.path().to_path_buf()),
            "/app/network/unpair",
            json!({"fingerprint": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_ne!(status, StatusCode::NOT_FOUND);
        assert_ne!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "paired_device_not_found");
        assert!(!path.exists());
    }

    #[tokio::test]
    async fn init_is_reachable_on_the_shared_router_when_unestablished() {
        let temporary = TempDir::new();
        let app = crate::router(temporary.path().to_path_buf());
        for path in ["/init", "/init/api/state", "/init/mark"] {
            let mut request = Request::get(path).body(Body::empty()).expect("request");
            request.extensions_mut().insert(AccessBasis::Localhost);
            let response = app.clone().oneshot(request).await.expect("response");
            assert_ne!(response.status(), StatusCode::FOUND, "{path}");
            assert_ne!(response.status(), StatusCode::NOT_FOUND, "{path}");
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn linked_device_pair_start_and_nonce_status_on_both_prefixes() {
        use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};

        let cid = LinkedDeviceCid::try_from(
            "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        )
        .unwrap();
        let basis = AccessBasis::LinkedDevice {
            cid,
            carrier: Carrier::Direct,
            leaf_spki: vec![0x30, 0x00],
        };

        for prefix in NETWORK_ROUTE_PREFIXES {
            let temporary = TempDir::new();
            committed_identity(temporary.path());
            fs::write(
                temporary.path().join("config/journal.json"),
                r#"{"setup":{"completed_at":1},"pairing":{"home_address":"10.0.0.2:7657","local_network":true}}"#,
            )
            .expect("config");
            let app = crate::router(temporary.path().to_path_buf()).layer(Extension(basis.clone()));

            // same_machine: true -> 400 pairing_request_invalid
            let (status, body) = post_json(
                app.clone(),
                &format!("{prefix}/pair-start"),
                json!({"device_label": "phone", "same_machine": true}),
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{prefix}");
            assert_eq!(body["reason_code"], "pairing_request_invalid", "{prefix}");
            assert_eq!(
                body["detail"], "same-machine pairing requires a hardened loopback request",
                "{prefix}"
            );
            assert!(
                !temporary.path().join("link/nonces.json").exists(),
                "{prefix}: nonces.json must not be created on rejected same-machine mint"
            );

            // same_machine: false -> 200 and nonce present
            let (status, body) = post_json(
                app.clone(),
                &format!("{prefix}/pair-start"),
                json!({"device_label": "phone", "same_machine": false}),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{prefix}");
            let nonce = body["nonce"].as_str().expect("nonce string");

            // nonce-status query -> 200
            let (status, body) = request_json(
                app.clone(),
                &format!("{prefix}/api/pair/nonce-status?nonce={nonce}"),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{prefix}");
            assert_eq!(body["present"], true, "{prefix}");
            assert_eq!(body["used"], false, "{prefix}");
        }
    }

    #[tokio::test]
    async fn unpair_removes_paired_device_push_tokens_and_preserves_other_devices() {
        let client_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let client_b = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(
            temporary.path(),
            json!([
                {
                    "fingerprint": client_a,
                    "device_label": "phone",
                    "paired_at": "2026-08-13T00:00:00Z",
                    "instance_id": "a",
                    "kind": "cert",
                },
                {
                    "fingerprint": client_b,
                    "device_label": "laptop",
                    "paired_at": "2026-08-13T00:00:01Z",
                    "instance_id": "b",
                    "kind": "cert",
                }
            ]),
        );
        fs::write(
            temporary.path().join("config/push-registry.json"),
            json!({
                "version": 2,
                "devices": [
                    {
                        "platform": "ios",
                        "cid": client_a,
                        "device_token": "0000000000000001",
                        "bundle_id": "org.example.app",
                        "environment": "development",
                        "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                        "registered_at": "2026-08-13T00:00:00Z"
                    },
                    {
                        "platform": "ios",
                        "cid": client_b,
                        "device_token": "0000000000000002",
                        "bundle_id": "org.example.app",
                        "environment": "development",
                        "push_key": "S2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2k",
                        "registered_at": "2026-08-13T00:00:00Z"
                    },
                    {
                        "platform": "ios",
                        "cid": client_a,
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

        let app = crate::uninstalled_network_test_router(temporary.path().to_path_buf());
        let (status, body) =
            post_json(app, "/app/network/unpair", json!({"fingerprint": client_a})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"unpaired": client_a}));
        assert_eq!(ledger_fingerprints(temporary.path()), [client_b]);

        let registry: Value = serde_json::from_slice(
            &fs::read(temporary.path().join("config/push-registry.json")).expect("registry file"),
        )
        .expect("registry json");
        let devices = registry["devices"].as_array().expect("devices array");
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0]["cid"], client_b);
        assert_eq!(devices[0]["device_token"], "0000000000000002");
        assert_eq!(
            devices[0]["push_key"],
            "S2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2lvS2k"
        );
    }

    #[tokio::test]
    async fn unpair_with_corrupt_push_registry_removes_ledger_and_logs_error() {
        let client_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(temporary.path(), one_client());
        let registry_path = temporary.path().join("config/push-registry.json");
        fs::write(&registry_path, b"{\"corrupt\":").expect("corrupt registry");

        let app = crate::uninstalled_network_test_router(temporary.path().to_path_buf());
        let (status, body) =
            post_json(app, "/app/network/unpair", json!({"fingerprint": client_a})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({"unpaired": client_a}));
        assert_eq!(ledger_fingerprints(temporary.path()), Vec::<String>::new());
        assert_eq!(
            fs::read(&registry_path).expect("registry read"),
            b"{\"corrupt\":"
        );
    }

    #[tokio::test]
    async fn unpair_with_malformed_ledger_returns_error_and_preserves_registry() {
        let client_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let temporary = TempDir::new();
        established_journal(temporary.path());
        let registry_path = temporary.path().join("config/push-registry.json");
        let initial_registry = json!({
            "version": 2,
            "devices": [{
                "platform": "ios",
                "cid": client_a,
                "device_token": "0000000000000001",
                "bundle_id": "org.example.app",
                "environment": "development",
                "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                "registered_at": "2026-08-13T00:00:00Z"
            }]
        })
        .to_string();
        fs::write(&registry_path, &initial_registry).expect("registry write");
        fs::create_dir_all(temporary.path().join("link")).expect("link directory");
        fs::write(temporary.path().join("link/authorized_clients.json"), b"{")
            .expect("malformed ledger");

        let app = crate::uninstalled_network_test_router(temporary.path().to_path_buf());
        let (status, body) =
            post_json(app, "/app/network/unpair", json!({"fingerprint": client_a})).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "authorization_ledger_malformed");
        assert_eq!(
            fs::read_to_string(&registry_path).expect("registry read"),
            initial_registry
        );
    }

    #[tokio::test]
    async fn unknown_cid_cleans_up_leftover_push_rows_across_unpair_and_delete_and_forget() {
        let client_u1 = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
        let client_u2 = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
        let client_u3 = "sha256:3333333333333333333333333333333333333333333333333333333333333333";
        let temporary = TempDir::new();
        established_journal(temporary.path());
        let registry_path = temporary.path().join("config/push-registry.json");
        fs::write(
            &registry_path,
            json!({
                "version": 2,
                "devices": [
                    {
                        "platform": "ios",
                        "cid": client_u1,
                        "device_token": "0000000000000001",
                        "bundle_id": "org.example.app",
                        "environment": "development",
                        "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                        "registered_at": "2026-08-13T00:00:00Z"
                    },
                    {
                        "platform": "ios",
                        "cid": client_u2,
                        "device_token": "0000000000000002",
                        "bundle_id": "org.example.app",
                        "environment": "development",
                        "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                        "registered_at": "2026-08-13T00:00:00Z"
                    },
                    {
                        "platform": "ios",
                        "cid": client_u3,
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

        let app = crate::uninstalled_network_test_router(temporary.path().to_path_buf());

        // unpair -> 400 paired_device_not_found, u1 removed
        let (status, body) = post_json(
            app.clone(),
            "/app/network/unpair",
            json!({"fingerprint": client_u1}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "paired_device_not_found");

        let registry: Value =
            serde_json::from_slice(&fs::read(&registry_path).expect("read")).expect("json");
        let devices = registry["devices"].as_array().expect("devices");
        assert_eq!(devices.len(), 2);
        assert!(!devices.iter().any(|d| d["cid"] == client_u1));

        // delete_client -> 404 paired_device_not_found, u2 removed
        let req = Request::delete(format!("/app/network/api/clients/{client_u2}"))
            .body(Body::empty())
            .expect("delete req");
        let resp = app.clone().oneshot(req).await.expect("resp");
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        let resp_body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.expect("bytes"))
                .expect("json");
        assert_eq!(resp_body["reason_code"], "paired_device_not_found");

        let registry: Value =
            serde_json::from_slice(&fs::read(&registry_path).expect("read")).expect("json");
        let devices = registry["devices"].as_array().expect("devices");
        assert_eq!(devices.len(), 1);
        assert!(!devices.iter().any(|d| d["cid"] == client_u2));

        // forget_device -> 404 paired_device_not_found, u3 removed
        let req = Request::post(format!("/app/network/api/devices/{client_u3}/forget"))
            .body(Body::empty())
            .expect("forget req");
        let resp = app.clone().oneshot(req).await.expect("resp");
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        let resp_body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.expect("bytes"))
                .expect("json");
        assert_eq!(resp_body["reason_code"], "paired_device_not_found");

        let registry: Value =
            serde_json::from_slice(&fs::read(&registry_path).expect("read")).expect("json");
        let devices = registry["devices"].as_array().expect("devices");
        assert_eq!(devices.len(), 0);
    }

    #[tokio::test]
    async fn forget_device_refusal_cases_preserve_push_registry() {
        let client_host = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let client_delivered =
            "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let temporary = TempDir::new();
        established_journal(temporary.path());
        write_authorized_clients(
            temporary.path(),
            json!([
                {
                    "fingerprint": client_host,
                    "device_label": "this-machine",
                    "client_label": "this-machine",
                    "paired_at": "2026-08-13T00:00:00Z",
                    "instance_id": "a",
                    "kind": "cert",
                },
                {
                    "fingerprint": client_delivered,
                    "device_label": "delivered-phone",
                    "client_label": "delivered-phone",
                    "paired_at": "2026-08-13T00:00:01Z",
                    "instance_id": "b",
                    "kind": "cert",
                }
            ]),
        );
        fs::write(
            temporary.path().join("link/devices.json"),
            json!({
                client_delivered: {
                    "last_seen_at": "2026-08-13T00:02:00Z",
                    "last_accepted_ingest_at": "2026-08-13T00:02:00Z"
                }
            })
            .to_string(),
        )
        .expect("devices activity");

        let initial_registry = json!({
            "version": 2,
            "devices": [
                {
                    "platform": "ios",
                    "cid": client_host,
                    "device_token": "0000000000000001",
                    "bundle_id": "org.example.app",
                    "environment": "development",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": "2026-08-13T00:00:00Z"
                },
                {
                    "platform": "ios",
                    "cid": client_delivered,
                    "device_token": "0000000000000002",
                    "bundle_id": "org.example.app",
                    "environment": "development",
                    "push_key": "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio",
                    "registered_at": "2026-08-13T00:00:00Z"
                }
            ]
        })
        .to_string();
        let registry_path = temporary.path().join("config/push-registry.json");
        fs::write(&registry_path, &initial_registry).expect("push registry");

        let app = crate::uninstalled_network_test_router(temporary.path().to_path_buf()).layer(
            Extension(crate::network_writes::HostLabelOverride(
                "this-machine".to_owned(),
            )),
        );

        // 1. Refuse this-host -> 409 device_is_this_host
        let req = Request::post(format!("/app/network/api/devices/{client_host}/forget"))
            .body(Body::empty())
            .expect("req");
        let resp = app.clone().oneshot(req).await.expect("resp");
        assert_eq!(resp.status(), StatusCode::CONFLICT);
        let resp_body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.expect("bytes"))
                .expect("json");
        assert_eq!(resp_body["reason_code"], "device_is_this_host");
        assert_eq!(
            fs::read_to_string(&registry_path).expect("read"),
            initial_registry
        );

        // 2. Refuse delivered -> 409 device_has_delivered
        let req = Request::post(format!(
            "/app/network/api/devices/{client_delivered}/forget"
        ))
        .body(Body::empty())
        .expect("req");
        let resp = app.clone().oneshot(req).await.expect("resp");
        assert_eq!(resp.status(), StatusCode::CONFLICT);
        let resp_body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.expect("bytes"))
                .expect("json");
        assert_eq!(resp_body["reason_code"], "device_has_delivered");
        assert_eq!(
            fs::read_to_string(&registry_path).expect("read"),
            initial_registry
        );

        // 3. Refuse empty fingerprint -> 400 missing_required_field
        let req = Request::post("/app/network/api/devices/%20/forget")
            .body(Body::empty())
            .expect("req");
        let resp = app.clone().oneshot(req).await.expect("resp");
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let resp_body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.expect("bytes"))
                .expect("json");
        assert_eq!(resp_body["reason_code"], "missing_required_field");
        assert_eq!(
            fs::read_to_string(&registry_path).expect("read"),
            initial_registry
        );

        // 4. Bad ledger -> 503 authorization_ledger_malformed
        fs::write(temporary.path().join("link/authorized_clients.json"), b"{").expect("bad ledger");
        let req = Request::post(format!(
            "/app/network/api/devices/{client_delivered}/forget"
        ))
        .body(Body::empty())
        .expect("req");
        let resp = app.clone().oneshot(req).await.expect("resp");
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        let resp_body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.expect("bytes"))
                .expect("json");
        assert_eq!(resp_body["reason_code"], "authorization_ledger_malformed");
        assert_eq!(
            fs::read_to_string(&registry_path).expect("read"),
            initial_registry
        );
    }

    fn notice_envelope(notice: Value) -> CallosumEnvelope {
        serde_json::from_value(notice).expect("owner notice is a Callosum envelope")
    }

    #[test]
    fn moved_pairing_records_one_reviewable_event_without_untrusted_control_text() {
        let journal = TempDir::new();
        let now = time::OffsetDateTime::UNIX_EPOCH;
        let event = notice_envelope(moved_notice(&"b".repeat(32), "phone\nforged"));
        let card = crate::owner_notices::handle(journal.path(), "", &event, now).unwrap();
        assert_eq!(card["title"], "pairing moved to a new device");
        assert_eq!(card["action"], "/app/network");
        let body = card["message"].as_str().unwrap();
        assert!(body.contains("review your paired devices") && !body.contains("forged"));
        assert!(crate::owner_notices::handle(journal.path(), "", &event, now).is_none());
        let history = fs::read_to_string(journal.path().join("health/notifications.json")).unwrap();
        assert!(history.contains("pairing moved to a new device"));
    }

    #[test]
    fn a_paired_device_notifies_once_and_a_new_pairing_notifies_again() {
        let journal = TempDir::new();
        let now = time::OffsetDateTime::UNIX_EPOCH;
        let first_occurrence = "a".repeat(32);
        let first = notice_envelope(device_access_notice(&first_occurrence, "phone"));
        let card = crate::owner_notices::handle(journal.path(), "", &first, now)
            .expect("a new device shows once");
        assert_eq!(
            card["key"],
            format!("owner_notice:access:{first_occurrence}")
        );
        assert_eq!(card["action"], "/app/network");
        assert!(card["title"].as_str().expect("title").contains("phone"));
        for words in [&card["title"], &card["message"]] {
            assert!(!words.as_str().expect("words").contains("sha256"));
        }
        let history =
            fs::read_to_string(journal.path().join("health/notifications.json")).expect("history");
        assert!(history.contains(&format!("/app/network?highlight={first_occurrence}")));
        assert!(
            history.contains("\"state\": \"event\"") || history.contains("\"state\":\"event\"")
        );
        assert!(!history.contains("sha256"));
        assert!(
            crate::owner_notices::handle(journal.path(), "", &first, now).is_none(),
            "the same pairing announced again stays quiet"
        );
        let again_occurrence = "b".repeat(32);
        let again = notice_envelope(device_access_notice(&again_occurrence, "phone"));
        assert!(
            crate::owner_notices::handle(journal.path(), "", &again, now).is_some(),
            "a pairing that issued a new certificate is new access"
        );
    }

    #[test]
    fn a_device_name_that_cannot_read_as_a_name_is_left_out() {
        let occurrence = "a".repeat(32);
        let unnamed = device_access_notice(&occurrence, "");
        for label in ["   ", "line\nbreak", &"x".repeat(49)] {
            let notice = device_access_notice(&occurrence, label);
            assert_eq!(notice, unnamed, "{label:?}");
        }
        let named = device_access_notice(&occurrence, &"x".repeat(48));
        assert!(
            named["title"]
                .as_str()
                .expect("title")
                .contains(&"x".repeat(48))
        );
    }

    #[tokio::test]
    async fn device_detail_shell_and_link_redirect_routes_work() {
        let established = TempDir::new();
        established_journal(established.path());
        let app = crate::router(established.path().to_path_buf());

        for path in [
            "/app/network/devices/abcdef0123456789",
            "/app/network/devices/abcdef0123456789/",
        ] {
            let resp = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::OK, "{path}");
        }

        for (path, expected) in [
            (
                "/app/link/devices/abcdef0123456789",
                "/app/network/devices/abcdef0123456789",
            ),
            (
                "/app/link/devices/abcdef0123456789/",
                "/app/network/devices/abcdef0123456789",
            ),
            (
                "/app/link/devices/abcdef0123456789?highlight=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "/app/network/devices/abcdef0123456789?highlight=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ),
        ] {
            let resp = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::PERMANENT_REDIRECT, "{path}");
            assert_eq!(
                resp.headers()
                    .get(axum::http::header::LOCATION)
                    .and_then(|v| v.to_str().ok()),
                Some(expected),
                "{path}"
            );
        }

        // Hostile or control-bearing slugs never 500 or inject into Location.
        for bad in [
            "/app/link/devices/bad%0d%0aSet-Cookie%3A%20x",
            "/app/link/devices/..%2F..%2Finit",
            "/app/link/devices/bad%3Fnext=evil",
            "/app/link/devices/%C3%A9",
        ] {
            let resp = app
                .clone()
                .oneshot(Request::get(bad).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::NOT_FOUND, "{bad}");
        }

        // Unestablished journal gates /app/network/devices/{cid} to setup, never serving shell.
        let unestablished = TempDir::new();
        let gated_app = crate::router(unestablished.path().to_path_buf());
        let resp = gated_app
            .oneshot(
                Request::get("/app/network/devices/abcdef0123456789")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_ne!(resp.status(), StatusCode::OK);
    }
}
