// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The dual-signed Linux release catalogue, read and verified in-process.
//!
//! Checking for an update fetches `trust.cbor` and the lane's ML-DSA-65
//! `offer.cose`, verifies the trust bundle (persisting root transitions and
//! policy revocations immediately), verifies `offer.cose`, enforces mandatory
//! security-advisory binding on `release`, confirms `latest` agrees with the
//! offered coordinate, verifies `platform.json` and `platform.json.minisig`
//! against both `offer.targets` and the compiled minisign platform release key,
//! cross-checks `installer` and `bootstrap` digests against `offer.targets`,
//! verifies the bound immutable security advisory against both `offer` and
//! minisign, and only then commits the lane's offer/advisory/release watermarks.
//! It runs no downloaded code.

use std::path::Path;
use std::sync::Mutex;

use minisign::PublicKey;

use crate::auth::{
    MAX_ADVISORY_BYTES, MAX_ADVISORY_SIG_BYTES, MAX_BUNDLE_BYTES, MAX_OFFER_BYTES, Root,
    TRUST_BUNDLE_PATH, VerifiedAdvisoryCommit, VerifiedPqAuthorization, active_root_pin,
    check_advisory_ref_canonical, check_target_bytes, commit_verified_offer, commit_verified_trust,
    current_now_unix, hex, load_trusted_root, offer_origin_path, parse_semver_tuple, sha256,
    verify_bundle_with_policy_bytes, verify_linux_tree_offer,
};
use crate::fetch::{FetchError, download_bytes, download_bytes_checked, update_origin};

const LATEST_MAX_BYTES: u64 = 86;
const MANIFEST_MAX_BYTES: u64 = 4 * 1024 * 1024;
const SIGNATURE_MAX_BYTES: u64 = MAX_ADVISORY_SIG_BYTES as u64;
const ADVISORY_MAX_BYTES: u64 = MAX_ADVISORY_BYTES as u64;
const MAX_DIGITS: usize = 20;

/// What a verified catalogue says is current on a lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueListing {
    /// The catalogue coordinate, such as `2.0.59-r1`.
    pub platform_version: String,
    pub journal_version: String,
    pub desktop_version: Option<String>,
    /// The installer copy published beside this catalogue, as the signed
    /// catalogue names it.
    pub installer: Option<InstallerCopy>,
    /// The standalone journal bootstrap script named in `components.journal.provenance.bootstrap`.
    pub bootstrap: Option<BootstrapCopy>,
    /// Verified ML-DSA-65 authorization material for this catalogue.
    pub pq: Option<VerifiedPqAuthorization>,
}

/// An installer copy a signed catalogue names: published at
/// `solstone/<lane>/<coordinate>/<filename>` on the update origin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallerCopy {
    pub filename: String,
    pub sha256: String,
    pub revision: u64,
}

/// A standalone journal bootstrap copy named in `platform.json`: published at
/// `solstone-journal/<lane>/<journal_version>/<filename>` on the update origin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootstrapCopy {
    pub filename: String,
    pub url: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueRefusal {
    pub code: &'static str,
    pub message: String,
}

impl CatalogueRefusal {
    pub(crate) fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Where the update check learns the latest release. The only production
/// implementation, [`RealPlatformCatalogue`], dual-verifies before it answers.
pub trait PlatformCatalogue: Send + Sync {
    fn listing(
        &self,
        lane: &str,
        version: Option<&str>,
    ) -> Result<CatalogueListing, CatalogueRefusal>;
    fn listing_for(
        &self,
        _locale: &str,
        lane: &str,
        version: Option<&str>,
    ) -> Result<CatalogueListing, CatalogueRefusal> {
        self.listing(lane, version)
    }
}

/// Reads one catalogue or authorization document by its origin-root path
/// (leading `/`).
pub trait CatalogueBytes {
    fn get(&self, path: &str, max_bytes: u64) -> std::io::Result<Vec<u8>>;

    fn get_checked(&self, path: &str, max_bytes: u64) -> Result<Vec<u8>, FetchError> {
        self.get(path, max_bytes).map_err(|err| match err.kind() {
            std::io::ErrorKind::ConnectionRefused
            | std::io::ErrorKind::ConnectionReset
            | std::io::ErrorKind::ConnectionAborted
            | std::io::ErrorKind::NotConnected
            | std::io::ErrorKind::TimedOut
            | std::io::ErrorKind::AddrNotAvailable
            | std::io::ErrorKind::HostUnreachable
            | std::io::ErrorKind::NetworkUnreachable => FetchError::Offline(err.to_string()),
            std::io::ErrorKind::NotFound => FetchError::HttpStatus(404),
            _ => {
                let msg = err.to_string();
                if msg == "404" || msg.contains("status 404") {
                    FetchError::HttpStatus(404)
                } else {
                    FetchError::Invalid(msg)
                }
            }
        })
    }
}

struct HttpCatalogueBytes;

impl CatalogueBytes for HttpCatalogueBytes {
    fn get(&self, path: &str, max_bytes: u64) -> std::io::Result<Vec<u8>> {
        let (origin, host) = update_origin();
        download_bytes(&format!("{origin}{path}"), host, max_bytes)
    }

    fn get_checked(&self, path: &str, max_bytes: u64) -> Result<Vec<u8>, FetchError> {
        let (origin, host) = update_origin();
        download_bytes_checked(&format!("{origin}{path}"), host, max_bytes)
    }
}

pub struct RealPlatformCatalogue;

impl PlatformCatalogue for RealPlatformCatalogue {
    fn listing(
        &self,
        lane: &str,
        version: Option<&str>,
    ) -> Result<CatalogueListing, CatalogueRefusal> {
        self.listing_for(solstone_core_cli_copy::ENGLISH, lane, version)
    }

    fn listing_for(
        &self,
        locale: &str,
        lane: &str,
        version: Option<&str>,
    ) -> Result<CatalogueListing, CatalogueRefusal> {
        let key = crate::fetch::update_platform_key().ok_or_else(|| {
            CatalogueRefusal::new(
                "pin-invalid",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.catalogue.key",
                    &[],
                ),
            )
        })?;
        let pq_pin = active_root_pin().map_err(|err| {
            CatalogueRefusal::new(
                "pin-invalid",
                format!("update authorization root pin is invalid: {}", err.detail),
            )
        })?;
        let data_dir = crate::owner_data_dir();
        let now_unix = current_now_unix();
        verified_dual_listing_in(
            locale,
            &HttpCatalogueBytes,
            &key,
            &pq_pin,
            data_dir.as_deref(),
            now_unix,
            lane,
            version,
        )
    }
}

/// The answer a scheduled check last got. Reading it never touches the network,
/// so what reads it leaves no trace at the update origin.
#[derive(Debug, Default)]
pub struct StoredCatalogue {
    answer: Mutex<Option<StoredAnswer>>,
}

#[derive(Debug)]
struct StoredAnswer {
    lane: String,
    listing: Result<CatalogueListing, CatalogueRefusal>,
}

impl StoredCatalogue {
    pub const fn new() -> Self {
        Self {
            answer: Mutex::new(None),
        }
    }

    /// Ask `source` and keep what it says, a refusal included. Returns whether
    /// it answered with a verified listing.
    pub fn refresh(&self, source: &dyn PlatformCatalogue, lane: &str) -> bool {
        let listing = source.listing(lane, None);
        let verified = listing.is_ok();
        *self.answer.lock().unwrap_or_else(|p| p.into_inner()) = Some(StoredAnswer {
            lane: lane.to_owned(),
            listing,
        });
        verified
    }
}

impl PlatformCatalogue for StoredCatalogue {
    fn listing(
        &self,
        lane: &str,
        version: Option<&str>,
    ) -> Result<CatalogueListing, CatalogueRefusal> {
        let answer = self.answer.lock().unwrap_or_else(|p| p.into_inner());
        match answer.as_ref() {
            Some(answer) if version.is_none() && answer.lane == lane => answer.listing.clone(),
            _ => Err(CatalogueRefusal::new(
                "update-check-pending",
                "the journal has not checked for updates yet.",
            )),
        }
    }
}

const MAX_POLICY_RACE_RETRIES: usize = 3;

/// Fetch and dual-verify the catalogue for `lane` under both ML-DSA-65
/// (`solpbc-update-auth/1`) and native Ed25519 minisign.
///
/// If a concurrent process advances the persisted policy between Stage-1 trust
/// commit and Stage-2 offer commit (`policy-stale`), retries from the start up
/// to [`MAX_POLICY_RACE_RETRIES`] attempts so stale or revoked-leaf offers can
/// never be committed.
#[allow(clippy::too_many_arguments)]
pub fn verified_dual_listing_in(
    locale: &str,
    bytes: &dyn CatalogueBytes,
    key: &PublicKey,
    pq_pin: &Root,
    data_dir: Option<&Path>,
    now_unix: u64,
    lane: &str,
    version: Option<&str>,
) -> Result<CatalogueListing, CatalogueRefusal> {
    if !matches!(lane, "release" | "staging" | "dev") {
        return Err(CatalogueRefusal::new(
            "lane-invalid",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.sol.update.catalogue.lane",
                [("lane", &(lane))],
            ),
        ));
    }
    if let Some(v) = version
        && !is_catalogue_coordinate(v)
    {
        return Err(CatalogueRefusal::new(
            "version-invalid",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.version",
                &[],
            ),
        ));
    }

    let mut last_err = None;
    for _ in 0..MAX_POLICY_RACE_RETRIES {
        match verified_dual_listing_once(
            locale, bytes, key, pq_pin, data_dir, now_unix, lane, version,
        ) {
            Ok(listing) => return Ok(listing),
            Err(err) if err.code == "policy-stale" => last_err = Some(err),
            Err(err) => return Err(err),
        }
    }
    Err(last_err.unwrap_or_else(|| {
        CatalogueRefusal::new(
            "policy-stale",
            "persisted policy changed repeatedly before offer commit",
        )
    }))
}

#[allow(clippy::too_many_arguments)]
fn verified_dual_listing_once(
    locale: &str,
    bytes: &dyn CatalogueBytes,
    key: &PublicKey,
    pq_pin: &Root,
    data_dir: Option<&Path>,
    now_unix: u64,
    lane: &str,
    version: Option<&str>,
) -> Result<CatalogueListing, CatalogueRefusal> {
    let trust_bytes = fetch_pq(locale, bytes, TRUST_BUNDLE_PATH, MAX_BUNDLE_BYTES as u64)?;

    let trusted_root = match data_dir {
        Some(dir) => {
            load_trusted_root(dir, pq_pin).map_err(|e| CatalogueRefusal::new(e.code, e.detail))?
        }
        None => pq_pin.clone(),
    };
    let (verified_root, policy, policy_bytes) =
        verify_bundle_with_policy_bytes(&trust_bytes, &trusted_root, now_unix)
            .map_err(|e| CatalogueRefusal::new(e.code, e.detail))?;

    // Stage 1 watermark commit: authenticate and persist trust.cbor BEFORE
    // fetching offer.cose so a stopped promotion, missing offer (404), server
    // error, or offline interruption never drops a newer policy revocation or
    // root transition.
    let cached_trust_path = match data_dir {
        Some(dir) => Some(
            commit_verified_trust(
                dir,
                pq_pin,
                &trust_bytes,
                &verified_root,
                &policy,
                &policy_bytes,
            )
            .map_err(|e| CatalogueRefusal::new(e.code, e.detail))?,
        ),
        None => None,
    };

    let offer_path = offer_origin_path(lane);
    let offer_bytes = fetch_pq(locale, bytes, &offer_path, MAX_OFFER_BYTES as u64)?;

    let offer = verify_linux_tree_offer(&offer_bytes, &policy, lane, now_unix)
        .map_err(|e| CatalogueRefusal::new(e.code, e.detail))?;
    if offer.release.revision == 0 {
        return Err(CatalogueRefusal::new(
            "release-coordinate",
            "linux tree offer must carry a positive catalogue revision",
        ));
    }

    // Release lane requires an advisory from first admission, even with no
    // previously persisted advisory in state.json.
    if lane == "release" && offer.advisories.len() != 1 {
        return Err(CatalogueRefusal::new(
            "advisory-missing",
            "release offer must bind a security advisory",
        ));
    }
    if let Some(adv_ref) = offer.advisories.first() {
        check_advisory_ref_canonical(adv_ref)
            .map_err(|e| CatalogueRefusal::new(e.code, e.detail))?;
    }

    // Always enforce the lane cutover rule (`latest` == authorized offer),
    // including for explicit `--version` requests, so a pinned request cannot
    // select a candidate whose offer landed before `latest` promotion finished.
    let latest = fetch_catalogue(
        locale,
        bytes,
        &format!("/solstone/{lane}/latest"),
        LATEST_MAX_BYTES,
    )?;
    let parsed_latest = parse_latest(locale, &latest)?;
    if parsed_latest != offer.release.coordinate {
        return Err(CatalogueRefusal::new(
            "pq-offer-mismatch",
            format!(
                "lane pointer {parsed_latest} does not match authorized offer {}",
                offer.release.coordinate
            ),
        ));
    }

    let offer_journal_ver = offer.release.version_string();
    let resolved = match version {
        None => parsed_latest,
        Some(v) if v == parsed_latest => parsed_latest,
        Some(v) if !v.contains("-r") && v == offer_journal_ver => parsed_latest,
        Some(v) => {
            return Err(CatalogueRefusal::new(
                "pq-version-not-offered",
                format!(
                    "requested version {v} is not the active authorized release ({})",
                    offer.release.coordinate
                ),
            ));
        }
    };

    let catalogue_rel = format!("solstone/{lane}/{resolved}/platform.json");
    let sig_rel = format!("solstone/{lane}/{resolved}/platform.json.minisig");
    let manifest = fetch_catalogue(
        locale,
        bytes,
        &format!("/{catalogue_rel}"),
        MANIFEST_MAX_BYTES,
    )?;
    let signature = fetch_catalogue(locale, bytes, &format!("/{sig_rel}"), SIGNATURE_MAX_BYTES)?;

    verify_typed_any_target(&offer, &catalogue_rel, "catalogue", &manifest)?;
    verify_typed_any_target(&offer, &sig_rel, "signature", &signature)?;

    solstone_core_installed_payload::verify_prehashed_signature_with(
        key,
        &manifest,
        Path::new("platform.json.minisig"),
        &signature,
    )
    .map_err(|_| {
        CatalogueRefusal::new(
            "signature-invalid",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.signature",
                &[],
            ),
        )
    })?;

    let mut listing = read_manifest(locale, &manifest, key, lane, &resolved)?;
    if listing.platform_version != offer.release.coordinate
        || listing.journal_version != offer_journal_ver
    {
        return Err(CatalogueRefusal::new(
            "pq-offer-mismatch",
            "catalogue release coordinates disagree with the authorized offer",
        ));
    }

    let installer_rel = format!("solstone/{lane}/{resolved}/install.sh");
    let installer_target = offer.find_target(&installer_rel);
    let installer_length = match (&listing.installer, installer_target) {
        (Some(copy), Some(target)) => {
            if target.kind != "installer"
                || target.arch != "any"
                || hex(&target.sha256) != copy.sha256
            {
                return Err(CatalogueRefusal::new(
                    "pq-offer-mismatch",
                    "catalogue installer copy does not match the authorized offer",
                ));
            }
            Some(target.length)
        }
        (Some(_), None) | (None, Some(_)) => {
            return Err(CatalogueRefusal::new(
                "pq-offer-mismatch",
                "catalogue installer declaration does not match the authorized offer",
            ));
        }
        (None, None) => None,
    };

    let bootstrap_rel = format!(
        "solstone-journal/{lane}/{}/solstone-journal-{}-install.sh",
        listing.journal_version, listing.journal_version
    );
    let bootstrap_target = offer.find_target(&bootstrap_rel);
    let bootstrap_length = match (&listing.bootstrap, bootstrap_target) {
        (Some(copy), Some(target)) => {
            if target.kind != "bootstrap"
                || target.arch != "any"
                || hex(&target.sha256) != copy.sha256
            {
                return Err(CatalogueRefusal::new(
                    "pq-offer-mismatch",
                    "catalogue journal bootstrap does not match the authorized offer",
                ));
            }
            Some(target.length)
        }
        (Some(_), None) | (None, Some(_)) => {
            return Err(CatalogueRefusal::new(
                "pq-offer-mismatch",
                "catalogue journal bootstrap declaration does not match the authorized offer",
            ));
        }
        (None, None) => None,
    };

    let mut advisory_sequence = None;
    let mut advisory_path = None;
    let mut advisory_linux_floor = None;
    let mut advisory_document = None;
    let mut advisory_signature = None;

    if let Some(adv_ref) = offer.advisories.first() {
        if adv_ref.length > ADVISORY_MAX_BYTES {
            return Err(CatalogueRefusal::new(
                "advisory-too-large",
                "bound security advisory exceeds maximum size",
            ));
        }
        let doc = fetch_advisory(
            locale,
            bytes,
            &format!("/{}", adv_ref.path),
            ADVISORY_MAX_BYTES,
        )?;
        if doc.len() as u64 != adv_ref.length || sha256(&doc) != adv_ref.sha256 {
            return Err(CatalogueRefusal::new(
                "advisory-mismatch",
                "fetched security advisory does not match the authorized offer",
            ));
        }
        let sig = fetch_advisory(
            locale,
            bytes,
            &format!("/{}.minisig", adv_ref.path),
            SIGNATURE_MAX_BYTES,
        )?;
        let verified = crate::advisory::verify(&doc, &sig, key, now_unix, None).map_err(|err| {
            let code = match err {
                crate::advisory::AdvisoryRefusal::Expired => "advisory-expired",
                crate::advisory::AdvisoryRefusal::SignatureInvalid => "advisory-signature-invalid",
                crate::advisory::AdvisoryRefusal::SchemaInvalid => "advisory-schema-invalid",
                crate::advisory::AdvisoryRefusal::Replayed => "advisory-rollback",
                crate::advisory::AdvisoryRefusal::PinInvalid => "pin-invalid",
                crate::advisory::AdvisoryRefusal::FetchFailed => "fetch-failed",
            };
            CatalogueRefusal::new(
                code,
                format!("security advisory verification failed ({code})"),
            )
        })?;
        if verified.sequence != adv_ref.sequence {
            return Err(CatalogueRefusal::new(
                "advisory-sequence-mismatch",
                format!(
                    "security advisory sequence {} does not match offer sequence {}",
                    verified.sequence, adv_ref.sequence
                ),
            ));
        }
        advisory_sequence = Some(verified.sequence);
        advisory_path = Some(adv_ref.path.clone());
        advisory_linux_floor = verified.journal.get("linux").map(|f| f.fixed_in.clone());
        advisory_document = Some(doc);
        advisory_signature = Some(sig);
    }

    let desktop_tuple = listing
        .desktop_version
        .as_deref()
        .and_then(parse_semver_tuple);

    // Stage 2 watermark commit: only after offer, latest, catalogue, minisign,
    // cross-field digests, and mandatory advisory all pass.
    let cached_offer_path = match data_dir {
        Some(dir) => {
            let adv_commit = match (
                advisory_sequence,
                advisory_document.as_deref(),
                advisory_signature.as_deref(),
            ) {
                (Some(sequence), Some(document), Some(signature)) => Some(VerifiedAdvisoryCommit {
                    sequence,
                    document,
                    signature,
                }),
                _ => None,
            };
            Some(
                commit_verified_offer(
                    dir,
                    pq_pin,
                    lane,
                    &policy,
                    &policy_bytes,
                    &offer_bytes,
                    &offer,
                    adv_commit,
                    desktop_tuple,
                )
                .map_err(|e| CatalogueRefusal::new(e.code, e.detail))?,
            )
        }
        None => None,
    };

    listing.pq = Some(VerifiedPqAuthorization {
        offer_sha256: hex(&sha256(&offer_bytes)),
        offer_sequence: offer.sequence,
        policy_generation: policy.generation,
        trust_bytes,
        offer_bytes,
        cached_trust_path,
        cached_offer_path,
        installer_length,
        bootstrap_length,
        advisory_sequence,
        advisory_path,
        advisory_linux_floor,
        advisory_document,
        advisory_signature,
    });
    Ok(listing)
}

fn verify_typed_any_target(
    offer: &crate::auth::Offer,
    path: &str,
    expected_kind: &str,
    bytes: &[u8],
) -> Result<(), CatalogueRefusal> {
    let Some(target) = offer.find_target(path) else {
        return Err(CatalogueRefusal::new(
            "target-missing",
            format!("authorized offer does not name {path}"),
        ));
    };
    if target.kind != expected_kind {
        return Err(CatalogueRefusal::new(
            "pq-offer-mismatch",
            format!(
                "authorized target {path} has unexpected kind {}",
                target.kind
            ),
        ));
    }
    if target.arch != "any" {
        return Err(CatalogueRefusal::new(
            "target-arch",
            format!("authorized target {path} must have arch any"),
        ));
    }
    check_target_bytes(offer, path, bytes).map_err(|e| CatalogueRefusal::new(e.code, e.detail))
}

fn fetch_pq(
    locale: &str,
    bytes: &dyn CatalogueBytes,
    path: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, CatalogueRefusal> {
    bytes.get_checked(path, max_bytes).map_err(|err| match err {
        FetchError::Offline(_) => CatalogueRefusal::new(
            "fetch-failed",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.download",
                &[],
            ),
        ),
        FetchError::HttpStatus(404) => CatalogueRefusal::new(
            "pq-missing",
            "update authorization metadata is missing on the update origin.",
        ),
        FetchError::HttpStatus(status) => CatalogueRefusal::new(
            "pq-unavailable",
            format!("update authorization metadata returned status {status}."),
        ),
        FetchError::Invalid(msg) => CatalogueRefusal::new("pq-unavailable", msg),
    })
}

fn fetch_catalogue(
    locale: &str,
    bytes: &dyn CatalogueBytes,
    path: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, CatalogueRefusal> {
    bytes.get_checked(path, max_bytes).map_err(|err| match err {
        FetchError::Offline(_) => CatalogueRefusal::new(
            "fetch-failed",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.download",
                &[],
            ),
        ),
        FetchError::HttpStatus(status) => CatalogueRefusal::new(
            "catalogue-unavailable",
            format!("release catalogue fetch failed with status {status}."),
        ),
        FetchError::Invalid(msg) => CatalogueRefusal::new("catalogue-unavailable", msg),
    })
}

fn fetch_advisory(
    locale: &str,
    bytes: &dyn CatalogueBytes,
    path: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, CatalogueRefusal> {
    bytes.get_checked(path, max_bytes).map_err(|err| match err {
        FetchError::Offline(_) => CatalogueRefusal::new(
            "fetch-failed",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.download",
                &[],
            ),
        ),
        FetchError::HttpStatus(404) => CatalogueRefusal::new(
            "advisory-missing",
            "bound security advisory is missing on the update origin.",
        ),
        FetchError::HttpStatus(status) => CatalogueRefusal::new(
            "advisory-unavailable",
            format!("bound security advisory returned status {status}."),
        ),
        FetchError::Invalid(msg) => CatalogueRefusal::new("advisory-unavailable", msg),
    })
}

fn parse_latest(locale: &str, bytes: &[u8]) -> Result<String, CatalogueRefusal> {
    let text = std::str::from_utf8(bytes).ok();
    let coordinate = text
        .map(|text| {
            text.strip_suffix("\r\n")
                .or_else(|| text.strip_suffix('\n'))
                .unwrap_or(text)
        })
        .filter(|coordinate| is_catalogue_coordinate(coordinate));
    coordinate.map(str::to_owned).ok_or_else(|| {
        CatalogueRefusal::new(
            "latest-invalid",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.latest",
                &[],
            ),
        )
    })
}

fn read_manifest(
    locale: &str,
    bytes: &[u8],
    key: &PublicKey,
    lane: &str,
    resolved: &str,
) -> Result<CatalogueListing, CatalogueRefusal> {
    let invalid = |message| CatalogueRefusal::new("schema-invalid", message);
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| {
        invalid(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.catalogue.schema.not.json",
            &[],
        ))
    })?;
    if value["protocol_version"].as_u64() != Some(1) {
        return Err(invalid(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.catalogue.schema.unsupported.protocol",
            &[],
        )));
    }
    let version = value["version"].as_str().ok_or_else(|| {
        invalid(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.catalogue.schema.no.version",
            &[],
        ))
    })?;
    let journal = value["components"]["journal"]["version"]
        .as_str()
        .ok_or_else(|| {
            invalid(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.schema.no.journal.version",
                &[],
            ))
        })?;
    let desktop_version = match value["components"]["desktop"]["version"].as_str() {
        Some(v) if is_canonical_version(v) => Some(v.to_owned()),
        Some(_) => {
            return Err(invalid(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.schema.bad.desktop.version",
                &[],
            )));
        }
        None => None,
    };
    let coordinate = match value["schema_version"].as_u64() {
        Some(1) if value.get("catalogue_revision").is_none() => version.to_owned(),
        Some(2) => match value["catalogue_revision"].as_u64() {
            Some(revision) if revision > 0 && version == journal => {
                format!("{version}-r{revision}")
            }
            _ => {
                return Err(invalid(solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.catalogue.schema.bad.catalogue.revision",
                    &[],
                )));
            }
        },
        _ => {
            return Err(invalid(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.schema.unsupported.schema",
                &[],
            )));
        }
    };
    if !is_canonical_version(version) || !is_canonical_version(journal) {
        return Err(invalid(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.catalogue.schema.bad.version",
            &[],
        )));
    }
    if coordinate != resolved || value["lane"].as_str() != Some(lane) {
        return Err(CatalogueRefusal::new(
            "release-coherence",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.release",
                &[],
            ),
        ));
    }
    let installer = match value.get("installer") {
        None => None,
        Some(block) if value["schema_version"].as_u64() == Some(2) => {
            Some(read_installer_copy(block).ok_or_else(|| {
                invalid(solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.catalogue.schema.bad.installer",
                    &[],
                ))
            })?)
        }
        Some(_) => {
            return Err(invalid(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema",
                &[],
            )));
        }
    };
    let bootstrap = match value["components"]["journal"]["provenance"].get("bootstrap") {
        None => None,
        Some(block) => Some(read_bootstrap_copy(block, lane, journal).ok_or_else(|| {
            invalid("journal bootstrap provenance in catalogue is malformed".to_owned())
        })?),
    };
    let keynum: [u8; 8] = key.keynum().try_into().map_err(|_| {
        invalid(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.catalogue.schema.key.id",
            &[],
        ))
    })?;
    if value["platform_key_id"].as_str()
        != Some(format!("{:016X}", u64::from_le_bytes(keynum)).as_str())
    {
        return Err(CatalogueRefusal::new(
            "pin-mismatch",
            solstone_core_cli_copy::render_for(locale, "journal.cli.sol.update.catalogue.pin", &[]),
        ));
    }
    Ok(CatalogueListing {
        platform_version: coordinate,
        journal_version: journal.to_owned(),
        desktop_version,
        installer,
        bootstrap,
        pq: None,
    })
}

fn is_lower_hex64(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn read_installer_copy(block: &serde_json::Value) -> Option<InstallerCopy> {
    let fields = block.as_object()?;
    if fields.len() != 3 {
        return None;
    }
    let filename = fields.get("filename")?.as_str()?;
    let sha256 = fields.get("sha256")?.as_str()?;
    let revision = fields.get("revision")?.as_u64()?;
    (filename == "install.sh" && is_lower_hex64(sha256) && revision > 0).then(|| InstallerCopy {
        filename: filename.to_owned(),
        sha256: sha256.to_owned(),
        revision,
    })
}

fn read_bootstrap_copy(
    block: &serde_json::Value,
    lane: &str,
    journal_version: &str,
) -> Option<BootstrapCopy> {
    let fields = block.as_object()?;
    if fields.len() != 3 {
        return None;
    }
    let url = fields.get("url")?.as_str()?;
    let sha256 = fields.get("sha256")?.as_str()?;
    let contract_version = fields.get("contract_version")?.as_u64()?;
    let expected_filename = format!("solstone-journal-{journal_version}-install.sh");
    let expected_suffix = format!("/solstone-journal/{lane}/{journal_version}/{expected_filename}");
    let url_ok = (url.starts_with("https://") || url.starts_with("http://127.0.0.1:"))
        && !url.contains('?')
        && url.ends_with(&expected_suffix);
    (url_ok && is_lower_hex64(sha256) && contract_version == 2).then(|| BootstrapCopy {
        filename: expected_filename,
        url: url.to_owned(),
        sha256: sha256.to_owned(),
    })
}

fn is_canonical_version(candidate: &str) -> bool {
    let parts: Vec<&str> = candidate.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.len() <= MAX_DIGITS
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && (part == &"0" || !part.starts_with('0'))
        })
}

fn is_catalogue_coordinate(candidate: &str) -> bool {
    if is_canonical_version(candidate) {
        return true;
    }
    candidate.rsplit_once("-r").is_some_and(|(core, revision)| {
        is_canonical_version(core)
            && !revision.is_empty()
            && revision.len() <= MAX_DIGITS
            && !revision.starts_with('0')
            && revision.bytes().all(|byte| byte.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::io::Cursor;

    use minisign::KeyPair;

    use super::*;
    use crate::auth::profile::{
        AdvisoryRef, Bundle, DAY, Offer, PRODUCT_LINUX_TREE, Policy, PolicySigner, Release, Scope,
        SigningKey, TYP_POLICY, Target, sign_offer, sign1, verify_offer,
    };

    const NOW: u64 = 1_800_000_000;

    struct Served {
        files: HashMap<String, Vec<u8>>,
        statuses: HashMap<String, u16>,
        offline: bool,
    }

    impl Served {
        fn new(files: HashMap<String, Vec<u8>>) -> Self {
            Self {
                files,
                statuses: HashMap::new(),
                offline: false,
            }
        }
    }

    impl CatalogueBytes for Served {
        fn get(&self, path: &str, max_bytes: u64) -> std::io::Result<Vec<u8>> {
            self.get_checked(path, max_bytes).map_err(|err| match err {
                FetchError::Offline(m) => {
                    std::io::Error::new(std::io::ErrorKind::ConnectionRefused, m)
                }
                FetchError::HttpStatus(404) => {
                    std::io::Error::new(std::io::ErrorKind::NotFound, "404")
                }
                FetchError::HttpStatus(code) => std::io::Error::other(format!("status {code}")),
                FetchError::Invalid(m) => std::io::Error::new(std::io::ErrorKind::InvalidData, m),
            })
        }

        fn get_checked(&self, path: &str, max_bytes: u64) -> Result<Vec<u8>, FetchError> {
            if self.offline {
                return Err(FetchError::Offline("connection refused".to_owned()));
            }
            if let Some(&code) = self.statuses.get(path) {
                return Err(FetchError::HttpStatus(code));
            }
            let Some(bytes) = self.files.get(path).cloned() else {
                return Err(FetchError::HttpStatus(404));
            };
            if bytes.len() as u64 > max_bytes {
                return Err(FetchError::Invalid(format!(
                    "response exceeds {max_bytes} bytes"
                )));
            }
            Ok(bytes)
        }
    }

    struct DualFixture {
        ed: KeyPair,
        root: SigningKey,
        leaf: SigningKey,
        leaf2: SigningKey,
        pin: Root,
        bundle_g1: Vec<u8>,
    }

    impl DualFixture {
        fn new() -> Self {
            let root = SigningKey::from_label("cat-root-1");
            let pin = Root::new(1, root.public_key.clone()).unwrap();
            let mut fx = Self {
                ed: KeyPair::generate_unencrypted_keypair().unwrap(),
                root,
                leaf: SigningKey::from_label("cat-leaf-1"),
                leaf2: SigningKey::from_label("cat-leaf-2"),
                pin,
                bundle_g1: Vec::new(),
            };
            fx.bundle_g1 = fx.bundle(1, false);
            fx
        }

        fn bundle(&self, policy_gen: u64, revoke_leaf1: bool) -> Vec<u8> {
            let mut signers = vec![PolicySigner {
                kid: self.leaf2.kid,
                public_key: self.leaf2.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned(), "staging".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }];
            let mut revoked = Vec::new();
            if revoke_leaf1 {
                revoked.push(self.leaf.kid);
            } else {
                signers.push(PolicySigner {
                    kid: self.leaf.kid,
                    public_key: self.leaf.public_key.clone(),
                    role: "release".to_owned(),
                    scopes: vec![Scope {
                        product: PRODUCT_LINUX_TREE.to_owned(),
                        lanes: vec!["release".to_owned(), "staging".to_owned()],
                        arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                    }],
                });
            }
            signers.sort_by_key(|s| s.kid);
            let pol = Policy {
                root_generation: 1,
                root_kid: self.root.kid,
                generation: policy_gen,
                issued: NOW - 100,
                expires: NOW + 30 * DAY,
                signers,
                revoked,
            };
            Bundle {
                policy: sign1(&self.root, TYP_POLICY, &pol.to_payload()).unwrap(),
                transitions: vec![],
            }
            .encode()
        }

        #[allow(clippy::too_many_arguments)]
        fn build_served(
            &self,
            lane: &str,
            ver: [u64; 3],
            rev: u64,
            seq: u64,
            include_advisory: bool,
            adv_seq: u64,
            adv_expires: u64,
        ) -> Served {
            let jver = format!("{}.{}.{}", ver[0], ver[1], ver[2]);
            let coord = format!("{jver}-r{rev}");
            let inst_bytes = b"#!/bin/sh\necho platform\n".to_vec();
            let boot_bytes = b"#!/bin/sh\necho bootstrap\n".to_vec();
            let manifest = serde_json::to_vec(&serde_json::json!({
                "catalogue_revision": rev,
                "components": {
                    "journal": {
                        "version": jver,
                        "provenance": {
                            "bootstrap": {
                                "url": format!("https://updates.example.test/solstone-journal/{lane}/{jver}/solstone-journal-{jver}-install.sh"),
                                "sha256": hex(&sha256(&boot_bytes)),
                                "contract_version": 2,
                            }
                        }
                    },
                    "desktop": {"version": "2.0.50"},
                },
                "installer": {
                    "filename": "install.sh",
                    "revision": 24,
                    "sha256": hex(&sha256(&inst_bytes)),
                },
                "lane": lane,
                "minimum_installer_revision": 20,
                "platform_key_id": key_id(&self.ed.pk),
                "protocol_version": 1,
                "schema_version": 2,
                "version": jver,
            }))
            .unwrap();
            let sig = sign(&self.ed, &manifest, "solstone platform release manifest");

            let cat_rel = format!("solstone/{lane}/{coord}/platform.json");
            let sig_rel = format!("solstone/{lane}/{coord}/platform.json.minisig");
            let inst_rel = format!("solstone/{lane}/{coord}/install.sh");
            let boot_rel =
                format!("solstone-journal/{lane}/{jver}/solstone-journal-{jver}-install.sh");

            let mut targets = vec![
                Target {
                    path: cat_rel.clone(),
                    kind: "catalogue".to_owned(),
                    arch: "any".to_owned(),
                    length: manifest.len() as u64,
                    sha256: sha256(&manifest),
                },
                Target {
                    path: sig_rel.clone(),
                    kind: "signature".to_owned(),
                    arch: "any".to_owned(),
                    length: sig.len() as u64,
                    sha256: sha256(&sig),
                },
                Target {
                    path: inst_rel.clone(),
                    kind: "installer".to_owned(),
                    arch: "any".to_owned(),
                    length: inst_bytes.len() as u64,
                    sha256: sha256(&inst_bytes),
                },
                Target {
                    path: boot_rel.clone(),
                    kind: "bootstrap".to_owned(),
                    arch: "any".to_owned(),
                    length: boot_bytes.len() as u64,
                    sha256: sha256(&boot_bytes),
                },
            ];
            targets.sort_by(|a, b| a.path.cmp(&b.path));

            let mut files = HashMap::from([
                (TRUST_BUNDLE_PATH.to_owned(), self.bundle_g1.clone()),
                (
                    format!("/solstone/{lane}/latest"),
                    format!("{coord}\n").into_bytes(),
                ),
                (format!("/{cat_rel}"), manifest),
                (format!("/{sig_rel}"), sig),
                (format!("/{inst_rel}"), inst_bytes),
                (format!("/{boot_rel}"), boot_bytes),
            ]);

            let advisories = if include_advisory {
                let adv_doc = serde_json::to_vec(&serde_json::json!({
                    "schema_version": 1,
                    "sequence": adv_seq,
                    "issued_unix": NOW - 50,
                    "expires_unix": adv_expires,
                    "journal": {"linux": {"fixed_in": jver, "notes": "https://solstone.app/notes"}},
                    "clients": {},
                }))
                .unwrap();
                let adv_sig = sign(
                    &self.ed,
                    &adv_doc,
                    &crate::advisory::trusted_comment(adv_seq),
                );
                let adv_sha = sha256(&adv_doc);
                let adv_rel = format!("security/advisories/{}.json", hex(&adv_sha));
                files.insert(format!("/{adv_rel}"), adv_doc.clone());
                files.insert(format!("/{adv_rel}.minisig"), adv_sig);
                vec![AdvisoryRef {
                    path: adv_rel,
                    length: adv_doc.len() as u64,
                    sha256: adv_sha,
                    sequence: adv_seq,
                }]
            } else {
                vec![]
            };

            let offer = Offer {
                product: PRODUCT_LINUX_TREE.to_owned(),
                lane: lane.to_owned(),
                policy_generation: 1,
                sequence: seq,
                issued: NOW - 50,
                expires: NOW + 14 * DAY,
                release: Release::new(ver, rev),
                targets,
                advisories,
            };
            files.insert(
                offer_origin_path(lane),
                sign_offer(&self.leaf, &offer).unwrap(),
            );
            Served::new(files)
        }
    }

    fn key_id(key: &PublicKey) -> String {
        format!(
            "{:016X}",
            u64::from_le_bytes(key.keynum().try_into().unwrap())
        )
    }

    fn sign(pair: &KeyPair, bytes: &[u8], comment: &str) -> Vec<u8> {
        minisign::sign(
            Some(&pair.pk),
            &pair.sk,
            Cursor::new(bytes),
            Some(comment),
            None,
        )
        .unwrap()
        .into_string()
        .into_bytes()
    }

    fn check(
        fx: &DualFixture,
        site: &Served,
        data_dir: Option<&Path>,
        lane: &str,
        version: Option<&str>,
    ) -> Result<CatalogueListing, CatalogueRefusal> {
        verified_dual_listing_in(
            solstone_core_cli_copy::ENGLISH,
            site,
            &fx.ed.pk,
            &fx.pin,
            data_dir,
            NOW,
            lane,
            version,
        )
    }

    #[test]
    fn dual_verified_release_commits_state_and_binds_installer_bootstrap_and_advisory() {
        let fx = DualFixture::new();
        let dir = tempfile::tempdir().unwrap();
        let site = fx.build_served("release", [2, 0, 101], 1, 1, true, 1, NOW + 7 * DAY);
        let got = check(&fx, &site, Some(dir.path()), "release", None).unwrap();
        assert_eq!(got.platform_version, "2.0.101-r1");
        assert_eq!(got.journal_version, "2.0.101");
        assert_eq!(got.desktop_version.as_deref(), Some("2.0.50"));
        assert!(got.installer.is_some());
        assert!(got.bootstrap.is_some());
        let pq = got.pq.unwrap();
        assert_eq!(pq.offer_sequence, 1);
        assert_eq!(pq.advisory_sequence, Some(1));
        assert_eq!(pq.advisory_linux_floor.as_deref(), Some("2.0.101"));
        assert!(pq.cached_trust_path.unwrap().is_file());
        assert!(pq.cached_offer_path.unwrap().is_file());
        let adv_cache =
            crate::auth::cached_advisory_path(dir.path(), PRODUCT_LINUX_TREE, "release");
        let adv_sig_cache =
            crate::auth::cached_advisory_sig_path(dir.path(), PRODUCT_LINUX_TREE, "release");
        assert_eq!(
            std::fs::read(&adv_cache).unwrap(),
            pq.advisory_document.as_deref().unwrap()
        );
        assert_eq!(
            std::fs::read(&adv_sig_cache).unwrap(),
            pq.advisory_signature.as_deref().unwrap()
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&adv_cache).unwrap().permissions().mode() & 0o777,
                0o600
            );
            assert_eq!(
                std::fs::metadata(&adv_sig_cache)
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }

        // Renewed offer with incremented advisory sequence and identical release updates cached advisory bytes.
        let renewed = fx.build_served("release", [2, 0, 101], 1, 2, true, 2, NOW + 14 * DAY);
        let got2 = check(&fx, &renewed, Some(dir.path()), "release", None).unwrap();
        let pq2 = got2.pq.unwrap();
        assert_eq!(pq2.advisory_sequence, Some(2));
        assert_eq!(
            std::fs::read(&adv_cache).unwrap(),
            pq2.advisory_document.as_deref().unwrap()
        );
        assert_eq!(
            std::fs::read(&adv_sig_cache).unwrap(),
            pq2.advisory_signature.as_deref().unwrap()
        );
        assert_ne!(
            pq.advisory_document.as_deref().unwrap(),
            pq2.advisory_document.as_deref().unwrap()
        );
    }

    #[cfg(all(feature = "full-tests", target_os = "linux"))]
    #[test]
    fn narrowed_host_grant_applies_to_listings_cached_advisories_and_the_shell_verifier() {
        use crate::advisory::{
            CachedPqAdvisoryInput, verify_cached_pq_advisory_with_pin, verify_pq_advisory_with_pin,
        };
        use crate::auth::{VerifyTargetRequest, read_state, verify_target_with_pin};

        let fx = DualFixture::new();
        let dir = tempfile::tempdir().unwrap();
        let lane = "release";
        let host = std::env::consts::ARCH;
        let other = if host == "x86_64" {
            "aarch64"
        } else {
            "x86_64"
        };
        let mut site = fx.build_served(lane, [2, 0, 101], 1, 1, true, 1, NOW + DAY);
        let fresh_advisory = |site: &Served| {
            verify_pq_advisory_with_pin(
                lane,
                Some(dir.path()),
                &fx.pin,
                &fx.ed.pk,
                NOW,
                None,
                &|path, max| {
                    site.get(path, max)
                        .map_err(|err| ("fetch-failed", err.to_string()))
                },
            )
        };
        let original = fresh_advisory(&site).unwrap();
        let cached = CachedPqAdvisoryInput {
            lane,
            document: &original.document,
            signature: &original.signature,
            advisory_path: &original.advisory_path,
            offer_sha256: &original.offer_sha256,
            offer_sequence: original.offer_sequence,
            offer_bytes: &original.offer_bytes,
        };
        let read_cached = |input: &CachedPqAdvisoryInput<'_>| {
            verify_cached_pq_advisory_with_pin(dir.path(), &fx.pin, &fx.ed.pk, NOW, input)
        };
        let (_, mut policy, _) =
            verify_bundle_with_policy_bytes(&fx.bundle_g1, &fx.pin, NOW).unwrap();
        let offer_path = offer_origin_path(lane);
        let mut replacement = verify_offer(
            &original.offer_bytes,
            &policy,
            PRODUCT_LINUX_TREE,
            lane,
            NOW,
        )
        .unwrap();
        replacement.sequence += 1;
        site.files.insert(
            offer_path.clone(),
            sign_offer(&fx.leaf2, &replacement).unwrap(),
        );
        let pq = check(&fx, &site, Some(dir.path()), lane, None)
            .unwrap()
            .pq
            .unwrap();
        let target = &replacement.targets[0];
        let file = dir.path().join("target");
        std::fs::write(&file, &site.files[&format!("/{}", target.path)]).unwrap();
        let request = VerifyTargetRequest {
            trust: pq.cached_trust_path.unwrap(),
            offer: pq.cached_offer_path.unwrap(),
            state_dir: Some(dir.path().to_owned()),
            coordinate: Some(replacement.release.coordinate.clone()),
            lane: lane.to_owned(),
            arch: host.to_owned(),
            path: target.path.clone(),
            file,
        };
        verify_target_with_pin(&request, &fx.pin, NOW).unwrap();
        let current = CachedPqAdvisoryInput {
            offer_bytes: &pq.offer_bytes,
            offer_sequence: pq.offer_sequence,
            offer_sha256: &pq.offer_sha256,
            ..cached
        };
        read_cached(&cached).unwrap();
        read_cached(&current).unwrap();
        let resolve_lane = || {
            crate::advisory::resolve_cached_pq_advisory_with_pin(
                dir.path(),
                lane,
                &fx.pin,
                &fx.ed.pk,
                NOW,
                None,
            )
        };
        resolve_lane().unwrap();
        let previous = read_state(dir.path(), &fx.pin).unwrap().unwrap();
        // Only the replacement signer loses this host. The cached original still
        // authenticates, so confirming it requires checking the replacement too.
        let scope = &mut policy
            .signers
            .iter_mut()
            .find(|s| s.kid == fx.leaf2.kid)
            .unwrap()
            .scopes[0];
        scope.arches = vec![other.to_owned()];
        policy.generation += 1;
        let bundle = Bundle {
            policy: sign1(&fx.root, TYP_POLICY, &policy.to_payload()).unwrap(),
            transitions: vec![],
        };
        site.files
            .insert(TRUST_BUNDLE_PATH.to_owned(), bundle.encode());
        replacement.sequence += 1;
        site.files
            .insert(offer_path, sign_offer(&fx.leaf2, &replacement).unwrap());
        assert_eq!(
            check(&fx, &site, Some(dir.path()), lane, None)
                .unwrap_err()
                .code,
            "signer-scope"
        );
        let after = read_state(dir.path(), &fx.pin).unwrap().unwrap();
        assert_eq!(after.policy_generation, policy.generation);
        assert_eq!(after.lanes, previous.lanes);
        assert_eq!(fresh_advisory(&site).unwrap_err().0, "signer-scope");
        assert_eq!(read_cached(&cached).unwrap_err().0, "signer-scope");
        assert_eq!(read_cached(&current).unwrap_err().0, "signer-scope");
        assert_eq!(resolve_lane().unwrap_err().0, "signer-scope");
        assert_eq!(
            verify_target_with_pin(&request, &fx.pin, NOW)
                .unwrap_err()
                .code,
            "signer-scope"
        );
    }

    #[test]
    fn http_404_is_pq_missing_non_200_is_pq_unavailable_and_offline_is_fetch_failed() {
        let fx = DualFixture::new();
        let mut ed_only = fx.build_served("release", [2, 0, 101], 1, 1, true, 1, NOW + 7 * DAY);
        ed_only.files.remove(&offer_origin_path("release"));
        assert_eq!(
            check(&fx, &ed_only, None, "release", None)
                .unwrap_err()
                .code,
            "pq-missing"
        );

        ed_only.statuses.insert(offer_origin_path("release"), 500);
        assert_eq!(
            check(&fx, &ed_only, None, "release", None)
                .unwrap_err()
                .code,
            "pq-unavailable"
        );

        ed_only.offline = true;
        assert_eq!(
            check(&fx, &ed_only, None, "release", None)
                .unwrap_err()
                .code,
            "fetch-failed"
        );
    }

    #[test]
    fn release_requires_advisory_from_first_admission_even_with_empty_state() {
        let fx = DualFixture::new();
        let dir = tempfile::tempdir().unwrap();
        let no_adv = fx.build_served("release", [2, 0, 101], 1, 1, false, 1, NOW + 7 * DAY);
        assert_eq!(
            check(&fx, &no_adv, Some(dir.path()), "release", None)
                .unwrap_err()
                .code,
            "advisory-missing"
        );
        // Non-release lane may omit advisory on first admission.
        let staging = fx.build_served("staging", [2, 0, 101], 1, 1, false, 1, NOW + 7 * DAY);
        assert!(check(&fx, &staging, Some(dir.path()), "staging", None).is_ok());
    }

    #[test]
    fn refuses_expired_or_tampered_advisory_latest_mismatch_and_bad_minisig() {
        let fx = DualFixture::new();
        // Expired advisory under valid offer.
        let exp = fx.build_served("release", [2, 0, 101], 1, 1, true, 1, NOW);
        assert_eq!(
            check(&fx, &exp, None, "release", None).unwrap_err().code,
            "advisory-expired"
        );

        // Tampered advisory signature (wrong minisign key).
        let mut bad_adv_sig = fx.build_served("release", [2, 0, 101], 1, 1, true, 1, NOW + DAY);
        let other = KeyPair::generate_unencrypted_keypair().unwrap();
        let adv_sig_key = bad_adv_sig
            .files
            .keys()
            .find(|k| k.starts_with("/security/advisories/") && k.ends_with(".minisig"))
            .unwrap()
            .clone();
        let adv_doc_key = adv_sig_key.strip_suffix(".minisig").unwrap().to_owned();
        let doc_bytes = bad_adv_sig.files.get(&adv_doc_key).unwrap().clone();
        bad_adv_sig.files.insert(
            adv_sig_key,
            sign(&other, &doc_bytes, &crate::advisory::trusted_comment(1)),
        );
        assert_eq!(
            check(&fx, &bad_adv_sig, None, "release", None)
                .unwrap_err()
                .code,
            "advisory-signature-invalid"
        );

        // `latest` mismatch against offer coordinate.
        let mut mismatch = fx.build_served("release", [2, 0, 101], 1, 1, true, 1, NOW + DAY);
        mismatch.files.insert(
            "/solstone/release/latest".to_owned(),
            b"2.0.102-r1\n".to_vec(),
        );
        assert_eq!(
            check(&fx, &mismatch, None, "release", None)
                .unwrap_err()
                .code,
            "pq-offer-mismatch"
        );

        // Requested version not matching active offer.
        let good = fx.build_served("release", [2, 0, 101], 1, 1, true, 1, NOW + DAY);
        assert_eq!(
            check(&fx, &good, None, "release", Some("2.0.102-r1"))
                .unwrap_err()
                .code,
            "pq-version-not-offered"
        );
    }

    #[test]
    fn partial_admission_persists_trust_revocation_without_advancing_offer_sequence() {
        let fx = DualFixture::new();
        let dir = tempfile::tempdir().unwrap();
        // Serve policy gen 2 revoking leaf1 alongside an offer still signed by leaf1.
        let mut site = fx.build_served("release", [2, 0, 101], 1, 7, true, 1, NOW + DAY);
        site.files
            .insert(TRUST_BUNDLE_PATH.to_owned(), fx.bundle(2, true));
        assert_eq!(
            check(&fx, &site, Some(dir.path()), "release", None)
                .unwrap_err()
                .code,
            "signer-revoked"
        );
        let st = crate::auth::read_state(dir.path(), &fx.pin)
            .unwrap()
            .unwrap();
        assert_eq!(st.policy_generation, 2);
        assert!(st.lane_state(PRODUCT_LINUX_TREE, "release").is_none());
    }

    #[test]
    fn trust_bundle_persists_when_offer_is_missing_and_blocks_old_leaf_across_restart() {
        let fx = DualFixture::new();
        let dir = tempfile::tempdir().unwrap();
        // Stopped promotion: gen-2 trust revoking leaf1 is published while offer.cose is 404.
        let mut stopped = fx.build_served("release", [2, 0, 101], 1, 7, true, 1, NOW + DAY);
        stopped
            .files
            .insert(TRUST_BUNDLE_PATH.to_owned(), fx.bundle(2, true));
        stopped.files.remove(&offer_origin_path("release"));
        assert_eq!(
            check(&fx, &stopped, Some(dir.path()), "release", None)
                .unwrap_err()
                .code,
            "pq-missing"
        );
        // Fresh read (simulating process restart): gen-2 policy watermark persisted.
        let st = crate::auth::read_state(dir.path(), &fx.pin)
            .unwrap()
            .unwrap();
        assert_eq!(st.policy_generation, 2);

        // Even if the origin reverts to gen-1 trust + leaf1 offer, restart rejects it.
        let old = fx.build_served("release", [2, 0, 101], 1, 7, true, 1, NOW + DAY);
        assert_eq!(
            check(&fx, &old, Some(dir.path()), "release", None)
                .unwrap_err()
                .code,
            "policy-rollback"
        );
    }

    #[test]
    fn dual_listing_retries_on_concurrent_policy_advance_and_rejects_or_rotates() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let fx = DualFixture::new();
        let b2 = fx.bundle(2, true);
        let (vr2, vp2, vp2_bytes) = verify_bundle_with_policy_bytes(&b2, &fx.pin, NOW).unwrap();

        struct RacingSite<'a> {
            dir: &'a Path,
            pin: &'a Root,
            b2: &'a [u8],
            vr2: &'a Root,
            vp2: &'a Policy,
            vp2_bytes: &'a [u8],
            first: &'a Served,
            second: &'a Served,
            trust_fetches: AtomicUsize,
            injected: AtomicUsize,
        }
        impl CatalogueBytes for RacingSite<'_> {
            fn get(&self, path: &str, max_bytes: u64) -> std::io::Result<Vec<u8>> {
                let attempt = if path == TRUST_BUNDLE_PATH {
                    self.trust_fetches.fetch_add(1, Ordering::SeqCst) + 1
                } else {
                    self.trust_fetches.load(Ordering::SeqCst)
                };
                if attempt >= 2 {
                    return self.second.get(path, max_bytes);
                }
                let out = self.first.get(path, max_bytes);
                if path.starts_with("/security/advisories/")
                    && path.ends_with(".minisig")
                    && self
                        .injected
                        .compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst)
                        .is_ok()
                {
                    // Simulate another process committing gen-2 policy (revoking leaf1)
                    // after Stage-1 trust commit and all fetches, right before Stage-2 offer commit.
                    commit_verified_trust(
                        self.dir,
                        self.pin,
                        self.b2,
                        self.vr2,
                        self.vp2,
                        self.vp2_bytes,
                    )
                    .unwrap();
                }
                out
            }
        }

        // Case 1: retry observes gen-2 trust revoking leaf1 alongside stale leaf1 offer -> signer-revoked.
        let dir_rev = tempfile::tempdir().unwrap();
        let site_g1 = fx.build_served("release", [2, 0, 101], 1, 7, true, 1, NOW + DAY);
        let mut site_g2_revoked = fx.build_served("release", [2, 0, 101], 1, 7, true, 1, NOW + DAY);
        site_g2_revoked
            .files
            .insert(TRUST_BUNDLE_PATH.to_owned(), b2.clone());
        let race_rev = RacingSite {
            dir: dir_rev.path(),
            pin: &fx.pin,
            b2: &b2,
            vr2: &vr2,
            vp2: &vp2,
            vp2_bytes: &vp2_bytes,
            first: &site_g1,
            second: &site_g2_revoked,
            trust_fetches: AtomicUsize::new(0),
            injected: AtomicUsize::new(0),
        };
        let err = verified_dual_listing_in(
            solstone_core_cli_copy::ENGLISH,
            &race_rev,
            &fx.ed.pk,
            &fx.pin,
            Some(dir_rev.path()),
            NOW,
            "release",
            None,
        )
        .unwrap_err();
        assert_eq!(err.code, "signer-revoked");
        assert_eq!(race_rev.trust_fetches.load(Ordering::SeqCst), 2);
        let st_rev = crate::auth::read_state(dir_rev.path(), &fx.pin)
            .unwrap()
            .unwrap();
        assert_eq!(st_rev.policy_generation, 2);
        assert!(st_rev.lane_state(PRODUCT_LINUX_TREE, "release").is_none());

        // Case 2: retry observes gen-2 trust + rotated leaf2 offer -> succeeds and commits leaf2!
        let dir_ok = tempfile::tempdir().unwrap();
        let mut site_g2_ok = fx.build_served("release", [2, 0, 101], 1, 8, true, 2, NOW + DAY);
        let old_offer_bytes = site_g2_ok.files.get(&offer_origin_path("release")).unwrap();
        let (_, vp1, _) = verify_bundle_with_policy_bytes(&fx.bundle_g1, &fx.pin, NOW).unwrap();
        let mut offer2 =
            verify_offer(old_offer_bytes, &vp1, PRODUCT_LINUX_TREE, "release", NOW).unwrap();
        offer2.policy_generation = 2;
        site_g2_ok
            .files
            .insert(TRUST_BUNDLE_PATH.to_owned(), b2.clone());
        site_g2_ok.files.insert(
            offer_origin_path("release"),
            sign_offer(&fx.leaf2, &offer2).unwrap(),
        );
        let race_ok = RacingSite {
            dir: dir_ok.path(),
            pin: &fx.pin,
            b2: &b2,
            vr2: &vr2,
            vp2: &vp2,
            vp2_bytes: &vp2_bytes,
            first: &site_g1,
            second: &site_g2_ok,
            trust_fetches: AtomicUsize::new(0),
            injected: AtomicUsize::new(0),
        };
        let listing = verified_dual_listing_in(
            solstone_core_cli_copy::ENGLISH,
            &race_ok,
            &fx.ed.pk,
            &fx.pin,
            Some(dir_ok.path()),
            NOW,
            "release",
            None,
        )
        .unwrap();
        assert_eq!(race_ok.trust_fetches.load(Ordering::SeqCst), 2);
        let pq = listing.pq.unwrap();
        assert_eq!(pq.policy_generation, 2);
        assert_eq!(pq.offer_sequence, 8);
        let st_ok = crate::auth::read_state(dir_ok.path(), &fx.pin)
            .unwrap()
            .unwrap();
        assert_eq!(st_ok.policy_generation, 2);
        assert_eq!(
            st_ok
                .lane_state(PRODUCT_LINUX_TREE, "release")
                .unwrap()
                .highest_offer_sequence,
            8
        );
    }

    #[test]
    fn explicit_version_refuses_offer_before_latest_promotion() {
        let fx = DualFixture::new();
        let mut site = fx.build_served("release", [2, 0, 102], 1, 9, true, 1, NOW + DAY);
        // Stopped promotion: offer.cose already names 2.0.102-r1 while latest is still 2.0.101-r1.
        site.files.insert(
            "/solstone/release/latest".to_owned(),
            b"2.0.101-r1\n".to_vec(),
        );
        assert_eq!(
            check(&fx, &site, None, "release", Some("2.0.102-r1"))
                .unwrap_err()
                .code,
            "pq-offer-mismatch"
        );
        assert_eq!(
            check(&fx, &site, None, "release", Some("2.0.102"))
                .unwrap_err()
                .code,
            "pq-offer-mismatch"
        );
        assert_eq!(
            check(&fx, &site, None, "release", Some("2.0.101-r1"))
                .unwrap_err()
                .code,
            "pq-offer-mismatch"
        );
    }

    #[test]
    fn stored_catalogue_overwrites_prior_good_listing_with_pq_refusal() {
        let fx = DualFixture::new();
        let good = fx.build_served("release", [2, 0, 101], 1, 1, true, 1, NOW + DAY);
        let mut bad = fx.build_served("release", [2, 0, 101], 1, 1, true, 1, NOW + DAY);
        bad.files.remove(&offer_origin_path("release"));

        struct SiteCat<'a>(&'a DualFixture, &'a Served);
        impl PlatformCatalogue for SiteCat<'_> {
            fn listing(
                &self,
                lane: &str,
                version: Option<&str>,
            ) -> Result<CatalogueListing, CatalogueRefusal> {
                check(self.0, self.1, None, lane, version)
            }
        }

        let stored = StoredCatalogue::new();
        assert!(stored.refresh(&SiteCat(&fx, &good), "release"));
        assert!(stored.listing("release", None).is_ok());
        assert!(!stored.refresh(&SiteCat(&fx, &bad), "release"));
        assert_eq!(
            stored.listing("release", None).unwrap_err().code,
            "pq-missing"
        );
    }

    #[test]
    fn installer_copy_validation_rejects_malformed_fields() {
        let digest = "ab".repeat(32);
        assert!(
            read_installer_copy(&serde_json::json!({
                "filename": "install.sh",
                "revision": 24,
                "sha256": digest,
            }))
            .is_some()
        );
        for block in [
            serde_json::json!({"filename": "other.sh", "revision": 24, "sha256": digest}),
            serde_json::json!({"filename": "install.sh", "revision": 24, "sha256": "AB".repeat(32)}),
            serde_json::json!({"filename": "install.sh", "revision": "24", "sha256": digest}),
            serde_json::json!({"filename": "install.sh", "revision": 24, "sha256": digest, "url": "x"}),
            serde_json::json!("install.sh"),
        ] {
            assert!(read_installer_copy(&block).is_none());
        }
    }

    #[test]
    fn the_compiled_platform_pin_parses() {
        let key = solstone_core_installed_payload::platform_pin().unwrap();
        assert_eq!(key.keynum().len(), 8);
    }

    #[test]
    fn coordinates_follow_the_catalogue_grammar() {
        for good in ["2.0.59", "2.0.59-r1", "0.0.0", "10.20.30-r12"] {
            assert!(is_catalogue_coordinate(good), "{good}");
        }
        for bad in [
            "2.0",
            "2.0.059",
            "2.0.59-r0",
            "2.0.59-r",
            "2.0.59-r01",
            "../x",
            "",
        ] {
            assert!(!is_catalogue_coordinate(bad), "{bad}");
        }
        assert_eq!(
            parse_latest(solstone_core_cli_copy::ENGLISH, b"2.0.59-r1\r\n").unwrap(),
            "2.0.59-r1"
        );
        assert!(parse_latest(solstone_core_cli_copy::ENGLISH, b"2.0.59-r1\n\n").is_err());
    }

    #[cfg(all(feature = "full-tests", target_os = "linux"))]
    #[test]
    fn valid_dual_signed_older_offer_refuses_at_downgrade_check_with_zero_mutation() {
        use std::os::unix::fs::symlink;
        use std::path::PathBuf;
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

        use crate::automatic::{
            CHOICE_FILENAME, InstallerCopyFetch, Meter, SecurityFloor, UnattendedRun,
        };
        use crate::delegate::{InstallerOutput, InstallerRunner, StdinMode};
        use crate::fetch::{CopyFetchError, InstallerFetch, InstallerSource};
        use crate::ownership::PackageProbe;
        use crate::{Availability, check_selected_with_listing, parse_args, perform};

        struct DualCatalogue<'a> {
            fx: &'a DualFixture,
            site: &'a Served,
            auth_dir: Option<&'a Path>,
        }

        impl PlatformCatalogue for DualCatalogue<'_> {
            fn listing(
                &self,
                lane: &str,
                version: Option<&str>,
            ) -> Result<CatalogueListing, CatalogueRefusal> {
                self.listing_for(solstone_core_cli_copy::ENGLISH, lane, version)
            }

            fn listing_for(
                &self,
                locale: &str,
                lane: &str,
                version: Option<&str>,
            ) -> Result<CatalogueListing, CatalogueRefusal> {
                verified_dual_listing_in(
                    locale,
                    self.site,
                    &self.fx.ed.pk,
                    &self.fx.pin,
                    self.auth_dir,
                    NOW,
                    lane,
                    version,
                )
            }
        }

        struct CountingProbe;
        impl PackageProbe for CountingProbe {
            fn journal_version(&self, _: &Path) -> Option<String> {
                Some("2.0.102".to_owned())
            }
            fn payload_matches(&self, _: &Path, _: &str) -> bool {
                true
            }
            fn owns_journal(&self, _: &Path) -> bool {
                false
            }
            fn has_repo_source(&self, _: &Path) -> bool {
                false
            }
        }

        struct CountingFetch(AtomicUsize);
        impl InstallerFetch for CountingFetch {
            fn fetch(&self, _: InstallerSource) -> std::io::Result<PathBuf> {
                self.0.fetch_add(1, AtomicOrdering::SeqCst);
                Err(std::io::Error::other(
                    "installer fetch must not run on downgrade refusal",
                ))
            }
            fn fetch_verified_bytes(
                &self,
                _: InstallerSource,
                _: &str,
                _: u64,
                _: &str,
            ) -> Result<Vec<u8>, CopyFetchError> {
                self.0.fetch_add(1, AtomicOrdering::SeqCst);
                Err(CopyFetchError::Unavailable)
            }
        }
        impl InstallerCopyFetch for CountingFetch {
            fn fetch_copy(
                &self,
                _: &str,
                _: &str,
                _: &InstallerCopy,
            ) -> Result<PathBuf, CopyFetchError> {
                self.0.fetch_add(1, AtomicOrdering::SeqCst);
                Err(CopyFetchError::Unavailable)
            }
            fn cleanup(&self, _: &Path) {}
        }

        struct CountingRunner(AtomicUsize);
        impl InstallerRunner for CountingRunner {
            fn run(
                &self,
                _: &Path,
                _: &[std::ffi::OsString],
                _: StdinMode,
            ) -> std::io::Result<InstallerOutput> {
                self.0.fetch_add(1, AtomicOrdering::SeqCst);
                panic!("installer runner must not execute on downgrade refusal");
            }
        }

        struct Unmetered;
        impl Meter for Unmetered {
            fn metered(&self) -> Option<bool> {
                Some(false)
            }
        }

        struct NoFloor;
        impl SecurityFloor for NoFloor {
            fn linux_floor(&self) -> Option<String> {
                None
            }
        }

        fn setup_installed_2_0_102(root: &Path) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
            let prefix = root.join("prefix");
            let data = root.join("data");
            let etc = root.join("etc");
            let digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
            let entry = format!("2.0.102-{}", &digest[..12]);
            let vdir = prefix.join("versions").join(&entry);
            let bin = vdir.join("bin");
            std::fs::create_dir_all(&bin).unwrap();
            std::fs::create_dir_all(&data).unwrap();
            std::fs::create_dir_all(&etc).unwrap();
            std::fs::write(bin.join("solstone"), b"#!/bin/sh\n").unwrap();
            std::fs::write(vdir.join(".archive-sha256"), digest).unwrap();
            std::fs::write(
                vdir.join(".release"),
                "product=solstone-journal\nversion=2.0.102\nupgrade_epoch=journal-v2\nretention_window=3\nstate_reader_min=1.0.0\nstate_reader_max=2.0.102\n",
            )
            .unwrap();
            symlink(format!("versions/{entry}"), prefix.join("current")).unwrap();
            std::fs::write(
                prefix.join("install-receipt"),
                "schema_version=1\norigin=https://updates.solstone.app\nroute=tree\njournal_version=2.0.102\nlane=release\nrole=journal\nservice_policy=start\njournal_state=present\nsignature_verification=verified\n",
            )
            .unwrap();
            std::fs::write(
                data.join("install.conf"),
                format!(
                    "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.102-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
                    prefix.display()
                ),
            )
            .unwrap();
            std::fs::write(data.join(CHOICE_FILENAME), "on\n").unwrap();
            (prefix.join("current/bin/solstone"), prefix, data, etc)
        }

        let fx = DualFixture::new();
        // Older coordinate 2.0.101-r1 signed with STRICTLY HIGHER offer.sequence (2 > 1)
        // and advisory.sequence (2 >= 1) so signature and anti-replay checks pass and the
        // refusal is proven to come from the downgrade check ("downgrade-refused").
        let site_current = fx.build_served("release", [2, 0, 102], 1, 1, true, 1, NOW + 7 * DAY);
        let site_older = fx.build_served("release", [2, 0, 101], 1, 2, true, 2, NOW + 7 * DAY);

        // Case A: Seeded persisted floor in update-auth/state.json (commit_verified_offer guard).
        {
            let tmp = tempfile::tempdir().unwrap();
            let (exe, prefix, data, etc) = setup_installed_2_0_102(tmp.path());
            let seeded = check(&fx, &site_current, Some(&data), "release", None).unwrap();
            assert_eq!(seeded.platform_version, "2.0.102-r1");

            let state_path = data.join("update-auth/state.json");
            let state_before = std::fs::read(&state_path).unwrap();
            let conf_before = std::fs::read(data.join("install.conf")).unwrap();
            let receipt_before = std::fs::read(prefix.join("install-receipt")).unwrap();
            let current_before = std::fs::read_link(prefix.join("current")).unwrap();

            let cat = DualCatalogue {
                fx: &fx,
                site: &site_older,
                auth_dir: Some(&data),
            };
            let fetch = CountingFetch(AtomicUsize::new(0));
            let runner = CountingRunner(AtomicUsize::new(0));

            let (chk_rep, _) = check_selected_with_listing(
                solstone_core_cli_copy::ENGLISH,
                &cat,
                &CountingProbe,
                &exe,
                &data,
                &etc,
                true,
                None,
                None,
                Some("2.0.102"),
            );
            assert_eq!(chk_rep.availability, Availability::Unknown);
            assert_eq!(chk_rep.code.as_deref(), Some("downgrade-refused"));

            let (man_rep, man_rc) = perform(
                &cat,
                &runner,
                &fetch,
                &CountingProbe,
                &exe,
                &data,
                &etc,
                true,
                &parse_args(&[std::ffi::OsString::from("--yes")]).unwrap(),
            )
            .unwrap_err();
            assert_eq!(man_rc, 1);
            assert_eq!(man_rep.code.as_deref(), Some("downgrade-refused"));

            let auto = UnattendedRun {
                catalogue: &cat,
                copy_fetch: &fetch,
                runner: &runner,
                probe: &CountingProbe,
                meter: &Unmetered,
                floor: &NoFloor,
                executable: &exe,
                data_dir: &data,
                etc_dir: &etc,
                now_unix: NOW,
            }
            .run_with_compiled_version(Some("2.0.102"));
            assert_eq!(auto.result, "downgrade-refused");
            assert!(auto.failure);
            assert_eq!(auto.installed, None);

            assert_eq!(fetch.0.load(AtomicOrdering::SeqCst), 0);
            assert_eq!(runner.0.load(AtomicOrdering::SeqCst), 0);
            assert_eq!(std::fs::read(&state_path).unwrap(), state_before);
            assert_eq!(
                std::fs::read(data.join("install.conf")).unwrap(),
                conf_before
            );
            assert_eq!(
                std::fs::read(prefix.join("install-receipt")).unwrap(),
                receipt_before
            );
            assert_eq!(
                std::fs::read_link(prefix.join("current")).unwrap(),
                current_before
            );
        }

        // Case B: Fresh state (no prior persisted floor in update-auth/state.json);
        // dual-signed older offer verifies cleanly, then pq_floor_is_downgrade refuses it.
        {
            let tmp = tempfile::tempdir().unwrap();
            let (exe, prefix, data, etc) = setup_installed_2_0_102(tmp.path());
            let conf_before = std::fs::read(data.join("install.conf")).unwrap();
            let receipt_before = std::fs::read(prefix.join("install-receipt")).unwrap();
            let current_before = std::fs::read_link(prefix.join("current")).unwrap();

            let cat = DualCatalogue {
                fx: &fx,
                site: &site_older,
                auth_dir: None,
            };
            // Sanity: dual verification itself succeeds for the valid older offer.
            let verified_older = cat
                .listing_for(solstone_core_cli_copy::ENGLISH, "release", None)
                .expect("older dual-signed offer must pass cryptographic verification");
            assert_eq!(verified_older.platform_version, "2.0.101-r1");

            let fetch = CountingFetch(AtomicUsize::new(0));
            let runner = CountingRunner(AtomicUsize::new(0));

            let (chk_rep, _) = check_selected_with_listing(
                solstone_core_cli_copy::ENGLISH,
                &cat,
                &CountingProbe,
                &exe,
                &data,
                &etc,
                true,
                None,
                None,
                Some("2.0.102"),
            );
            assert_eq!(chk_rep.availability, Availability::Unknown);
            assert_eq!(chk_rep.code.as_deref(), Some("downgrade-refused"));

            let (man_rep, man_rc) = perform(
                &cat,
                &runner,
                &fetch,
                &CountingProbe,
                &exe,
                &data,
                &etc,
                true,
                &parse_args(&[std::ffi::OsString::from("--yes")]).unwrap(),
            )
            .unwrap_err();
            assert_eq!(man_rc, 1);
            assert_eq!(man_rep.code.as_deref(), Some("downgrade-refused"));

            let auto = UnattendedRun {
                catalogue: &cat,
                copy_fetch: &fetch,
                runner: &runner,
                probe: &CountingProbe,
                meter: &Unmetered,
                floor: &NoFloor,
                executable: &exe,
                data_dir: &data,
                etc_dir: &etc,
                now_unix: NOW,
            }
            .run_with_compiled_version(Some("2.0.102"));
            assert_eq!(auto.result, "downgrade-refused");
            assert!(auto.failure);
            assert_eq!(auto.installed, None);

            assert_eq!(fetch.0.load(AtomicOrdering::SeqCst), 0);
            assert_eq!(runner.0.load(AtomicOrdering::SeqCst), 0);
            assert_eq!(
                std::fs::read(data.join("install.conf")).unwrap(),
                conf_before
            );
            assert_eq!(
                std::fs::read(prefix.join("install-receipt")).unwrap(),
                receipt_before
            );
            assert_eq!(
                std::fs::read_link(prefix.join("current")).unwrap(),
                current_before
            );
        }
    }
}
