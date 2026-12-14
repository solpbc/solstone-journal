// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-carrier legacy state is prepared only for an absent ALPN.

use super::*;

pub(super) async fn legacy_config(
    config: &DoorConnectionConfig,
    slot: &Arc<preauth::Slot>,
    relay: Option<RelayAdmissionClaim>,
    carrier_peer: &str,
    identity: IdentityCell,
    pairing: &mut Option<PairingAdmission>,
) -> Option<HomeConfig> {
    #[cfg(debug_assertions)]
    config
        .handshake_authorization_read_ticks
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    *pairing = match relay {
        // Even a stale bridge must remain relay-typed. Its exact nonce
        // is checked again by the route. Never inherit a direct window.
        Some(RelayAdmissionClaim::Current(identity) | RelayAdmissionClaim::Stale(identity)) => {
            Some(PairingAdmission::Relay(identity))
        }
        None => {
            let root = config.journal_root.clone();
            slot.blocking(move || {
                direct_pairing_window_open(&NonceStore::new(&root), unix_seconds())
            })
            .await
            .ok()?
            .then_some(PairingAdmission::Direct)
        }
    };
    let path = config.authorized_clients_path.clone();
    let now = tokio::time::Instant::now();
    if now >= slot.end {
        return None;
    }
    let authorization = match slot
        .read(async { slot.blocking(move || read_authorized_clients(&path)).await })
        .await
    {
        Some(Ok(posture)) => DeviceDoorAuthorization::from(posture),
        None => {
            log::warn!("paired-device handshake authorization read timed out");
            DeviceDoorAuthorization::from(AuthorizedClientsRead::Unreadable)
        }
        Some(Err(error)) => {
            log::warn!("paired-device handshake authorization read task failed: {error}");
            DeviceDoorAuthorization::from(AuthorizedClientsRead::Unreadable)
        }
    };
    let device_verifier = Arc::new(DeviceDoorVerifier::new(
        config.verifier.clone(),
        authorization,
    ));
    if tokio::time::Instant::now() >= slot.end {
        return None;
    }
    let (certificate_chain, private_key) = match tokio::time::timeout_at(
        slot.end,
        dual::server_identity_for_admission(slot, config.server_identity.clone(), unix_seconds()),
    )
    .await
    {
        Ok(Ok(material)) => material,
        Err(_) => return None,
        Ok(Err(error)) => {
            log::warn!(
                "paired-device carrier certificate unavailable peer={carrier_peer}: {error}"
            );
            return None;
        }
    };
    let home_config = HomeConfig {
        certificate_chain,
        private_key,
        client_cert_verifier: Arc::new(DoorIdentityVerifier::new(
            device_verifier,
            identity,
            pairing.is_some(),
        )),
        // The seventeenth peer-opened stream (wire id 33) is refused with
        // `refuse(StreamLimit)` rather than tearing down the carrier. Per
        // carrier: 16 x 1 MiB inbound + 16 x
        // MAX_STAGED_WRITE_BYTES_PER_STREAM + the 16,777,223-byte decoder
        // ceiling on a growing Vec = 50,331,655 bytes, about 48 MiB. The
        // cert-less pairing population is separately capped at four carriers
        // (201,326,620 bytes); linked-device carriers remain independent, so N
        // saturated authorized carriers retain N x 50,331,655 bytes.
        mux_limits: MuxLimits {
            max_concurrent_streams: MAX_CONCURRENT_STREAMS,
            decoder_buffer_bytes: DEFAULT_DECODER_BUFFER_BYTES,
        },
    };

    Some(home_config)
}

pub(super) struct PairingLease(pub Arc<PairingCarrierRegistry>, pub u64);

impl Drop for PairingLease {
    fn drop(&mut self) {
        self.0.release(self.1);
    }
}
