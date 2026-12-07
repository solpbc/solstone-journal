// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Post-quantum (`solpbc-update-auth/1`) verification, state, and internal target checker.

pub mod cbor;
pub mod profile;
pub mod state;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

pub use profile::{
    ADVISORY_IMMUTABLE_PREFIX, AdvisoryRef, Bundle, CLOCK_SKEW, KIND_FULL_PACKAGE, LANE_RELEASE,
    MAX_BUNDLE_BYTES, MAX_OFFER_BYTES, Offer, PRODUCT_LINUX_TREE, PRODUCT_WINDOWS_JOURNAL_AARCH64,
    PRODUCT_WINDOWS_JOURNAL_X86_64, PRODUCTION_ROOT_KID_HEX, Policy, R, Refusal, Release, Root,
    TRUST_BUNDLE_PATH, Target, active_root_pin, authenticate_bundle_with_policy_bytes,
    authenticate_offer, authenticate_policy, check_advisory_ref_canonical, check_target_bytes,
    check_target_bytes_for_arch, check_target_digest, check_target_file_for_arch,
    compiled_linux_arch, compiled_production_root, current_now_unix, hex, offer_origin_path,
    offer_origin_path_for, open_regular_no_follow, read_bounded_regular_file, sha256,
    stream_open_file_sha256, stream_reader_sha256, stream_regular_file_sha256,
    verify_bundle_with_policy_bytes, verify_offer, verify_policy,
};
pub use state::{
    AuthenticatedCachedTrust, CachedLaneSnapshot, LaneState, MAX_ADVISORY_BYTES,
    MAX_ADVISORY_SIG_BYTES, OFFLINE_FLOOR_FILENAME, OFFLINE_OFFERS_DIR_NAME, OfflineAdvisoryRef,
    OfflineOfferFloor, OfflineOfferFloorEntry, PendingInstall, PersistedState, ReleaseFloor,
    VerifiedAdvisoryCommit, cached_advisory_path, cached_advisory_sig_path, cached_offer_path,
    cached_trust_path, check_floor_forward, check_installed_payload_digest,
    check_watermarks_for_target, commit_offline_offer, commit_verified_advisory,
    commit_verified_offer, commit_verified_trust, load_authenticated_cached_trust,
    load_cached_lane_snapshot, load_trusted_root, load_verified_cached_trust,
    measure_installed_payload, offline_floor_path, offline_offer_cose_path, offline_offers_dir,
    parse_coordinate_tuple, parse_semver_tuple, prune_staged_offers_except, read_cached_offer,
    read_offline_floor, read_staged_offer, read_state, read_state_and_offline_floor,
    record_install_completed, record_installed_floor_for_product, record_pending_install,
    remove_staged_offer, resolve_cached_auth_files, restore_pending_install, stage_verified_script,
    staged_offer_path, try_acquire_install_lock, write_staged_bytes, write_staged_offer,
};

/// Authenticated post-quantum authorization metadata attached to a verified
/// [`crate::CatalogueListing`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedPqAuthorization {
    pub trust_bytes: Vec<u8>,
    pub offer_bytes: Vec<u8>,
    pub offer_sha256: String,
    pub offer_sequence: u64,
    pub policy_generation: u64,
    pub cached_trust_path: Option<PathBuf>,
    pub cached_offer_path: Option<PathBuf>,
    pub installer_length: Option<u64>,
    pub bootstrap_length: Option<u64>,
    pub advisory_sequence: Option<u64>,
    pub advisory_path: Option<String>,
    pub advisory_linux_floor: Option<String>,
    pub advisory_document: Option<Vec<u8>>,
    pub advisory_signature: Option<Vec<u8>>,
}

/// Resolve the running executable to its canonical versioned path so flipping
/// `current` during a multi-component upgrade cannot swap the verifier mid-run.
#[must_use]
pub fn canonical_verifier_path(executable: &Path) -> PathBuf {
    let normalized = crate::ownership::normalize_executable_path(executable);
    fs::canonicalize(&normalized).unwrap_or(normalized)
}

/// Flag values handed from the installed `solstone` binary to delegated installers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelegatedPqContext {
    pub verifier: PathBuf,
    pub trust: PathBuf,
    pub offer: PathBuf,
    pub state_dir: Option<PathBuf>,
}

const VERIFY_TARGET_USAGE: &str = "usage: solstone update --verify-target --trust FILE --offer FILE --lane LANE --arch ARCH --path REL_PATH --file FILE [--coordinate COORD] [--state-dir DIR]\n";
const COMMIT_OFFER_USAGE: &str = "usage: solstone update --commit-offer --trust FILE --offer FILE --lane LANE --arch ARCH --path REL_PATH --file FILE --state-dir DIR [--same-version-replace --active-archive-sha256 HEX64]\n";
const VERIFY_MINISIG_USAGE: &str =
    "usage: solstone update --verify-minisig --pubkey BASE64 --file FILE --sig FILE\n";
const MAX_MINISIG_FILE_BYTES: usize = 16 * 1024 * 1024;
const MAX_MINISIG_SIG_BYTES: usize = 16 * 1024;

/// Internal entry point `solstone update --verify-minisig ...`, used by
/// delegated shell installers when `minisign` is absent from `PATH` so bridge
/// updates keep native Ed25519 minisign verification without downloading a
/// helper from a second host.
///
/// Returns `(exit_code, stdout, stderr)`:
/// - `0`: valid prehashed minisign signature (`allow_legacy = false`)
/// - `1`: refused (`refused: <code>: <detail>\n` on stderr)
/// - `2`: usage error
#[must_use]
pub fn run_verify_minisig_cli(args: &[OsString]) -> (i32, String, String) {
    let (pubkey_b64, file_path, sig_path) = match parse_verify_minisig_args(args) {
        Ok(parsed) => parsed,
        Err(msg) => return (2, String::new(), format!("{msg}\n{VERIFY_MINISIG_USAGE}")),
    };
    let Ok(pk) = minisign::PublicKey::from_base64(pubkey_b64.trim()) else {
        return (
            1,
            String::new(),
            "refused: pin-invalid: malformed minisign public key\n".to_owned(),
        );
    };
    let file_bytes =
        match profile::read_bounded_regular_file(&file_path, MAX_MINISIG_FILE_BYTES, "signed file")
        {
            Ok(b) => b,
            Err(err) => return (1, String::new(), format!("refused: {err}\n")),
        };
    let sig_bytes = match profile::read_bounded_regular_file(
        &sig_path,
        MAX_MINISIG_SIG_BYTES,
        "minisign signature",
    ) {
        Ok(b) => b,
        Err(err) => return (1, String::new(), format!("refused: {err}\n")),
    };
    match solstone_core_installed_payload::verify_prehashed_signature_with(
        &pk,
        &file_bytes,
        &sig_path,
        &sig_bytes,
    ) {
        Ok(()) => (0, String::new(), String::new()),
        Err(_) => (
            1,
            String::new(),
            "refused: signature-invalid: minisign verification failed\n".to_owned(),
        ),
    }
}

fn parse_verify_minisig_args(args: &[OsString]) -> Result<(String, PathBuf, PathBuf), String> {
    let mut pubkey: Option<String> = None;
    let mut file: Option<PathBuf> = None;
    let mut sig: Option<PathBuf> = None;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let Some(s) = arg.to_str() else {
            return Err("invalid non-utf8 argument".to_owned());
        };
        if s == "--verify-minisig" {
            continue;
        }
        let (flag, inline) = match s.split_once('=') {
            Some((k, v)) => (k, Some(v)),
            None => (s, None),
        };
        let take_val = |it: &mut std::slice::Iter<'_, OsString>| -> Result<String, String> {
            let v = match inline {
                Some(v) => v.to_owned(),
                None => it
                    .next()
                    .and_then(|x| x.to_str())
                    .map(str::to_owned)
                    .ok_or_else(|| format!("{flag} requires a value"))?,
            };
            if v.is_empty() {
                return Err(format!("{flag} requires a non-empty value"));
            }
            Ok(v)
        };
        match flag {
            "--pubkey" => pubkey = Some(take_val(&mut iter)?),
            "--file" => file = Some(PathBuf::from(take_val(&mut iter)?)),
            "--sig" => sig = Some(PathBuf::from(take_val(&mut iter)?)),
            _ => return Err(format!("unrecognized argument {s}")),
        }
    }
    Ok((
        pubkey.ok_or_else(|| "--pubkey is required".to_owned())?,
        file.ok_or_else(|| "--file is required".to_owned())?,
        sig.ok_or_else(|| "--sig is required".to_owned())?,
    ))
}

const VERIFY_TRUST_USAGE: &str =
    "usage: solstone update --verify-trust --trust <FILE> --state-dir <DIR>\n";

/// Entry point for the hidden `solstone update --verify-trust` internal helper.
///
/// Authenticates `trust.cbor` against the pinned root (or persisted rotated root
/// in `--state-dir`) and commits the verified policy/root bundle atomically into
/// `<state-dir>/update-auth/state.json` before `offer.cose` is fetched. Works on
/// first use when `state.json` does not exist yet.
///
/// Exit codes:
/// - `0`: trust bundle authenticated and persisted (or already current)
/// - `1`: cryptographic, rollback, conflict, or I/O refusal
/// - `2`: usage error
#[must_use]
pub fn run_verify_trust_cli(args: &[OsString]) -> (i32, String, String) {
    let parsed = match parse_verify_trust_args(args) {
        Ok(parsed) => parsed,
        Err(msg) => return (2, String::new(), format!("{msg}\n{VERIFY_TRUST_USAGE}")),
    };
    let pin = match active_root_pin() {
        Ok(pin) => pin,
        Err(err) => return (1, String::new(), format!("refused: {err}\n")),
    };
    let now = current_now_unix();
    match verify_and_commit_trust_with_pin(&parsed, &pin, now) {
        Ok(()) => (0, String::new(), String::new()),
        Err(err) => (1, String::new(), format!("refused: {err}\n")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyTrustRequest {
    pub trust: PathBuf,
    pub state_dir: PathBuf,
}

fn parse_verify_trust_args(args: &[OsString]) -> Result<VerifyTrustRequest, String> {
    let mut trust: Option<PathBuf> = None;
    let mut state_dir: Option<PathBuf> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let Some(s) = arg.to_str() else {
            return Err("invalid non-utf8 argument".to_owned());
        };
        if s == "--verify-trust" {
            continue;
        }
        let (flag, inline) = match s.split_once('=') {
            Some((k, v)) => (k, Some(v)),
            None => (s, None),
        };
        let val = match inline {
            Some(v) => v.to_owned(),
            None => iter
                .next()
                .and_then(|x| x.to_str())
                .map(str::to_owned)
                .ok_or_else(|| format!("{flag} requires a value"))?,
        };
        if val.is_empty() {
            return Err(format!("{flag} requires a non-empty value"));
        }
        match flag {
            "--trust" => trust = Some(PathBuf::from(val)),
            "--state-dir" => state_dir = Some(PathBuf::from(val)),
            _ => return Err(format!("unrecognized argument {s}")),
        }
    }
    Ok(VerifyTrustRequest {
        trust: trust.ok_or_else(|| "--trust is required".to_owned())?,
        state_dir: state_dir.ok_or_else(|| "--state-dir is required".to_owned())?,
    })
}

pub fn verify_and_commit_trust_with_pin(req: &VerifyTrustRequest, pin: &Root, now: u64) -> R<()> {
    let trusted_root = load_trusted_root(&req.state_dir, pin)?;
    let trust_bytes =
        profile::read_bounded_regular_file(&req.trust, MAX_BUNDLE_BYTES, "trust bundle")?;
    let (new_root, policy, policy_bytes) =
        verify_bundle_with_policy_bytes(&trust_bytes, &trusted_root, now)?;
    commit_verified_trust(
        &req.state_dir,
        pin,
        &trust_bytes,
        &new_root,
        &policy,
        &policy_bytes,
    )?;
    Ok(())
}

/// Local Linux admission uses the architecture of the installed updater.
pub(crate) fn verify_linux_tree_offer(
    bytes: &[u8],
    policy: &Policy,
    lane: &str,
    now: u64,
) -> R<Offer> {
    profile::verify_offer_for_host(
        bytes,
        policy,
        PRODUCT_LINUX_TREE,
        lane,
        now,
        std::env::consts::ARCH,
    )
}

/// Internal entry point `solstone update --verify-target ...`, invoked by
/// delegated shell installers against the already-installed trusted binary.
///
/// Returns `(exit_code, stdout, stderr)`:
/// - `0`: accepted
/// - `1`: refused (`refused: <code>: <detail>\n` on stderr)
/// - `2`: usage error
#[must_use]
pub fn run_verify_target_cli(args: &[OsString]) -> (i32, String, String) {
    let parsed = match parse_verify_target_args(args) {
        Ok(parsed) => parsed,
        Err(msg) => return (2, String::new(), format!("{msg}\n{VERIFY_TARGET_USAGE}")),
    };
    let pin = match active_root_pin() {
        Ok(pin) => pin,
        Err(err) => return (1, String::new(), format!("refused: {err}\n")),
    };
    let now = current_now_unix();
    match verify_target_with_pin(&parsed, &pin, now) {
        Ok(()) => (0, String::new(), String::new()),
        Err(err) => (1, String::new(), format!("refused: {err}\n")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyTargetRequest {
    pub trust: PathBuf,
    pub offer: PathBuf,
    pub lane: String,
    pub arch: String,
    pub path: String,
    pub file: PathBuf,
    pub coordinate: Option<String>,
    pub state_dir: Option<PathBuf>,
}

fn parse_verify_target_args(args: &[OsString]) -> Result<VerifyTargetRequest, String> {
    let mut trust: Option<PathBuf> = None;
    let mut offer: Option<PathBuf> = None;
    let mut lane: Option<String> = None;
    let mut arch: Option<String> = None;
    let mut path: Option<String> = None;
    let mut file: Option<PathBuf> = None;
    let mut coordinate: Option<String> = None;
    let mut state_dir: Option<PathBuf> = None;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let Some(s) = arg.to_str() else {
            return Err("invalid non-utf8 argument".to_owned());
        };
        if s == "--verify-target" {
            continue;
        }
        let take_val = |flag: &str,
                        inline: Option<&str>,
                        it: &mut std::slice::Iter<'_, OsString>|
         -> Result<String, String> {
            let v = match inline {
                Some(v) => v.to_owned(),
                None => it
                    .next()
                    .and_then(|x| x.to_str())
                    .map(str::to_owned)
                    .ok_or_else(|| format!("{flag} requires a value"))?,
            };
            if v.is_empty() {
                return Err(format!("{flag} requires a non-empty value"));
            }
            Ok(v)
        };
        let (flag, inline) = match s.split_once('=') {
            Some((k, v)) => (k, Some(v)),
            None => (s, None),
        };
        match flag {
            "--trust" => trust = Some(PathBuf::from(take_val(flag, inline, &mut iter)?)),
            "--offer" => offer = Some(PathBuf::from(take_val(flag, inline, &mut iter)?)),
            "--lane" => lane = Some(take_val(flag, inline, &mut iter)?),
            "--arch" => arch = Some(take_val(flag, inline, &mut iter)?),
            "--path" => path = Some(take_val(flag, inline, &mut iter)?),
            "--file" => file = Some(PathBuf::from(take_val(flag, inline, &mut iter)?)),
            "--coordinate" => coordinate = Some(take_val(flag, inline, &mut iter)?),
            "--state-dir" => state_dir = Some(PathBuf::from(take_val(flag, inline, &mut iter)?)),
            _ => return Err(format!("unrecognized argument {s}")),
        }
    }

    let lane = lane.ok_or_else(|| "--lane is required".to_owned())?;
    if !matches!(lane.as_str(), "release" | "staging" | "dev") {
        return Err(format!("invalid lane {lane:?}"));
    }
    let arch = arch.ok_or_else(|| "--arch is required".to_owned())?;
    if !matches!(arch.as_str(), "x86_64" | "aarch64") {
        return Err(format!("invalid arch {arch:?}"));
    }
    Ok(VerifyTargetRequest {
        trust: trust.ok_or_else(|| "--trust is required".to_owned())?,
        offer: offer.ok_or_else(|| "--offer is required".to_owned())?,
        lane,
        arch,
        path: path.ok_or_else(|| "--path is required".to_owned())?,
        file: file.ok_or_else(|| "--file is required".to_owned())?,
        coordinate,
        state_dir,
    })
}

pub fn verify_target_with_pin(req: &VerifyTargetRequest, pin: &Root, now: u64) -> R<()> {
    if let Some(host_arch) = compiled_linux_arch()
        && req.arch != host_arch
    {
        return profile::refuse(
            "target-arch",
            format!(
                "requested arch {} does not match host {host_arch}",
                req.arch
            ),
        );
    }
    let trusted_root = match req.state_dir.as_deref() {
        Some(dir) => load_trusted_root(dir, pin)?,
        None => pin.clone(),
    };
    let trust_bytes =
        profile::read_bounded_regular_file(&req.trust, MAX_BUNDLE_BYTES, "trust bundle")?;
    let offer_bytes = profile::read_bounded_regular_file(&req.offer, MAX_OFFER_BYTES, "offer")?;
    let (_root, policy, policy_bytes) =
        verify_bundle_with_policy_bytes(&trust_bytes, &trusted_root, now)?;
    let offer = verify_linux_tree_offer(&offer_bytes, &policy, &req.lane, now)?;
    if req.lane == "release" {
        let Some(adv) = offer.advisories.first() else {
            return profile::refuse(
                "advisory-missing",
                "release offer must bind a security advisory",
            );
        };
        check_advisory_ref_canonical(adv)?;
    } else if let Some(adv) = offer.advisories.first() {
        check_advisory_ref_canonical(adv)?;
    }
    if let Some(ref coord) = req.coordinate
        && &offer.release.coordinate != coord
    {
        return profile::refuse(
            "pq-offer-mismatch",
            format!(
                "offer authorizes {}, not requested {coord}",
                offer.release.coordinate
            ),
        );
    }
    if let Some(dir) = req.state_dir.as_deref() {
        check_watermarks_for_target(
            dir,
            pin,
            &req.lane,
            &policy,
            &policy_bytes,
            &offer,
            &offer_bytes,
        )?;
    }
    check_target_file_for_arch(&offer, &req.path, &req.arch, &req.file)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitOfferRequest {
    pub trust: PathBuf,
    pub offer: PathBuf,
    pub lane: String,
    pub arch: String,
    pub path: String,
    pub file: PathBuf,
    pub state_dir: PathBuf,
    pub same_version_replace: bool,
    pub active_archive_sha256: Option<String>,
}

/// Internal entry point `solstone update --commit-offer ...`, invoked pre-activation
/// by the standalone Linux Journal installer after authenticating candidate bytes.
///
/// Exit codes:
/// - `0`: authenticated and persisted (or already persisted identically)
/// - `1`: refused (`refused: <code>: <detail>\n` on stderr)
/// - `2`: usage error
#[must_use]
pub fn run_commit_offer_cli(args: &[OsString]) -> (i32, String, String) {
    let parsed = match parse_commit_offer_args(args) {
        Ok(parsed) => parsed,
        Err(msg) => return (2, String::new(), format!("{msg}\n{COMMIT_OFFER_USAGE}")),
    };
    let pin = match active_root_pin() {
        Ok(pin) => pin,
        Err(err) => return (1, String::new(), format!("refused: {err}\n")),
    };
    let now = current_now_unix();
    match commit_offline_offer_with_pin(&parsed, &pin, now) {
        Ok(()) => (0, String::new(), String::new()),
        Err(err) => (1, String::new(), format!("refused: {err}\n")),
    }
}

fn parse_commit_offer_args(args: &[OsString]) -> Result<CommitOfferRequest, String> {
    let mut trust: Option<PathBuf> = None;
    let mut offer: Option<PathBuf> = None;
    let mut lane: Option<String> = None;
    let mut arch: Option<String> = None;
    let mut path: Option<String> = None;
    let mut file: Option<PathBuf> = None;
    let mut state_dir: Option<PathBuf> = None;
    let mut same_version_replace = false;
    let mut active_archive_sha256: Option<String> = None;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let Some(s) = arg.to_str() else {
            return Err("invalid non-utf8 argument".to_owned());
        };
        if s == "--commit-offer" {
            continue;
        }
        if s == "--same-version-replace" {
            if same_version_replace {
                return Err("--same-version-replace specified more than once".to_owned());
            }
            same_version_replace = true;
            continue;
        }
        if s.starts_with("--same-version-replace=") {
            return Err("--same-version-replace does not take a value".to_owned());
        }
        let take_val = |flag: &str,
                        inline: Option<&str>,
                        it: &mut std::slice::Iter<'_, OsString>|
         -> Result<String, String> {
            let v = match inline {
                Some(v) => v.to_owned(),
                None => it
                    .next()
                    .and_then(|x| x.to_str())
                    .map(str::to_owned)
                    .ok_or_else(|| format!("{flag} requires a value"))?,
            };
            if v.is_empty() {
                return Err(format!("{flag} requires a non-empty value"));
            }
            Ok(v)
        };
        let (flag, inline) = match s.split_once('=') {
            Some((k, v)) => (k, Some(v)),
            None => (s, None),
        };
        match flag {
            "--trust" => trust = Some(PathBuf::from(take_val(flag, inline, &mut iter)?)),
            "--offer" => offer = Some(PathBuf::from(take_val(flag, inline, &mut iter)?)),
            "--lane" => lane = Some(take_val(flag, inline, &mut iter)?),
            "--arch" => arch = Some(take_val(flag, inline, &mut iter)?),
            "--path" => path = Some(take_val(flag, inline, &mut iter)?),
            "--file" => file = Some(PathBuf::from(take_val(flag, inline, &mut iter)?)),
            "--state-dir" => state_dir = Some(PathBuf::from(take_val(flag, inline, &mut iter)?)),
            "--active-archive-sha256" => {
                if active_archive_sha256.is_some() {
                    return Err("--active-archive-sha256 specified more than once".to_owned());
                }
                let val = take_val(flag, inline, &mut iter)?;
                if !state::is_hex64(&val) {
                    return Err(
                        "--active-archive-sha256 must be 64 lowercase hex characters".to_owned(),
                    );
                }
                active_archive_sha256 = Some(val);
            }
            _ => return Err(format!("unrecognized argument {s}")),
        }
    }

    let lane = lane.ok_or_else(|| "--lane is required".to_owned())?;
    if !matches!(lane.as_str(), "release" | "staging" | "dev") {
        return Err(format!("invalid lane {lane:?}"));
    }
    let arch = arch.ok_or_else(|| "--arch is required".to_owned())?;
    if !matches!(arch.as_str(), "x86_64" | "aarch64") {
        return Err(format!("invalid arch {arch:?}"));
    }
    if same_version_replace && active_archive_sha256.is_none() {
        return Err("--same-version-replace requires --active-archive-sha256".to_owned());
    }
    if !same_version_replace && active_archive_sha256.is_some() {
        return Err("--active-archive-sha256 requires --same-version-replace".to_owned());
    }
    Ok(CommitOfferRequest {
        trust: trust.ok_or_else(|| "--trust is required".to_owned())?,
        offer: offer.ok_or_else(|| "--offer is required".to_owned())?,
        lane,
        arch,
        path: path.ok_or_else(|| "--path is required".to_owned())?,
        file: file.ok_or_else(|| "--file is required".to_owned())?,
        state_dir: state_dir.ok_or_else(|| "--state-dir is required".to_owned())?,
        same_version_replace,
        active_archive_sha256,
    })
}

pub fn commit_offline_offer_with_pin(req: &CommitOfferRequest, pin: &Root, now: u64) -> R<()> {
    if let Some(host_arch) = compiled_linux_arch()
        && req.arch != host_arch
    {
        return profile::refuse(
            "target-arch",
            format!(
                "requested arch {} does not match host {host_arch}",
                req.arch
            ),
        );
    }
    if req.same_version_replace && req.active_archive_sha256.is_none() {
        return profile::refuse(
            "offer-order-unknown",
            "same-version replacement requires active archive SHA-256",
        );
    }
    let trust_bytes =
        profile::read_bounded_regular_file(&req.trust, MAX_BUNDLE_BYTES, "trust bundle")?;
    let offer_bytes = profile::read_bounded_regular_file(&req.offer, MAX_OFFER_BYTES, "offer")?;
    commit_offline_offer(
        &req.state_dir,
        pin,
        &req.lane,
        &req.arch,
        &req.path,
        &req.file,
        &trust_bytes,
        &offer_bytes,
        now,
        if req.same_version_replace {
            req.active_archive_sha256.as_deref()
        } else {
            None
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use profile::{DAY, PolicySigner, Scope, SigningKey, TYP_POLICY, sign_offer, sign1};

    #[test]
    fn verify_target_cli_usage_errors_return_exit_2() {
        let (code, _, stderr) = run_verify_target_cli(&[OsString::from("--verify-target")]);
        assert_eq!(code, 2);
        assert!(stderr.contains("usage:"));

        let (code, _, _) =
            run_verify_target_cli(&[OsString::from("--verify-target"), OsString::from("--bogus")]);
        assert_eq!(code, 2);
    }

    #[test]
    fn verify_minisig_cli_verifies_prehashed_and_refuses_tamper_wrong_key_symlink_and_usage() {
        let (code, _, stderr) = run_verify_minisig_cli(&[OsString::from("--verify-minisig")]);
        assert_eq!(code, 2);
        assert!(stderr.contains("usage:"));

        let dir = tempfile::tempdir().unwrap();
        let kp = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let other = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let msg = b"{\"files\":{}}\n";
        let sig = minisign::sign(
            Some(&kp.pk),
            &kp.sk,
            std::io::Cursor::new(msg),
            Some("trusted comment"),
            None,
        )
        .unwrap()
        .into_string();
        let file = dir.path().join("manifest.json");
        let bad = dir.path().join("bad.json");
        let sig_file = dir.path().join("manifest.json.minisig");
        fs::write(&file, msg).unwrap();
        fs::write(&bad, b"{\"files\":{\"a\":\"b\"}}\n").unwrap();
        fs::write(&sig_file, sig.as_bytes()).unwrap();
        let pk_b64 = kp.pk.to_base64();

        let call = |pk: &str, f: &Path, s: &Path| {
            run_verify_minisig_cli(&[
                OsString::from("--verify-minisig"),
                OsString::from("--pubkey"),
                OsString::from(pk),
                OsString::from("--file"),
                f.as_os_str().to_os_string(),
                OsString::from("--sig"),
                s.as_os_str().to_os_string(),
            ])
        };
        assert_eq!(call(&pk_b64, &file, &sig_file).0, 0);
        assert_eq!(call(&pk_b64, &bad, &sig_file).0, 1);
        assert_eq!(call(&other.pk.to_base64(), &file, &sig_file).0, 1);
        assert_eq!(call("not-base64", &file, &sig_file).0, 1);
        #[cfg(unix)]
        {
            let link = dir.path().join("link.json");
            std::os::unix::fs::symlink(&file, &link).unwrap();
            assert_eq!(call(&pk_b64, &link, &sig_file).0, 1);
        }
    }

    #[test]
    fn verify_target_accepts_good_file_and_refuses_tamper_arch_symlink_and_revoked() {
        let dir = tempfile::tempdir().unwrap();
        let root = SigningKey::from_label("vt-root");
        let leaf1 = SigningKey::from_label("vt-leaf1");
        let leaf2 = SigningKey::from_label("vt-leaf2");
        let pin = Root::new(1, root.public_key.clone()).unwrap();
        let host_arch = compiled_linux_arch().unwrap_or("x86_64");
        let other_arch = if host_arch == "x86_64" {
            "aarch64"
        } else {
            "x86_64"
        };

        let target_bytes = b"verified-archive-payload";
        let adv_bytes = b"advisory-payload";
        let adv_sha = sha256(adv_bytes);
        let target_path = format!("solstone/release/2.0.101-r1/pkg-{host_arch}.tar.gz");
        let other_path = format!("solstone/release/2.0.101-r1/pkg-{other_arch}.tar.gz");

        let pol1 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 1,
            issued: 1000,
            expires: 1000 + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf1.kid,
                public_key: leaf1.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }],
            revoked: vec![],
        };
        let b1 = Bundle {
            policy: sign1(&root, TYP_POLICY, &pol1.to_payload()).unwrap(),
            transitions: vec![],
        }
        .encode();
        let mut targets = vec![
            Target {
                path: target_path.clone(),
                kind: "archive".to_owned(),
                arch: host_arch.to_owned(),
                length: target_bytes.len() as u64,
                sha256: sha256(target_bytes),
            },
            Target {
                path: other_path.clone(),
                kind: "archive".to_owned(),
                arch: other_arch.to_owned(),
                length: target_bytes.len() as u64,
                sha256: sha256(target_bytes),
            },
        ];
        targets.sort_by(|a, b| a.path.cmp(&b.path));
        let offer = Offer {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lane: "release".to_owned(),
            policy_generation: 1,
            sequence: 5,
            issued: 1000,
            expires: 1000 + 10 * DAY,
            release: Release::new([2, 0, 101], 1),
            targets,
            advisories: vec![AdvisoryRef {
                path: format!("security/advisories/{}.json", hex(&adv_sha)),
                length: adv_bytes.len() as u64,
                sha256: adv_sha,
                sequence: 1,
            }],
        };
        let o1 = sign_offer(&leaf1, &offer).unwrap();

        let trust_file = dir.path().join("trust.cbor");
        let offer_file = dir.path().join("offer.cose");
        let good_file = dir.path().join("good.tar.gz");
        let bad_file = dir.path().join("bad.tar.gz");
        fs::write(&trust_file, &b1).unwrap();
        fs::write(&offer_file, &o1).unwrap();
        fs::write(&good_file, target_bytes).unwrap();
        fs::write(&bad_file, b"verified-archive-payloae").unwrap();

        let base_req = VerifyTargetRequest {
            trust: trust_file.clone(),
            offer: offer_file.clone(),
            lane: "release".to_owned(),
            arch: host_arch.to_owned(),
            path: target_path.clone(),
            file: good_file.clone(),
            coordinate: Some("2.0.101-r1".to_owned()),
            state_dir: Some(dir.path().to_path_buf()),
        };
        verify_target_with_pin(&base_req, &pin, 1100).unwrap();

        // Tampered byte refused.
        let mut r = base_req.clone();
        r.file = bad_file;
        assert_eq!(
            verify_target_with_pin(&r, &pin, 1100).unwrap_err().code,
            "target-mismatch"
        );

        // Wrong arch target refused.
        let mut r = base_req.clone();
        r.path = other_path;
        assert_eq!(
            verify_target_with_pin(&r, &pin, 1100).unwrap_err().code,
            "target-arch"
        );

        // Wrong coordinate refused.
        let mut r = base_req.clone();
        r.coordinate = Some("2.0.102-r1".to_owned());
        assert_eq!(
            verify_target_with_pin(&r, &pin, 1100).unwrap_err().code,
            "pq-offer-mismatch"
        );

        // Expired offer refused.
        assert_eq!(
            verify_target_with_pin(&base_req, &pin, 1000 + 10 * DAY)
                .unwrap_err()
                .code,
            "offer-expired"
        );

        // Symlink file refused.
        #[cfg(unix)]
        {
            let link = dir.path().join("link.tar.gz");
            std::os::unix::fs::symlink(&good_file, &link).unwrap();
            let mut r = base_req.clone();
            r.file = link;
            assert_eq!(
                verify_target_with_pin(&r, &pin, 1100).unwrap_err().code,
                "target-not-regular"
            );
        }

        // Release offer without advisory refused even on empty state.
        let mut no_adv = offer.clone();
        no_adv.advisories.clear();
        let no_adv_file = dir.path().join("no-adv.cose");
        fs::write(&no_adv_file, sign_offer(&leaf1, &no_adv).unwrap()).unwrap();
        let mut r = base_req.clone();
        r.offer = no_adv_file;
        assert_eq!(
            verify_target_with_pin(&r, &pin, 1100).unwrap_err().code,
            "advisory-missing"
        );

        // Persisted policy gen 2 revoking leaf1 rejects older trust bundle & leaf1 offer.
        let pol2 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 2,
            issued: 1050,
            expires: 1050 + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf2.kid,
                public_key: leaf2.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }],
            revoked: vec![leaf1.kid],
        };
        let b2 = Bundle {
            policy: sign1(&root, TYP_POLICY, &pol2.to_payload()).unwrap(),
            transitions: vec![],
        }
        .encode();
        let (vr2, vp2, vp2_bytes) = verify_bundle_with_policy_bytes(&b2, &pin, 1100).unwrap();
        commit_verified_trust(dir.path(), &pin, &b2, &vr2, &vp2, &vp2_bytes).unwrap();
        assert_eq!(
            verify_target_with_pin(&base_req, &pin, 1100)
                .unwrap_err()
                .code,
            "policy-rollback"
        );
        let trust2 = dir.path().join("trust2.cbor");
        fs::write(&trust2, &b2).unwrap();
        let mut r = base_req;
        r.trust = trust2;
        assert_eq!(
            verify_target_with_pin(&r, &pin, 1100).unwrap_err().code,
            "signer-revoked"
        );
    }

    #[test]
    fn verify_trust_cli_commits_first_use_and_persists_revocation_before_offer() {
        let (code, _, stderr) = run_verify_trust_cli(&[OsString::from("--verify-trust")]);
        assert_eq!(code, 2);
        assert!(stderr.contains("--verify-trust --trust"));

        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("owner-data");
        // Empty state (first use without prior update-auth/state.json or parent dir).
        let root = SigningKey::from_label("vtr-root");
        let leaf1 = SigningKey::from_label("vtr-leaf1");
        let leaf2 = SigningKey::from_label("vtr-leaf2");
        let pin = Root::new(1, root.public_key.clone()).unwrap();
        let scope = vec![Scope {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lanes: vec!["release".to_owned()],
            arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
        }];
        let pol1 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 1,
            issued: 1000,
            expires: 1000 + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf1.kid,
                public_key: leaf1.public_key.clone(),
                role: "release".to_owned(),
                scopes: scope.clone(),
            }],
            revoked: vec![],
        };
        let b1_path = dir.path().join("t1.cbor");
        fs::write(
            &b1_path,
            Bundle {
                policy: sign1(&root, TYP_POLICY, &pol1.to_payload()).unwrap(),
                transitions: vec![],
            }
            .encode(),
        )
        .unwrap();
        verify_and_commit_trust_with_pin(
            &VerifyTrustRequest {
                trust: b1_path.clone(),
                state_dir: data.clone(),
            },
            &pin,
            1100,
        )
        .unwrap();
        assert_eq!(
            read_state(&data, &pin).unwrap().unwrap().policy_generation,
            1
        );

        // Gen-2 revoking leaf1 commits before any offer exists; rollback to gen-1 then refuses.
        let pol2 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 2,
            issued: 1050,
            expires: 1050 + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf2.kid,
                public_key: leaf2.public_key.clone(),
                role: "release".to_owned(),
                scopes: scope,
            }],
            revoked: vec![leaf1.kid],
        };
        let b2_path = dir.path().join("t2.cbor");
        fs::write(
            &b2_path,
            Bundle {
                policy: sign1(&root, TYP_POLICY, &pol2.to_payload()).unwrap(),
                transitions: vec![],
            }
            .encode(),
        )
        .unwrap();
        verify_and_commit_trust_with_pin(
            &VerifyTrustRequest {
                trust: b2_path,
                state_dir: data.clone(),
            },
            &pin,
            1100,
        )
        .unwrap();
        assert_eq!(
            read_state(&data, &pin).unwrap().unwrap().policy_generation,
            2
        );
        assert_eq!(
            verify_and_commit_trust_with_pin(
                &VerifyTrustRequest {
                    trust: b1_path,
                    state_dir: data,
                },
                &pin,
                1100,
            )
            .unwrap_err()
            .code,
            "policy-rollback"
        );
    }

    #[test]
    fn commit_offer_cli_usage_errors_and_inline_flag_rejected() {
        let base: Vec<OsString> = [
            "--commit-offer",
            "--trust",
            "/var/tmp/t",
            "--offer",
            "/var/tmp/o",
            "--lane",
            "release",
            "--arch",
            "x86_64",
            "--path",
            "solstone-journal/release/2.0.103/solstone-journal-2.0.103-linux-x86_64.tar.gz",
            "--file",
            "/var/tmp/f",
            "--state-dir",
            "/var/tmp/s",
        ]
        .into_iter()
        .map(OsString::from)
        .collect();

        // Missing required args.
        let (code, _, stderr) = run_commit_offer_cli(&[OsString::from("--commit-offer")]);
        assert_eq!(code, 2);
        assert!(stderr.contains("usage:"));

        // Inline value on boolean --same-version-replace rejected with exit 2.
        let mut inline_svr = base.clone();
        inline_svr.push(OsString::from("--same-version-replace=true"));
        assert_eq!(run_commit_offer_cli(&inline_svr).0, 2);

        // Unpaired --same-version-replace rejected with exit 2.
        let mut unpaired_svr = base.clone();
        unpaired_svr.push(OsString::from("--same-version-replace"));
        assert_eq!(run_commit_offer_cli(&unpaired_svr).0, 2);

        // Unpaired --active-archive-sha256 rejected with exit 2.
        let mut unpaired_sha = base.clone();
        unpaired_sha.push(OsString::from("--active-archive-sha256"));
        unpaired_sha.push(OsString::from("a".repeat(64)));
        assert_eq!(run_commit_offer_cli(&unpaired_sha).0, 2);

        // Malformed / uppercase / short --active-archive-sha256 rejected with exit 2.
        for bad in ["short", &"A".repeat(64), &"g".repeat(64)] {
            let mut bad_sha = base.clone();
            bad_sha.push(OsString::from("--same-version-replace"));
            bad_sha.push(OsString::from("--active-archive-sha256"));
            bad_sha.push(OsString::from(bad));
            assert_eq!(run_commit_offer_cli(&bad_sha).0, 2, "bad={bad}");
        }

        // Duplicate --same-version-replace rejected with exit 2.
        let mut dup_svr = base;
        dup_svr.push(OsString::from("--same-version-replace"));
        dup_svr.push(OsString::from("--same-version-replace"));
        dup_svr.push(OsString::from("--active-archive-sha256"));
        dup_svr.push(OsString::from("a".repeat(64)));
        assert_eq!(run_commit_offer_cli(&dup_svr).0, 2);
    }
}
