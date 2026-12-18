// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::door::DoorLifecycle;
use solstone_core_sol_link::{
    committed::load_committed_identity,
    pairing::addresses::{configured_home_candidates, resolve_pair_link_candidates},
};
use spl_core::pairlink::v2::{Route, parse};

pub(super) fn status(door: &DoorLifecycle, id: &str, close: bool) -> Response {
    let current = door.invitation_status(id, close);
    let cid = current.as_ref().and_then(|(_, cid)| cid.as_deref());
    // A successful exchange stages a certificate. Only approval on the other
    // device publishes it in the ordinary authorization ledger.
    let device = cid.and_then(|cid| paired_device_summary(door.journal_root(), cid));
    Json(json!({
        "present": current.is_some(),
        "pending": cid.is_some() && device.is_none(),
        "used": device.is_some(),
        "device": device
    }))
    .into_response()
}

pub(super) async fn open(
    door: &DoorLifecycle,
    request: &MintRequest,
    relay: bool,
) -> Result<Value, PairingError> {
    let identity = load_committed_identity(door.journal_root())
        .map_err(PairingError::CommittedIdentityUnavailable)?;
    let jid = identity.instance_id().to_owned();
    let mark = tokio::task::spawn_blocking(move || {
        solstone_core_sol_link::mark::mark_from_jid(&jid).map(|mark| mark.to_render_spec())
    })
    .await
    .ok()
    .and_then(Result::ok)
    .ok_or(PairingError::OperationNoLongerAvailable)?;
    let direct = if relay {
        None
    } else {
        let snapshot = snapshot_from_sources(&SystemInterfaceSource, &SystemRouteIpv4Source);
        let candidates = if let Some(home) = request.configured_home.address {
            let snapshot = snapshot.unwrap_or_default();
            configured_home_candidates(home, &snapshot.endpoints, snapshot.route_ipv4)
        } else {
            let snapshot = snapshot.map_err(PairingError::Address)?;
            resolve_pair_link_candidates(&snapshot.endpoints, snapshot.route_ipv4)
        };
        if candidates.is_empty() {
            return Err(PairingError::PairingRequestInvalid(
                PairingRequestRefusal::NoLocalAddress,
            ));
        }
        Some(candidates)
    };
    let fragment = door.invitation(direct).await.ok_or(if relay {
        PairingError::RelayPairingUnavailable
    } else {
        PairingError::OperationNoLongerAvailable
    })?;
    let link = parse(fragment.expose()).ok_or(PairingError::OperationNoLongerAvailable)?;
    let id = format!("{:032x}", u128::from_be_bytes(link.window()));
    let Some((seconds, None)) = door.invitation_status(&id, false) else {
        return Err(PairingError::OperationNoLongerAvailable);
    };
    if seconds == 0 || !door.invitation_identity_matches(identity.instance_id()) {
        door.invitation_status(&id, true);
        return Err(PairingError::OperationNoLongerAvailable);
    }
    let addresses = match link.route() {
        Route::Direct { addresses, port } => addresses
            .iter()
            .map(|ip| format!("{ip}:{port}"))
            .collect::<Vec<_>>(),
        Route::Relay(_) => Vec::new(),
    };
    Ok(json!({
        "window": id,
        "mark": mark,
        "pair_link": format!("https://go.solstone.app/p#{}", fragment.expose()),
        "expires_in": seconds,
        "ca_fingerprint": spl_core::ca::sha256_hex(identity.certificate_der()),
        "home_address_is_public": !relay && request.configured_home.address.is_some_and(is_public_ipv4),
        "relay": relay,
        "link_addresses": addresses
    }))
}
