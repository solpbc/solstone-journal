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
const ADVISORY_MAX_BYTES: u64 = crate::auth::MAX_ADVISORY_BYTES as u64;
const SIGNATURE_MAX_BYTES: u64 = crate::auth::MAX_ADVISORY_SIG_BYTES as u64;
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

/// The advisory record kept inside a journal so a restart or an offline day
/// still knows the last verified floors until the advisory expires.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct StoredAdvisoryRecord {
    pub document: String,
    pub signature: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pq_verified: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lane: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advisory_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer_sequence: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer_hex: Option<String>,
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
    let offer = crate::auth::verify_linux_tree_offer(&offer_bytes, &policy, lane, now_unix)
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
            crate::auth::VerifiedAdvisoryCommit {
                sequence: advisory.sequence,
                document: &document,
                signature: &signature,
            },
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

/// Re-authenticate the lane's cached Linux security advisory under
/// `<data_dir>/update-auth/cache/` using the active root pin and persisted
/// policy, revocation state, and monotone watermarks.
pub fn verify_cached_lane_pq_advisory(
    data_dir: &Path,
    lane: &str,
    key: &PublicKey,
    now_unix: u64,
) -> Result<VerifiedPqAdvisory, (&'static str, String)> {
    let pin = crate::auth::active_root_pin().map_err(|e| (e.code, e.detail))?;
    verify_cached_lane_pq_advisory_with_pin(data_dir, lane, &pin, key, now_unix)
}

/// Testable re-authentication of the lane's cached Linux security advisory read
/// alongside `state.json`, `cache/trust.cbor`, and `offer.cose` under one
/// shared `update-auth.lock`.
pub fn verify_cached_lane_pq_advisory_with_pin(
    data_dir: &Path,
    lane: &str,
    pin: &crate::auth::Root,
    key: &PublicKey,
    now_unix: u64,
) -> Result<VerifiedPqAdvisory, (&'static str, String)> {
    if !matches!(lane, "release" | "staging" | "dev") {
        return Err(("lane-invalid", format!("invalid lane {lane:?}")));
    }
    let snap = crate::auth::load_cached_lane_snapshot(
        data_dir,
        pin,
        crate::auth::PRODUCT_LINUX_TREE,
        lane,
        now_unix,
    )
    .map_err(|e| (e.code, e.detail))?;
    verify_cached_lane_snapshot(&snap, lane, key, now_unix)
}

/// Resolve the active cached Linux security advisory using the active root pin:
/// prefers the authenticated lane cache under `<data_dir>/update-auth/cache/`,
/// falling back to `fallback_stored_json` (`StoredAdvisoryRecord`) **only** when
/// the lane cache returns `pq-missing` (for example before the lane cache files
/// have been written). Any cryptographic, revocation, expiry, rollback,
/// conflict, size, or symlink refusal fails closed without falling back.
pub fn resolve_cached_pq_advisory(
    data_dir: &Path,
    lane: &str,
    key: &PublicKey,
    now_unix: u64,
    fallback_stored_json: Option<&[u8]>,
) -> Result<Advisory, (&'static str, String)> {
    let pin = crate::auth::active_root_pin().map_err(|e| (e.code, e.detail))?;
    resolve_cached_pq_advisory_with_pin(data_dir, lane, &pin, key, now_unix, fallback_stored_json)
}

/// Testable lane-cache-first resolution of a Linux security advisory under a
/// single shared `update-auth.lock` snapshot.
pub fn resolve_cached_pq_advisory_with_pin(
    data_dir: &Path,
    lane: &str,
    pin: &crate::auth::Root,
    key: &PublicKey,
    now_unix: u64,
    fallback_stored_json: Option<&[u8]>,
) -> Result<Advisory, (&'static str, String)> {
    if !matches!(lane, "release" | "staging" | "dev") {
        return Err(("lane-invalid", format!("invalid lane {lane:?}")));
    }
    let snap = crate::auth::load_cached_lane_snapshot(
        data_dir,
        pin,
        crate::auth::PRODUCT_LINUX_TREE,
        lane,
        now_unix,
    )
    .map_err(|e| (e.code, e.detail))?;
    match verify_cached_lane_snapshot(&snap, lane, key, now_unix) {
        Ok(verified) => Ok(verified.advisory),
        Err(("pq-missing", missing_detail)) => {
            let Some(raw) = fallback_stored_json else {
                return Err(("pq-missing", missing_detail));
            };
            let Ok(stored) = serde_json::from_slice::<StoredAdvisoryRecord>(raw) else {
                return Err(("pq-missing", missing_detail));
            };
            if !stored.pq_verified {
                return Err(("pq-missing", missing_detail));
            }
            let Some(stored_lane) = stored.lane.as_deref().filter(|l| *l == lane) else {
                return Err(("pq-missing", missing_detail));
            };
            let (Some(advisory_path), Some(offer_sha256), Some(offer_sequence), Some(offer_bytes)) = (
                stored.advisory_path.as_deref(),
                stored.offer_sha256.as_deref(),
                stored.offer_sequence,
                stored
                    .offer_hex
                    .as_deref()
                    .and_then(crate::auth::profile::unhex),
            ) else {
                return Err(("pq-missing", missing_detail));
            };
            let input = CachedPqAdvisoryInput {
                lane: stored_lane,
                document: stored.document.as_bytes(),
                signature: stored.signature.as_bytes(),
                advisory_path,
                offer_sha256,
                offer_sequence,
                offer_bytes: &offer_bytes,
            };
            verify_cached_pq_advisory_against_snapshot(&snap, key, now_unix, &input)
        }
        Err(other) => Err(other),
    }
}

fn verify_cached_lane_snapshot(
    snap: &crate::auth::CachedLaneSnapshot,
    lane: &str,
    key: &PublicKey,
    now_unix: u64,
) -> Result<VerifiedPqAdvisory, (&'static str, String)> {
    let Some(entry) = snap
        .state
        .lane_state(crate::auth::PRODUCT_LINUX_TREE, lane)
        .filter(|e| e.highest_offer_sequence > 0)
    else {
        return Err((
            "pq-missing",
            "no authenticated offer watermark persisted for lane".to_owned(),
        ));
    };
    let Some(offer_bytes) = snap.offer_bytes.as_deref() else {
        return Err(("pq-missing", "cached lane offer is missing".to_owned()));
    };
    let offer_sha256 = crate::auth::hex(&crate::auth::sha256(offer_bytes));
    if offer_sha256 != entry.highest_offer_sha256 {
        return Err((
            "offer-conflict",
            "cached lane offer digest disagrees with persisted state".to_owned(),
        ));
    }
    let offer = crate::auth::verify_linux_tree_offer(offer_bytes, &snap.policy, lane, now_unix)
        .map_err(|e| (e.code, e.detail))?;
    if offer.sequence != entry.highest_offer_sequence {
        return Err((
            "pq-offer-mismatch",
            "cached lane offer sequence disagrees with persisted state".to_owned(),
        ));
    }
    if lane == "release" && offer.advisories.len() != 1 {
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
    let (Some(document), Some(signature)) = (
        snap.advisory_document.as_deref(),
        snap.advisory_signature.as_deref(),
    ) else {
        return Err((
            "pq-missing",
            "cached lane security advisory is missing".to_owned(),
        ));
    };
    if adv_ref.length > ADVISORY_MAX_BYTES {
        return Err((
            "advisory-too-large",
            "bound advisory exceeds maximum size".to_owned(),
        ));
    }
    let doc_sha = crate::auth::sha256(document);
    if document.len() as u64 != adv_ref.length || doc_sha != adv_ref.sha256 {
        return Err((
            "advisory-mismatch",
            "cached advisory bytes do not match authenticated offer".to_owned(),
        ));
    }
    let advisory = verify(document, signature, key, now_unix, None)
        .map_err(|e| (e.code(), format!("cached advisory invalid: {}", e.code())))?;
    if advisory.sequence != adv_ref.sequence {
        return Err((
            "advisory-sequence-mismatch",
            "cached advisory sequence does not match authenticated offer".to_owned(),
        ));
    }
    if let Some(prev_seq) = entry.highest_advisory_sequence {
        if advisory.sequence < prev_seq {
            return Err((
                "advisory-rollback",
                "cached advisory sequence is older than persisted watermark".to_owned(),
            ));
        }
        if advisory.sequence == prev_seq
            && entry.highest_advisory_sha256.as_deref() != Some(crate::auth::hex(&doc_sha).as_str())
        {
            return Err((
                "advisory-conflict",
                "cached advisory digest conflicts with persisted watermark".to_owned(),
            ));
        }
    }
    check_cached_advisory_against_offline_floor(
        snap,
        lane,
        &offer,
        &offer_sha256,
        adv_ref,
        document.len() as u64,
        &doc_sha,
        now_unix,
    )?;
    Ok(VerifiedPqAdvisory {
        document: document.to_vec(),
        signature: signature.to_vec(),
        advisory,
        lane: lane.to_owned(),
        advisory_path: adv_ref.path.clone(),
        offer_sha256,
        offer_sequence: offer.sequence,
        offer_bytes: offer_bytes.to_vec(),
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

fn check_cached_input_envelope(
    input: &CachedPqAdvisoryInput<'_>,
) -> Result<String, (&'static str, String)> {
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
    Ok(actual_offer_sha)
}

/// Testable re-authentication of a cached Linux security advisory against an
/// explicit root pin and `data_dir/update-auth/` read under a single shared
/// `update-auth.lock`. Checks offer digest, offer signature under the current
/// persisted policy (catching leaf revocation and policy/offer expiry), offer
/// sequence and lane watermarks, exact advisory path/length/SHA-256 binding,
/// and the detached minisign signature.
pub fn verify_cached_pq_advisory_with_pin(
    data_dir: &Path,
    pin: &crate::auth::Root,
    key: &PublicKey,
    now_unix: u64,
    input: &CachedPqAdvisoryInput<'_>,
) -> Result<Advisory, (&'static str, String)> {
    let _ = check_cached_input_envelope(input)?;
    let snap = crate::auth::load_cached_lane_snapshot(
        data_dir,
        pin,
        crate::auth::PRODUCT_LINUX_TREE,
        input.lane,
        now_unix,
    )
    .map_err(|e| (e.code, e.detail))?;
    verify_cached_pq_advisory_against_snapshot(&snap, key, now_unix, input)
}

fn verify_cached_pq_advisory_against_snapshot(
    snap: &crate::auth::CachedLaneSnapshot,
    key: &PublicKey,
    now_unix: u64,
    input: &CachedPqAdvisoryInput<'_>,
) -> Result<Advisory, (&'static str, String)> {
    let actual_offer_sha = check_cached_input_envelope(input)?;

    let offer =
        crate::auth::verify_linux_tree_offer(input.offer_bytes, &snap.policy, input.lane, now_unix)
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

    if let Some(entry) = snap
        .state
        .lane_state(crate::auth::PRODUCT_LINUX_TREE, input.lane)
    {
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
            let Some(newer_bytes) = snap.offer_bytes.as_deref() else {
                return Err((
                    "offer-superseded",
                    "cached advisory offer was superseded and latest offer cache is missing"
                        .to_owned(),
                ));
            };
            if crate::auth::hex(&crate::auth::sha256(newer_bytes)) != entry.highest_offer_sha256 {
                return Err((
                    "offer-superseded",
                    "cached advisory offer was superseded and latest offer cache does not match state"
                        .to_owned(),
                ));
            }
            let newer_offer = crate::auth::verify_linux_tree_offer(
                newer_bytes,
                &snap.policy,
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

    check_cached_advisory_against_offline_floor(
        snap,
        input.lane,
        &offer,
        &actual_offer_sha,
        adv_ref,
        input.document.len() as u64,
        &doc_sha,
        now_unix,
    )?;

    Ok(advisory)
}

#[allow(clippy::too_many_arguments)]
fn check_cached_advisory_against_offline_floor(
    snap: &crate::auth::CachedLaneSnapshot,
    lane: &str,
    offer: &crate::auth::Offer,
    actual_offer_sha: &str,
    adv_ref: &crate::auth::AdvisoryRef,
    doc_len: u64,
    doc_sha: &[u8; 32],
    now_unix: u64,
) -> Result<(), (&'static str, String)> {
    let Some(offline) = snap.offline_offer_floor.as_ref() else {
        return Ok(());
    };
    if offer.sequence == offline.sequence && offline.offer_sha256 != actual_offer_sha {
        return Err((
            "offer-conflict",
            "cached offer digest conflicts with persisted offline offer sequence".to_owned(),
        ));
    }
    if offer.sequence < offline.sequence {
        let Some(offline_bytes) = snap.offline_offer_cose.as_deref() else {
            return Err((
                "pq-state-corrupt",
                "persisted offline offer bytes are missing".to_owned(),
            ));
        };
        if crate::auth::hex(&crate::auth::sha256(offline_bytes)) != offline.offer_sha256 {
            return Err((
                "pq-state-corrupt",
                "persisted offline offer bytes disagree with offline offer floor".to_owned(),
            ));
        }
        let newer_offer =
            crate::auth::verify_linux_tree_offer(offline_bytes, &snap.policy, lane, now_unix)
                .map_err(|e| (e.code, e.detail))?;
        if newer_offer.sequence != offline.sequence {
            return Err((
                "pq-state-corrupt",
                "persisted offline offer sequence disagrees with offline offer floor".to_owned(),
            ));
        }
        if lane == "release" && newer_offer.advisories.len() != 1 {
            return Err((
                "offer-superseded",
                "superseded release offer's offline replacement does not bind one advisory"
                    .to_owned(),
            ));
        }
        let Some(newer_adv) = newer_offer.advisories.first() else {
            return Err((
                "offer-superseded",
                "superseded offer's offline replacement does not bind an advisory".to_owned(),
            ));
        };
        crate::auth::check_advisory_ref_canonical(newer_adv).map_err(|e| (e.code, e.detail))?;
        let matches_floor = offline
            .advisory
            .as_ref()
            .is_some_and(|a| a.matches_advisory_ref(newer_adv));
        if !matches_floor {
            return Err((
                "pq-state-corrupt",
                "persisted offline offer advisory disagrees with offline offer floor".to_owned(),
            ));
        }
        if newer_adv.path != adv_ref.path
            || newer_adv.sequence != adv_ref.sequence
            || newer_adv.length != doc_len
            || newer_adv.sha256 != *doc_sha
        {
            return Err((
                "offer-superseded",
                "cached advisory was superseded by a newer offline offer".to_owned(),
            ));
        }
    }
    crate::auth::state::check_advisory_against_offline_entry(offline, Some(adv_ref))
        .map_err(|e| (e.code, e.detail))?;
    Ok(())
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

    fn document_with_floor(sequence: u64, expires_unix: u64, linux_floor: &str) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "schema_version": 1,
            "sequence": sequence,
            "issued_unix": NOW - 100,
            "expires_unix": expires_unix,
            "journal": {"linux": {"fixed_in": linux_floor, "notes": "https://solstone.app/notes"}},
            "clients": {},
        }))
        .unwrap()
    }

    fn stored_record_json(
        doc: &[u8],
        sig: &[u8],
        lane: &str,
        advisory_path: &str,
        offer_sequence: u64,
        offer_bytes: &[u8],
    ) -> Vec<u8> {
        serde_json::to_vec(&StoredAdvisoryRecord {
            document: String::from_utf8(doc.to_vec()).unwrap(),
            signature: String::from_utf8(sig.to_vec()).unwrap(),
            pq_verified: true,
            lane: Some(lane.to_owned()),
            advisory_path: Some(advisory_path.to_owned()),
            offer_sha256: Some(crate::auth::hex(&crate::auth::sha256(offer_bytes))),
            offer_sequence: Some(offer_sequence),
            offer_hex: Some(crate::auth::hex(offer_bytes)),
        })
        .unwrap()
    }

    #[test]
    fn pq_advisory_offer_supersede_leaf_rotation_and_expiry_stay_confirmed_offline() {
        use crate::auth::profile::{
            AdvisoryRef, Bundle, Offer, PRODUCT_LINUX_TREE, Policy, PolicySigner, Release, Root,
            Scope, SigningKey, TYP_POLICY, Target, hex, sha256, sign_offer, sign1,
            verify_bundle_with_policy_bytes, verify_offer,
        };
        let keys = keys();
        let dir = tempfile::tempdir().unwrap();
        let root_sk = SigningKey::from_label("sup-root");
        let leaf1_sk = SigningKey::from_label("sup-leaf1");
        let leaf2_sk = SigningKey::from_label("sup-leaf2");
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
        let mk_offer =
            |sk: &SigningKey, pgen: u64, seq: u64, expires: u64, adv_seq: u64, doc: &[u8]| {
                let doc_sha = sha256(doc);
                let adv_path = format!("security/advisories/{}.json", hex(&doc_sha));
                let offer = Offer {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lane: "release".to_owned(),
                    policy_generation: pgen,
                    sequence: seq,
                    issued: NOW - 30,
                    expires,
                    release: Release::new([2, 0, 102], 1),
                    targets: vec![Target {
                        path: "solstone/release/2.0.102-r1/platform.json".to_owned(),
                        kind: "catalogue".to_owned(),
                        arch: "any".to_owned(),
                        length: 2,
                        sha256: sha256(b"{}"),
                    }],
                    advisories: vec![AdvisoryRef {
                        path: adv_path.clone(),
                        sequence: adv_seq,
                        length: doc.len() as u64,
                        sha256: doc_sha,
                    }],
                };
                (sign_offer(sk, &offer).unwrap(), adv_path)
            };

        let b1 = mk_bundle(1, false);
        let (vr1, vp1, vp1_b) = verify_bundle_with_policy_bytes(&b1, &pin, NOW).unwrap();
        crate::auth::commit_verified_trust(dir.path(), &pin, &b1, &vr1, &vp1, &vp1_b).unwrap();

        let doc30 = document_with_floor(30, NOW + 25 * 86_400, "2.0.94");
        let sig30 = sign(&keys, &doc30, &trusted_comment(30));
        let (o1, p30) = mk_offer(&leaf1_sk, 1, 10, NOW + 7 * 86_400, 30, &doc30);
        let vo1 = verify_offer(&o1, &vp1, PRODUCT_LINUX_TREE, "release", NOW).unwrap();
        crate::auth::commit_verified_advisory(
            dir.path(),
            &pin,
            "release",
            &vp1,
            &vp1_b,
            &o1,
            &vo1,
            crate::auth::VerifiedAdvisoryCommit {
                sequence: 30,
                document: &doc30,
                signature: &sig30,
            },
        )
        .unwrap();
        let stale_stored = stored_record_json(&doc30, &sig30, "release", &p30, 10, &o1);
        let o1_sha = hex(&sha256(&o1));

        // Commit renewed offer (seq 11) under UNCHANGED release 2.0.102-r1 with advisory seq 31.
        let doc31 = document_with_floor(31, NOW + 25 * 86_400, "2.0.102");
        let sig31 = sign(&keys, &doc31, &trusted_comment(31));
        let (o2, _) = mk_offer(&leaf1_sk, 1, 11, NOW + 7 * 86_400, 31, &doc31);
        let vo2 = verify_offer(&o2, &vp1, PRODUCT_LINUX_TREE, "release", NOW).unwrap();
        crate::auth::commit_verified_offer(
            dir.path(),
            &pin,
            "release",
            &vp1,
            &vp1_b,
            &o2,
            &vo2,
            Some(crate::auth::VerifiedAdvisoryCommit {
                sequence: 31,
                document: &doc31,
                signature: &sig31,
            }),
            None,
        )
        .unwrap();

        // Pre-fix direct verification of the older stored record fails closed with offer-superseded.
        assert_eq!(
            verify_cached_pq_advisory_with_pin(
                dir.path(),
                &pin,
                &keys.pk,
                NOW,
                &CachedPqAdvisoryInput {
                    lane: "release",
                    document: &doc30,
                    signature: &sig30,
                    advisory_path: &p30,
                    offer_sha256: &o1_sha,
                    offer_sequence: 10,
                    offer_bytes: &o1,
                },
            )
            .unwrap_err()
            .0,
            "offer-superseded"
        );

        // Lane-cache-first resolution stays confirmed offline with advisory 31 (with or without stale stored file).
        for fallback in [Some(stale_stored.as_slice()), None] {
            let adv = resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                fallback,
            )
            .unwrap();
            assert_eq!(adv.sequence, 31);
            assert_eq!(adv.journal["linux"].fixed_in, "2.0.102");
        }

        // Gen-2 policy revoking leaf1 + new leaf2 offer (seq 12, longer expiry) keeps same advisory confirmed offline
        // even past offer1's expiry.
        let b2 = mk_bundle(2, true);
        let (vr2, vp2, vp2_b) = verify_bundle_with_policy_bytes(&b2, &pin, NOW).unwrap();
        crate::auth::commit_verified_trust(dir.path(), &pin, &b2, &vr2, &vp2, &vp2_b).unwrap();
        let (o3, _) = mk_offer(&leaf2_sk, 2, 12, NOW + 20 * 86_400, 31, &doc31);
        let vo3 = verify_offer(&o3, &vp2, PRODUCT_LINUX_TREE, "release", NOW).unwrap();
        crate::auth::commit_verified_offer(
            dir.path(),
            &pin,
            "release",
            &vp2,
            &vp2_b,
            &o3,
            &vo3,
            Some(crate::auth::VerifiedAdvisoryCommit {
                sequence: 31,
                document: &doc31,
                signature: &sig31,
            }),
            None,
        )
        .unwrap();
        for check_now in [NOW, NOW + 10 * 86_400] {
            let adv = resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                check_now,
                Some(stale_stored.as_slice()),
            )
            .unwrap();
            assert_eq!(adv.sequence, 31);
            assert_eq!(adv.journal["linux"].fixed_in, "2.0.102");
        }
    }

    #[test]
    fn pq_advisory_lane_cache_fails_closed_without_fallback_and_handles_missing_cache() {
        use crate::auth::profile::{
            AdvisoryRef, Bundle, Offer, PRODUCT_LINUX_TREE, Policy, PolicySigner, Release, Root,
            Scope, SigningKey, TYP_POLICY, Target, Transition, hex, sha256, sign_offer,
            sign_transition, sign1, verify_bundle_with_policy_bytes, verify_offer,
        };
        let keys = keys();
        let wrong_keys = self::keys();
        let dir = tempfile::tempdir().unwrap();
        let root1 = SigningKey::from_label("neg-root1");
        let root2 = SigningKey::from_label("neg-root2");
        let leaf1 = SigningKey::from_label("neg-leaf1");
        let leaf2 = SigningKey::from_label("neg-leaf2");
        let pin = Root::new(1, root1.public_key.clone()).unwrap();
        let scope = vec![Scope {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lanes: vec!["release".to_owned()],
            arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
        }];
        let mk_policy_bundle = |generation: u64, issued: u64, expires: u64, revoke_leaf1: bool| {
            let signers = if revoke_leaf1 {
                vec![PolicySigner {
                    kid: leaf2.kid,
                    public_key: leaf2.public_key.clone(),
                    role: "release".to_owned(),
                    scopes: scope.clone(),
                }]
            } else {
                vec![PolicySigner {
                    kid: leaf1.kid,
                    public_key: leaf1.public_key.clone(),
                    role: "release".to_owned(),
                    scopes: scope.clone(),
                }]
            };
            let revoked = if revoke_leaf1 {
                vec![leaf1.kid]
            } else {
                vec![]
            };
            let pol = Policy {
                root_generation: 1,
                root_kid: root1.kid,
                generation,
                issued,
                expires,
                signers,
                revoked,
            };
            Bundle {
                transitions: vec![],
                policy: sign1(&root1, TYP_POLICY, &pol.to_payload()).unwrap(),
            }
            .encode()
        };

        let b1 = mk_policy_bundle(1, NOW - 60, NOW + 30 * 86_400, false);
        let (vr1, vp1, vp1_b) = verify_bundle_with_policy_bytes(&b1, &pin, NOW).unwrap();
        crate::auth::commit_verified_trust(dir.path(), &pin, &b1, &vr1, &vp1, &vp1_b).unwrap();

        let doc = document_with_floor(30, NOW + 5 * 86_400, "2.0.102");
        let sig = sign(&keys, &doc, &trusted_comment(30));
        let wrong_sig = sign(&wrong_keys, &doc, &trusted_comment(30));
        let doc_sha = sha256(&doc);
        let adv_path = format!("security/advisories/{}.json", hex(&doc_sha));
        let offer = Offer {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lane: "release".to_owned(),
            policy_generation: 1,
            sequence: 10,
            issued: NOW - 30,
            expires: NOW + 10 * 86_400,
            release: Release::new([2, 0, 102], 1),
            targets: vec![Target {
                path: "solstone/release/2.0.102-r1/platform.json".to_owned(),
                kind: "catalogue".to_owned(),
                arch: "any".to_owned(),
                length: 2,
                sha256: sha256(b"{}"),
            }],
            advisories: vec![AdvisoryRef {
                path: adv_path.clone(),
                sequence: 30,
                length: doc.len() as u64,
                sha256: doc_sha,
            }],
        };
        let o1 = sign_offer(&leaf1, &offer).unwrap();
        let o1_sha = hex(&sha256(&o1));
        let vo1 = verify_offer(&o1, &vp1, PRODUCT_LINUX_TREE, "release", NOW).unwrap();
        crate::auth::commit_verified_offer(
            dir.path(),
            &pin,
            "release",
            &vp1,
            &vp1_b,
            &o1,
            &vo1,
            Some(crate::auth::VerifiedAdvisoryCommit {
                sequence: 30,
                document: &doc,
                signature: &sig,
            }),
            None,
        )
        .unwrap();

        // Same-sequence, independently valid stored record (non-vacuous fallback control).
        let valid_same_seq = stored_record_json(&doc, &sig, "release", &adv_path, 10, &o1);
        let same_seq_input = CachedPqAdvisoryInput {
            lane: "release",
            document: &doc,
            signature: &sig,
            advisory_path: &adv_path,
            offer_sha256: &o1_sha,
            offer_sequence: 10,
            offer_bytes: &o1,
        };
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &same_seq_input)
                .unwrap()
                .sequence,
            30
        );

        let trust_p = crate::auth::cached_trust_path(dir.path());
        let offer_p = crate::auth::cached_offer_path(dir.path(), PRODUCT_LINUX_TREE, "release");
        let adv_p = crate::auth::cached_advisory_path(dir.path(), PRODUCT_LINUX_TREE, "release");
        let sig_p =
            crate::auth::cached_advisory_sig_path(dir.path(), PRODUCT_LINUX_TREE, "release");
        let state_p = crate::auth::state::state_path(dir.path());
        let orig_state = std::fs::read(&state_p).unwrap();

        // Tampered advisory.json must fail closed without falling back to the valid stored record.
        let mut bad_doc = doc.clone();
        bad_doc[0] ^= 0x01;
        std::fs::write(&adv_p, &bad_doc).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "advisory-mismatch"
        );
        std::fs::write(&adv_p, &doc).unwrap();

        // Invalid/wrong-key .minisig must fail closed without falling back.
        std::fs::write(&sig_p, &wrong_sig).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "signature-invalid"
        );
        std::fs::write(&sig_p, &sig).unwrap();

        // Tampered offer.cose still allows direct same-sequence input verification, yet lane-cache resolution refuses without fallback.
        let mut bad_offer = o1.clone();
        bad_offer[0] ^= 0x01;
        std::fs::write(&offer_p, &bad_offer).unwrap();
        assert!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &same_seq_input)
                .is_ok()
        );
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "offer-conflict"
        );
        std::fs::write(&offer_p, &o1).unwrap();

        // Missing advisory.json, missing .minisig, or both missing fall back safely to matching stored record.
        for (drop_doc, drop_sig) in [(true, false), (false, true), (true, true)] {
            if drop_doc {
                std::fs::remove_file(&adv_p).unwrap();
            }
            if drop_sig {
                std::fs::remove_file(&sig_p).unwrap();
            }
            assert_eq!(
                verify_cached_lane_pq_advisory_with_pin(dir.path(), "release", &pin, &keys.pk, NOW)
                    .unwrap_err()
                    .0,
                "pq-missing"
            );
            assert_eq!(
                resolve_cached_pq_advisory_with_pin(
                    dir.path(),
                    "release",
                    &pin,
                    &keys.pk,
                    NOW,
                    Some(&valid_same_seq),
                )
                .unwrap()
                .sequence,
                30
            );
            std::fs::write(&adv_p, &doc).unwrap();
            std::fs::write(&sig_p, &sig).unwrap();
        }

        // Oversized cache files fail closed with too-large, including when the sibling is absent.
        std::fs::write(&adv_p, vec![b'a'; crate::auth::MAX_ADVISORY_BYTES + 1]).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "too-large"
        );
        std::fs::remove_file(&adv_p).unwrap();
        std::fs::write(&sig_p, vec![b's'; crate::auth::MAX_ADVISORY_SIG_BYTES + 1]).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "too-large"
        );
        std::fs::write(&adv_p, &doc).unwrap();
        std::fs::write(&sig_p, &sig).unwrap();

        // Symlinked cache files fail closed with pq-state-corrupt, including when sibling is absent.
        #[cfg(unix)]
        {
            let target = dir.path().join("sym-target");
            std::fs::write(&target, &doc).unwrap();
            std::fs::remove_file(&adv_p).unwrap();
            std::os::unix::fs::symlink(&target, &adv_p).unwrap();
            assert_eq!(
                resolve_cached_pq_advisory_with_pin(
                    dir.path(),
                    "release",
                    &pin,
                    &keys.pk,
                    NOW,
                    Some(&valid_same_seq),
                )
                .unwrap_err()
                .0,
                "pq-state-corrupt"
            );
            std::fs::remove_file(&adv_p).unwrap();
            std::fs::remove_file(&sig_p).unwrap();
            std::os::unix::fs::symlink(&target, &sig_p).unwrap();
            assert_eq!(
                resolve_cached_pq_advisory_with_pin(
                    dir.path(),
                    "release",
                    &pin,
                    &keys.pk,
                    NOW,
                    Some(&valid_same_seq),
                )
                .unwrap_err()
                .0,
                "pq-state-corrupt"
            );
            std::fs::remove_file(&sig_p).unwrap();
            std::fs::write(&adv_p, &doc).unwrap();
            std::fs::write(&sig_p, &sig).unwrap();
        }

        // Expiry codes: advisory expires at +5d, offer at +10d, policy at +30d.
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW + 6 * 86_400,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "expired"
        );
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW + 11 * 86_400,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "offer-expired"
        );
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW + 31 * 86_400,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "policy-expired"
        );

        // Policy conflict (higher generation), same-gen digest conflict, and root mismatch on both verifiers.
        let b1_diff = mk_policy_bundle(1, NOW - 50, NOW + 30 * 86_400, false);
        std::fs::write(&trust_p, &b1_diff).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "policy-conflict"
        );
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &same_seq_input)
                .unwrap_err()
                .0,
            "policy-conflict"
        );

        let b_high = mk_policy_bundle(3, NOW - 60, NOW + 30 * 86_400, false);
        std::fs::write(&trust_p, &b_high).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "policy-conflict"
        );
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &same_seq_input)
                .unwrap_err()
                .0,
            "policy-conflict"
        );

        let transition = Transition {
            from_generation: 1,
            from_kid: root1.kid,
            to_generation: 2,
            to_kid: root2.kid,
            to_public_key: root2.public_key.clone(),
            issued: NOW - 60,
        };
        let pol_r2 = Policy {
            root_generation: 2,
            root_kid: root2.kid,
            generation: 1,
            issued: NOW - 60,
            expires: NOW + 30 * 86_400,
            signers: vec![PolicySigner {
                kid: leaf1.kid,
                public_key: leaf1.public_key.clone(),
                role: "release".to_owned(),
                scopes: scope.clone(),
            }],
            revoked: vec![],
        };
        let b_root2 = Bundle {
            transitions: vec![sign_transition(&root1, &root2, &transition).unwrap()],
            policy: sign1(&root2, TYP_POLICY, &pol_r2.to_payload()).unwrap(),
        }
        .encode();
        std::fs::write(&trust_p, &b_root2).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "policy-root"
        );
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &same_seq_input)
                .unwrap_err()
                .0,
            "policy-root"
        );
        std::fs::write(&trust_p, &b1).unwrap();

        // Advisory watermark rollback and same-sequence digest conflict fail closed.
        let mut st_val: serde_json::Value = serde_json::from_slice(&orig_state).unwrap();
        st_val["lanes"]["solstone-linux-tree/release"]["highest_advisory_sequence"] = json!(99);
        std::fs::write(&state_p, serde_json::to_vec(&st_val).unwrap()).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "advisory-rollback"
        );
        st_val["lanes"]["solstone-linux-tree/release"]["highest_advisory_sequence"] = json!(30);
        st_val["lanes"]["solstone-linux-tree/release"]["highest_advisory_sha256"] =
            json!("0".repeat(64));
        std::fs::write(&state_p, serde_json::to_vec(&st_val).unwrap()).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "advisory-conflict"
        );

        // Superseded stored record with absent cache/*-offer.cose fails closed without panicking.
        st_val = serde_json::from_slice(&orig_state).unwrap();
        st_val["lanes"]["solstone-linux-tree/release"]["highest_offer_sequence"] = json!(11);
        std::fs::write(&state_p, serde_json::to_vec(&st_val).unwrap()).unwrap();
        std::fs::remove_file(&offer_p).unwrap();
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &same_seq_input)
                .unwrap_err()
                .0,
            "offer-superseded"
        );
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "offer-superseded"
        );
        std::fs::write(&state_p, &orig_state).unwrap();
        std::fs::write(&offer_p, &o1).unwrap();

        // Gen-2 policy revoking leaf1 fails closed without fallback, and an expired lower-gen trust
        // bundle reports policy-rollback before policy-expired.
        let b2 = mk_policy_bundle(2, NOW - 30, NOW + 30 * 86_400, true);
        let (vr2, vp2, vp2_b) = verify_bundle_with_policy_bytes(&b2, &pin, NOW).unwrap();
        crate::auth::commit_verified_trust(dir.path(), &pin, &b2, &vr2, &vp2, &vp2_b).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "signer-revoked"
        );
        let expired_gen1 = mk_policy_bundle(1, NOW - 200, NOW - 10, false);
        std::fs::write(&trust_p, &expired_gen1).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                dir.path(),
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&valid_same_seq),
            )
            .unwrap_err()
            .0,
            "policy-rollback"
        );
        assert_eq!(
            verify_cached_pq_advisory_with_pin(dir.path(), &pin, &keys.pk, NOW, &same_seq_input)
                .unwrap_err()
                .0,
            "policy-rollback"
        );
    }

    #[test]
    fn cached_advisory_reconciles_offline_offer_floor_expiry_revocation_and_refresh() {
        use crate::auth::profile::{
            AdvisoryRef, Bundle, Offer, PRODUCT_LINUX_TREE, Policy, PolicySigner, Release, Root,
            Scope, SigningKey, TYP_POLICY, Target, hex, sha256, sign_offer, sign1,
            verify_bundle_with_policy_bytes, verify_offer,
        };
        let host_arch = crate::auth::compiled_linux_arch().unwrap_or("x86_64");
        let t_path = format!(
            "solstone-journal/release/2.0.103/solstone-journal-2.0.103-linux-{host_arch}.tar.gz"
        );
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("owner");
        let payload = dir.path().join("archive.tar.gz");
        let payload_bytes = b"offline-journal-archive";
        std::fs::write(&payload, payload_bytes).unwrap();

        let keys = keys();
        let root = SigningKey::from_label("adv-off-root");
        let leaf1 = SigningKey::from_label("adv-off-leaf1");
        let leaf2 = SigningKey::from_label("adv-off-leaf2");
        let pin = Root::new(1, root.public_key.clone()).unwrap();

        let mk_bundle = |generation: u64, revoke_leaf1: bool| {
            let mut signers = vec![PolicySigner {
                kid: leaf2.kid,
                public_key: leaf2.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }];
            let mut revoked = vec![];
            if revoke_leaf1 {
                revoked.push(leaf1.kid);
            } else {
                signers.push(PolicySigner {
                    kid: leaf1.kid,
                    public_key: leaf1.public_key.clone(),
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
                root_kid: root.kid,
                generation,
                issued: NOW - 60,
                expires: NOW + 60 * 86_400,
                signers,
                revoked,
            };
            Bundle {
                transitions: vec![],
                policy: sign1(&root, TYP_POLICY, &pol.to_payload()).unwrap(),
            }
            .encode()
        };

        let doc1 = document_with_floor(1, NOW + 30 * 86_400, "2.0.102");
        let sig1 = sign(&keys, &doc1, &trusted_comment(1));
        let doc1_sha = sha256(&doc1);
        let adv1_path = format!("security/advisories/{}.json", hex(&doc1_sha));

        let doc2 = document_with_floor(2, NOW + 30 * 86_400, "2.0.103");
        let sig2 = sign(&keys, &doc2, &trusted_comment(2));
        let doc2_sha = sha256(&doc2);
        let adv2_path = format!("security/advisories/{}.json", hex(&doc2_sha));

        let mk_o = |signer: &SigningKey,
                    pol_gen: u64,
                    seq: u64,
                    expires: u64,
                    rev: u64,
                    adv_seq: u64,
                    adv_doc: &[u8],
                    adv_p: &str| {
            let offer = Offer {
                product: PRODUCT_LINUX_TREE.to_owned(),
                lane: "release".to_owned(),
                policy_generation: pol_gen,
                sequence: seq,
                issued: NOW - 30,
                expires,
                release: Release::new([2, 0, 103], rev),
                targets: vec![Target {
                    path: t_path.clone(),
                    kind: "archive".to_owned(),
                    arch: host_arch.to_owned(),
                    length: payload_bytes.len() as u64,
                    sha256: sha256(payload_bytes),
                }],
                advisories: vec![AdvisoryRef {
                    path: adv_p.to_owned(),
                    sequence: adv_seq,
                    length: adv_doc.len() as u64,
                    sha256: sha256(adv_doc),
                }],
            };
            sign_offer(signer, &offer).unwrap()
        };

        let b1 = mk_bundle(1, false);
        let (r1, p1, p1_b) = verify_bundle_with_policy_bytes(&b1, &pin, NOW).unwrap();
        crate::auth::commit_verified_trust(&data, &pin, &b1, &r1, &p1, &p1_b).unwrap();

        // Cache online offer_10 (leaf2, expires +20d) carrying adv_1.
        let o10 = mk_o(&leaf2, 1, 10, NOW + 20 * 86_400, 1, 1, &doc1, &adv1_path);
        let vo10 = verify_offer(&o10, &p1, PRODUCT_LINUX_TREE, "release", NOW).unwrap();
        crate::auth::commit_verified_offer(
            &data,
            &pin,
            "release",
            &p1,
            &p1_b,
            &o10,
            &vo10,
            Some(crate::auth::VerifiedAdvisoryCommit {
                sequence: 1,
                document: &doc1,
                signature: &sig1,
            }),
            None,
        )
        .unwrap();
        let stored_10 = stored_record_json(&doc1, &sig1, "release", &adv1_path, 10, &o10);

        // Commit offline offer_11 (leaf1, expires +10d) binding IDENTICAL adv_1 -> readable!
        let o11 = mk_o(&leaf1, 1, 11, NOW + 10 * 86_400, 2, 1, &doc1, &adv1_path);
        crate::auth::commit_offline_offer(
            &data, &pin, "release", host_arch, &t_path, &payload, &b1, &o11, NOW, None,
        )
        .unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(&data, "release", &pin, &keys.pk, NOW, None)
                .unwrap()
                .sequence,
            1
        );

        // Once offline offer_11 expires (NOW + 12d) while cached offer_10 (expires +20d) is still
        // unexpired, re-verifying offline COSE bytes MUST refuse offer-expired!
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                &data,
                "release",
                &pin,
                &keys.pk,
                NOW + 12 * 86_400,
                Some(&stored_10),
            )
            .unwrap_err()
            .0,
            "offer-expired"
        );

        // Policy gen 2 revoking leaf1 (offline offer_11's signer) while leaf2 stays active
        // MUST refuse signer-revoked!
        let b2 = mk_bundle(2, true);
        let (r2, p2, p2_b) = verify_bundle_with_policy_bytes(&b2, &pin, NOW).unwrap();
        crate::auth::commit_verified_trust(&data, &pin, &b2, &r2, &p2, &p2_b).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                &data,
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&stored_10),
            )
            .unwrap_err()
            .0,
            "signer-revoked"
        );

        // Offline offer_12 (leaf2) binding CHANGED adv_2 -> offer-superseded on lane cache & fallback!
        let o12 = mk_o(&leaf2, 2, 12, NOW + 25 * 86_400, 3, 2, &doc2, &adv2_path);
        crate::auth::commit_offline_offer(
            &data, &pin, "release", host_arch, &t_path, &payload, &b2, &o12, NOW, None,
        )
        .unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(
                &data,
                "release",
                &pin,
                &keys.pk,
                NOW,
                Some(&stored_10),
            )
            .unwrap_err()
            .0,
            "offer-superseded"
        );

        // Simulated older 2.0.102 writer writing offer_13 (13 > 12) with regressed adv_1 (seq 1 < 2)
        // into state.json + cache/ -> caught as advisory-rollback even though 13 > 12!
        let o13_reg = mk_o(&leaf2, 2, 13, NOW + 25 * 86_400, 4, 1, &doc1, &adv1_path);
        let state_p = crate::auth::state::state_path(&data);
        let saved_state = std::fs::read(&state_p).unwrap();
        let saved_offer = std::fs::read(crate::auth::cached_offer_path(
            &data,
            PRODUCT_LINUX_TREE,
            "release",
        ))
        .unwrap();
        let mut st_json: serde_json::Value = serde_json::from_slice(&saved_state).unwrap();
        st_json["lanes"]["solstone-linux-tree/release"]["highest_offer_sequence"] =
            serde_json::json!(13);
        st_json["lanes"]["solstone-linux-tree/release"]["highest_offer_sha256"] =
            serde_json::json!(hex(&sha256(&o13_reg)));
        std::fs::write(&state_p, serde_json::to_vec_pretty(&st_json).unwrap()).unwrap();
        std::fs::write(
            crate::auth::cached_offer_path(&data, PRODUCT_LINUX_TREE, "release"),
            &o13_reg,
        )
        .unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(&data, "release", &pin, &keys.pk, NOW, None)
                .unwrap_err()
                .0,
            "advisory-rollback"
        );
        std::fs::write(&state_p, &saved_state).unwrap();
        std::fs::write(
            crate::auth::cached_offer_path(&data, PRODUCT_LINUX_TREE, "release"),
            &saved_offer,
        )
        .unwrap();

        // Missing persisted offline COSE archive fails closed (pq-state-corrupt).
        let o12_cose = crate::auth::offline_offer_cose_path(&data, &hex(&sha256(&o12))).unwrap();
        let saved_cose = std::fs::read(&o12_cose).unwrap();
        std::fs::remove_file(&o12_cose).unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(&data, "release", &pin, &keys.pk, NOW, None)
                .unwrap_err()
                .0,
            "pq-state-corrupt"
        );
        std::fs::write(&o12_cose, &saved_cose).unwrap();

        // Subsequent online refresh with offer_12 + signed adv_2 clears supersession!
        let vo12 = verify_offer(&o12, &p2, PRODUCT_LINUX_TREE, "release", NOW).unwrap();
        crate::auth::commit_verified_offer(
            &data,
            &pin,
            "release",
            &p2,
            &p2_b,
            &o12,
            &vo12,
            Some(crate::auth::VerifiedAdvisoryCommit {
                sequence: 2,
                document: &doc2,
                signature: &sig2,
            }),
            None,
        )
        .unwrap();
        assert_eq!(
            resolve_cached_pq_advisory_with_pin(&data, "release", &pin, &keys.pk, NOW, None)
                .unwrap()
                .sequence,
            2
        );

        // Purely-offline host (state.json lanes: {}): fallback StoredAdvisoryRecord for offer_10
        // returns offer-superseded against offline offer_12 (runs outside if let Some(entry)).
        let pure_off = dir.path().join("pure-offline");
        crate::auth::commit_verified_trust(&pure_off, &pin, &b2, &r2, &p2, &p2_b).unwrap();
        crate::auth::commit_offline_offer(
            &pure_off, &pin, "release", host_arch, &t_path, &payload, &b2, &o12, NOW, None,
        )
        .unwrap();
        let in10 = CachedPqAdvisoryInput {
            lane: "release",
            document: &doc1,
            signature: &sig1,
            advisory_path: &adv1_path,
            offer_sha256: &hex(&sha256(&o10)),
            offer_sequence: 10,
            offer_bytes: &o10,
        };
        assert_eq!(
            verify_cached_pq_advisory_with_pin(&pure_off, &pin, &keys.pk, NOW, &in10)
                .unwrap_err()
                .0,
            "offer-superseded"
        );
    }
}
