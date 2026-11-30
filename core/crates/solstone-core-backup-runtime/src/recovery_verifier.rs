// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_backup::{Destination, HostedBinding, parse_recovery_key};
use solstone_core_journal_io::JournalRoot;

use crate::BackupServices;
use crate::hosted_runtime::hosted_credentials_request;

/// Publish the public proof key for the paper key that actually unlocks this
/// repository. The key object is opaque and allows Services to detect a later
/// rotation performed by a previously released journal.
pub fn register_if_available(
    root: &JournalRoot,
    services: &BackupServices<'_>,
    binding: &HostedBinding,
    destination: &Destination,
    recovery: &str,
    expected_origin: &str,
) {
    if let Err(reason) = register(
        root,
        services,
        binding,
        destination,
        recovery,
        expected_origin,
    ) {
        log::warn!("backup recovery proof registration deferred: {reason}");
    }
}
fn register(
    root: &JournalRoot,
    services: &BackupServices<'_>,
    binding: &HostedBinding,
    destination: &Destination,
    recovery: &str,
    expected_origin: &str,
) -> Result<(), &'static str> {
    if binding.broker_endpoint.trim_end_matches('/') != expected_origin.trim_end_matches('/')
        || !expected_origin.starts_with("https://")
        || binding.is_restore_grant()
    {
        return Err("restore_source_mismatch");
    }
    let canonical = parse_recovery_key(recovery).map_err(|_| "invalid_key")?;
    let key_object = crate::repo::capture_rotation_key_id(
        services.runner,
        destination,
        &canonical,
        services
            .restic_invocation()
            .map_err(|_| "restic_unavailable")?,
        Some(Duration::from_secs(60)),
    )
    .map_err(|_| "restore_failed")?;
    if key_object.len() != 64
        || !key_object
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("restore_failed");
    }
    let verifier = public_verifier(&canonical, &binding.account_id, &binding.instance_id)?;
    let post = |body: Value| -> Result<Value, &'static str> {
        let mut request = hosted_credentials_request(binding, "", services.version);
        request.body = serde_json::to_vec(&body).map_err(|_| "broker_error")?;
        let response = services
            .http
            .execute(&request)
            .map_err(|_| "broker_unreachable")?;
        if response.status != 200 {
            return Err("broker_error");
        }
        serde_json::from_slice(&response.body).map_err(|_| "broker_error")
    };
    let state = post(json!({"scope":"verifier-state"}))?;
    let revision = state
        .get("revision")
        .filter(|v| v.is_null() || v.as_str().is_some_and(|s| s.len() == 36))
        .ok_or("broker_error")?;
    if state["verifier"].as_str() == Some(&verifier)
        && state["key_object"].as_str() == Some(&key_object)
    {
        return Ok(());
    }
    root.revalidate_canonical_binding()
        .map_err(|_| "destination_admission_failed")?;
    #[cfg(unix)]
    let identity = solstone_core_sol_link::committed::load_committed_identity_bound(root);
    #[cfg(not(unix))]
    let identity =
        solstone_core_sol_link::committed::load_committed_identity(root.canonical_path());
    let identity = identity.map_err(|_| "restore_source_mismatch")?;
    if identity.instance_id() != binding.instance_id {
        return Err("restore_source_mismatch");
    }
    let writer = format!("{:x}", Sha256::digest(binding.broker_token.as_bytes()));
    let message = serde_json::to_vec(&json!([
        binding.account_id,
        binding.instance_id,
        writer,
        revision,
        verifier,
        key_object
    ]))
    .map_err(|_| "broker_error")?;
    let nonce = format!("spb-verifier-v1/{:x}", Sha256::digest(message));
    let signed = solstone_core_sol_link::home_reach::sign_service_enable_assertion(
        &identity,
        "spb",
        &nonce,
        services.clock.now_unix(),
    )
    .map_err(|_| "restore_failed")?;
    root.revalidate_canonical_binding()
        .map_err(|_| "destination_admission_failed")?;
    let updated = post(
        json!({"scope":"verifier-set","revision":revision,"verifier":verifier,"key_object":key_object,
      "assertion":signed.compact,"ca_pubkey":signed.ca_pubkey_pem}),
    )?;
    if updated["verifier"].as_str() != Some(&verifier) {
        return Err("broker_error");
    }
    Ok(())
}

fn public_verifier(canonical: &str, account: &str, instance: &str) -> Result<String, &'static str> {
    let mut seed = zeroize::Zeroizing::new([0u8; 32]);
    let kdf = hkdf::Hkdf::<Sha256>::new(
        Some(b"solstone/spb/recovery-proof/v1"),
        canonical.as_bytes(),
    );
    let info = serde_json::to_vec(&["Ed25519 signing seed", account, instance])
        .map_err(|_| "invalid_key")?;
    kdf.expand(&info, &mut *seed).map_err(|_| "invalid_key")?;
    let key = Ed25519KeyPair::from_seed_unchecked(&*seed).map_err(|_| "invalid_key")?;
    Ok(URL_SAFE_NO_PAD.encode(key.public_key().as_ref()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn paper_key_matches_the_browser_proof_vector() {
        let paper = "0123456789ABCDEFGHJKMNPQRSTVWXYZ".repeat(2);
        assert_eq!(
            super::public_verifier(&paper, "test-account", "test-journal").unwrap(),
            "tmny16pJpgB6OZG3sg_ahGRmPm72RokbOI22Ro-_3J4"
        );
    }
}
