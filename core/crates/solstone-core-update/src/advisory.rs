// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The signed security advisory: which versions are missing a security fix.
//!
//! One small document, signed with the platform release key, names the
//! version of the journal on each desktop OS and of each desktop solstone app
//! that carries the latest security fix. A journal fetches it with a bare GET,
//! verifies it, and compares its own version and each paired app's against it.
//! A floor only ever causes a notice: nothing is refused because of it.
//!
//! An advisory the journal cannot confirm (unreachable, unsigned, expired,
//! older than one it already accepted) flags nothing.

use std::collections::BTreeMap;
use std::path::Path;

pub use minisign::PublicKey;
use serde::{Deserialize, Serialize};

use crate::fetch::{download_bytes, update_origin};

pub const ADVISORY_PATH: &str = "/security/advisory.json";
pub const SIGNATURE_PATH: &str = "/security/advisory.json.minisig";
const ADVISORY_MAX_BYTES: u64 = 64 * 1024;
const SIGNATURE_MAX_BYTES: u64 = 16 * 1024;
const MAX_DIGITS: usize = 20;

/// The only schema this journal reads. A newer schema is unconfirmable here,
/// which flags nothing.
pub const SCHEMA_VERSION: u64 = 1;

/// The signed trusted comment that makes these bytes an advisory, so no other
/// document signed with the same key is read as one.
#[must_use]
pub fn trusted_comment(sequence: u64) -> String {
    format!("solstone security advisory {sequence}")
}

/// One floor: an install below `fixed_in` is missing a security fix that
/// `notes` describes.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Floor {
    pub fixed_in: String,
    pub notes: String,
}

/// A verified advisory.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Advisory {
    pub schema_version: u64,
    pub sequence: u64,
    pub issued_unix: u64,
    pub expires_unix: u64,
    /// Journal floors by OS (`linux`, `macos`, `windows`).
    #[serde(default)]
    pub journal: BTreeMap<String, Floor>,
    /// App floors by the app id a paired device reports.
    #[serde(default)]
    pub clients: BTreeMap<String, Floor>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdvisoryRefusal {
    FetchFailed,
    SignatureInvalid,
    SchemaInvalid,
    Expired,
    /// A lower sequence than an advisory this journal already accepted.
    Replayed,
    PinInvalid,
}

impl AdvisoryRefusal {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::FetchFailed => "fetch-failed",
            Self::SignatureInvalid => "signature-invalid",
            Self::SchemaInvalid => "schema-invalid",
            Self::Expired => "expired",
            Self::Replayed => "replayed",
            Self::PinInvalid => "pin-invalid",
        }
    }
}

/// Verify `document` against `signature` and `key` at `now_unix`, refusing a
/// sequence below `accepted_sequence`.
pub fn verify(
    document: &[u8],
    signature: &[u8],
    key: &PublicKey,
    now_unix: u64,
    accepted_sequence: Option<u64>,
) -> Result<Advisory, AdvisoryRefusal> {
    solstone_core_installed_payload::verify_prehashed_signature_with(
        key,
        document,
        Path::new("advisory.json.minisig"),
        signature,
    )
    .map_err(|_| AdvisoryRefusal::SignatureInvalid)?;
    let advisory = parse(document)?;
    // The trusted comment is covered by the signature: it binds the purpose
    // and the sequence, so another signed document is never an advisory.
    let comment = std::str::from_utf8(signature)
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("trusted comment: "))
        })
        .ok_or(AdvisoryRefusal::SignatureInvalid)?;
    if comment != trusted_comment(advisory.sequence) {
        return Err(AdvisoryRefusal::SignatureInvalid);
    }
    if now_unix >= advisory.expires_unix {
        return Err(AdvisoryRefusal::Expired);
    }
    if accepted_sequence.is_some_and(|accepted| advisory.sequence < accepted) {
        return Err(AdvisoryRefusal::Replayed);
    }
    Ok(advisory)
}

fn parse(document: &[u8]) -> Result<Advisory, AdvisoryRefusal> {
    let advisory: Advisory =
        serde_json::from_slice(document).map_err(|_| AdvisoryRefusal::SchemaInvalid)?;
    let floors_valid = advisory
        .journal
        .values()
        .chain(advisory.clients.values())
        .all(|floor| canonical_version(&floor.fixed_in) && floor.notes.starts_with("https://"));
    if advisory.schema_version != SCHEMA_VERSION
        || advisory.expires_unix <= advisory.issued_unix
        || !floors_valid
    {
        return Err(AdvisoryRefusal::SchemaInvalid);
    }
    Ok(advisory)
}

/// Fetch the advisory and its signature with a bare GET each: no identifier,
/// no version and nothing about the owner is sent.
pub fn fetch() -> Result<(Vec<u8>, Vec<u8>), AdvisoryRefusal> {
    let get = |path: &str, max: u64| {
        let (origin, host) = update_origin();
        download_bytes(&format!("{origin}{path}"), host, max)
            .map_err(|_| AdvisoryRefusal::FetchFailed)
    };
    Ok((
        get(ADVISORY_PATH, ADVISORY_MAX_BYTES)?,
        get(SIGNATURE_PATH, SIGNATURE_MAX_BYTES)?,
    ))
}

/// A security advisory authenticated by both the ML-DSA-65 update offer and
/// the compiled minisign platform release key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedPqAdvisory {
    pub document: Vec<u8>,
    pub signature: Vec<u8>,
    pub advisory: Advisory,
    pub lane: String,
    pub advisory_path: String,
    pub offer_sha256: String,
    pub offer_sequence: u64,
    pub offer_bytes: Vec<u8>,
}

/// Persisted Linux security-advisory record to be re-authenticated against the
/// current trusted `update-auth/` policy, revocation state, watermarks, and
/// `now_unix` before treating it as `confirmed`.
#[derive(Clone, Copy, Debug)]
pub struct CachedPqAdvisoryInput<'a> {
    pub lane: &'a str,
    pub document: &'a [u8],
    pub signature: &'a [u8],
    pub advisory_path: &'a str,
    pub offer_sha256: &'a str,
    pub offer_sequence: u64,
    pub offer_bytes: &'a [u8],
}

/// Fetch and dual-verify the Linux security advisory bound by the active
/// `solstone-linux-tree` ML-DSA-65 offer for `lane`, updating stage-1 trust
/// watermarks (and checking advisory monotonicity against `accepted_sequence`
/// and `update-auth/state.json`).
pub fn fetch_and_verify_pq_for_linux(
    lane: &str,
    data_dir: Option<&Path>,
    key: &PublicKey,
    now_unix: u64,
    accepted_sequence: Option<u64>,
) -> Result<VerifiedPqAdvisory, (&'static str, String)> {
    let get = |path: &str, max: u64| -> Result<Vec<u8>, (&'static str, String)> {
        let (origin, host) = update_origin();
        crate::fetch::download_bytes_checked(&format!("{origin}{path}"), host, max).map_err(|err| {
            match err {
                crate::fetch::FetchError::Offline(msg) => ("fetch-failed", msg),
                crate::fetch::FetchError::HttpStatus(404) => {
                    ("pq-missing", format!("{path} returned HTTP 404"))
                }
                crate::fetch::FetchError::HttpStatus(code) => {
                    ("pq-unavailable", format!("{path} returned HTTP {code}"))
                }
                crate::fetch::FetchError::Invalid(msg) => ("pq-unavailable", msg),
            }
        })
    };
    verify_pq_advisory_from_getter(lane, data_dir, key, now_unix, accepted_sequence, &get)
}

/// Byte fetcher seam used by [`verify_pq_advisory_from_getter`] and tests.
pub type PqAdvisoryGetter<'a> = dyn Fn(&str, u64) -> Result<Vec<u8>, (&'static str, String)> + 'a;

/// Testable implementation of dual-verified Linux advisory admission.
pub fn verify_pq_advisory_from_getter(
    lane: &str,
    data_dir: Option<&Path>,
    key: &PublicKey,
    now_unix: u64,
    accepted_sequence: Option<u64>,
    get: &PqAdvisoryGetter<'_>,
) -> Result<VerifiedPqAdvisory, (&'static str, String)> {
    let pin = crate::auth::active_root_pin().map_err(|e| (e.code, e.detail))?;
    verify_pq_advisory_with_pin(lane, data_dir, &pin, key, now_unix, accepted_sequence, get)
}

const MAX_ADVISORY_POLICY_RACE_RETRIES: usize = 3;

pub fn verify_pq_advisory_with_pin(
    lane: &str,
    data_dir: Option<&Path>,
    pin: &crate::auth::Root,
    key: &PublicKey,
    now_unix: u64,
    accepted_sequence: Option<u64>,
    get: &PqAdvisoryGetter<'_>,
) -> Result<VerifiedPqAdvisory, (&'static str, String)> {
    if !matches!(lane, "release" | "staging" | "dev") {
        return Err(("lane-invalid", format!("invalid lane {lane:?}")));
    }
    let mut last_err = None;
    for _ in 0..MAX_ADVISORY_POLICY_RACE_RETRIES {
        match verify_pq_advisory_once(lane, data_dir, pin, key, now_unix, accepted_sequence, get) {
            Ok(verified) => return Ok(verified),
            Err(err) if err.0 == "policy-stale" => last_err = Some(err),
            Err(err) => return Err(err),
        }
    }
    Err(last_err.unwrap_or_else(|| {
        (
            "policy-stale",
            "persisted policy changed repeatedly before advisory commit".to_owned(),
        )
    }))
}

fn verify_pq_advisory_once(
    lane: &str,
    data_dir: Option<&Path>,
    pin: &crate::auth::Root,
    key: &PublicKey,
    now_unix: u64,
    accepted_sequence: Option<u64>,
    get: &PqAdvisoryGetter<'_>,
) -> Result<VerifiedPqAdvisory, (&'static str, String)> {
    let trust_bytes = get(
        crate::auth::TRUST_BUNDLE_PATH,
        crate::auth::MAX_BUNDLE_BYTES as u64,
    )?;
    let trusted_root = match data_dir {
        Some(dir) => crate::auth::load_trusted_root(dir, pin).map_err(|e| (e.code, e.detail))?,
        None => pin.clone(),
    };
    let (verified_root, policy, policy_bytes) =
        crate::auth::verify_bundle_with_policy_bytes(&trust_bytes, &trusted_root, now_unix)
            .map_err(|e| (e.code, e.detail))?;
    // Persist the authenticated trust bundle BEFORE fetching offer.cose so a
    // missing/unavailable offer during stopped promotion never drops a newer
    // policy revocation or root transition.
    if let Some(dir) = data_dir {
        crate::auth::commit_verified_trust(
            dir,
            pin,
            &trust_bytes,
            &verified_root,
            &policy,
            &policy_bytes,
        )
        .map_err(|e| (e.code, e.detail))?;
    }
    let offer_path = crate::auth::offer_origin_path(lane);
    let offer_bytes = get(&offer_path, crate::auth::MAX_OFFER_BYTES as u64)?;
    let offer = crate::auth::verify_offer(
        &offer_bytes,
        &policy,
        crate::auth::PRODUCT_LINUX_TREE,
        lane,
        now_unix,
    )
    .map_err(|e| (e.code, e.detail))?;
    if lane == "release" && offer.advisories.len() != 1 {
        return Err((
            "advisory-missing",
            "release offer must bind exactly one security advisory".to_owned(),
        ));
    }
    let Some(adv_ref) = offer.advisories.first() else {
        return Err((
            "advisory-missing",
            "active offer does not bind a security advisory".to_owned(),
        ));
    };
    crate::auth::check_advisory_ref_canonical(adv_ref).map_err(|e| (e.code, e.detail))?;
    if let Some(dir) = data_dir {
        crate::auth::check_watermarks_for_target(
            dir,
            pin,
            lane,
            &policy,
            &policy_bytes,
            &offer,
            &offer_bytes,
        )
        .map_err(|e| (e.code, e.detail))?;
        if let Some(state) = crate::auth::read_state(dir, pin).map_err(|e| (e.code, e.detail))?
            && let Some(entry) = state.lane_state(crate::auth::PRODUCT_LINUX_TREE, lane)
            && let Some(prev_seq) = entry.highest_advisory_sequence
        {
            if adv_ref.sequence < prev_seq {
                return Err((
                    "advisory-rollback",
                    "advisory sequence is lower than persisted sequence".to_owned(),
                ));
            }
            if adv_ref.sequence == prev_seq
                && entry.highest_advisory_sha256.as_deref()
                    != Some(crate::auth::hex(&adv_ref.sha256).as_str())
            {
                return Err((
                    "advisory-conflict",
                    "advisory digest conflicts with persisted sequence".to_owned(),
                ));
            }
        }
    }
    if adv_ref.length > ADVISORY_MAX_BYTES {
        return Err((
            "advisory-too-large",
            "bound advisory exceeds maximum size".to_owned(),
        ));
    }
    let document = get(&format!("/{}", adv_ref.path), ADVISORY_MAX_BYTES)?;
    if document.len() as u64 != adv_ref.length || crate::auth::sha256(&document) != adv_ref.sha256 {
        return Err((
            "advisory-mismatch",
            "fetched advisory bytes do not match offer reference".to_owned(),
        ));
    }
    let signature = get(&format!("/{}.minisig", adv_ref.path), SIGNATURE_MAX_BYTES)?;
    let advisory =
        verify(&document, &signature, key, now_unix, accepted_sequence).map_err(|e| {
            (
                e.code(),
                format!("advisory verification failed: {}", e.code()),
            )
        })?;
    if advisory.sequence != adv_ref.sequence {
        return Err((
            "advisory-sequence-mismatch",
            format!(
                "advisory sequence {} does not match offer sequence {}",
                advisory.sequence, adv_ref.sequence
            ),
        ));
    }
    if let Some(dir) = data_dir {
        crate::auth::commit_verified_advisory(
            dir,
            pin,
            lane,
            &policy,
            &policy_bytes,
            &offer_bytes,
            &offer,
            advisory.sequence,
            &document,
        )
        .map_err(|e| (e.code, e.detail))?;
    }
    let offer_sha256 = crate::auth::hex(&crate::auth::sha256(&offer_bytes));
    Ok(VerifiedPqAdvisory {
        document,
        signature,
        advisory,
        lane: lane.to_owned(),
        advisory_path: adv_ref.path.clone(),
        offer_sha256,
        offer_sequence: offer.sequence,
        offer_bytes,
    })
}

/// Re-authenticate a cached Linux security advisory using the active root pin
/// and the persisted `update-auth/` trust bundle and monotone watermarks.
pub fn verify_cached_pq_advisory(
    data_dir: &Path,
    key: &PublicKey,
    now_unix: u64,
    input: &CachedPqAdvisoryInput<'_>,
) -> Result<Advisory, (&'static str, String)> {
    let pin = crate::auth::active_root_pin().map_err(|e| (e.code, e.detail))?;
    verify_cached_pq_advisory_with_pin(data_dir, &pin, key, now_unix, input)
}

/// Testable re-authentication of a cached Linux security advisory against an
/// explicit root pin and `data_dir/update-auth/`. Checks offer digest, offer
/// signature under the current persisted policy (catching leaf revocation and
/// policy/offer expiry), offer sequence and lane watermarks, exact advisory
/// path/length/SHA-256 binding, and the detached minisign signature.
pub fn verify_cached_pq_advisory_with_pin(
    data_dir: &Path,
    pin: &crate::auth::Root,
    key: &PublicKey,
    now_unix: u64,
    input: &CachedPqAdvisoryInput<'_>,
) -> Result<Advisory, (&'static str, String)> {
    if !matches!(input.lane, "release" | "staging" | "dev") {
        return Err(("lane-invalid", format!("invalid lane {:?}", input.lane)));
    }
    if input.offer_bytes.is_empty() || input.offer_bytes.len() > crate::auth::MAX_OFFER_BYTES {
        return Err(("pq-invalid", "cached offer size out of bounds".to_owned()));
    }
    let actual_offer_sha = crate::auth::hex(&crate::auth::sha256(input.offer_bytes));
    if actual_offer_sha != input.offer_sha256 {
        return Err((
            "pq-offer-mismatch",
            "cached offer digest does not match stored provenance".to_owned(),
        ));
    }
    let Some(state) = crate::auth::read_state(data_dir, pin).map_err(|e| (e.code, e.detail))?
    else {
        return Err((
            "pq-missing",
            "no authenticated trust state persisted under update-auth/".to_owned(),
        ));
    };
    if state.policy_generation == 0 || state.policy_sha256.is_empty() {
        return Err((
            "pq-missing",
            "persisted trust state has no authenticated policy".to_owned(),
        ));
    }
    let trust_path = crate::auth::cached_trust_path(data_dir);
    let trust_bytes = crate::auth::profile::read_bounded_regular_file(
        &trust_path,
        crate::auth::MAX_BUNDLE_BYTES,
        "cached trust bundle",
    )
    .map_err(|e| (e.code, e.detail))?;
    let trusted_root = state.trusted_root(pin).map_err(|e| (e.code, e.detail))?;
    let (_verified_root, policy, policy_bytes) =
        crate::auth::verify_bundle_with_policy_bytes(&trust_bytes, &trusted_root, now_unix)
            .map_err(|e| (e.code, e.detail))?;
    if policy.generation < state.policy_generation {
        return Err((
            "policy-rollback",
            "cached trust bundle policy is older than persisted state".to_owned(),
        ));
    }
    if policy.generation == state.policy_generation
        && crate::auth::hex(&crate::auth::sha256(&policy_bytes)) != state.policy_sha256
    {
        return Err((
            "policy-conflict",
            "cached trust bundle policy digest conflicts with persisted state".to_owned(),
        ));
    }

    let offer = crate::auth::verify_offer(
        input.offer_bytes,
        &policy,
        crate::auth::PRODUCT_LINUX_TREE,
        input.lane,
        now_unix,
    )
    .map_err(|e| (e.code, e.detail))?;
    if offer.sequence != input.offer_sequence {
        return Err((
            "pq-offer-mismatch",
            "cached offer sequence does not match stored provenance".to_owned(),
        ));
    }
    if input.lane == "release" && offer.advisories.len() != 1 {
        return Err((
            "advisory-missing",
            "cached release offer must bind a security advisory".to_owned(),
        ));
    }
    let Some(adv_ref) = offer.advisories.first() else {
        return Err((
            "advisory-missing",
            "cached offer does not bind a security advisory".to_owned(),
        ));
    };
    crate::auth::check_advisory_ref_canonical(adv_ref).map_err(|e| (e.code, e.detail))?;
    if adv_ref.path != input.advisory_path {
        return Err((
            "advisory-mismatch",
            "cached advisory path does not match authenticated offer".to_owned(),
        ));
    }
    let doc_sha = crate::auth::sha256(input.document);
    if input.document.len() as u64 != adv_ref.length || doc_sha != adv_ref.sha256 {
        return Err((
            "advisory-mismatch",
            "cached advisory bytes do not match authenticated offer".to_owned(),
        ));
    }
    let advisory = verify(input.document, input.signature, key, now_unix, None)
        .map_err(|e| (e.code(), format!("cached advisory invalid: {}", e.code())))?;
    if advisory.sequence != adv_ref.sequence {
        return Err((
            "advisory-sequence-mismatch",
            "cached advisory sequence does not match authenticated offer".to_owned(),
        ));
    }

    if let Some(entry) = state.lane_state(crate::auth::PRODUCT_LINUX_TREE, input.lane) {
        if offer.sequence == entry.highest_offer_sequence
            && entry.highest_offer_sha256 != actual_offer_sha
        {
            return Err((
                "offer-conflict",
                "cached offer digest conflicts with persisted offer sequence".to_owned(),
            ));
        }
        if offer.sequence < entry.highest_offer_sequence {
            // Confirm the newer persisted lane offer still authorizes this exact
            // advisory document; otherwise treat the cached advisory as unconfirmed.
            let newer_path = crate::auth::cached_offer_path(
                data_dir,
                crate::auth::PRODUCT_LINUX_TREE,
                input.lane,
            );
            let newer_bytes = crate::auth::profile::read_bounded_regular_file(
                &newer_path,
                crate::auth::MAX_OFFER_BYTES,
                "cached lane offer",
            )
            .map_err(|e| (e.code, e.detail))?;
            if crate::auth::hex(&crate::auth::sha256(&newer_bytes)) != entry.highest_offer_sha256 {
                return Err((
                    "offer-superseded",
                    "cached advisory offer was superseded and latest offer cache does not match state"
                        .to_owned(),
                ));
            }
            let newer_offer = crate::auth::verify_offer(
                &newer_bytes,
                &policy,
                crate::auth::PRODUCT_LINUX_TREE,
                input.lane,
                now_unix,
            )
            .map_err(|e| (e.code, e.detail))?;
            let Some(newer_adv) = newer_offer.advisories.first() else {
                return Err((
                    "offer-superseded",
                    "superseded offer's replacement does not bind an advisory".to_owned(),
                ));
            };
            if newer_offer.sequence != entry.highest_offer_sequence
                || newer_adv.path != input.advisory_path
                || newer_adv.sequence != advisory.sequence
                || newer_adv.length != input.document.len() as u64
                || newer_adv.sha256 != doc_sha
            {
                return Err((
                    "offer-superseded",
                    "cached advisory was superseded by a newer offer".to_owned(),
                ));
            }
        }
        if let Some(prev_seq) = entry.highest_advisory_sequence {
            if advisory.sequence < prev_seq {
                return Err((
                    "advisory-rollback",
                    "cached advisory sequence is older than persisted watermark".to_owned(),
                ));
            }
            if advisory.sequence == prev_seq
                && entry.highest_advisory_sha256.as_deref()
                    != Some(crate::auth::hex(&doc_sha).as_str())
            {
                return Err((
                    "advisory-conflict",
                    "cached advisory digest conflicts with persisted watermark".to_owned(),
                ));
            }
        }
    }

    Ok(advisory)
}

/// The compiled platform release key, which signs the advisory.
pub fn platform_key() -> Result<PublicKey, AdvisoryRefusal> {
    crate::fetch::update_platform_key().ok_or(AdvisoryRefusal::PinInvalid)
}

/// Whether `installed` is below `fixed_in`. An installed version this cannot
/// read is not flagged. A device's version may carry a build after the
/// version, as in `2.0.64 (130)`; only the leading version counts.
#[must_use]
pub fn is_below(installed: &str, fixed_in: &str) -> bool {
    match (leading_version(installed), leading_version(fixed_in)) {
        (Some(installed), Some(fixed_in)) => installed < fixed_in,
        _ => false,
    }
}

/// The `X.Y.Z` a reported version starts with, as in `2.0.64` for
/// `2.0.64 (130)`.
#[must_use]
pub fn version_of(text: &str) -> Option<&str> {
    let text = text.trim();
    let text = text.strip_prefix('v').unwrap_or(text);
    let end = text
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(text.len());
    let core = &text[..end];
    canonical_version(core).then_some(core)
}

fn leading_version(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version_of(text)?
        .split('.')
        .map(|part| part.parse::<u64>().ok());
    Some((parts.next()??, parts.next()??, parts.next()??))
}

fn canonical_version(candidate: &str) -> bool {
    let parts: Vec<&str> = candidate.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.len() <= MAX_DIGITS
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && (*part == "0" || !part.starts_with('0'))
        })
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use minisign::KeyPair;
    use serde_json::json;

    use super::*;

    const NOW: u64 = 2_000_000_000;

    fn document(sequence: u64, expires_unix: u64) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "schema_version": 1,
            "sequence": sequence,
            "issued_unix": NOW - 100,
            "expires_unix": expires_unix,
            "journal": {"linux": {"fixed_in": "2.0.66", "notes": "https://solstone.app/notes"}},
            "clients": {"app.solstone.windows": {"fixed_in": "2.0.45", "notes": "https://solstone.app/w"}},
            "added_later": {"ios": "ignored by this journal"},
        }))
        .unwrap()
    }

    fn sign(keys: &KeyPair, bytes: &[u8], comment: &str) -> Vec<u8> {
        minisign::sign(
            Some(&keys.pk),
            &keys.sk,
            Cursor::new(bytes),
            Some(comment),
            Some("signature from the platform key"),
        )
        .unwrap()
        .to_string()
        .into_bytes()
    }

    fn keys() -> KeyPair {
        KeyPair::generate_unencrypted_keypair().unwrap()
    }

    #[test]
    fn a_signed_current_advisory_verifies_and_reads_its_floors() {
        let keys = keys();
        let bytes = document(7, NOW + 100);
        let signature = sign(&keys, &bytes, &trusted_comment(7));
        let advisory = verify(&bytes, &signature, &keys.pk, NOW, Some(7)).unwrap();
        assert_eq!(advisory.sequence, 7);
        assert_eq!(advisory.journal["linux"].fixed_in, "2.0.66");
        assert_eq!(advisory.clients["app.solstone.windows"].fixed_in, "2.0.45");
    }

    #[test]
    fn an_unsigned_expired_replayed_or_repurposed_advisory_is_refused() {
        let keys = keys();
        let bytes = document(7, NOW + 100);
        let good = sign(&keys, &bytes, &trusted_comment(7));
        let other = self::keys();
        let refused = |signature: &[u8], now: u64, accepted: Option<u64>| {
            verify(&bytes, signature, &keys.pk, now, accepted).unwrap_err()
        };
        use AdvisoryRefusal::{Expired, Replayed, SignatureInvalid};
        assert_eq!(
            refused(&sign(&other, &bytes, &trusted_comment(7)), NOW, None),
            SignatureInvalid
        );
        assert_eq!(refused(b"not a signature", NOW, None), SignatureInvalid);
        // The release catalogue's signature, or any other, is not an advisory's.
        let catalogue = sign(&keys, &bytes, "solstone platform release manifest");
        assert_eq!(refused(&catalogue, NOW, None), SignatureInvalid);
        assert_eq!(
            refused(&sign(&keys, &bytes, &trusted_comment(8)), NOW, None),
            SignatureInvalid
        );
        assert_eq!(refused(&good, NOW + 100, None), Expired);
        assert_eq!(refused(&good, NOW, Some(8)), Replayed);
        let mut tampered = bytes;
        let at = tampered.windows(6).position(|w| w == b"2.0.66").unwrap();
        tampered[at + 5] = b'5';
        assert_eq!(
            verify(&tampered, &good, &keys.pk, NOW, None),
            Err(AdvisoryRefusal::SignatureInvalid)
        );
    }

    #[test]
    fn a_malformed_floor_or_another_schema_is_refused() {
        let keys = keys();
        for bad in [
            json!({"schema_version": 2, "sequence": 1, "issued_unix": 1, "expires_unix": NOW + 1}),
            json!({"schema_version": 1, "sequence": 1, "issued_unix": 1, "expires_unix": NOW + 1,
                   "journal": {"linux": {"fixed_in": "2.0", "notes": "https://x"}}}),
            json!({"schema_version": 1, "sequence": 1, "issued_unix": 1, "expires_unix": NOW + 1,
                   "clients": {"a": {"fixed_in": "2.0.1", "notes": "http://x"}}}),
        ] {
            let bytes = serde_json::to_vec(&bad).unwrap();
            let signature = sign(&keys, &bytes, &trusted_comment(1));
            assert_eq!(
                verify(&bytes, &signature, &keys.pk, NOW, None),
                Err(AdvisoryRefusal::SchemaInvalid)
            );
        }
    }

    #[test]
    fn a_version_below_its_floor_is_flagged_and_an_unreadable_one_is_not() {
        assert!(is_below("2.0.65", "2.0.66"));
        assert!(is_below("2.0.9", "2.0.10"));
        assert!(is_below("2.0.63 (144)", "2.0.64"));
        assert!(is_below("v1.9.99", "2.0.0"));
        assert!(!is_below("2.0.66", "2.0.66"));
        assert!(!is_below("2.0.64 (145)", "2.0.64"));
        assert!(!is_below("2.1.0", "2.0.66"));
        assert!(!is_below("unknown", "2.0.66"));
        assert!(!is_below("", "2.0.66"));
        assert!(!is_below("2.0", "2.0.66"));
    }

    #[test]
    fn pq_advisory_commits_trust_before_missing_offer_and_revalidates_cached_revocation() {
        use crate::auth::profile::{
            AdvisoryRef, Bundle, Offer, PRODUCT_LINUX_TREE, Policy, PolicySigner, Release, Root,
            Scope, SigningKey, TRUST_BUNDLE_PATH, TYP_POLICY, Target, offer_origin_path, sha256,
            sign_offer, sign1,
        };
        let keys = keys();
        let dir = tempfile::tempdir().unwrap();
        let root_sk = SigningKey::from_label("adv-test-root");
        let leaf1_sk = SigningKey::from_label("adv-test-leaf1");
        let leaf2_sk = SigningKey::from_label("adv-test-leaf2");
        let pin = Root::new(1, root_sk.public_key.clone()).unwrap();
        let scope = vec![Scope {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lanes: vec!["release".to_owned()],
            arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
        }];
        let mk_bundle = |generation: u64, revoke_leaf1: bool| -> Vec<u8> {
            let signers = if revoke_leaf1 {
                vec![PolicySigner {
                    kid: leaf2_sk.kid,
                    public_key: leaf2_sk.public_key.clone(),
                    role: "release".to_owned(),
                    scopes: scope.clone(),
                }]
            } else {
                vec![PolicySigner {
                    kid: leaf1_sk.kid,
                    public_key: leaf1_sk.public_key.clone(),
                    role: "release".to_owned(),
                    scopes: scope.clone(),
                }]
            };
            let revoked = if revoke_leaf1 {
                vec![leaf1_sk.kid]
            } else {
                vec![]
            };
            let pol = Policy {
                root_generation: 1,
                root_kid: root_sk.kid,
                generation,
                issued: NOW - 60,
                expires: NOW + 30 * 86_400,
                signers,
                revoked,
            };
            Bundle {
                transitions: vec![],
                policy: sign1(&root_sk, TYP_POLICY, &pol.to_payload()).unwrap(),
            }
            .encode()
        };

        let doc = document(5, NOW + 10 * 86_400);
        let sig = sign(&keys, &doc, &trusted_comment(5));
        let doc_sha = sha256(&doc);
        let adv_path = format!("security/advisories/{}.json", crate::auth::hex(&doc_sha));
        let offer = Offer {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lane: "release".to_owned(),
            policy_generation: 1,
            sequence: 10,
            issued: NOW - 30,
            expires: NOW + 7 * 86_400,
            release: Release::new([2, 0, 101], 1),
            targets: vec![Target {
                path: "solstone/release/2.0.101-r1/platform.json".to_owned(),
                kind: "catalogue".to_owned(),
                arch: "any".to_owned(),
                length: 2,
                sha256: sha256(b"{}"),
            }],
            advisories: vec![AdvisoryRef {
                path: adv_path.clone(),
                sequence: 5,
                length: doc.len() as u64,
                sha256: doc_sha,
            }],
        };
        let offer_bytes = sign_offer(&leaf1_sk, &offer).unwrap();

        let b1 = mk_bundle(1, false);
        let offer_url = offer_origin_path("release");
        let get_ok = |path: &str, _max: u64| -> Result<Vec<u8>, (&'static str, String)> {
            if path == TRUST_BUNDLE_PATH {
                Ok(b1.clone())
            } else if path == offer_url {
                Ok(offer_bytes.clone())
            } else if path == format!("/{adv_path}") {
                Ok(doc.clone())
            } else if path == format!("/{adv_path}.minisig") {
                Ok(sig.clone())
            } else {
                Err(("pq-missing", format!("missing {path}")))
            }
        };
        let verified = verify_pq_advisory_with_pin(
            "release",
            Some(dir.path()),
            &pin,
            &keys.pk,
            NOW,
            None,
            &get_ok,
        )
        .unwrap();
        let cached_input = CachedPqAdvisoryInput {
            lane: &verified.lane,
            document: &verified.document,
            signature: &verified.signature,
            advisory_path: &verified.advisory_path,
            offer_sha256: &verified.offer_sha256,
            offer_sequence: verified.offer_sequence,
            offer_bytes: &verified.offer_bytes,
        };
        // Valid cached advisory verifies while gen-1 trust is current and offer is unexpired.
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &cached_input)
                .unwrap()
                .sequence,
            5
        );
        // Expired offer (even before advisory's own expires_unix at +10d) fails closed.
        assert_eq!(
            verify_cached_pq_advisory_with_pin(
                dir.path(),
                &pin,
                &keys.pk,
                NOW + 8 * 86_400,
                &cached_input
            )
            .unwrap_err()
            .0,
            "offer-expired"
        );
        // Forged offer digest fails closed.
        let bad_sha = "0".repeat(64);
        let mut forged = cached_input;
        forged.offer_sha256 = &bad_sha;
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &forged)
                .unwrap_err()
                .0,
            "pq-offer-mismatch"
        );
        // Wrong sequence fails closed.
        let mut wrong_seq = cached_input;
        wrong_seq.offer_sequence = 99;
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &wrong_seq)
                .unwrap_err()
                .0,
            "pq-offer-mismatch"
        );

        // Stopped promotion: gen-2 trust revoking leaf1 arrives while offer.cose is 404.
        let b2 = mk_bundle(2, true);
        let get_missing_offer =
            |path: &str, _max: u64| -> Result<Vec<u8>, (&'static str, String)> {
                if path == TRUST_BUNDLE_PATH {
                    Ok(b2.clone())
                } else {
                    Err(("pq-missing", format!("{path} returned HTTP 404")))
                }
            };
        assert_eq!(
            verify_pq_advisory_with_pin(
                "release",
                Some(dir.path()),
                &pin,
                &keys.pk,
                NOW,
                Some(5),
                &get_missing_offer,
            )
            .unwrap_err()
            .0,
            "pq-missing"
        );
        // Restart: gen-2 revocation persisted despite missing offer.
        assert_eq!(
            crate::auth::read_state(dir.path(), &pin)
                .unwrap()
                .unwrap()
                .policy_generation,
            2
        );
        // Cached advisory signed by revoked leaf1 is now unconfirmed!
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &cached_input)
                .unwrap_err()
                .0,
            "signer-revoked"
        );
    }

    #[test]
    fn pq_advisory_retries_on_concurrent_policy_advance_and_rejects_or_rotates() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        use crate::auth::profile::{
            AdvisoryRef, Bundle, Offer, PRODUCT_LINUX_TREE, Policy, PolicySigner, Release, Root,
            Scope, SigningKey, TYP_POLICY, Target, hex, offer_origin_path, sha256, sign_offer,
            sign1, verify_bundle_with_policy_bytes,
        };
        let keys = KeyPair::generate_unencrypted_keypair().unwrap();
        let root_sk = SigningKey::from_label("adv-race-root");
        let leaf1_sk = SigningKey::from_label("adv-race-leaf1");
        let leaf2_sk = SigningKey::from_label("adv-race-leaf2");
        let pin = Root::new(1, root_sk.public_key.clone()).unwrap();

        let mk_bundle = |generation: u64, revoke_leaf1: bool| -> Vec<u8> {
            let mut signers = vec![PolicySigner {
                kid: leaf2_sk.kid,
                public_key: leaf2_sk.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }];
            let mut revoked = Vec::new();
            if revoke_leaf1 {
                revoked.push(leaf1_sk.kid);
            } else {
                signers.push(PolicySigner {
                    kid: leaf1_sk.kid,
                    public_key: leaf1_sk.public_key.clone(),
                    role: "release".to_owned(),
                    scopes: vec![Scope {
                        product: PRODUCT_LINUX_TREE.to_owned(),
                        lanes: vec!["release".to_owned()],
                        arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                    }],
                });
            }
            signers.sort_by_key(|s| s.kid);
            let pol = Policy {
                root_generation: 1,
                root_kid: root_sk.kid,
                generation,
                issued: NOW - 60,
                expires: NOW + 30 * 86_400,
                signers,
                revoked,
            };
            Bundle {
                policy: sign1(&root_sk, TYP_POLICY, &pol.to_payload()).unwrap(),
                transitions: vec![],
            }
            .encode()
        };

        let doc = document(5, NOW + 10 * 86_400);
        let sig = sign(&keys, &doc, &trusted_comment(5));
        let doc_sha = sha256(&doc);
        let adv_path = format!("security/advisories/{}.json", hex(&doc_sha));
        let mk_offer = |sk: &SigningKey, pgen: u64, seq: u64| {
            sign_offer(
                sk,
                &Offer {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lane: "release".to_owned(),
                    policy_generation: pgen,
                    sequence: seq,
                    issued: NOW - 30,
                    expires: NOW + 7 * 86_400,
                    release: Release::new([2, 0, 101], 1),
                    targets: vec![Target {
                        path: "solstone/release/2.0.101-r1/platform.json".to_owned(),
                        kind: "catalogue".to_owned(),
                        arch: "any".to_owned(),
                        length: 2,
                        sha256: sha256(b"{}"),
                    }],
                    advisories: vec![AdvisoryRef {
                        path: adv_path.clone(),
                        sequence: 5,
                        length: doc.len() as u64,
                        sha256: doc_sha,
                    }],
                },
            )
            .unwrap()
        };
        let b1 = mk_bundle(1, false);
        let b2 = mk_bundle(2, true);
        let (vr2, vp2, vp2_bytes) = verify_bundle_with_policy_bytes(&b2, &pin, NOW).unwrap();
        let o1 = mk_offer(&leaf1_sk, 1, 10);
        let o2 = mk_offer(&leaf2_sk, 2, 11);
        let offer_url = offer_origin_path("release");

        // Case 1: concurrent gen-2 revocation committed mid-fetch; retry rejects revoked leaf1.
        let dir_rev = tempfile::tempdir().unwrap();
        let switched_rev = AtomicUsize::new(0);
        let get_rev = |path: &str, _max: u64| -> Result<Vec<u8>, (&'static str, String)> {
            if path == crate::auth::TRUST_BUNDLE_PATH {
                Ok(if switched_rev.load(Ordering::SeqCst) > 0 {
                    b2.clone()
                } else {
                    b1.clone()
                })
            } else if path == offer_url {
                Ok(o1.clone())
            } else if path == format!("/{adv_path}") {
                if switched_rev
                    .compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
                {
                    crate::auth::commit_verified_trust(
                        dir_rev.path(),
                        &pin,
                        &b2,
                        &vr2,
                        &vp2,
                        &vp2_bytes,
                    )
                    .unwrap();
                }
                Ok(doc.clone())
            } else if path == format!("/{adv_path}.minisig") {
                Ok(sig.clone())
            } else {
                Err(("pq-missing", format!("missing {path}")))
            }
        };
        assert_eq!(
            verify_pq_advisory_with_pin(
                "release",
                Some(dir_rev.path()),
                &pin,
                &keys.pk,
                NOW,
                None,
                &get_rev,
            )
            .unwrap_err()
            .0,
            "signer-revoked"
        );
        let st_rev = crate::auth::read_state(dir_rev.path(), &pin)
            .unwrap()
            .unwrap();
        assert_eq!(st_rev.policy_generation, 2);
        assert!(st_rev.lane_state(PRODUCT_LINUX_TREE, "release").is_none());

        // Case 2: concurrent gen-2 rotation; retry accepts leaf2 offer and commits watermarks.
        let dir_ok = tempfile::tempdir().unwrap();
        let switched_ok = AtomicUsize::new(0);
        let get_ok = |path: &str, _max: u64| -> Result<Vec<u8>, (&'static str, String)> {
            if path == crate::auth::TRUST_BUNDLE_PATH {
                Ok(if switched_ok.load(Ordering::SeqCst) > 0 {
                    b2.clone()
                } else {
                    b1.clone()
                })
            } else if path == offer_url {
                Ok(if switched_ok.load(Ordering::SeqCst) > 0 {
                    o2.clone()
                } else {
                    o1.clone()
                })
            } else if path == format!("/{adv_path}") {
                if switched_ok
                    .compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
                {
                    crate::auth::commit_verified_trust(
                        dir_ok.path(),
                        &pin,
                        &b2,
                        &vr2,
                        &vp2,
                        &vp2_bytes,
                    )
                    .unwrap();
                }
                Ok(doc.clone())
            } else if path == format!("/{adv_path}.minisig") {
                Ok(sig.clone())
            } else {
                Err(("pq-missing", format!("missing {path}")))
            }
        };
        let verified = verify_pq_advisory_with_pin(
            "release",
            Some(dir_ok.path()),
            &pin,
            &keys.pk,
            NOW,
            None,
            &get_ok,
        )
        .unwrap();
        assert_eq!(verified.offer_sequence, 11);
        let st_ok = crate::auth::read_state(dir_ok.path(), &pin)
            .unwrap()
            .unwrap();
        assert_eq!(st_ok.policy_generation, 2);
        let ls_ok = st_ok.lane_state(PRODUCT_LINUX_TREE, "release").unwrap();
        assert_eq!(ls_ok.highest_offer_sequence, 11);
        assert_eq!(ls_ok.highest_advisory_sequence, Some(5));
        assert!(ls_ok.accepted_release.is_none());
    }
}
