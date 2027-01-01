// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The journal app updates itself and the journal together: they are one
//! signed Velopack package on the journal's own feed. An update stops every
//! process in the install; the package's after-update step then starts the
//! journal again only if the owner had it running, so a stop the owner chose
//! holds across an update.
//!
//! The feed request carries nothing about this PC: a plain GET of the
//! release list with no query string, and the per-install staging id Velopack
//! would mint is kept empty on disk.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use solstone_core_update::auth;
use velopack::bundle::Manifest;
use velopack::sources::UpdateSource;
use velopack::{
    Error, UpdateCheck, UpdateInfo, UpdateManager, UpdateOptions, VelopackAsset, VelopackAssetFeed,
};

use crate::prefs::{self, CheckInterval, Prefs};

#[path = "package_admission.rs"]
mod package_admission;

/// The journal's Windows release feed on sol pbc's own update origin.
pub const FEED_URL: &str = "https://updates.solstone.app/solstone-journal/release/windows";
const TARGET_PREFIX: &str = "solstone-journal/release/windows/";
const MAX_FEED_BYTES: usize = 1024 * 1024;
const CHANNEL: &str =
    package_identity(solstone_core_installed_payload::compiled_windows_architecture()).channel;

#[derive(Clone, Copy)]
struct PackageIdentity {
    channel: &'static str,
    rid: &'static str,
    machine_architecture: &'static str,
    product: &'static str,
    arch: &'static str,
    package_suffix: &'static str,
    target_prefix: &'static str,
}

const fn package_identity(
    architecture: solstone_core_installed_payload::WindowsArchitecture,
) -> PackageIdentity {
    use solstone_core_installed_payload::WindowsArchitecture;
    match architecture {
        WindowsArchitecture::X86_64 => PackageIdentity {
            channel: "win",
            rid: "win-x64",
            machine_architecture: "x64",
            product: auth::PRODUCT_WINDOWS_JOURNAL_X86_64,
            arch: "x86_64",
            package_suffix: "-full.nupkg",
            target_prefix: TARGET_PREFIX,
        },
        WindowsArchitecture::Aarch64 => PackageIdentity {
            channel: "win-arm64",
            rid: "win-arm64",
            machine_architecture: "arm64",
            product: auth::PRODUCT_WINDOWS_JOURNAL_AARCH64,
            arch: "aarch64",
            package_suffix: "-win-arm64-full.nupkg",
            target_prefix: TARGET_PREFIX,
        },
    }
}

const fn compiled_identity() -> PackageIdentity {
    package_identity(solstone_core_installed_payload::compiled_windows_architecture())
}

fn canonical_package_filename(version: &str, identity: PackageIdentity) -> String {
    format!("SolstoneJournal-{version}{}", identity.package_suffix)
}

fn expected_target_path(coordinate: &str, identity: PackageIdentity) -> String {
    format!(
        "{}{}",
        identity.target_prefix,
        canonical_package_filename(coordinate, identity)
    )
}

#[cfg(test)]
type AuthNowFn = Arc<dyn Fn() -> u64 + Send + Sync>;

#[cfg(test)]
thread_local! {
    static TEST_PQ_PIN: std::cell::RefCell<Option<auth::Root>> = const { std::cell::RefCell::new(None) };
    static TEST_PQ_NOW: std::cell::RefCell<Option<AuthNowFn>> = const { std::cell::RefCell::new(None) };
}

fn resolve_root_pin(#[cfg(test)] captured: Option<&auth::Root>) -> Result<auth::Root, Error> {
    #[cfg(test)]
    if let Some(pin) = captured {
        return Ok(pin.clone());
    }
    #[cfg(test)]
    if let Some(pin) = TEST_PQ_PIN.with(|cell| cell.borrow().clone()) {
        return Ok(pin);
    }
    auth::active_root_pin().map_err(|e| Error::Other(format!("pq pin invalid: {e}")))
}

fn resolve_auth_now(#[cfg(test)] captured: Option<&AuthNowFn>) -> u64 {
    #[cfg(test)]
    if let Some(clock) = captured {
        return clock();
    }
    #[cfg(test)]
    if let Some(clock) = TEST_PQ_NOW.with(|cell| cell.borrow().clone()) {
        return clock();
    }
    auth::current_now_unix()
}

/// Validate an HTTP(S) update feed base URL and return its bare origin
/// (`scheme://host[:port]`). Rejects non-http(s) schemes, missing hosts,
/// userinfo, query strings, and fragments before any network call.
pub(crate) fn validate_and_derive_http_origin(base: &str) -> Result<String, Error> {
    let parsed =
        url::Url::parse(base).map_err(|e| Error::Other(format!("invalid update feed URL: {e}")))?;
    match parsed.scheme() {
        "http" | "https" => {}
        scheme => {
            return Err(Error::Other(format!(
                "unsupported update feed URL scheme: {scheme}"
            )));
        }
    }
    let Some(host) = parsed.host_str() else {
        return Err(Error::Other("update feed URL must include a host".into()));
    };
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(Error::Other(
            "update feed URL must not include userinfo".into(),
        ));
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(Error::Other(
            "update feed URL must not include a query or fragment".into(),
        ));
    }
    Ok(match parsed.port() {
        Some(port) => format!("{}://{host}:{port}", parsed.scheme()),
        None => format!("{}://{host}", parsed.scheme()),
    })
}

fn read_bounded_http_bytes(url: &str, max_bytes: usize, what: &str) -> Result<Vec<u8>, Error> {
    let mut response = request_without_redirects(url)?;
    let mut out = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(max_bytes as u64 + 1)
        .read_to_end(&mut out)
        .map_err(|e| Error::Other(format!("could not read {what}: {e}")))?;
    if out.len() > max_bytes {
        return Err(Error::Other(format!(
            "{what} exceeds maximum size of {max_bytes} bytes"
        )));
    }
    Ok(out)
}

/// The first-party feed: one GET for the release list, then the package file
/// by name from the same place. Nothing else is sent.
#[derive(Clone)]
pub(crate) struct FirstPartyFeed {
    pub(crate) base: String,
}

// A feed entry may name only a sibling file, and neither request follows
// redirects. The updater must not contact a different host before verifying
// the downloaded package: that would already disclose an installation.
pub(crate) fn request_without_redirects(
    url: &str,
) -> Result<ureq::http::Response<ureq::Body>, Error> {
    use std::time::Duration;
    #[cfg(test)]
    let idle = Duration::from_secs(1);
    #[cfg(not(test))]
    let idle = Duration::from_secs(30);
    let response = solstone_core_https::download_agent(idle, Duration::from_secs(30))
        .get(url)
        .call()
        .map_err(|error| Error::Other(error.to_string()))?;
    if !response.status().is_success() {
        return Err(Error::Other(format!(
            "the update origin returned HTTP {}",
            response.status()
        )));
    }
    Ok(response)
}

impl FirstPartyFeed {
    pub(crate) fn origin(&self) -> Result<String, Error> {
        validate_and_derive_http_origin(&self.base)
    }

    pub(crate) fn trust_bundle_url(&self) -> Result<String, Error> {
        Ok(format!("{}{}", self.origin()?, auth::TRUST_BUNDLE_PATH))
    }

    pub(crate) fn offer_url(&self, product: &str, lane: &str) -> Result<String, Error> {
        Ok(format!(
            "{}{}",
            self.origin()?,
            auth::offer_origin_path_for(product, lane)
        ))
    }

    pub(crate) fn asset_url(&self, file_name: &str) -> Result<String, Error> {
        let _ = self.origin()?;
        if !asset_name_is_plain(file_name) {
            return Err(Error::Other(format!(
                "the update feed names a file outside itself: {file_name}"
            )));
        }
        Ok(format!("{}/{file_name}", self.base.trim_end_matches('/')))
    }

    pub(crate) fn get_release_feed(
        &self,
        channel: &str,
        _app: &Manifest,
        _staged_user_id: &str,
    ) -> Result<VelopackAssetFeed, Error> {
        let _ = self.origin()?;
        let url = format!(
            "{}/releases.{channel}.json",
            self.base.trim_end_matches('/')
        );
        let bytes = read_bounded_http_bytes(&url, MAX_FEED_BYTES, "release feed")?;
        let json = std::str::from_utf8(&bytes)
            .map_err(|error| Error::Other(format!("release feed is not valid UTF-8: {error}")))?;
        serde_json::from_str(json).map_err(Error::from)
    }
}

/// A package file the feed names must sit beside the feed itself.
pub(crate) fn asset_name_is_plain(file_name: &str) -> bool {
    !file_name.is_empty()
        && !file_name.starts_with('.')
        && !file_name.contains(['/', '\\', '?', '#', ':', '%'])
}

#[derive(Clone)]
enum FeedStore {
    Http(FirstPartyFeed),
    Dir(PathBuf),
}

#[derive(Clone)]
struct BoundOffer {
    file_name: String,
    version: String,
    offer_bytes: Vec<u8>,
    target: auth::Target,
}

#[derive(Clone)]
struct SignedFeed {
    store: FeedStore,
    state_dir: PathBuf,
    bound_offer: Arc<Mutex<Option<BoundOffer>>>,
    #[cfg(test)]
    test_pin: Option<auth::Root>,
    #[cfg(test)]
    test_now: Option<AuthNowFn>,
}

fn validate_windows_journal_offer(
    offer: &auth::Offer,
    identity: PackageIdentity,
) -> Result<auth::Target, Error> {
    if offer.release.revision != 0 {
        return Err(Error::Other(format!(
            "offer-revision: expected revision 0, got {}",
            offer.release.revision
        )));
    }
    if !offer.advisories.is_empty() {
        return Err(Error::Other(
            "offer-advisories: Windows offers must not carry advisories".into(),
        ));
    }
    let [target] = offer.targets.as_slice() else {
        return Err(Error::Other(format!(
            "offer-targets: expected exactly 1 target, got {}",
            offer.targets.len()
        )));
    };
    let expected_path = expected_target_path(&offer.release.coordinate, identity);
    if target.path != expected_path {
        return Err(Error::Other(format!(
            "target-path: expected {expected_path:?}, got {:?}",
            target.path
        )));
    }
    if target.kind != auth::KIND_FULL_PACKAGE {
        return Err(Error::Other(format!(
            "target-kind: expected {:?}, got {:?}",
            auth::KIND_FULL_PACKAGE,
            target.kind
        )));
    }
    if target.arch != identity.arch {
        return Err(Error::Other(format!(
            "target-arch: expected {:?}, got {:?}",
            identity.arch, target.arch
        )));
    }
    if target.length == 0 {
        return Err(Error::Other(
            "target-length: target length must be greater than zero".into(),
        ));
    }
    Ok(target.clone())
}

fn verify_asset_matches_offer(
    asset: &VelopackAsset,
    offer: &auth::Offer,
    target: &auth::Target,
    identity: PackageIdentity,
) -> Result<(), Error> {
    let canonical_file = canonical_package_filename(&offer.release.coordinate, identity);
    let expected_sha = auth::hex(&target.sha256);
    if !asset.Type.eq_ignore_ascii_case("Full") {
        return Err(Error::Other(
            "feed-offer-mismatch: asset is not a Full release".into(),
        ));
    }
    if asset.PackageId != "SolstoneJournal" {
        return Err(Error::Other(format!(
            "feed-offer-mismatch: unexpected PackageId {:?}",
            asset.PackageId
        )));
    }
    if asset.Version != offer.release.coordinate {
        return Err(Error::Other(format!(
            "feed-offer-mismatch: asset version {:?} disagrees with offered {:?}",
            asset.Version, offer.release.coordinate
        )));
    }
    if asset.FileName != canonical_file {
        return Err(Error::Other(format!(
            "feed-offer-mismatch: expected FileName {canonical_file:?}, got {:?}",
            asset.FileName
        )));
    }
    if asset.Size != target.length {
        return Err(Error::Other(format!(
            "feed-offer-mismatch: expected Size {}, got {}",
            target.length, asset.Size
        )));
    }
    if asset.SHA256.is_empty() || !asset.SHA256.eq_ignore_ascii_case(&expected_sha) {
        return Err(Error::Other(
            "feed-offer-mismatch: SHA256 is empty or does not match offer target".into(),
        ));
    }
    Ok(())
}

fn select_and_verify_feed_asset(
    feed: &VelopackAssetFeed,
    offer: &auth::Offer,
    target: &auth::Target,
    identity: PackageIdentity,
) -> Result<VelopackAsset, Error> {
    let mut matched: Option<VelopackAsset> = None;
    for asset in &feed.Assets {
        if asset.Type.eq_ignore_ascii_case("Delta") {
            continue;
        }
        if !asset.Type.eq_ignore_ascii_case("Full") {
            return Err(Error::Other(format!(
                "feed-invalid: unsupported asset type {:?}",
                asset.Type
            )));
        }
        let parsed = semver::Version::parse(&asset.Version).map_err(|_| {
            Error::Other(format!(
                "feed-invalid: unparseable Full asset version {:?}",
                asset.Version
            ))
        })?;
        let numeric = [parsed.major, parsed.minor, parsed.patch];
        if !parsed.pre.is_empty() || !parsed.build.is_empty() || parsed.to_string() != asset.Version
        {
            if numeric >= offer.release.version {
                return Err(Error::Other(format!(
                    "feed-invalid: non-canonical Full asset version {:?}",
                    asset.Version
                )));
            }
            continue;
        }
        if numeric > offer.release.version {
            return Err(Error::Other(format!(
                "feed-offer-mismatch: feed lists newer Full version {} than offered {}",
                asset.Version, offer.release.coordinate
            )));
        }
        if numeric == offer.release.version {
            if matched.is_some() {
                return Err(Error::Other(format!(
                    "feed-invalid: duplicate Full entry for version {}",
                    offer.release.coordinate
                )));
            }
            verify_asset_matches_offer(asset, offer, target, identity)?;
            matched = Some(asset.clone());
        }
    }
    matched.ok_or_else(|| {
        Error::Other(format!(
            "feed-offer-mismatch: feed omits Full entry for offered version {}",
            offer.release.coordinate
        ))
    })
}

fn seed_installed_floor(state_dir: &Path, pin: &auth::Root, current_version: &str) -> auth::R<()> {
    let Some(version) = auth::parse_semver_tuple(current_version) else {
        return Ok(());
    };
    let identity = compiled_identity();
    auth::record_installed_floor_for_product(
        state_dir,
        pin,
        identity.product,
        auth::LANE_RELEASE,
        version,
        0,
    )
}

impl SignedFeed {
    fn new(store: FeedStore, state_dir: PathBuf) -> Self {
        Self {
            store,
            state_dir,
            bound_offer: Arc::new(Mutex::new(None)),
            #[cfg(test)]
            test_pin: TEST_PQ_PIN.with(|cell| cell.borrow().clone()),
            #[cfg(test)]
            test_now: TEST_PQ_NOW.with(|cell| cell.borrow().clone()),
        }
    }

    fn root_pin(&self) -> Result<auth::Root, Error> {
        #[cfg(test)]
        {
            resolve_root_pin(self.test_pin.as_ref())
        }
        #[cfg(not(test))]
        {
            resolve_root_pin()
        }
    }

    fn auth_now(&self) -> u64 {
        #[cfg(test)]
        {
            resolve_auth_now(self.test_now.as_ref())
        }
        #[cfg(not(test))]
        {
            resolve_auth_now()
        }
    }

    fn latest_bound_offer(&self) -> Option<BoundOffer> {
        self.bound_offer.lock().expect("bound offer lock").clone()
    }

    fn fetch_trust_bytes(&self) -> Result<Vec<u8>, Error> {
        match &self.store {
            FeedStore::Http(feed) => {
                let url = feed.trust_bundle_url()?;
                read_bounded_http_bytes(&url, auth::MAX_BUNDLE_BYTES, "trust bundle")
            }
            FeedStore::Dir(dir) => {
                let rel = auth::TRUST_BUNDLE_PATH.trim_start_matches('/');
                auth::read_bounded_regular_file(
                    &dir.join(rel),
                    auth::MAX_BUNDLE_BYTES,
                    "trust bundle",
                )
                .map_err(|e| Error::Other(format!("could not read trust bundle: {e}")))
            }
        }
    }

    fn fetch_offer_bytes(&self, identity: PackageIdentity) -> Result<Vec<u8>, Error> {
        match &self.store {
            FeedStore::Http(feed) => {
                let url = feed.offer_url(identity.product, auth::LANE_RELEASE)?;
                read_bounded_http_bytes(&url, auth::MAX_OFFER_BYTES, "update offer")
            }
            FeedStore::Dir(dir) => {
                let path = auth::offer_origin_path_for(identity.product, auth::LANE_RELEASE);
                let rel = path.trim_start_matches('/');
                auth::read_bounded_regular_file(&dir.join(rel), auth::MAX_OFFER_BYTES, "offer")
                    .map_err(|e| Error::Other(format!("could not read update offer: {e}")))
            }
        }
    }

    fn fetch_raw_release_feed(
        &self,
        channel: &str,
        app: &Manifest,
        staged_user_id: &str,
    ) -> Result<VelopackAssetFeed, Error> {
        match &self.store {
            FeedStore::Http(feed) => feed.get_release_feed(channel, app, staged_user_id),
            FeedStore::Dir(dir) => {
                let release_file = dir.join(format!("releases.{channel}.json"));
                let bytes =
                    auth::read_bounded_regular_file(&release_file, MAX_FEED_BYTES, "release feed")
                        .map_err(|e| Error::Other(format!("could not read release feed: {e}")))?;
                let content = std::str::from_utf8(&bytes)
                    .map_err(|e| Error::Other(format!("release feed is not valid UTF-8: {e}")))?;
                serde_json::from_str(content)
                    .map_err(|e| Error::Other(format!("could not parse release feed: {e}")))
            }
        }
    }

    fn resolve_verified_bound_offer(
        &self,
        asset: &VelopackAsset,
        preferred: Option<&BoundOffer>,
    ) -> Result<BoundOffer, Error> {
        let identity = compiled_identity();
        let pin = self.root_pin()?;
        let now = self.auth_now();
        let cached_trust = auth::load_verified_cached_trust(&self.state_dir, &pin, now)
            .map_err(|e| Error::Other(format!("pq trust refused: {e}")))?;

        let captured = preferred.cloned().or_else(|| self.latest_bound_offer());
        if let Some(bound) = captured
            && bound.file_name == asset.FileName
            && bound.version == asset.Version
        {
            let offer = auth::verify_offer(
                &bound.offer_bytes,
                &cached_trust.policy,
                identity.product,
                auth::LANE_RELEASE,
                now,
            )
            .map_err(|e| Error::Other(format!("pq offer refused: {e}")))?;
            let target = validate_windows_journal_offer(&offer, identity)?;
            verify_asset_matches_offer(asset, &offer, &target, identity)?;
            return Ok(BoundOffer {
                file_name: asset.FileName.clone(),
                version: asset.Version.clone(),
                offer_bytes: bound.offer_bytes,
                target,
            });
        }

        let cached_bytes =
            auth::read_cached_offer(&self.state_dir, identity.product, auth::LANE_RELEASE)
                .map_err(|e| Error::Other(format!("pq offer read failed: {e}")))?
                .ok_or_else(|| {
                    Error::Other("pq-missing: no verified offer bound to download".into())
                })?;
        let offer = auth::verify_offer(
            &cached_bytes,
            &cached_trust.policy,
            identity.product,
            auth::LANE_RELEASE,
            now,
        )
        .map_err(|e| Error::Other(format!("pq offer refused: {e}")))?;
        let target = validate_windows_journal_offer(&offer, identity)?;
        verify_asset_matches_offer(asset, &offer, &target, identity)?;
        Ok(BoundOffer {
            file_name: asset.FileName.clone(),
            version: asset.Version.clone(),
            offer_bytes: cached_bytes,
            target,
        })
    }
}

impl UpdateSource for SignedFeed {
    fn open_admitted_release_entry(
        &self,
        asset: &VelopackAsset,
        local_file: &Path,
    ) -> Result<Option<std::fs::File>, Error> {
        let pin = self.root_pin()?;
        let now = self.auth_now();
        let sidecar = local_file.with_file_name(format!("{}.minisig", asset.FileName));
        match classify_staged_package(
            &self.state_dir,
            &pin,
            now,
            local_file,
            &sidecar,
            &asset.FileName,
            "0.0.0",
            Some(asset),
        ) {
            StagedAdmission::Admitted { file, .. } => Ok(Some(file)),
            StagedAdmission::DeferredExpired(reason) => {
                Err(Error::Other(format!("pq-deferred-expired: {reason}")))
            }
            StagedAdmission::RetireInvalid(reason) => {
                Err(Error::Other(format!("pq-refused: {reason}")))
            }
        }
    }

    fn get_release_feed(
        &self,
        channel: &str,
        app: &Manifest,
        staged_user_id: &str,
    ) -> Result<VelopackAssetFeed, Error> {
        let identity = compiled_identity();
        if channel != identity.channel {
            return Err(Error::Other(format!(
                "channel-mismatch: expected {:?}, got {channel:?}",
                identity.channel
            )));
        }
        let pin = self.root_pin()?;
        let now = self.auth_now();
        let running_version = [app.version.major, app.version.minor, app.version.patch];

        for attempt in 0..2 {
            // Stage 1: fetch, verify, and persist trust.cbor strictly BEFORE fetching offer.cose.
            let trusted_root = auth::load_trusted_root(&self.state_dir, &pin)
                .map_err(|e| Error::Other(format!("pq trust state refused: {e}")))?;
            let trust_bytes = self.fetch_trust_bytes()?;
            let (verified_root, verified_policy, policy_bytes) =
                auth::verify_bundle_with_policy_bytes(&trust_bytes, &trusted_root, now)
                    .map_err(|e| Error::Other(format!("pq trust bundle refused: {e}")))?;
            auth::commit_verified_trust(
                &self.state_dir,
                &pin,
                &trust_bytes,
                &verified_root,
                &verified_policy,
                &policy_bytes,
            )
            .map_err(|e| Error::Other(format!("pq trust commit refused: {e}")))?;

            // Stage 2: fetch and verify offer.cose against the Stage 1 policy.
            let offer_bytes = self.fetch_offer_bytes(identity)?;
            let offer = auth::verify_offer(
                &offer_bytes,
                &verified_policy,
                identity.product,
                auth::LANE_RELEASE,
                now,
            )
            .map_err(|e| Error::Other(format!("pq offer refused: {e}")))?;
            let target = validate_windows_journal_offer(&offer, identity)?;

            // Refuse downgrade relative to the running version BEFORE committing offer watermarks.
            if offer.release.version < running_version {
                return Err(Error::Other(format!(
                    "downgrade-refused: offered release {} is older than running {}.{}.{}",
                    offer.release.coordinate,
                    running_version[0],
                    running_version[1],
                    running_version[2]
                )));
            }

            let raw_feed = self.fetch_raw_release_feed(channel, app, staged_user_id)?;
            let verified_full = select_and_verify_feed_asset(&raw_feed, &offer, &target, identity)?;

            match auth::commit_verified_offer(
                &self.state_dir,
                &pin,
                auth::LANE_RELEASE,
                &verified_policy,
                &policy_bytes,
                &offer_bytes,
                &offer,
                None,
                None,
            ) {
                Ok(_) => {
                    let bound = BoundOffer {
                        file_name: verified_full.FileName.clone(),
                        version: verified_full.Version.clone(),
                        offer_bytes,
                        target,
                    };
                    *self.bound_offer.lock().expect("bound offer lock") = Some(bound);
                    return Ok(VelopackAssetFeed {
                        Assets: vec![verified_full],
                    });
                }
                Err(err) if err.code == "policy-stale" && attempt == 0 => {
                    log::info!("update policy advanced during check; retrying once from Stage 1");
                    continue;
                }
                Err(err) => {
                    return Err(Error::Other(format!("pq offer commit refused: {err}")));
                }
            }
        }
        Err(Error::Other(
            "policy-stale: update policy changed repeatedly during check".into(),
        ))
    }

    fn download_release_entry(
        &self,
        asset: &VelopackAsset,
        local_file: &Path,
        progress_sender: Option<Sender<i16>>,
    ) -> Result<(), Error> {
        let bound = self.resolve_verified_bound_offer(asset, None)?;
        let dl_result = match &self.store {
            FeedStore::Http(feed) => package_admission::download_http_package(
                feed,
                asset,
                &bound.target.sha256,
                local_file,
                progress_sender,
                || true,
                true,
            ),
            FeedStore::Dir(dir) => package_admission::download_dir_package(
                dir,
                asset,
                &bound.target.sha256,
                local_file,
                progress_sender,
                || true,
                true,
            ),
        };
        dl_result?;
        // Re-verify the bound offer under current persisted trust before exposing
        // the staged offer so a revocation committed mid-download aborts promotion.
        let post_result: Result<(), Error> = (|| {
            let _ = self.resolve_verified_bound_offer(asset, Some(&bound))?;
            auth::write_staged_offer(&self.state_dir, &asset.FileName, &bound.offer_bytes)
                .map_err(|e| Error::Other(format!("could not persist staged offer: {e}")))?;
            Ok(())
        })();
        if let Err(err) = post_result {
            discard_transfer(local_file);
            if let Some(parent) = local_file.parent() {
                discard_transfer(&parent.join(format!("{}.minisig", asset.FileName)));
            }
            return Err(err);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectionReport {
    pub known: bool,
    pub unrestricted: bool,
    pub roaming: bool,
    pub over_data_limit: bool,
    pub background_restricted: bool,
}

pub fn background_download_allowed(report: ConnectionReport) -> bool {
    report.known
        && report.unrestricted
        && !report.roaming
        && !report.over_data_limit
        && !report.background_restricted
}

pub fn deferral_reason(report: ConnectionReport) -> Option<&'static str> {
    if !report.known {
        Some("unknown")
    } else if report.roaming {
        Some("roaming")
    } else if !report.unrestricted {
        Some("metered")
    } else if report.over_data_limit || report.background_restricted {
        Some("restricted")
    } else {
        None
    }
}

#[cfg(windows)]
pub fn probe_connection() -> ConnectionReport {
    use windows::Networking::Connectivity::{
        NetworkConnectivityLevel, NetworkCostType, NetworkInformation,
    };

    use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
    use windows::Win32::System::Com::CoIncrementMTAUsage;
    use windows::Win32::System::WinRT::{
        RO_INIT_MULTITHREADED, RO_INIT_SINGLETHREADED, RoInitialize, RoUninitialize,
    };

    let unknown = || ConnectionReport {
        known: false,
        unrestricted: false,
        roaming: false,
        over_data_limit: false,
        background_restricted: false,
    };
    // windows-rs caches agile activation factories for the process. Keep one
    // MTA lease for that same lifetime, including between short-lived workers.
    // Releasing the last apartment per probe can invalidate the cached factory.
    static MTA_AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*MTA_AVAILABLE.get_or_init(|| unsafe { CoIncrementMTAUsage() }.is_ok()) {
        return unknown();
    }
    let initialized = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.or_else(|error| {
        if error.code() == RPC_E_CHANGED_MODE {
            unsafe { RoInitialize(RO_INIT_SINGLETHREADED) }
        } else {
            Err(error)
        }
    });
    if initialized.is_err() {
        return unknown();
    }
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { RoUninitialize() };
        }
    }
    let _apartment = Apartment;

    let profile = match NetworkInformation::GetInternetConnectionProfile() {
        Ok(p) => p,
        Err(_) => {
            return ConnectionReport {
                known: false,
                unrestricted: false,
                roaming: false,
                over_data_limit: false,
                background_restricted: false,
            };
        }
    };

    let connected = match profile.GetNetworkConnectivityLevel() {
        Ok(level) => level == NetworkConnectivityLevel::InternetAccess,
        Err(_) => false,
    };
    if !connected {
        return ConnectionReport {
            known: false,
            unrestricted: false,
            roaming: false,
            over_data_limit: false,
            background_restricted: false,
        };
    }

    let cost_obj = match profile.GetConnectionCost() {
        Ok(c) => c,
        Err(_) => {
            return ConnectionReport {
                known: false,
                unrestricted: false,
                roaming: false,
                over_data_limit: false,
                background_restricted: false,
            };
        }
    };

    let (Ok(roaming), Ok(over_data_limit), Ok(background_restricted), Ok(kind)) = (
        cost_obj.Roaming(),
        cost_obj.OverDataLimit(),
        cost_obj.BackgroundDataUsageRestricted(),
        cost_obj.NetworkCostType(),
    ) else {
        return unknown();
    };
    let unrestricted = match kind {
        NetworkCostType::Unrestricted => true,
        NetworkCostType::Fixed | NetworkCostType::Variable => false,
        _ => return unknown(),
    };

    ConnectionReport {
        known: true,
        unrestricted,
        roaming,
        over_data_limit,
        background_restricted,
    }
}

#[cfg(not(windows))]
pub fn probe_connection() -> ConnectionReport {
    ConnectionReport {
        known: false,
        unrestricted: false,
        roaming: false,
        over_data_limit: false,
        background_restricted: false,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LaunchKind {
    Plain,
    SignIn,
    AfterUpdate,
}

pub type SpawnHelperFn = Box<dyn FnOnce(&Path, &VelopackAsset) -> Result<(), String> + Send>;

pub struct ApplyHooks {
    pub stop_journal: Box<dyn FnOnce() -> Result<(), String> + Send>,
    pub resume_journal: Box<dyn FnOnce() -> Result<(), String> + Send>,
    pub spawn_helper: SpawnHelperFn,
    pub exit_process: Box<dyn FnOnce(i32) + Send>,
}

fn production_stop_journal() -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::journal::stop_for_update()
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

fn production_resume_journal() -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::journal::restore_update_intent()
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

pub fn production_apply_hooks(feed: Option<&str>) -> ApplyHooks {
    let feed_str = feed.map(|s| s.to_string());
    let state_dir = prefs::state_dir();
    ApplyHooks {
        stop_journal: Box::new(production_stop_journal),
        resume_journal: Box::new(production_resume_journal),
        spawn_helper: Box::new(move |packages_dir, asset| {
            let (manager, _, _, update_path, signed_feed) =
                build_manager(feed_str.as_deref(), state_dir.clone());
            let (Some(manager), Some(update_path)) = (manager, update_path) else {
                return Err("update manager unavailable".into());
            };
            let pin = signed_feed.root_pin().map_err(|e| e.to_string())?;
            let now = signed_feed.auth_now();
            spawn_verified_helper_with_auth(
                &manager,
                packages_dir,
                &update_path,
                &state_dir,
                &pin,
                now,
                asset,
            )
            .map_err(|e| e.to_string())
        }),
        exit_process: Box::new(|code| {
            std::process::exit(code);
        }),
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum StartApply {
    NotCandidate,
    AppliedExiting,
    Deferred {
        failure: &'static str,
        detail: String,
        stop_attempted: bool,
        restore_error: Option<String>,
    },
}

pub fn is_newer_version(candidate: &str, baseline: &str) -> bool {
    match (
        semver::Version::parse(candidate),
        semver::Version::parse(baseline),
    ) {
        (Ok(cand), Ok(base)) => cand > base,
        _ => false,
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct PendingRecord {
    pub file: String,
}

fn pending_update_path_for(state_dir: &Path) -> PathBuf {
    state_dir.join("pending-update.json")
}

fn read_pending_record_in(state_dir: &Path) -> Option<PendingRecord> {
    let path = pending_update_path_for(state_dir);
    let content = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

fn write_pending_record_in(state_dir: &Path, record: &PendingRecord) -> Result<(), std::io::Error> {
    let path = pending_update_path_for(state_dir);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let content = serde_json::to_string(record).map_err(std::io::Error::other)?;
    let temp = path.with_extension("tmp");
    std::fs::write(&temp, content)?;
    std::fs::rename(&temp, &path)?;
    Ok(())
}

#[cfg(all(test, feature = "full-tests"))]
pub fn read_pending_record() -> Option<PendingRecord> {
    read_pending_record_in(&prefs::state_dir())
}

#[cfg(all(test, feature = "full-tests"))]
pub fn write_pending_record(record: &PendingRecord) -> Result<(), std::io::Error> {
    write_pending_record_in(&prefs::state_dir(), record)
}

fn owned_package_version_for(name: &str, identity: PackageIdentity) -> Option<String> {
    let version = name
        .strip_prefix("SolstoneJournal-")?
        .strip_suffix(identity.package_suffix)?;
    let parsed = semver::Version::parse(version).ok()?;
    (parsed.pre.is_empty() && parsed.build.is_empty() && parsed.to_string() == version)
        .then(|| version.to_owned())
}

fn owned_package_version(name: &str) -> Option<String> {
    owned_package_version_for(name, compiled_identity())
}

enum StagedAdmission {
    Admitted {
        file: std::fs::File,
        version: String,
        length: u64,
        squirrel_sha256: [u8; 32],
    },
    DeferredExpired(String),
    RetireInvalid(String),
}

enum OfferEval {
    Fresh,
    Expired,
    DifferentPackage,
    Invalid(String),
}

fn evaluate_offer_for_package(
    offer_bytes: &[u8],
    policy: &auth::Policy,
    identity: PackageIdentity,
    file_version: &str,
    pkg_len: u64,
    pkg_sha256: &[u8; 32],
    now: u64,
) -> OfferEval {
    let offer =
        match auth::authenticate_offer(offer_bytes, policy, identity.product, auth::LANE_RELEASE) {
            Ok(o) => o,
            Err(err) => return OfferEval::Invalid(err.to_string()),
        };
    let target = match validate_windows_journal_offer(&offer, identity) {
        Ok(t) => t,
        Err(err) => return OfferEval::Invalid(err.to_string()),
    };
    if offer.release.coordinate != file_version
        || target.length != pkg_len
        || &target.sha256 != pkg_sha256
    {
        return OfferEval::DifferentPackage;
    }
    if offer.issued > now.saturating_add(auth::CLOCK_SKEW) {
        return OfferEval::Invalid("offer-future: offer issued in the future".into());
    }
    if now >= offer.expires {
        return OfferEval::Expired;
    }
    OfferEval::Fresh
}

#[allow(clippy::too_many_arguments)]
fn classify_staged_package(
    state_dir: &Path,
    pin: &auth::Root,
    now: u64,
    package_path: &Path,
    sidecar_path: &Path,
    canonical_file_name: &str,
    current_version: &str,
    expected_asset: Option<&VelopackAsset>,
) -> StagedAdmission {
    let identity = compiled_identity();
    if !asset_name_is_plain(canonical_file_name) {
        return StagedAdmission::RetireInvalid("filename is not plain".into());
    }
    let Some(file_version) = owned_package_version_for(canonical_file_name, identity) else {
        return StagedAdmission::RetireInvalid(format!(
            "package filename {canonical_file_name:?} is not canonical for {}",
            identity.product
        ));
    };
    let Some(file_ver_tuple) = auth::parse_semver_tuple(&file_version) else {
        return StagedAdmission::RetireInvalid("package version is not canonical".into());
    };
    if let Some(asset) = expected_asset {
        if !asset.Type.eq_ignore_ascii_case("Full") {
            return StagedAdmission::RetireInvalid("only full updates are supported".into());
        }
        if asset.PackageId != "SolstoneJournal"
            || asset.FileName != canonical_file_name
            || asset.Version != file_version
            || asset.Size == 0
        {
            return StagedAdmission::RetireInvalid(
                "asset metadata disagrees with canonical package identity".into(),
            );
        }
    }
    if !is_newer_version(&file_version, current_version) {
        return StagedAdmission::RetireInvalid(format!(
            "downgrade-refused: staged package {file_version} is not newer than {current_version}"
        ));
    }

    // Authenticate cached trust against state.json BEFORE evaluating expiry so
    // policy-rollback/policy-conflict and signer-revoked (even under an expired
    // policy) always classify as RetireInvalid, never DeferredExpired.
    let cached_trust = match auth::load_authenticated_cached_trust(state_dir, pin) {
        Ok(trust) => trust,
        Err(err) => return StagedAdmission::RetireInvalid(err.to_string()),
    };
    if cached_trust.policy.issued > now.saturating_add(auth::CLOCK_SKEW) {
        return StagedAdmission::RetireInvalid(
            "policy-future: cached policy is in the future".into(),
        );
    }
    let policy_expired = now >= cached_trust.policy.expires;

    if let Some(lane) = cached_trust
        .state
        .lane_state(identity.product, auth::LANE_RELEASE)
        && let Some(ref floor) = lane.installed_release
        && ((file_ver_tuple, 0) < floor.key() || file_ver_tuple < floor.journal_version)
    {
        return StagedAdmission::RetireInvalid(format!(
            "downgrade-refused: staged package {file_version} is below installed floor {}",
            floor.coordinate
        ));
    }

    // Verify native minisign (exact `package <canonical_file_name>`), length,
    // SHA-256, strict `.nuspec`, and unique `Squirrel.exe` from one open handle.
    let native = match expected_asset {
        Some(asset) => package_admission::admit_existing_package(package_path, sidecar_path, asset),
        None => package_admission::admit_cached_package(package_path, sidecar_path),
    };
    let native = match native {
        Ok(admitted) => admitted,
        Err(err) => return StagedAdmission::RetireInvalid(err.to_string()),
    };
    if native.version != file_version {
        return StagedAdmission::RetireInvalid(format!(
            "nuspec version {} disagrees with filename version {file_version}",
            native.version
        ));
    }
    if let Some(asset) = expected_asset {
        if native.length != asset.Size {
            return StagedAdmission::RetireInvalid("package size mismatch".into());
        }
        if !asset.SHA256.is_empty()
            && !asset
                .SHA256
                .eq_ignore_ascii_case(&auth::hex(&native.sha256))
        {
            return StagedAdmission::RetireInvalid("package SHA-256 mismatch".into());
        }
    }

    // Check cache/<product>-release-offer.cose first when coordinate/length/sha256
    // match (upgrading staged/<FileName>.offer.cose on fresh match), else fall back
    // to staged/<FileName>.offer.cose.
    let cached_offer =
        match auth::read_cached_offer(state_dir, identity.product, auth::LANE_RELEASE) {
            Ok(bytes) => bytes,
            Err(err) => return StagedAdmission::RetireInvalid(err.to_string()),
        };
    let staged_offer = match auth::read_staged_offer(state_dir, canonical_file_name) {
        Ok(bytes) => bytes,
        Err(err) => return StagedAdmission::RetireInvalid(err.to_string()),
    };

    let mut cached_expired = false;
    let mut cached_invalid: Option<String> = None;
    if let Some(ref cached_bytes) = cached_offer {
        match evaluate_offer_for_package(
            cached_bytes,
            &cached_trust.policy,
            identity,
            &file_version,
            native.length,
            &native.sha256,
            now,
        ) {
            OfferEval::Fresh => {
                if policy_expired {
                    return StagedAdmission::DeferredExpired("policy-expired".into());
                }
                if staged_offer.as_deref() != Some(cached_bytes.as_slice()) {
                    let _ = auth::write_staged_offer(state_dir, canonical_file_name, cached_bytes);
                }
                return StagedAdmission::Admitted {
                    file: native.file,
                    version: native.version,
                    length: native.length,
                    squirrel_sha256: native.squirrel_sha256,
                };
            }
            OfferEval::Expired => {
                cached_expired = true;
            }
            OfferEval::DifferentPackage => {}
            OfferEval::Invalid(reason) => {
                cached_invalid = Some(reason);
            }
        }
    }

    if let Some(ref staged_bytes) = staged_offer {
        match evaluate_offer_for_package(
            staged_bytes,
            &cached_trust.policy,
            identity,
            &file_version,
            native.length,
            &native.sha256,
            now,
        ) {
            OfferEval::Fresh => {
                if policy_expired {
                    StagedAdmission::DeferredExpired("policy-expired".into())
                } else {
                    StagedAdmission::Admitted {
                        file: native.file,
                        version: native.version,
                        length: native.length,
                        squirrel_sha256: native.squirrel_sha256,
                    }
                }
            }
            OfferEval::Expired => StagedAdmission::DeferredExpired(if policy_expired {
                "policy-expired".into()
            } else {
                "offer-expired".into()
            }),
            OfferEval::Invalid(reason) => {
                if cached_expired {
                    // A non-revoked renewed offer already sits in cache for these
                    // exact bytes and only expired; keep the package for renewal.
                    StagedAdmission::DeferredExpired(if policy_expired {
                        "policy-expired".into()
                    } else {
                        "offer-expired".into()
                    })
                } else {
                    StagedAdmission::RetireInvalid(reason)
                }
            }
            OfferEval::DifferentPackage => {
                if cached_expired {
                    StagedAdmission::DeferredExpired(if policy_expired {
                        "policy-expired".into()
                    } else {
                        "offer-expired".into()
                    })
                } else {
                    StagedAdmission::RetireInvalid(
                        "staged offer disagrees with package coordinate, length, or SHA-256".into(),
                    )
                }
            }
        }
    } else if cached_expired {
        StagedAdmission::DeferredExpired(if policy_expired {
            "policy-expired".into()
        } else {
            "offer-expired".into()
        })
    } else if let Some(reason) = cached_invalid {
        StagedAdmission::RetireInvalid(reason)
    } else {
        StagedAdmission::RetireInvalid("pq-missing: staged package has no bound PQ offer".into())
    }
}

fn retire_staged_file_set(packages_dir: &Path, state_dir: &Path, file_name: &str, current: &str) {
    if owned_package_version(file_name).is_some_and(|v| is_newer_version(&v, current)) {
        let _ = remove_if_present(&packages_dir.join(file_name));
        let _ = remove_if_present(&packages_dir.join(format!("{file_name}.minisig")));
    }
    remove_offer(state_dir, file_name);
}

fn remove_offer(dir: &Path, name: &str) {
    if auth::remove_staged_offer(dir, name).is_err() {
        app_warn!("could not remove staged offer");
    }
}

fn cleanup_failure(error: &std::io::Error) {
    let code = error.raw_os_error();
    log::warn!(target: &format!("journal-app:update cleanup failed ({:?}, os={code:?})", error.kind()), "");
}

// Only for files this worker created. Do not sleep in startup recovery.
fn discard_transfer(path: &Path) {
    #[cfg(windows)]
    let remove = remove_abandoned_file;
    #[cfg(not(windows))]
    let remove = |path: &Path| std::fs::remove_file(path);
    for attempt in 0..=3 {
        match remove(path) {
            Ok(()) => {
                log::info!(target: "journal-app:cleanup_complete", "");
                return;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(e) => {
                cleanup_failure(&e);
                if !cfg!(windows) || attempt == 3 || !matches!(e.raw_os_error(), Some(32 | 33)) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(50 << attempt));
            }
        }
    }
}

fn remove_if_present(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result.inspect_err(cleanup_failure),
    }
}

// Only these two forms are written by download_impl. In particular,
// accepting a filename for signature verification does not give us ownership.
#[cfg(windows)]
fn sweep_partials(directory: &Path) {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(e) => return cleanup_failure(&e),
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                cleanup_failure(&e);
                continue;
            }
        };
        let name = entry.file_name();
        let Some(stem) = name.to_str().and_then(|n| n.strip_suffix(".partial")) else {
            continue;
        };
        let package = stem
            .strip_suffix(".minisig")
            .map_or_else(|| format!("{stem}.nupkg"), str::to_owned);
        if owned_package_version(&package).is_some() {
            match remove_abandoned_file(&entry.path()) {
                Ok(()) => log::info!(target: "journal-app:abandoned transfer removed", ""),
                Err(e) => cleanup_failure(&e),
            }
        }
    }
}

fn cache_operation_lock(directory: &Path) -> Result<velopack::lockfile::LockFile, Error> {
    std::fs::create_dir_all(directory)?;
    Ok(velopack::lockfile::LockFile::try_acquire_lock(
        directory.join(".solstone_update_lock"),
    )?)
}

fn retire_other_pending(
    directory: &Path,
    state_dir: &Path,
    current: &str,
    keep: Option<&str>,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let base = name.strip_suffix(".minisig").unwrap_or(name);
        if keep == Some(base) {
            continue;
        }
        if owned_package_version(base).is_some_and(|version| is_newer_version(&version, current)) {
            remove_if_present(&entry.path())?;
        }
    }
    let keep_slice: Vec<&str> = keep.into_iter().collect();
    auth::prune_staged_offers_except(state_dir, &keep_slice)
        .inspect_err(|_| app_warn!("could not prune staged offers"))
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(())
}

// Cache recovery mutates only our canonical package namespace, under the same
// lock used by transfer and apply. Installed-version cache files remain intact,
// and authentic-but-expired staged packages stay retained for zero-GET renewal.
fn hydrate_pending(
    directory: &Path,
    manager: &UpdateManager,
    state_dir: &Path,
    pin: &auth::Root,
    now: u64,
) -> Option<String> {
    let result = (|| -> Result<Option<String>, Error> {
        let _guard = cache_operation_lock(directory)?;
        #[cfg(windows)]
        sweep_partials(directory);
        let current = manager.get_current_version_as_string();
        let record = read_pending_record_in(state_dir);
        let pending_path = pending_update_path_for(state_dir);

        let mut keep: Option<&str> = None;
        let mut keep_pending_record = false;
        let mut ready_version: Option<String> = None;

        if let Some(ref record) = record {
            match owned_package_version(&record.file) {
                Some(file_ver) if is_newer_version(&file_ver, &current) => {
                    let pkg = directory.join(&record.file);
                    let sig = directory.join(format!("{}.minisig", record.file));
                    match classify_staged_package(
                        state_dir,
                        pin,
                        now,
                        &pkg,
                        &sig,
                        &record.file,
                        &current,
                        None,
                    ) {
                        StagedAdmission::Admitted { version, .. } => {
                            keep = Some(record.file.as_str());
                            keep_pending_record = true;
                            ready_version = Some(version);
                        }
                        StagedAdmission::DeferredExpired(reason) => {
                            log::info!(
                                "retaining expired staged update {} for renewal: {reason}",
                                record.file
                            );
                            keep = Some(record.file.as_str());
                            keep_pending_record = true;
                        }
                        StagedAdmission::RetireInvalid(reason) => {
                            app_warn!("retiring invalid staged update {}: {reason}", record.file);
                        }
                    }
                }
                _ => {
                    // Non-canonical or <= current_version: drop only pending-update.json
                    // (and any stale staged offer); keep installed-version .nupkg/.minisig.
                }
            }
        }

        retire_other_pending(directory, state_dir, &current, keep)?;
        if !keep_pending_record {
            remove_if_present(&pending_path)?;
        }
        Ok(ready_version)
    })();
    match result {
        Ok(version) => version,
        Err(error) => {
            app_warn!("pending update recovery failed: {error}");
            None
        }
    }
}

fn reconcile_pending_state(
    directory: &Path,
    state_dir: &Path,
    current: &str,
    pin: &auth::Root,
    now: u64,
) -> Option<String> {
    let Ok(_guard) = cache_operation_lock(directory) else {
        return None;
    };
    #[cfg(windows)]
    sweep_partials(directory);
    let pending_path = pending_update_path_for(state_dir);
    let Some(record) = read_pending_record_in(state_dir) else {
        let _ = retire_other_pending(directory, state_dir, current, None);
        return None;
    };
    let Some(file_ver) = owned_package_version(&record.file) else {
        let _ = remove_if_present(&pending_path);
        return None;
    };
    if !is_newer_version(&file_ver, current) {
        let _ = remove_if_present(&pending_path);
        remove_offer(state_dir, &record.file);
        return None;
    }
    let pkg = directory.join(&record.file);
    let sig = directory.join(format!("{}.minisig", record.file));
    match classify_staged_package(state_dir, pin, now, &pkg, &sig, &record.file, current, None) {
        StagedAdmission::Admitted { version, .. } => Some(version),
        StagedAdmission::DeferredExpired(reason) => {
            log::info!(
                "staged update {} deferred due to expiry ({reason}); retained for renewal",
                record.file
            );
            None
        }
        StagedAdmission::RetireInvalid(reason) => {
            app_warn!(
                "retiring staged update {} after check: {reason}",
                record.file
            );
            retire_staged_file_set(directory, state_dir, &record.file, current);
            let _ = remove_if_present(&pending_path);
            None
        }
    }
}

fn try_reuse_retained_package(
    packages_dir: &Path,
    update_path: Option<&Path>,
    state_dir: &Path,
    current: &str,
    asset: &VelopackAsset,
    bound: &BoundOffer,
) -> Option<String> {
    let Ok(_guard) = cache_operation_lock(packages_dir) else {
        return None;
    };
    let pkg_path = packages_dir.join(&asset.FileName);
    let sig_path = packages_dir.join(format!("{}.minisig", asset.FileName));
    let pkg_present = std::fs::symlink_metadata(&pkg_path).is_ok();
    let sig_present = std::fs::symlink_metadata(&sig_path).is_ok();
    if !pkg_present && !sig_present {
        return None;
    }
    if pkg_present
        && sig_present
        && let Ok(admitted) = package_admission::admit_existing_package(&pkg_path, &sig_path, asset)
        && admitted.length == bound.target.length
        && admitted.sha256 == bound.target.sha256
    {
        #[cfg(windows)]
        if let Some(helper_path) = update_path
            && package_admission::open_and_verify_helper(helper_path, &admitted.squirrel_sha256)
                .is_err()
            && let Err(err) = extract_helper_to_path(helper_path, &pkg_path)
        {
            app_warn!("could not refresh update helper for retained package: {err}");
            return None;
        }
        #[cfg(not(windows))]
        let _ = update_path;
        drop(admitted.file);
        if auth::write_staged_offer(state_dir, &asset.FileName, &bound.offer_bytes).is_ok()
            && write_pending_record_in(
                state_dir,
                &PendingRecord {
                    file: asset.FileName.clone(),
                },
            )
            .is_ok()
        {
            let _ = retire_other_pending(packages_dir, state_dir, current, Some(&asset.FileName));
            return Some(admitted.version);
        }
        return None;
    }

    // Retained bytes at the target filename failed dual check: retire them if newer
    // than running so the caller falls through to a clean fresh download.
    retire_staged_file_set(packages_dir, state_dir, &asset.FileName, current);
    if read_pending_record_in(state_dir).is_some_and(|rec| rec.file == asset.FileName) {
        let _ = remove_if_present(&pending_update_path_for(state_dir));
    }
    None
}

fn apply_on_start_packages(
    packages_dir: &Path,
    state_dir: &Path,
    current_version: &str,
    pin: &auth::Root,
    now: u64,
    hooks: ApplyHooks,
) -> StartApply {
    let _guard = match cache_operation_lock(packages_dir) {
        Ok(guard) => guard,
        Err(error) => {
            app_warn!("update cache unavailable: {error}");
            return StartApply::Deferred {
                failure: "install",
                detail: error.to_string(),
                stop_attempted: false,
                restore_error: None,
            };
        }
    };
    if let Err(err) = seed_installed_floor(state_dir, pin, current_version) {
        app_warn!("could not seed installed update floor: {err}");
    }
    let pending_path = pending_update_path_for(state_dir);
    let Ok(content) = std::fs::read_to_string(&pending_path) else {
        return StartApply::NotCandidate;
    };
    let Ok(record) = serde_json::from_str::<PendingRecord>(&content) else {
        let _ = remove_if_present(&pending_path);
        return StartApply::NotCandidate;
    };
    let Some(file_version) = owned_package_version(&record.file) else {
        let _ = remove_if_present(&pending_path);
        return StartApply::NotCandidate;
    };
    // Check filename version against current_version BEFORE deleting package files
    // so <= current_version installer cache entries (.nupkg/.minisig) remain intact.
    if !is_newer_version(&file_version, current_version) {
        let _ = remove_if_present(&pending_path);
        remove_offer(state_dir, &record.file);
        return StartApply::NotCandidate;
    }
    let package_path = packages_dir.join(&record.file);
    let sidecar_path = packages_dir.join(format!("{}.minisig", record.file));
    if std::fs::symlink_metadata(&package_path).is_err()
        || std::fs::symlink_metadata(&sidecar_path).is_err()
    {
        let _ = remove_if_present(&pending_path);
        remove_offer(state_dir, &record.file);
        return StartApply::NotCandidate;
    }

    let (admitted_file, admitted_version, admitted_len) = match classify_staged_package(
        state_dir,
        pin,
        now,
        &package_path,
        &sidecar_path,
        &record.file,
        current_version,
        None,
    ) {
        StagedAdmission::Admitted {
            file,
            version,
            length,
            ..
        } => (file, version, length),
        StagedAdmission::DeferredExpired(reason) => {
            app_warn!("cached package deferred due to expiry: {reason}");
            return StartApply::NotCandidate;
        }
        StagedAdmission::RetireInvalid(reason) => {
            app_warn!("cached package failed admission: {reason}");
            let _ = remove_if_present(&pending_path);
            let _ = remove_if_present(&package_path);
            let _ = remove_if_present(&sidecar_path);
            remove_offer(state_dir, &record.file);
            return StartApply::NotCandidate;
        }
    };

    if let Err(e) = (hooks.stop_journal)() {
        app_warn!("stop_journal failed: {e}");
        return StartApply::Deferred {
            failure: "stop",
            detail: e,
            stop_attempted: true,
            restore_error: (hooks.resume_journal)().err(),
        };
    }

    let asset = VelopackAsset {
        FileName: record.file.clone(),
        PackageId: "SolstoneJournal".into(),
        Version: admitted_version,
        Type: "Full".into(),
        Size: admitted_len,
        ..Default::default()
    };

    let spawn_result = (hooks.spawn_helper)(packages_dir, &asset);
    drop(admitted_file);
    match spawn_result {
        Ok(()) => {
            (hooks.exit_process)(0);
            StartApply::AppliedExiting
        }
        Err(e) => {
            app_warn!("spawn_helper failed: {e}");
            StartApply::Deferred {
                failure: "install",
                detail: e,
                stop_attempted: true,
                restore_error: (hooks.resume_journal)().err(),
            }
        }
    }
}

pub fn apply_on_start(acquired: bool, launch: LaunchKind, hooks: ApplyHooks) -> StartApply {
    if !acquired || launch == LaunchKind::AfterUpdate {
        return StartApply::NotCandidate;
    }
    let loc = match velopack::locator::auto_locate_app_manifest(
        velopack::locator::LocationContext::FromCurrentExe,
    ) {
        Ok(loc) => loc,
        Err(_) => return StartApply::NotCandidate,
    };
    let current_version = loc.get_manifest_version().to_string();
    let packages_dir = loc.get_packages_dir();
    let state_dir = prefs::state_dir();
    #[cfg(test)]
    let pin = match resolve_root_pin(None) {
        Ok(pin) => pin,
        Err(err) => {
            app_warn!("cannot resolve update root pin: {err}");
            return StartApply::NotCandidate;
        }
    };
    #[cfg(not(test))]
    let pin = match resolve_root_pin() {
        Ok(pin) => pin,
        Err(err) => {
            app_warn!("cannot resolve update root pin: {err}");
            return StartApply::NotCandidate;
        }
    };
    #[cfg(test)]
    let now = resolve_auth_now(None);
    #[cfg(not(test))]
    let now = resolve_auth_now();
    apply_on_start_packages(
        &packages_dir,
        &state_dir,
        &current_version,
        &pin,
        now,
        hooks,
    )
}

#[cfg(test)]
pub fn apply_on_start_test(
    acquired: bool,
    launch: LaunchKind,
    packages_dir: &Path,
    current_version: &str,
    hooks: ApplyHooks,
) -> StartApply {
    if !acquired || launch == LaunchKind::AfterUpdate {
        return StartApply::NotCandidate;
    }
    let state_dir = prefs::state_dir();
    let pin = match resolve_root_pin(None) {
        Ok(pin) => pin,
        Err(err) => {
            app_warn!("cannot resolve update root pin: {err}");
            return StartApply::NotCandidate;
        }
    };
    let now = resolve_auth_now(None);
    apply_on_start_packages(packages_dir, &state_dir, current_version, &pin, now, hooks)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Phase {
    Unavailable,
    Idle,
    Checking,
    Available,
    Downloading(i16),
    Ready,
    Installing,
    Failed(String),
}

fn phase_is_busy(phase: &Phase) -> bool {
    matches!(
        phase,
        Phase::Unavailable | Phase::Checking | Phase::Downloading(_) | Phase::Installing
    )
}

struct Inner {
    manager: Option<UpdateManager>,
    packages_dir: Option<PathBuf>,
    update_path: Option<PathBuf>,
    state_dir: PathBuf,
    feed_store: FeedStore,
    signed_feed: SignedFeed,
    phase: Phase,
    info: Option<UpdateInfo>,
    info_offer: Option<BoundOffer>,
    up_to_date: bool,
    prefs: Prefs,
    downloaded_version: Option<String>,
    failure: Option<&'static str>,
    restore_error: Option<String>,
    deferral: Option<&'static str>,
    last_download_failure_at: Option<u64>,
    clock: Arc<dyn Fn() -> u64 + Send + Sync>,
    probe: Arc<dyn Fn() -> ConnectionReport + Send + Sync>,
}

impl Inner {
    fn now(&self) -> u64 {
        (self.clock)()
    }

    fn probe(&self) -> ConnectionReport {
        (self.probe)()
    }
}

#[derive(Clone)]
pub struct Updater {
    inner: Arc<Mutex<Inner>>,
    notify: Arc<dyn Fn(Value) + Send + Sync>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// `<root>\current\bin\journal-app.exe` → `<root>`.
fn install_root() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .ancestors()
        .nth(3)
        .map(Path::to_path_buf)
}

/// Velopack reads a per-install staging id from `packages\.betaId` and mints
/// a random one when the file is absent. An empty file means none is minted
/// and none is kept.
fn keep_staging_id_empty() {
    if let Some(root) = install_root() {
        let packages = root.join("packages");
        let _ = std::fs::create_dir_all(&packages);
        let _ = std::fs::write(packages.join(".betaId"), "");
    }
}

fn build_manager(
    feed: Option<&str>,
    state_dir: PathBuf,
) -> (
    Option<UpdateManager>,
    Option<PathBuf>,
    FeedStore,
    Option<PathBuf>,
    SignedFeed,
) {
    keep_staging_id_empty();
    let options = UpdateOptions {
        ExplicitChannel: Some(CHANNEL.to_owned()),
        MaximumDeltasBeforeFallback: -1,
        ..Default::default()
    };
    let located = velopack::locator::auto_locate_app_manifest(
        velopack::locator::LocationContext::FromCurrentExe,
    )
    .ok();
    let packages_dir = located.as_ref().map(|locator| locator.get_packages_dir());
    let update_path = located.as_ref().map(|locator| locator.get_update_path());
    let feed_store = match feed {
        Some(feed) if Path::new(feed).is_dir() => FeedStore::Dir(PathBuf::from(feed)),
        Some(feed) => FeedStore::Http(FirstPartyFeed {
            base: feed.to_owned(),
        }),
        None => FeedStore::Http(FirstPartyFeed {
            base: FEED_URL.to_owned(),
        }),
    };
    let source = SignedFeed::new(feed_store.clone(), state_dir);
    let Some(packages_dir) = packages_dir else {
        return (None, None, feed_store, None, source);
    };

    let manager = UpdateManager::new(source.clone(), Some(options), None).ok();
    if manager.is_some() {
        (manager, Some(packages_dir), feed_store, update_path, source)
    } else {
        (None, None, feed_store, None, source)
    }
}

impl Updater {
    pub fn new(feed: Option<&str>, notify: impl Fn(Value) + Send + Sync + 'static) -> Self {
        prefs::initialize();
        let state_dir = prefs::state_dir();
        let (manager, packages_dir, feed_store, update_path, signed_feed) =
            build_manager(feed, state_dir.clone());
        let mut downloaded_version = None;
        let mut phase = if manager.is_some() {
            Phase::Idle
        } else {
            Phase::Unavailable
        };

        if let (Some(dir), Some(manager)) = (&packages_dir, &manager)
            && let Ok(pin) = signed_feed.root_pin()
        {
            let current = manager.get_current_version_as_string();
            if let Err(err) = seed_installed_floor(&state_dir, &pin, &current) {
                app_warn!("could not seed installed update floor: {err}");
            }
            downloaded_version =
                hydrate_pending(dir, manager, &state_dir, &pin, signed_feed.auth_now());
            if downloaded_version.is_some() {
                phase = Phase::Ready;
            }
        }

        Self {
            inner: Arc::new(Mutex::new(Inner {
                manager,
                packages_dir,
                update_path,
                state_dir,
                feed_store,
                signed_feed,
                phase,
                info: None,
                info_offer: None,
                up_to_date: false,
                prefs: prefs::load(),
                downloaded_version,
                failure: None,
                restore_error: None,
                deferral: None,
                last_download_failure_at: None,
                clock: Arc::new(now),
                probe: Arc::new(probe_connection),
            })),
            notify: Arc::new(notify),
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    pub fn new_with_locator(
        feed: Option<&str>,
        locator: velopack::locator::VelopackLocatorConfig,
        notify: impl Fn(Value) + Send + Sync + 'static,
    ) -> Self {
        prefs::initialize();
        keep_staging_id_empty();
        let state_dir = prefs::state_dir();
        let packages_dir = locator.PackagesDir.clone();
        let update_path = locator.UpdateExePath.clone();
        let options = UpdateOptions {
            ExplicitChannel: Some(CHANNEL.to_owned()),
            MaximumDeltasBeforeFallback: -1,
            ..Default::default()
        };
        let feed_store = match feed {
            Some(feed) if Path::new(feed).is_dir() => FeedStore::Dir(PathBuf::from(feed)),
            Some(feed) => FeedStore::Http(FirstPartyFeed {
                base: feed.to_owned(),
            }),
            None => FeedStore::Http(FirstPartyFeed {
                base: FEED_URL.to_owned(),
            }),
        };
        let signed_feed = SignedFeed::new(feed_store.clone(), state_dir.clone());
        let manager = UpdateManager::new(signed_feed.clone(), Some(options), Some(locator)).ok();
        let mut downloaded_version = None;
        let mut phase = if manager.is_some() {
            Phase::Idle
        } else {
            Phase::Unavailable
        };

        if let Some(manager) = &manager
            && let Ok(pin) = signed_feed.root_pin()
        {
            let current = manager.get_current_version_as_string();
            if let Err(err) = seed_installed_floor(&state_dir, &pin, &current) {
                app_warn!("could not seed installed update floor: {err}");
            }
            downloaded_version = hydrate_pending(
                &packages_dir,
                manager,
                &state_dir,
                &pin,
                signed_feed.auth_now(),
            );
            if downloaded_version.is_some() {
                phase = Phase::Ready;
            }
        }

        Self {
            inner: Arc::new(Mutex::new(Inner {
                manager,
                packages_dir: Some(packages_dir),
                update_path: Some(update_path),
                state_dir,
                feed_store,
                signed_feed,
                phase,
                info: None,
                info_offer: None,
                up_to_date: false,
                prefs: prefs::load(),
                downloaded_version,
                failure: None,
                restore_error: None,
                deferral: None,
                last_download_failure_at: None,
                clock: Arc::new(now),
                // Transport/state fixtures choose their cost explicitly. Real WinRT
                // lifetime is covered by the native probe regression and live app.
                probe: Arc::new(|| ConnectionReport {
                    known: false,
                    unrestricted: false,
                    roaming: false,
                    over_data_limit: false,
                    background_restricted: false,
                }),
            })),
            notify: Arc::new(notify),
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    pub fn set_clock(&self, clock: Arc<dyn Fn() -> u64 + Send + Sync>) {
        self.inner.lock().expect("update state").clock = clock;
    }

    #[cfg(all(test, feature = "full-tests"))]
    pub fn set_probe(&self, probe: Arc<dyn Fn() -> ConnectionReport + Send + Sync>) {
        self.inner.lock().expect("update state").probe = probe;
    }

    pub fn now(&self) -> u64 {
        self.inner.lock().expect("update state").now()
    }

    pub fn probe(&self) -> ConnectionReport {
        self.inner.lock().expect("update state").probe()
    }

    pub fn view(&self) -> Value {
        let inner = self.inner.lock().expect("update state");
        let (phase_str, percent) = match &inner.phase {
            Phase::Unavailable => ("unavailable", None),
            Phase::Idle => ("idle", None),
            Phase::Checking => ("checking", None),
            Phase::Available => ("available", None),
            Phase::Downloading(pct) => ("downloading", Some(*pct)),
            Phase::Ready => ("ready", None),
            Phase::Installing => ("installing", None),
            Phase::Failed(_) => ("failed", None),
        };
        let current = inner
            .manager
            .as_ref()
            .map(UpdateManager::get_current_version_as_string);
        let next_start = match (&inner.downloaded_version, &current) {
            (Some(downloaded), Some(cur)) => is_newer_version(downloaded, cur),
            _ => false,
        };
        let target_version = inner.info.as_ref().and_then(|info| {
            let feed_ver = &info.TargetFullRelease.Version;
            match &inner.downloaded_version {
                Some(downloaded) if !is_newer_version(feed_ver, downloaded) => None,
                _ => Some(feed_ver.clone()),
            }
        });
        let up_to_date = inner.up_to_date && inner.downloaded_version.is_none();
        json!({
            "phase": phase_str,
            "percent": percent,
            "current": current,
            "last_checked_at": inner.prefs.last_checked_at,
            "auto_check": inner.prefs.auto_check,
            "auto_download": inner.prefs.auto_download,
            "interval": inner.prefs.interval,
            "downloaded_version": inner.downloaded_version,
            "target_version": target_version,
            "deferral": if inner.prefs.auto_download { inner.deferral } else { None },
            "failure": inner.failure,
            "detail": match &inner.phase {
                Phase::Failed(detail) if matches!(inner.failure, Some("stop" | "install")) => Some(detail),
                _ => None,
            },
            "restore_error": inner.restore_error,
            "next_start": next_start,
            "up_to_date": up_to_date,
        })
    }

    fn push(&self) {
        (self.notify)(self.view());
    }

    fn set_phase(&self, phase: Phase) {
        self.inner.lock().expect("update state").phase = phase;
        self.push();
    }

    fn set_download_percent(&self, percent: i16) {
        let mut inner = self.inner.lock().expect("update state");
        if matches!(inner.phase, Phase::Downloading(_)) {
            inner.phase = Phase::Downloading(percent);
        }
        drop(inner);
        self.push();
    }

    /// Check the feed. Runs on the caller's thread; call it off the window's.
    pub fn check(&self) {
        {
            let mut inner = self.inner.lock().expect("update state");
            if phase_is_busy(&inner.phase) {
                return;
            }
            inner.phase = Phase::Checking;
        }
        self.push();
        let (manager, packages_dir, update_path, state_dir, signed_feed) = {
            let inner = self.inner.lock().expect("update state");
            (
                inner.manager.clone(),
                inner.packages_dir.clone(),
                inner.update_path.clone(),
                inner.state_dir.clone(),
                inner.signed_feed.clone(),
            )
        };
        let result = manager.as_ref().map(UpdateManager::check_for_updates);
        let current = manager
            .as_ref()
            .map(UpdateManager::get_current_version_as_string);
        let bound_after_check = signed_feed.latest_bound_offer();
        let auth_pin = signed_feed.root_pin().ok();
        let auth_now = signed_feed.auth_now();
        let now_ts = self.now();
        let auto_download = {
            let mut inner = self.inner.lock().expect("update state");
            match result {
                Some(Ok(UpdateCheck::UpdateAvailable(mut info))) => {
                    prefs::update_last_checked_at(now_ts);
                    inner.prefs.last_checked_at = Some(now_ts);

                    if !info.TargetFullRelease.Type.eq_ignore_ascii_case("Full") {
                        inner.info = None;
                        inner.info_offer = None;
                        inner.up_to_date = false;
                        inner.failure = Some("check");
                        app_warn!("only full updates are supported");
                        inner.phase = Phase::Failed("only full updates are supported".to_owned());
                        false
                    } else {
                        let matching_bound = bound_after_check.filter(|b| {
                            b.file_name == info.TargetFullRelease.FileName
                                && b.version == info.TargetFullRelease.Version
                        });
                        // Probe retained packages/<FileName> even when downloaded_version is None
                        // (e.g. after offline restart under DeferredExpired) so unchanged-byte
                        // offer renewals restore Ready with zero .nupkg GETs.
                        let reused_version = match (&packages_dir, &current, &matching_bound) {
                            (Some(dir), Some(cur), Some(bound))
                                if is_newer_version(&info.TargetFullRelease.Version, cur) =>
                            {
                                try_reuse_retained_package(
                                    dir,
                                    update_path.as_deref(),
                                    &state_dir,
                                    cur,
                                    &info.TargetFullRelease,
                                    bound,
                                )
                            }
                            _ => None,
                        };
                        if let Some(version) = reused_version {
                            inner.downloaded_version = Some(version);
                            inner.info = None;
                            inner.info_offer = None;
                            inner.failure = None;
                            inner.deferral = None;
                            inner.up_to_date = false;
                            inner.phase = Phase::Ready;
                            false
                        } else {
                            // Reconcile any previously staged older package against the newly
                            // committed policy (e.g. retire immediately if its leaf was revoked).
                            if let (Some(dir), Some(cur), Some(pin)) =
                                (&packages_dir, &current, &auth_pin)
                            {
                                inner.downloaded_version =
                                    reconcile_pending_state(dir, &state_dir, cur, pin, auth_now);
                            }
                            let target_v = &info.TargetFullRelease.Version;
                            let is_newer = match &inner.downloaded_version {
                                Some(d) => is_newer_version(target_v, d),
                                None => match &current {
                                    Some(c) => is_newer_version(target_v, c),
                                    None => true,
                                },
                            };
                            if is_newer {
                                info.BaseRelease = None;
                                info.DeltasToTarget.clear();
                                inner.info = Some(*info);
                                inner.info_offer = matching_bound;
                                inner.up_to_date = false;
                                inner.failure = None;
                                inner.phase = Phase::Available;
                                inner.prefs.auto_download
                            } else {
                                inner.info = None;
                                inner.info_offer = None;
                                inner.failure = None;
                                if inner.downloaded_version.is_some() {
                                    inner.phase = Phase::Ready;
                                    inner.up_to_date = false;
                                } else {
                                    inner.phase = Phase::Idle;
                                    inner.up_to_date = true;
                                }
                                false
                            }
                        }
                    }
                }
                Some(Ok(UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty)) => {
                    prefs::update_last_checked_at(now_ts);
                    inner.prefs.last_checked_at = Some(now_ts);
                    if let (Some(dir), Some(cur), Some(pin)) = (&packages_dir, &current, &auth_pin)
                    {
                        inner.downloaded_version =
                            reconcile_pending_state(dir, &state_dir, cur, pin, auth_now);
                    }
                    inner.info = None;
                    inner.info_offer = None;
                    inner.failure = None;
                    if inner.downloaded_version.is_some() {
                        inner.phase = Phase::Ready;
                        inner.up_to_date = false;
                    } else {
                        inner.phase = Phase::Idle;
                        inner.up_to_date = true;
                    }
                    false
                }
                Some(Err(error)) => {
                    prefs::update_last_checked_at(now_ts);
                    inner.prefs.last_checked_at = Some(now_ts);
                    app_warn!("update check failed: {error}");
                    // Stage 1 may have already persisted a revoking or newer policy before Stage 2
                    // failed; immediately reconcile any currently displayed staged package.
                    if let (Some(dir), Some(cur), Some(pin)) = (&packages_dir, &current, &auth_pin)
                    {
                        inner.downloaded_version =
                            reconcile_pending_state(dir, &state_dir, cur, pin, auth_now);
                    }
                    inner.info = None;
                    inner.info_offer = None;
                    inner.failure = Some("check");
                    inner.phase = Phase::Failed("the check failed".to_owned());
                    inner.up_to_date = false;
                    false
                }
                None => {
                    inner.phase = Phase::Unavailable;
                    inner.up_to_date = false;
                    false
                }
            }
        };
        self.push();
        if auto_download {
            self.download_background();
        }
    }

    /// Download the update the last check found, reporting progress.
    pub fn download(&self) {
        self.download_impl(false);
    }

    pub fn download_background(&self) {
        {
            let mut inner = self.inner.lock().expect("update state");
            if let Some(disk_prefs) = prefs::load_if_readable() {
                inner.prefs = disk_prefs;
            }
            if !inner.prefs.auto_download {
                return;
            }
        }
        self.download_impl(true);
    }

    fn download_impl(&self, is_background: bool) {
        let (
            info,
            info_offer,
            packages_dir,
            state_dir,
            feed_store,
            signed_feed,
            downloaded_version,
            update_path,
        ) = {
            let mut inner = self.inner.lock().expect("update state");
            if !matches!(inner.phase, Phase::Available | Phase::Failed(_))
                || inner.info.is_none()
                || inner.packages_dir.is_none()
            {
                return;
            }
            inner.phase = Phase::Downloading(0);
            inner.deferral = None;
            inner.failure = None;
            (
                inner.info.clone(),
                inner.info_offer.clone(),
                inner.packages_dir.clone(),
                inner.state_dir.clone(),
                inner.feed_store.clone(),
                inner.signed_feed.clone(),
                inner.downloaded_version.clone(),
                inner.update_path.clone(),
            )
        };
        let Some(info) = info else { return };
        let Some(packages_dir) = packages_dir else {
            self.set_phase(Phase::Unavailable);
            return;
        };

        if downloaded_version
            .as_deref()
            .is_some_and(|d| !is_newer_version(&info.TargetFullRelease.Version, d))
        {
            self.set_phase(Phase::Ready);
            return;
        }

        if is_background {
            let probe = self.probe();
            if !background_download_allowed(probe) {
                let mut inner = self.inner.lock().expect("update state");
                inner.deferral = deferral_reason(probe);
                inner.last_download_failure_at = None;
                inner.failure = None;
                inner.phase = Phase::Available;
                drop(inner);
                self.push();
                return;
            }
        }

        let asset = info.TargetFullRelease;
        if owned_package_version(&asset.FileName).as_deref() != Some(&asset.Version) {
            let mut inner = self.inner.lock().expect("update state");
            inner.last_download_failure_at = Some(inner.now());
            inner.failure = Some("download");
            app_warn!("target package name is not plain");
            inner.phase = Phase::Failed("target package name is not plain".into());
            drop(inner);
            self.push();
            return;
        }

        let bound_offer =
            match signed_feed.resolve_verified_bound_offer(&asset, info_offer.as_ref()) {
                Ok(bound) => bound,
                Err(error) => {
                    self.fail_download(error.to_string());
                    return;
                }
            };

        let final_nupkg = packages_dir.join(&asset.FileName);
        let final_sidecar = packages_dir.join(format!("{}.minisig", asset.FileName));
        let temp_nupkg = packages_dir.join(&asset.FileName).with_extension("partial");
        let temp_sidecar = packages_dir.join(format!("{}.minisig.partial", asset.FileName));

        if final_nupkg.is_dir() {
            let mut inner = self.inner.lock().expect("update state");
            inner.last_download_failure_at = Some(inner.now());
            inner.failure = Some("download");
            app_warn!("target package path is a directory");
            inner.phase = Phase::Failed("target package path is a directory".into());
            drop(inner);
            self.push();
            return;
        }

        let _cache_guard = match cache_operation_lock(&packages_dir) {
            Ok(guard) => guard,
            Err(error) => {
                self.fail_download(error.to_string());
                return;
            }
        };
        #[cfg(windows)]
        sweep_partials(&packages_dir);
        // A busy name for this version must fail before starting the transfer.
        #[cfg(windows)]
        for path in [&temp_nupkg, &temp_sidecar] {
            if let Err(error) = remove_abandoned_file(path) {
                cleanup_failure(&error);
                self.fail_download(error.to_string());
                return;
            }
        }
        self.push();
        let (sender, receiver) = channel::<i16>();
        let progress = self.clone();
        let reporter = std::thread::spawn(move || {
            for percent in receiver {
                progress.set_download_percent(percent);
            }
        });

        let updater_for_loop = self.clone();
        let is_allowed = move || {
            if is_background {
                background_download_allowed(updater_for_loop.probe())
            } else {
                true
            }
        };

        let dl_result = match feed_store {
            FeedStore::Http(feed) => package_admission::download_http_package(
                &feed,
                &asset,
                &bound_offer.target.sha256,
                &temp_nupkg,
                Some(sender),
                is_allowed,
                false,
            ),
            FeedStore::Dir(dir) => package_admission::download_dir_package(
                &dir,
                &asset,
                &bound_offer.target.sha256,
                &temp_nupkg,
                Some(sender),
                is_allowed,
                false,
            ),
        };

        let _ = reporter.join();

        if let Err(e) = dl_result {
            // Admission cleans just the files it created. Nothing is staged yet.
            if package_admission::is_deferral_error(&e) {
                let probe = self.probe();
                let mut inner = self.inner.lock().expect("update state");
                inner.deferral = deferral_reason(probe);
                inner.last_download_failure_at = None;
                inner.failure = None;
                inner.phase = Phase::Available;
                drop(inner);
                self.push();
                return;
            } else {
                let mut inner = self.inner.lock().expect("update state");
                app_warn!("package transfer or admission failed: {e}");
                inner.deferral = None;
                inner.last_download_failure_at = Some(inner.now());
                inner.failure = Some("download");
                inner.phase = Phase::Failed("the download did not finish".into());
                drop(inner);
                self.push();
                return;
            }
        }

        // Re-verify the bound offer under current persisted trust before extracting
        // the helper so a revocation committed mid-download aborts cleanly.
        if let Err(error) = signed_feed.resolve_verified_bound_offer(&asset, Some(&bound_offer)) {
            discard_transfer(&temp_nupkg);
            discard_transfer(&temp_sidecar);
            self.fail_download(error.to_string());
            return;
        }

        let prepare_result = prepare_verified_helper(
            &temp_nupkg,
            &temp_sidecar,
            bound_offer.target.length,
            &bound_offer.target.sha256,
            |package| {
                #[cfg(windows)]
                {
                    let path = update_path
                        .as_deref()
                        .ok_or_else(|| Error::Other("update helper path unavailable".into()))?;
                    extract_helper_to_path(path, package)
                }
                #[cfg(not(windows))]
                {
                    let _ = (update_path, package);
                    Ok(())
                }
            },
        );
        if let Err(error) = prepare_result {
            discard_transfer(&temp_nupkg);
            discard_transfer(&temp_sidecar);
            self.fail_download(error.to_string());
            return;
        }

        let current = self
            .inner
            .lock()
            .expect("update state")
            .manager
            .as_ref()
            .expect("installed update manager")
            .get_current_version_as_string();

        // Each rename transfers ownership of exactly one name. A blocked
        // destination can still belong to a previous download.
        let mut package = &temp_nupkg;
        let mut signature = &temp_sidecar;
        let mut wrote_offer = false;
        let post_delete_step = (|| -> Result<String, velopack::Error> {
            let pin = signed_feed.root_pin()?;
            let now = signed_feed.auth_now();
            // Re-verify under current persisted trust right before promotion.
            let _ = signed_feed.resolve_verified_bound_offer(&asset, Some(&bound_offer))?;
            // Refuse promotion if any older pending package cannot be retired.
            retire_other_pending(&packages_dir, &state_dir, &current, Some(&asset.FileName))
                .map_err(|error| Error::Other(error.to_string()))?;
            std::fs::rename(&temp_nupkg, &final_nupkg)
                .map_err(|e| velopack::Error::Other(e.to_string()))?;
            package = &final_nupkg;
            std::fs::rename(&temp_sidecar, &final_sidecar)
                .map_err(|e| velopack::Error::Other(e.to_string()))?;
            signature = &final_sidecar;
            auth::write_staged_offer(&state_dir, &asset.FileName, &bound_offer.offer_bytes)
                .map_err(|e| Error::Other(format!("could not persist staged offer: {e}")))?;
            wrote_offer = true;
            write_pending_record_in(
                &state_dir,
                &PendingRecord {
                    file: asset.FileName.clone(),
                },
            )
            .map_err(|e| velopack::Error::Other(e.to_string()))?;

            match classify_staged_package(
                &state_dir,
                &pin,
                now,
                &final_nupkg,
                &final_sidecar,
                &asset.FileName,
                &current,
                Some(&asset),
            ) {
                StagedAdmission::Admitted { version, .. } => Ok(version),
                StagedAdmission::DeferredExpired(reason) => {
                    Err(Error::Other(format!("pq-deferred-expired: {reason}")))
                }
                StagedAdmission::RetireInvalid(reason) => {
                    Err(Error::Other(format!("pq-refused: {reason}")))
                }
            }
        })();

        match post_delete_step {
            Ok(version) => {
                let mut inner = self.inner.lock().expect("update state");
                inner.downloaded_version = Some(version);
                inner.failure = None;
                inner.deferral = None;
                inner.phase = Phase::Ready;
                drop(inner);
                self.push();
            }
            Err(e) => {
                app_warn!("post-delete commit step failed: {e}");
                discard_transfer(package);
                discard_transfer(signature);
                if wrote_offer {
                    remove_offer(&state_dir, &asset.FileName);
                }

                let pending_path = pending_update_path_for(&state_dir);
                let mut keep_pending_record = false;
                let remaining_version = read_pending_record_in(&state_dir).and_then(|rec| {
                    if !asset_name_is_plain(&rec.file)
                        || (wrote_offer && rec.file == asset.FileName)
                    {
                        return None;
                    }
                    let pin = signed_feed.root_pin().ok()?;
                    let now = signed_feed.auth_now();
                    let pkg = packages_dir.join(&rec.file);
                    let sig = packages_dir.join(format!("{}.minisig", rec.file));
                    match classify_staged_package(
                        &state_dir, &pin, now, &pkg, &sig, &rec.file, &current, None,
                    ) {
                        StagedAdmission::Admitted { version, .. } => {
                            keep_pending_record = true;
                            Some(version)
                        }
                        StagedAdmission::DeferredExpired(_) => {
                            keep_pending_record = true;
                            None
                        }
                        StagedAdmission::RetireInvalid(_) => None,
                    }
                });

                if !keep_pending_record {
                    discard_transfer(&pending_path);
                }

                let mut inner = self.inner.lock().expect("update state");
                inner.downloaded_version = remaining_version;
                inner.deferral = None;
                inner.last_download_failure_at = Some(inner.now());
                inner.failure = Some("download");
                inner.phase = Phase::Failed("the download did not finish".into());
                drop(inner);
                self.push();
            }
        }
    }

    fn fail_download(&self, error: String) {
        app_warn!("update download failed: {error}");
        let mut inner = self.inner.lock().expect("update state");
        inner.deferral = None;
        inner.last_download_failure_at = Some(inner.now());
        inner.failure = Some("download");
        inner.phase = Phase::Failed("the download did not finish".into());
        drop(inner);
        self.push();
    }

    /// Hand off to the installer. On success this process exits here and the
    /// installer opens the app again once the update is in place.
    pub fn install(&self) {
        let (packages_dir, update_path, state_dir, current_version, manager, signed_feed) = {
            let mut inner = self.inner.lock().expect("update state");
            if phase_is_busy(&inner.phase) || inner.downloaded_version.is_none() {
                return;
            }
            inner.restore_error = None;
            inner.phase = Phase::Installing;
            let dir = inner.packages_dir.clone();
            let upd = inner.update_path.clone();
            let sdir = inner.state_dir.clone();
            let cur = inner
                .manager
                .as_ref()
                .map(UpdateManager::get_current_version_as_string)
                .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
            let mgr = inner.manager.clone();
            let feed = inner.signed_feed.clone();
            (dir, upd, sdir, cur, mgr, feed)
        };
        let (Some(packages_dir), Some(update_path), Some(manager)) =
            (packages_dir, update_path, manager)
        else {
            return;
        };

        self.push();

        let Ok(pin) = signed_feed.root_pin() else {
            self.note_start(StartApply::NotCandidate);
            return;
        };
        let now = signed_feed.auth_now();
        let spawn_state_dir = state_dir.clone();
        let spawn_pin = pin.clone();

        let hooks = ApplyHooks {
            stop_journal: Box::new(production_stop_journal),
            resume_journal: Box::new(production_resume_journal),
            spawn_helper: Box::new(move |packages_dir, asset| {
                spawn_verified_helper_with_auth(
                    &manager,
                    packages_dir,
                    &update_path,
                    &spawn_state_dir,
                    &spawn_pin,
                    now,
                    asset,
                )
                .map_err(|e| e.to_string())
            }),
            exit_process: Box::new(|code| {
                std::process::exit(code);
            }),
        };

        let outcome = apply_on_start_packages(
            &packages_dir,
            &state_dir,
            &current_version,
            &pin,
            now,
            hooks,
        );
        self.note_start(outcome);
    }

    #[cfg(all(test, feature = "full-tests"))]
    pub fn install_with_hooks(&self, hooks: ApplyHooks) {
        let (packages_dir, state_dir, current_version, signed_feed) = {
            let mut inner = self.inner.lock().expect("update state");
            if phase_is_busy(&inner.phase) || inner.downloaded_version.is_none() {
                return;
            }
            inner.restore_error = None;
            inner.phase = Phase::Installing;
            let dir = inner.packages_dir.clone();
            let sdir = inner.state_dir.clone();
            let cur = inner
                .manager
                .as_ref()
                .map(UpdateManager::get_current_version_as_string)
                .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
            let feed = inner.signed_feed.clone();
            (dir, sdir, cur, feed)
        };
        let Some(packages_dir) = packages_dir else {
            return;
        };

        self.push();
        let Ok(pin) = signed_feed.root_pin() else {
            self.note_start(StartApply::NotCandidate);
            return;
        };
        let now = signed_feed.auth_now();
        let outcome = apply_on_start_packages(
            &packages_dir,
            &state_dir,
            &current_version,
            &pin,
            now,
            hooks,
        );
        self.note_start(outcome);
    }

    pub fn note_start(&self, outcome: StartApply) {
        match outcome {
            StartApply::Deferred {
                failure,
                detail,
                restore_error,
                ..
            } => {
                let mut inner = self.inner.lock().expect("update state");
                inner.failure = Some(failure);
                app_warn!("the update did not finish");
                inner.restore_error = restore_error;
                inner.phase = Phase::Failed(detail);
                drop(inner);
                self.push();
            }
            StartApply::NotCandidate => {
                let mut inner = self.inner.lock().expect("update state");
                if inner.phase == Phase::Installing {
                    inner.downloaded_version = None;
                    inner.failure = Some("install");
                    app_warn!("downloaded update unavailable");
                    inner.phase =
                        Phase::Failed("the downloaded update is no longer available".into());
                    drop(inner);
                    self.push();
                }
            }
            StartApply::AppliedExiting => {}
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    pub fn set_prefs(&self, auto_check: bool, auto_download: bool, interval: CheckInterval) {
        let _ = self.try_set_prefs(auto_check, auto_download, interval);
    }

    pub fn try_set_prefs(
        &self,
        auto_check: bool,
        auto_download: bool,
        interval: CheckInterval,
    ) -> Result<(), String> {
        let updated = prefs::try_update_settings(auto_check, auto_download, interval)?;
        {
            let mut inner = self.inner.lock().expect("update state");
            inner.prefs = updated;
        }
        self.push();
        Ok(())
    }

    /// Whether a scheduled check is due now.
    pub fn check_due(&self) -> bool {
        let inner = self.inner.lock().expect("update state");
        if !inner.prefs.auto_check {
            return false;
        }
        if matches!(
            inner.phase,
            Phase::Unavailable | Phase::Checking | Phase::Downloading(_) | Phase::Installing
        ) {
            return false;
        }
        let now = inner.now();
        inner
            .prefs
            .last_checked_at
            .is_none_or(|at| now.saturating_sub(at) >= inner.prefs.interval.seconds())
    }

    pub fn poll_tick(&self) {
        if let Some(disk_prefs) = prefs::load_if_readable() {
            let mut inner = self.inner.lock().expect("update state");
            inner.prefs = disk_prefs;
        }

        if self.check_due() {
            self.check();
            return;
        }

        let should_retry = {
            let mut inner = self.inner.lock().expect("update state");
            if let Some(disk_prefs) = prefs::load_if_readable() {
                inner.prefs = disk_prefs;
            }
            if !inner.prefs.auto_download || inner.info.is_none() {
                false
            } else if inner.deferral.is_some() {
                true
            } else if inner.failure == Some("download") {
                if let Some(fail_ts) = inner.last_download_failure_at {
                    inner.now().saturating_sub(fail_ts) >= 900
                } else {
                    false
                }
            } else {
                false
            }
        };

        if should_retry {
            self.download_background();
        }
    }

    /// Check on the owner's schedule for as long as the app runs.
    pub fn run_schedule(&self) {
        let updater = self.clone();
        std::thread::spawn(move || {
            // Let the window and the journal settle before the first check.
            std::thread::sleep(std::time::Duration::from_secs(30));
            loop {
                updater.poll_tick();
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
        });
    }
}

// Keep the authenticated file open through helper extraction. On Windows the
// admission handle excludes writes/replacement, including through hard links.
fn prepare_verified_helper(
    package: &Path,
    sidecar: &Path,
    expected_length: u64,
    expected_sha256: &[u8; 32],
    prepare: impl FnOnce(&Path) -> Result<(), Error>,
) -> Result<(), Error> {
    let admitted = package_admission::admit_cached_package(package, sidecar)?;
    if admitted.length != expected_length || &admitted.sha256 != expected_sha256 {
        return Err(Error::Other(
            "staged package length or SHA-256 disagrees with authorized offer".into(),
        ));
    }
    let package_guard = admitted.file;
    prepare(package)?;
    drop(package_guard); // release before renaming the package on Windows
    Ok(())
}

// Hold the same exclusive handle through deletion. A writer may allow
// FILE_SHARE_DELETE, so removing by name would also unlink a live transfer.
#[cfg(windows)]
fn remove_abandoned_file(path: &Path) -> std::io::Result<()> {
    use std::io;
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FileDispositionInfo,
        GetFileInformationByHandle, SetFileInformationByHandle,
    };

    let file = match std::fs::OpenOptions::new()
        .access_mode(DELETE | FILE_READ_ATTRIBUTES)
        .share_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the handle stays open and the output is a writable file information structure.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // Opening without backup semantics excludes directories.
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 || info.nNumberOfLinks != 1 {
        return Err(io::Error::other("linked update temporary file"));
    }
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: the handle has DELETE access and the buffer matches the class and size.
    if unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfo,
            (&raw const disposition).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(windows)]
fn remove_abandoned_helpers(helper: &Path) -> std::io::Result<()> {
    let Some(parent) = helper.parent() else {
        return Ok(());
    };
    // Velopack's bundle extractor writes .<name>.tmp.<pid>.<nanos>.<attempt>
    // beside the destination, then renames it. Both callers hold the cache lock.
    let Some(name) = helper.file_name().and_then(|s| s.to_str()) else {
        return Ok(());
    };
    let prefix = format!(".{name}.tmp.");
    for entry in std::fs::read_dir(parent)? {
        let entry = entry?;
        let filename = entry.file_name();
        let Some(suffix) = filename.to_str().and_then(|s| s.strip_prefix(&prefix)) else {
            continue;
        };
        let mut parts = suffix.split('.');
        let (Some(pid), Some(nanos), Some(attempt), None) = (
            parts.next().and_then(|s| s.parse::<u32>().ok()),
            parts.next().and_then(|s| s.parse::<u128>().ok()),
            parts.next().and_then(|s| s.parse::<u32>().ok()),
            parts.next(),
        ) else {
            continue;
        };
        if pid != 0
            && attempt <= 32
            && suffix == format!("{pid}.{nanos}.{attempt}")
            && let Err(error) = remove_abandoned_file(&entry.path())
        {
            app_warn!("leaving update helper temporary file in place: {error}");
        }
    }
    Ok(())
}

#[cfg(any(windows, test))]
fn extract_helper_to_path(
    update_exe_path: &Path,
    temp_nupkg: &Path,
) -> Result<(), velopack::Error> {
    let bundle = velopack::bundle::load_bundle_from_file(temp_nupkg)?;
    #[cfg(windows)]
    if let Err(error) = remove_abandoned_helpers(update_exe_path) {
        app_warn!("could not check for interrupted helper extraction: {error}");
    }
    bundle.extract_zip_predicate_to_path(
        velopack::bundle::is_squirrel_helper_entry,
        update_exe_path,
    )?;
    Ok(())
}

/// Re-authenticate the staged package (dual ML-DSA-65 + prehashed minisign +
/// strict `.nuspec` + unique `Squirrel.exe`), compute `Squirrel.exe`'s SHA-256
/// directly from the open package handle, verify `<root>/Update.exe` matches
/// that digest and file identity without following symlinks/reparse points, and
/// launch the installer helper while holding both read-only handles.
///
/// Residual boundary: stock Velopack `Update.exe` waits for this process to
/// exit before reopening the package by path and does not verify signatures
/// itself; a same-user process modifying the local install root in that brief
/// post-exit window is outside the remote-origin threat model.
fn spawn_verified_helper_with_auth(
    manager: &UpdateManager,
    packages_dir: &Path,
    update_exe_path: &Path,
    state_dir: &Path,
    pin: &auth::Root,
    now: u64,
    asset: &VelopackAsset,
) -> Result<(), Error> {
    let package_path = packages_dir.join(&asset.FileName);
    let sidecar_path = packages_dir.join(format!("{}.minisig", asset.FileName));
    let current = manager.get_current_version_as_string();
    let (verified_file, squirrel_sha256) = match classify_staged_package(
        state_dir,
        pin,
        now,
        &package_path,
        &sidecar_path,
        &asset.FileName,
        &current,
        Some(asset),
    ) {
        StagedAdmission::Admitted {
            file,
            squirrel_sha256,
            ..
        } => (file, squirrel_sha256),
        StagedAdmission::DeferredExpired(reason) => {
            return Err(Error::Other(format!("pq-deferred-expired: {reason}")));
        }
        StagedAdmission::RetireInvalid(reason) => {
            return Err(Error::Other(format!("pq-refused: {reason}")));
        }
    };

    let symlink_meta = std::fs::symlink_metadata(&package_path)
        .map_err(|e| Error::Other(format!("could not re-query metadata before spawn: {e}")))?;
    if package_admission::is_symlink_or_reparse(&symlink_meta)
        || !symlink_meta.file_type().is_file()
    {
        return Err(Error::Other(
            "package is not a regular file immediately before spawn".into(),
        ));
    }
    let pre_spawn_id = package_admission::path_file_identity(&package_path)?;
    let file_id = package_admission::file_handle_identity(&verified_file)?;
    if pre_spawn_id != file_id {
        return Err(Error::Other(
            "package identity changed immediately before spawn".into(),
        ));
    }

    let helper_guard =
        package_admission::open_and_verify_helper(update_exe_path, &squirrel_sha256)?;

    manager.wait_exit_then_apply_updates(asset, false, true, ["--after-update"])?;
    drop(helper_guard);
    drop(verified_file);
    Ok(())
}

#[cfg(all(test, feature = "full-tests"))]
fn spawn_verified_helper(
    manager: &UpdateManager,
    packages_dir: &Path,
    update_exe_path: &Path,
    state_dir: &Path,
    asset: &VelopackAsset,
) -> Result<(), Error> {
    let pin = resolve_root_pin(None)?;
    let now = resolve_auth_now(None);
    spawn_verified_helper_with_auth(
        manager,
        packages_dir,
        update_exe_path,
        state_dir,
        &pin,
        now,
        asset,
    )
}

#[cfg(test)]
mod tests {
    use super::asset_name_is_plain;

    #[test]
    fn a_package_must_sit_beside_the_feed() {
        assert!(asset_name_is_plain("SolstoneJournal-2.0.28-full.nupkg"));
        for outside in [
            "",
            "../x.nupkg",
            "sub/x.nupkg",
            r"sub\x.nupkg",
            "https://elsewhere/x.nupkg",
            "x.nupkg?id=1",
            ".hidden",
            "x%2Fy.nupkg",
        ] {
            assert!(!asset_name_is_plain(outside), "{outside}");
        }
    }

    #[test]
    fn background_download_allowed_table() {
        use super::{ConnectionReport, background_download_allowed};

        let eligible = ConnectionReport {
            known: true,
            unrestricted: true,
            roaming: false,
            over_data_limit: false,
            background_restricted: false,
        };
        assert!(background_download_allowed(eligible));

        assert!(!background_download_allowed(ConnectionReport {
            known: false,
            ..eligible
        }));
        assert!(!background_download_allowed(ConnectionReport {
            unrestricted: false,
            ..eligible
        }));
        assert!(!background_download_allowed(ConnectionReport {
            roaming: true,
            ..eligible
        }));
        assert!(!background_download_allowed(ConnectionReport {
            over_data_limit: true,
            ..eligible
        }));
        assert!(!background_download_allowed(ConnectionReport {
            background_restricted: true,
            ..eligible
        }));
    }

    #[test]
    fn deferral_reason_priority() {
        use super::{ConnectionReport, deferral_reason};

        let eligible = ConnectionReport {
            known: true,
            unrestricted: true,
            roaming: false,
            over_data_limit: false,
            background_restricted: false,
        };
        assert_eq!(deferral_reason(eligible), None);

        let unknown = ConnectionReport {
            known: false,
            unrestricted: false,
            roaming: true,
            over_data_limit: true,
            background_restricted: true,
        };
        assert_eq!(deferral_reason(unknown), Some("unknown"));

        let roaming = ConnectionReport {
            known: true,
            unrestricted: false,
            roaming: true,
            over_data_limit: true,
            background_restricted: true,
        };
        assert_eq!(deferral_reason(roaming), Some("roaming"));

        let metered = ConnectionReport {
            known: true,
            unrestricted: false,
            roaming: false,
            over_data_limit: true,
            background_restricted: true,
        };
        assert_eq!(deferral_reason(metered), Some("metered"));

        let over_limit = ConnectionReport {
            known: true,
            unrestricted: true,
            roaming: false,
            over_data_limit: true,
            background_restricted: false,
        };
        assert_eq!(deferral_reason(over_limit), Some("restricted"));

        let background_restricted = ConnectionReport {
            known: true,
            unrestricted: true,
            roaming: false,
            over_data_limit: false,
            background_restricted: true,
        };
        assert_eq!(deferral_reason(background_restricted), Some("restricted"));
    }

    #[test]
    fn is_newer_version_table() {
        use super::is_newer_version;

        assert!(is_newer_version("2.0.0", "1.9.9"));
        assert!(is_newer_version("2.0.1", "2.0.0"));
        assert!(!is_newer_version("2.0.0", "2.0.0"));
        assert!(!is_newer_version("1.9.9", "2.0.0"));
        assert!(!is_newer_version("invalid", "2.0.0"));
        assert!(!is_newer_version("2.0.0", "invalid"));
        assert!(!is_newer_version("invalid", "invalid"));
    }

    #[test]
    fn owned_package_version_is_architecture_aware_and_rejects_prerelease() {
        use solstone_core_installed_payload::WindowsArchitecture;
        let x64 = super::package_identity(WindowsArchitecture::X86_64);
        let arm64 = super::package_identity(WindowsArchitecture::Aarch64);

        assert_eq!(
            super::owned_package_version_for("SolstoneJournal-2.0.100-full.nupkg", x64).as_deref(),
            Some("2.0.100")
        );
        for bad_x64 in [
            "SolstoneJournal-2.0.100-win-arm64-full.nupkg",
            "SolstoneJournal-2.0.100-rc1-full.nupkg",
            "SolstoneJournal-2.0.100+meta-full.nupkg",
            "SolstoneJournal-02.0.100-full.nupkg",
            "Solstone-2.0.100-full.nupkg",
            "SolstoneJournal-2.0.100-delta.nupkg",
        ] {
            assert_eq!(
                super::owned_package_version_for(bad_x64, x64),
                None,
                "x64 must reject {bad_x64}"
            );
        }

        assert_eq!(
            super::owned_package_version_for("SolstoneJournal-2.0.100-win-arm64-full.nupkg", arm64)
                .as_deref(),
            Some("2.0.100")
        );
        for bad_arm64 in [
            "SolstoneJournal-2.0.100-full.nupkg",
            "SolstoneJournal-2.0.100-rc1-win-arm64-full.nupkg",
            "SolstoneJournal-2.0.100+meta-win-arm64-full.nupkg",
            "SolstoneJournal-02.0.100-win-arm64-full.nupkg",
            "Solstone-2.0.100-win-arm64-full.nupkg",
        ] {
            assert_eq!(
                super::owned_package_version_for(bad_arm64, arm64),
                None,
                "arm64 must reject {bad_arm64}"
            );
        }
    }

    #[test]
    fn update_feed_url_validation_and_origin_derivation() {
        assert_eq!(
            super::validate_and_derive_http_origin("https://example.test/solstone-journal/release")
                .unwrap(),
            "https://example.test"
        );
        assert_eq!(
            super::validate_and_derive_http_origin("http://127.0.0.1:8080/feed/").unwrap(),
            "http://127.0.0.1:8080"
        );
        assert_eq!(
            super::validate_and_derive_http_origin("http://[::1]:9000/feed").unwrap(),
            "http://[::1]:9000"
        );
        for bad in [
            "ftp://example.test/feed",
            "file:///tmp/feed",
            "https://user@example.test/feed",
            "https://user:pass@example.test/feed",
            "https://example.test/feed?foo=bar",
            "https://example.test/feed#frag",
            "not-a-url",
            "http://",
        ] {
            assert!(
                super::validate_and_derive_http_origin(bad).is_err(),
                "must reject {bad}"
            );
        }
    }

    #[test]
    fn feed_cross_check_and_offer_shape_enforce_strict_singleton_binding() {
        use solstone_core_installed_payload::WindowsArchitecture;
        use solstone_core_update::auth::{
            AdvisoryRef, KIND_FULL_PACKAGE, LANE_RELEASE, Offer, Release, Target, hex, sha256,
        };
        use velopack::{VelopackAsset, VelopackAssetFeed};

        let digest = sha256(b"package-bytes");
        let digest_hex = hex(&digest);
        for arch in WindowsArchitecture::ALL {
            let id = super::package_identity(arch);
            let file_name = super::canonical_package_filename("2.0.101", id);
            let target_path = super::expected_target_path("2.0.101", id);
            let good_target = Target {
                path: target_path.clone(),
                kind: KIND_FULL_PACKAGE.to_owned(),
                arch: id.arch.to_owned(),
                length: 13,
                sha256: digest,
            };
            let good_offer = Offer {
                product: id.product.to_owned(),
                lane: LANE_RELEASE.to_owned(),
                policy_generation: 1,
                sequence: 1,
                issued: 1000,
                expires: 2000,
                release: Release::new([2, 0, 101], 0),
                targets: vec![good_target.clone()],
                advisories: vec![],
            };
            super::validate_windows_journal_offer(&good_offer, id).unwrap();

            // Revision != 0 refused.
            let mut bad_rev = good_offer.clone();
            bad_rev.release = Release::new([2, 0, 101], 1);
            assert!(super::validate_windows_journal_offer(&bad_rev, id).is_err());

            // Non-empty advisories refused.
            let mut bad_adv = good_offer.clone();
            bad_adv.advisories.push(AdvisoryRef {
                path: format!("security/advisories/{digest_hex}.json"),
                length: 4,
                sha256: digest,
                sequence: 1,
            });
            assert!(super::validate_windows_journal_offer(&bad_adv, id).is_err());

            // Extra target refused.
            let mut extra_target = good_offer.clone();
            extra_target.targets.push(Target {
                path: format!("{target_path}.extra"),
                ..good_target.clone()
            });
            assert!(super::validate_windows_journal_offer(&extra_target, id).is_err());

            // Zero length refused.
            let mut zero_len = good_offer.clone();
            zero_len.targets[0].length = 0;
            assert!(super::validate_windows_journal_offer(&zero_len, id).is_err());

            // Wrong kind / wrong arch / wrong path refused.
            let mut wrong_kind = good_offer.clone();
            wrong_kind.targets[0].kind = "archive".to_owned();
            assert!(super::validate_windows_journal_offer(&wrong_kind, id).is_err());
            let mut wrong_arch = good_offer.clone();
            wrong_arch.targets[0].arch = if id.arch == "x86_64" {
                "aarch64"
            } else {
                "x86_64"
            }
            .to_owned();
            assert!(super::validate_windows_journal_offer(&wrong_arch, id).is_err());
            let mut wrong_path = good_offer.clone();
            wrong_path.targets[0].path = "solstone-windows/Solstone-2.0.101-full.nupkg".to_owned();
            assert!(super::validate_windows_journal_offer(&wrong_path, id).is_err());

            let full = VelopackAsset {
                PackageId: "SolstoneJournal".into(),
                Version: "2.0.101".into(),
                Type: "Full".into(),
                FileName: file_name.clone(),
                Size: 13,
                SHA256: digest_hex.to_ascii_uppercase(),
                ..Default::default()
            };
            let older = VelopackAsset {
                Version: "2.0.100".into(),
                FileName: super::canonical_package_filename("2.0.100", id),
                ..full.clone()
            };
            let older_pre = VelopackAsset {
                Version: "2.0.100-rc1".into(),
                ..older.clone()
            };
            let delta = VelopackAsset {
                Type: "Delta".into(),
                FileName: "SolstoneJournal-2.0.101-delta.nupkg".into(),
                ..full.clone()
            };
            let selected = super::select_and_verify_feed_asset(
                &VelopackAssetFeed {
                    Assets: vec![older.clone(), older_pre, delta, full.clone()],
                },
                &good_offer,
                &good_target,
                id,
            )
            .unwrap();
            assert_eq!(selected.Version, "2.0.101");

            // Duplicate Full at offered version refused.
            assert!(
                super::select_and_verify_feed_asset(
                    &VelopackAssetFeed {
                        Assets: vec![full.clone(), full.clone()]
                    },
                    &good_offer,
                    &good_target,
                    id,
                )
                .is_err()
            );

            // Higher Full refused.
            let higher = VelopackAsset {
                Version: "2.0.102".into(),
                FileName: super::canonical_package_filename("2.0.102", id),
                ..full.clone()
            };
            assert!(
                super::select_and_verify_feed_asset(
                    &VelopackAssetFeed {
                        Assets: vec![full.clone(), higher]
                    },
                    &good_offer,
                    &good_target,
                    id,
                )
                .is_err()
            );

            // Non-3-part prerelease/build with numeric >= offered refused.
            for bad_pre in ["2.0.101-rc1", "2.0.102-rc1", "2.0.101+build1"] {
                let pre_asset = VelopackAsset {
                    Version: bad_pre.into(),
                    ..full.clone()
                };
                assert!(
                    super::select_and_verify_feed_asset(
                        &VelopackAssetFeed {
                            Assets: vec![full.clone(), pre_asset]
                        },
                        &good_offer,
                        &good_target,
                        id,
                    )
                    .is_err(),
                    "must reject {bad_pre}"
                );
            }

            // Empty SHA256, mismatched SHA256, wrong Size, wrong PackageId, wrong FileName refused.
            for mutated in [
                VelopackAsset {
                    SHA256: String::new(),
                    ..full.clone()
                },
                VelopackAsset {
                    SHA256: "0".repeat(64),
                    ..full.clone()
                },
                VelopackAsset {
                    Size: 12,
                    ..full.clone()
                },
                VelopackAsset {
                    PackageId: "Other".into(),
                    ..full.clone()
                },
                VelopackAsset {
                    FileName: "other.nupkg".into(),
                    ..full.clone()
                },
            ] {
                assert!(
                    super::select_and_verify_feed_asset(
                        &VelopackAssetFeed {
                            Assets: vec![mutated]
                        },
                        &good_offer,
                        &good_target,
                        id,
                    )
                    .is_err()
                );
            }
        }
    }

    #[cfg(not(feature = "update-test-origin"))]
    #[test]
    fn default_build_uses_compiled_production_root_pin() {
        let pin = super::resolve_root_pin(None).unwrap();
        assert_eq!(
            solstone_core_update::auth::hex(&pin.kid),
            solstone_core_update::auth::PRODUCTION_ROOT_KID_HEX
        );
    }

    #[test]
    fn apply_on_start_routine_short_circuits_before_files() {
        use super::{ApplyHooks, LaunchKind, StartApply, apply_on_start_test};
        use std::path::Path;
        use std::sync::atomic::{AtomicUsize, Ordering};

        let stop_calls = std::sync::Arc::new(AtomicUsize::new(0));
        let resume_calls = std::sync::Arc::new(AtomicUsize::new(0));
        let spawn_calls = std::sync::Arc::new(AtomicUsize::new(0));
        let exit_calls = std::sync::Arc::new(AtomicUsize::new(0));

        let make_hooks = || {
            let st = stop_calls.clone();
            let re = resume_calls.clone();
            let sp = spawn_calls.clone();
            let ex = exit_calls.clone();
            ApplyHooks {
                stop_journal: Box::new(move || {
                    st.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }),
                resume_journal: Box::new(move || {
                    re.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }),
                spawn_helper: Box::new(move |_, _| {
                    sp.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }),
                exit_process: Box::new(move |_| {
                    ex.fetch_add(1, Ordering::SeqCst);
                }),
            }
        };

        let dummy_path = Path::new("");

        let res1 = apply_on_start_test(false, LaunchKind::Plain, dummy_path, "1.0.0", make_hooks());
        assert_eq!(res1, StartApply::NotCandidate);
        assert_eq!(stop_calls.load(Ordering::SeqCst), 0);
        assert_eq!(resume_calls.load(Ordering::SeqCst), 0);
        assert_eq!(spawn_calls.load(Ordering::SeqCst), 0);
        assert_eq!(exit_calls.load(Ordering::SeqCst), 0);

        let res2 = apply_on_start_test(
            true,
            LaunchKind::AfterUpdate,
            dummy_path,
            "1.0.0",
            make_hooks(),
        );
        assert_eq!(res2, StartApply::NotCandidate);
        assert_eq!(stop_calls.load(Ordering::SeqCst), 0);
        assert_eq!(resume_calls.load(Ordering::SeqCst), 0);
        assert_eq!(spawn_calls.load(Ordering::SeqCst), 0);
        assert_eq!(exit_calls.load(Ordering::SeqCst), 0);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn redirect_is_refused_before_contacting_its_destination() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let origin = TcpListener::bind("127.0.0.1:0").unwrap();
        let destination = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin_url = format!("http://{}", origin.local_addr().unwrap());
        let destination_url = format!(
            "http://localhost:{}",
            destination.local_addr().unwrap().port()
        );
        origin.set_nonblocking(true).unwrap();
        let origin_server = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut stream = loop {
                match origin.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < deadline, "no origin request arrived");
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(error) => panic!("origin server: {error}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = [0; 4096];
            let _ = stream.read(&mut request).unwrap();
            write!(stream, "HTTP/1.1 302 Found\r\nLocation: {destination_url}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
        });
        destination.set_nonblocking(true).unwrap();
        let trap = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(2);
            while Instant::now() < deadline {
                match destination.accept() {
                    Ok((mut stream, _)) => {
                        stream.set_nonblocking(false).unwrap();
                        stream
                            .set_write_timeout(Some(Duration::from_secs(5)))
                            .unwrap();
                        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nleak").unwrap();
                        return true;
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(error) => panic!("redirect trap: {error}"),
                }
            }
            false
        });
        let result = super::request_without_redirects(&origin_url);
        origin_server.join().unwrap();
        let contacted = trap.join().unwrap();
        assert!(result.is_err(), "redirect must refuse");
        assert!(!contacted, "redirect destination received a request");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn update_waits_for_progress_and_recovers_after_silence() {
        use std::io::{BufRead, Write};
        use std::time::Duration;
        for silent in [true, false] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/package", listener.local_addr().unwrap());
            let worker = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(4)))
                    .unwrap();
                for line in std::io::BufReader::new(&stream).lines() {
                    if line.unwrap().is_empty() {
                        break;
                    }
                }
                if silent {
                    std::thread::sleep(Duration::from_secs(3));
                }
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\na",
                );
                for byte in b"bc" {
                    if !silent {
                        std::thread::sleep(Duration::from_millis(700));
                    }
                    let _ = stream.write_all(&[*byte]);
                }
            });
            let result = super::request_without_redirects(&url);
            if silent {
                assert!(result.is_err(), "stalled check outlived silence bound");
            } else {
                assert_eq!(result.unwrap().body_mut().read_to_string().unwrap(), "abc");
            }
            worker.join().unwrap();
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    mod full_tests {
        use std::io::{Cursor, Read, Write};
        use std::net::TcpListener;
        use std::path::{Path, PathBuf};
        use std::sync::{Arc, OnceLock};
        use std::time::{Duration, Instant};

        use velopack::sources::UpdateSource;
        use velopack::{UpdateInfo, UpdateManager, VelopackAsset};
        use zip::ZipWriter;
        use zip::write::SimpleFileOptions;

        use super::super::prefs;
        use super::super::{
            ApplyHooks, AuthNowFn, CHANNEL, CheckInterval, ConnectionReport, FeedStore,
            FirstPartyFeed, LaunchKind, PackageIdentity, PendingRecord, Phase, SignedFeed,
            StartApply, TEST_PQ_NOW, TEST_PQ_PIN, Updater, apply_on_start_test,
            canonical_package_filename, compiled_identity, expected_target_path,
            extract_helper_to_path, is_newer_version, package_identity, read_pending_record,
            retire_other_pending, spawn_verified_helper, write_pending_record,
        };
        use solstone_core_update::auth;
        use solstone_core_update::auth::profile::{
            AdvisoryRef, Bundle, DAY, KIND_FULL_PACKAGE, LANE_RELEASE, Offer, Policy, PolicySigner,
            Release, Root, Scope, SigningKey, TYP_POLICY, TYP_TRANSITION, Target, Transition,
            sign_offer, sign_transition, sign1,
        };

        const BASE_NOW: u64 = 1_800_000_000;

        struct TestKeys {
            _pin_dir: tempfile::TempDir,
            primary_sec: minisign::SecretKey,
            wrong_sec: minisign::SecretKey,
            pq_root1: SigningKey,
            pq_root2: SigningKey,
            pq_root3: SigningKey,
            pq_leaf1: SigningKey,
            pq_leaf2: SigningKey,
            pq_wrong_leaf: SigningKey,
            pq_desktop_leaf: SigningKey,
            pq_pin1: Root,
            default_trust: Vec<u8>,
        }

        static TEST_KEYS: OnceLock<TestKeys> = OnceLock::new();

        fn get_test_keys() -> &'static TestKeys {
            TEST_KEYS.get_or_init(|| {
                let pin_dir = tempfile::tempdir().unwrap();
                let primary = solstone_core_installed_payload::pin::test_fixture_keypair();
                let public_file = pin_dir.path().join("fixture.pub");
                std::fs::write(&public_file, primary.pk.to_box().unwrap().to_string()).unwrap();
                solstone_core_installed_payload::install_test_fixture_pin(&public_file).unwrap();
                let wrong = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
                let pq_root1 = SigningKey::from_label("win-journal-test-root-1");
                let pq_root2 = SigningKey::from_label("win-journal-test-root-2");
                let pq_root3 = SigningKey::from_label("win-journal-test-root-3");
                let pq_leaf1 = SigningKey::from_label("win-journal-test-leaf-1");
                let pq_leaf2 = SigningKey::from_label("win-journal-test-leaf-2");
                let pq_wrong_leaf = SigningKey::from_label("win-journal-test-wrong-leaf");
                let pq_desktop_leaf = SigningKey::from_label("win-journal-test-desktop-leaf");
                let pq_pin1 = Root::new(1, pq_root1.public_key.clone()).unwrap();
                let default_trust = make_policy_bundle(
                    &pq_root1,
                    1,
                    1,
                    &[&pq_leaf1],
                    &[],
                    vec![],
                    BASE_NOW - 100,
                    30 * DAY,
                );
                TestKeys {
                    _pin_dir: pin_dir,
                    primary_sec: primary.sk.clone(),
                    wrong_sec: wrong.sk,
                    pq_root1,
                    pq_root2,
                    pq_root3,
                    pq_leaf1,
                    pq_leaf2,
                    pq_wrong_leaf,
                    pq_desktop_leaf,
                    pq_pin1,
                    default_trust,
                }
            })
        }

        fn with_test_pq_auth<T>(pin: &Root, now: AuthNowFn, f: impl FnOnce() -> T) -> T {
            TEST_PQ_PIN.with(|pcell| {
                TEST_PQ_NOW.with(|ncell| {
                    let prev_pin = pcell.borrow_mut().replace(pin.clone());
                    let prev_now = ncell.borrow_mut().replace(now);
                    let res = f();
                    *pcell.borrow_mut() = prev_pin;
                    *ncell.borrow_mut() = prev_now;
                    res
                })
            })
        }

        fn with_test_env<T>(dir: &Path, f: impl FnOnce() -> T) -> T {
            let keys = get_test_keys();
            let now: AuthNowFn = Arc::new(|| BASE_NOW);
            prefs::with_test_state_dir(dir, || with_test_pq_auth(&keys.pq_pin1, now, f))
        }

        fn with_test_env_clock<T>(
            dir: &Path,
            clock: Arc<std::sync::atomic::AtomicU64>,
            f: impl FnOnce() -> T,
        ) -> T {
            let keys = get_test_keys();
            let now: AuthNowFn = Arc::new(move || clock.load(std::sync::atomic::Ordering::SeqCst));
            prefs::with_test_state_dir(dir, || with_test_pq_auth(&keys.pq_pin1, now, f))
        }

        fn canon_name(version: &str) -> String {
            canonical_package_filename(version, compiled_identity())
        }

        fn sign_package(key: &minisign::SecretKey, file_name: &str, data: &[u8]) -> Vec<u8> {
            sign_with_comment(key, &format!("package {file_name}"), data)
        }

        fn sign_with_comment(key: &minisign::SecretKey, comment: &str, data: &[u8]) -> Vec<u8> {
            minisign::sign(None, key, Cursor::new(data), Some(comment), None)
                .unwrap()
                .to_string()
                .into_bytes()
        }

        fn make_journal_scopes() -> Vec<Scope> {
            vec![
                Scope {
                    product: auth::PRODUCT_WINDOWS_JOURNAL_AARCH64.to_owned(),
                    lanes: vec![LANE_RELEASE.to_owned()],
                    arches: vec!["aarch64".to_owned()],
                },
                Scope {
                    product: auth::PRODUCT_WINDOWS_JOURNAL_X86_64.to_owned(),
                    lanes: vec![LANE_RELEASE.to_owned()],
                    arches: vec!["x86_64".to_owned()],
                },
            ]
        }

        #[allow(clippy::too_many_arguments)]
        fn make_policy_bundle(
            root: &SigningKey,
            root_gen: u64,
            pol_gen: u64,
            active_leaves: &[&SigningKey],
            revoked: &[[u8; 32]],
            transitions: Vec<Vec<u8>>,
            issued: u64,
            ttl: u64,
        ) -> Vec<u8> {
            let mut signers: Vec<PolicySigner> = active_leaves
                .iter()
                .map(|leaf| PolicySigner {
                    kid: leaf.kid,
                    public_key: leaf.public_key.clone(),
                    role: "release".to_owned(),
                    scopes: make_journal_scopes(),
                })
                .collect();
            signers.sort_by_key(|s| s.kid);
            let mut revoked_sorted = revoked.to_vec();
            revoked_sorted.sort();
            let pol = Policy {
                root_generation: root_gen,
                root_kid: root.kid,
                generation: pol_gen,
                issued,
                expires: issued + ttl,
                signers,
                revoked: revoked_sorted,
            };
            Bundle {
                policy: sign1(root, TYP_POLICY, &pol.to_payload()).unwrap(),
                transitions,
            }
            .encode()
        }

        fn default_trust_bundle(keys: &TestKeys) -> Vec<u8> {
            keys.default_trust.clone()
        }

        #[allow(clippy::too_many_arguments)]
        fn make_offer_for_identity(
            leaf: &SigningKey,
            identity: PackageIdentity,
            pol_gen: u64,
            seq: u64,
            version: &str,
            pkg_bytes: &[u8],
            issued: u64,
            ttl: u64,
        ) -> Vec<u8> {
            let ver = auth::parse_semver_tuple(version).expect("3-part version");
            let offer = Offer {
                product: identity.product.to_owned(),
                lane: LANE_RELEASE.to_owned(),
                policy_generation: pol_gen,
                sequence: seq,
                issued,
                expires: issued + ttl,
                release: Release::new(ver, 0),
                targets: vec![Target {
                    path: expected_target_path(version, identity),
                    kind: KIND_FULL_PACKAGE.to_owned(),
                    arch: identity.arch.to_owned(),
                    length: pkg_bytes.len() as u64,
                    sha256: auth::sha256(pkg_bytes),
                }],
                advisories: vec![],
            };
            sign_offer(leaf, &offer).unwrap()
        }

        fn make_default_offer(
            keys: &TestKeys,
            seq: u64,
            version: &str,
            pkg_bytes: &[u8],
        ) -> Vec<u8> {
            make_offer_for_identity(
                &keys.pq_leaf1,
                compiled_identity(),
                1,
                seq,
                version,
                pkg_bytes,
                BASE_NOW - 60,
                10 * DAY,
            )
        }

        fn write_dir_pq(feed_dir: &Path, trust_bytes: &[u8], offer_bytes: &[u8]) {
            let id = compiled_identity();
            let trust_path = feed_dir.join(auth::TRUST_BUNDLE_PATH.trim_start_matches('/'));
            std::fs::create_dir_all(trust_path.parent().unwrap()).unwrap();
            std::fs::write(trust_path, trust_bytes).unwrap();
            let offer_rel = auth::offer_origin_path_for(id.product, LANE_RELEASE);
            let offer_path = feed_dir.join(offer_rel.trim_start_matches('/'));
            std::fs::create_dir_all(offer_path.parent().unwrap()).unwrap();
            std::fs::write(offer_path, offer_bytes).unwrap();
        }

        fn commit_pq_state(
            state_dir: &Path,
            pin: &Root,
            now: u64,
            trust_bytes: &[u8],
            offer_bytes: &[u8],
            stage_file_name: Option<&str>,
        ) {
            let id = compiled_identity();
            let (vr, vp, vp_bytes) =
                auth::verify_bundle_with_policy_bytes(trust_bytes, pin, now).unwrap();
            auth::commit_verified_trust(state_dir, pin, trust_bytes, &vr, &vp, &vp_bytes).unwrap();
            let vo = auth::verify_offer(offer_bytes, &vp, id.product, LANE_RELEASE, now).unwrap();
            auth::commit_verified_offer(
                state_dir,
                pin,
                LANE_RELEASE,
                &vp,
                &vp_bytes,
                offer_bytes,
                &vo,
                None,
                None,
            )
            .unwrap();
            if let Some(name) = stage_file_name {
                auth::write_staged_offer(state_dir, name, offer_bytes).unwrap();
            }
        }

        fn make_asset(version: &str, pkg_bytes: &[u8]) -> VelopackAsset {
            VelopackAsset {
                PackageId: "SolstoneJournal".into(),
                Version: version.into(),
                Type: "Full".into(),
                FileName: canon_name(version),
                SHA256: sha256_hex(pkg_bytes),
                Size: pkg_bytes.len() as u64,
                ..Default::default()
            }
        }

        fn write_dir_release(
            feed_dir: &Path,
            keys: &TestKeys,
            seq: u64,
            version: &str,
            pkg_bytes: &[u8],
        ) -> VelopackAsset {
            let asset = make_asset(version, pkg_bytes);
            let sig = sign_package(&keys.primary_sec, &asset.FileName, pkg_bytes);
            std::fs::write(feed_dir.join(&asset.FileName), pkg_bytes).unwrap();
            std::fs::write(feed_dir.join(format!("{}.minisig", asset.FileName)), sig).unwrap();
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, seq, version, pkg_bytes);
            write_dir_pq(feed_dir, &trust, &offer);
            std::fs::write(
                feed_dir.join(format!("releases.{CHANNEL}.json")),
                serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap(),
            )
            .unwrap();
            asset
        }

        fn make_valid_nupkg(id: &str, version: &str, main_exe: &str) -> Vec<u8> {
            make_nupkg_for_architecture(
                id,
                version,
                main_exe,
                solstone_core_installed_payload::compiled_windows_architecture(),
            )
        }

        fn make_nupkg_for_architecture(
            id: &str,
            version: &str,
            main_exe: &str,
            architecture: solstone_core_installed_payload::WindowsArchitecture,
        ) -> Vec<u8> {
            let PackageIdentity {
                channel,
                rid,
                machine_architecture,
                ..
            } = package_identity(architecture);
            let nuspec = format!(
                r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
<metadata>
  <id>{id}</id>
  <version>{version}</version>
  <channel>{channel}</channel>
  <os>win</os>
  <rid>{rid}</rid>
  <machineArchitecture>{machine_architecture}</machineArchitecture>
  <mainExe>{main_exe}</mainExe>
</metadata>
</package>"#
            );
            let mut buf = Vec::new();
            let mut zip = ZipWriter::new(Cursor::new(&mut buf));
            zip.start_file(format!("{id}.nuspec"), SimpleFileOptions::default())
                .unwrap();
            zip.write_all(nuspec.as_bytes()).unwrap();
            zip.start_file("lib/net45/Squirrel.exe", SimpleFileOptions::default())
                .unwrap();
            let helper = if architecture
                == solstone_core_installed_payload::compiled_windows_architecture()
            {
                std::fs::read(get_test_recorder_binary()).unwrap()
            } else {
                b"synthetic foreign update helper".to_vec()
            };
            zip.write_all(&helper).unwrap();
            zip.finish().unwrap();
            buf
        }

        fn sha256_hex(data: &[u8]) -> String {
            use sha2::{Digest, Sha256};
            let mut hasher = Sha256::new();
            hasher.update(data);
            format!("{:x}", hasher.finalize())
        }

        fn get_test_recorder_binary() -> &'static Path {
            static RECORDER: OnceLock<PathBuf> = OnceLock::new();
            RECORDER.get_or_init(|| {
                let temp_dir = tempfile::Builder::new()
                    .prefix("recorder")
                    .tempdir()
                    .unwrap()
                    .keep();
                let src = temp_dir.join("recorder.rs");
                let bin = temp_dir.join(if cfg!(windows) {
                    "recorder.exe"
                } else {
                    "recorder"
                });
                std::fs::write(
                    &src,
                    r#"
fn main() {
    let args: Vec<String> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
    let current_exe = std::env::current_exe().unwrap();
    let argv_file = current_exe.with_extension("argv");
    let pending_file = current_exe.with_extension("argv.pending");
    std::fs::write(&pending_file, args.join("\n")).unwrap();
    // Existence is the parent's completion signal; publish only the closed file.
    std::fs::rename(&pending_file, &argv_file).unwrap();
}
"#,
                )
                .unwrap();
                let status = std::process::Command::new("rustc")
                    .arg(&src)
                    .arg("-o")
                    .arg(&bin)
                    .status()
                    .expect("compile recorder with rustc");
                assert!(status.success());
                bin
            })
        }

        fn create_test_locator(temp_dir: &Path) -> velopack::locator::VelopackLocatorConfig {
            let packages_dir = temp_dir.join("packages");
            std::fs::create_dir_all(&packages_dir).unwrap();
            let current_dir = temp_dir.join("current");
            std::fs::create_dir_all(&current_dir).unwrap();

            let manifest_path = current_dir.join("SolstoneJournal.nuspec");
            std::fs::write(
                &manifest_path,
                r#"<?xml version="1.0" encoding="utf-8"?>
<package>
<metadata>
  <id>SolstoneJournal</id>
  <version>1.0.0</version>
  <mainExe>bin/journal-app.exe</mainExe>
</metadata>
</package>"#,
            )
            .unwrap();

            let update_exe = temp_dir.join(if cfg!(windows) {
                "Update.exe"
            } else {
                "Update"
            });
            let recorder_bin = get_test_recorder_binary();
            std::fs::copy(recorder_bin, &update_exe).unwrap();

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = std::fs::metadata(&update_exe).unwrap().permissions();
                perms.set_mode(0o755);
                std::fs::set_permissions(&update_exe, perms).unwrap();
            }

            velopack::locator::VelopackLocatorConfig {
                RootAppDir: temp_dir.to_path_buf(),
                UpdateExePath: update_exe,
                PackagesDir: packages_dir,
                ManifestPath: manifest_path,
                CurrentBinaryDir: current_dir,
                IsPortable: true,
            }
        }

        #[test]
        fn signed_foreign_packages_cannot_replace_the_update_helper() {
            use solstone_core_installed_payload::{
                WindowsArchitecture, compiled_windows_architecture,
            };
            let keys = get_test_keys();
            let foreign = WindowsArchitecture::ALL
                .into_iter()
                .find(|architecture| *architecture != compiled_windows_architecture())
                .unwrap();
            let name = canon_name("2.0.28");
            for architecture in [compiled_windows_architecture(), foreign] {
                let bytes = make_nupkg_for_architecture(
                    "SolstoneJournal",
                    "2.0.28",
                    "bin/journal-app.exe",
                    architecture,
                );
                let signature = sign_package(&keys.primary_sec, &name, &bytes);
                let trust = default_trust_bundle(keys);
                let offer = make_default_offer(keys, 1, "2.0.28", &bytes);
                for cached in [false, true] {
                    let root = tempfile::tempdir().unwrap();
                    with_test_env(root.path(), || {
                        let feed_dir = root.path().join("feed");
                        std::fs::create_dir(&feed_dir).unwrap();
                        std::fs::write(feed_dir.join(&name), &bytes).unwrap();
                        std::fs::write(feed_dir.join(format!("{name}.minisig")), &signature)
                            .unwrap();
                        write_dir_pq(&feed_dir, &trust, &offer);
                        commit_pq_state(
                            root.path(),
                            &keys.pq_pin1,
                            BASE_NOW,
                            &trust,
                            &offer,
                            cached.then_some(name.as_str()),
                        );
                        let locator = create_test_locator(root.path());
                        let helper_before = std::fs::read(&locator.UpdateExePath).unwrap();
                        if cached {
                            std::fs::write(locator.PackagesDir.join(&name), &bytes).unwrap();
                            std::fs::write(
                                locator.PackagesDir.join(format!("{name}.minisig")),
                                &signature,
                            )
                            .unwrap();
                        }
                        let info = velopack::UpdateInfo {
                            TargetFullRelease: make_asset("2.0.28", &bytes),
                            BaseRelease: None,
                            DeltasToTarget: vec![],
                            IsDowngrade: false,
                        };
                        let manager = UpdateManager::new(
                            SignedFeed::new(FeedStore::Dir(feed_dir), root.path().to_path_buf()),
                            None,
                            Some(locator.clone()),
                        )
                        .unwrap();
                        assert_eq!(
                            manager.download_updates(&info, None).is_ok(),
                            architecture == compiled_windows_architecture()
                        );
                        assert_eq!(
                            std::fs::read(&locator.UpdateExePath).unwrap(),
                            helper_before
                        );
                    });
                }
            }
        }

        #[test]
        fn a_sibling_package_streams_to_disk_and_reports_progress() {
            let keys = get_test_keys();
            let name = canon_name("2.0.28");
            let pkg_bytes = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let sig_bytes = sign_package(&keys.primary_sec, &name, &pkg_bytes);
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 1, "2.0.28", &pkg_bytes);

            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            listener.set_nonblocking(true).unwrap();
            let server_sig = sig_bytes.clone();
            let server_pkg = pkg_bytes.clone();
            let expected_sig_req = format!("GET /{name}.minisig ").into_bytes();
            let expected_pkg_req = format!("GET /{name} ").into_bytes();

            let server = std::thread::spawn(move || {
                let deadline = Instant::now() + Duration::from_secs(5);
                for expected_path in [&expected_sig_req, &expected_pkg_req]
                    .into_iter()
                    .cycle()
                    .take(6)
                {
                    let mut stream = loop {
                        match listener.accept() {
                            Ok((stream, _)) => break stream,
                            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                                assert!(Instant::now() < deadline, "request timeout");
                                std::thread::sleep(Duration::from_millis(10));
                            }
                            Err(e) => panic!("server error: {e}"),
                        }
                    };
                    stream.set_nonblocking(false).unwrap();
                    let mut req = [0; 4096];
                    let size = stream.read(&mut req).unwrap();
                    assert!(req[..size].starts_with(expected_path));
                    assert!(!req[..size].contains(&b'?' as &u8));

                    let body = if expected_path == &expected_sig_req {
                        &server_sig
                    } else {
                        &server_pkg
                    };
                    write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .unwrap();
                    // An exclusive-create collision can close the body early.
                    let _ = stream.write_all(body);
                }
            });

            let temp = tempfile::Builder::new().prefix("dl").tempdir().unwrap();
            with_test_env(temp.path(), || {
                commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);
                let feed = SignedFeed::new(
                    FeedStore::Http(FirstPartyFeed {
                        base: format!("http://{addr}"),
                    }),
                    temp.path().to_path_buf(),
                );
                let path = temp.path().join(format!("{name}.partial"));
                let asset = make_asset("2.0.28", &pkg_bytes);

                let sig_partial = temp.path().join(format!("{name}.minisig.partial"));
                for collision in [&path, &sig_partial] {
                    std::fs::write(collision, b"other transfer").unwrap();
                    assert!(feed.download_release_entry(&asset, &path, None).is_err());
                    assert_eq!(std::fs::read(collision).unwrap(), b"other transfer");
                    std::fs::remove_file(collision).unwrap();
                    assert!(!path.exists());
                }
                let (sender, receiver) = std::sync::mpsc::channel();
                let result = feed.download_release_entry(&asset, &path, Some(sender));
                server.join().unwrap();
                result.expect("download and admission succeed");

                assert_eq!(std::fs::read(&path).unwrap(), pkg_bytes);
                let written_sidecar = temp.path().join(format!("{name}.minisig"));
                assert_eq!(std::fs::read(written_sidecar).unwrap(), sig_bytes);
                assert_eq!(
                    auth::read_staged_offer(temp.path(), &name).unwrap(),
                    Some(offer)
                );
                assert_eq!(receiver.into_iter().last(), Some(100));
            });
        }

        #[test]
        fn rejections_for_unsigned_wrong_key_tampered_and_mismatch() {
            let keys = get_test_keys();
            let name = canon_name("2.0.28");
            let pkg_bytes = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let valid_sig = sign_package(&keys.primary_sec, &name, &pkg_bytes);
            let wrong_sig = sign_package(&keys.wrong_sec, &name, &pkg_bytes);
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 1, "2.0.28", &pkg_bytes);

            let temp = tempfile::Builder::new().prefix("rej").tempdir().unwrap();
            with_test_env(temp.path(), || {
                let dir = temp.path().join("feed");
                std::fs::create_dir_all(&dir).unwrap();
                commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);

                let feed = SignedFeed::new(FeedStore::Dir(dir.clone()), temp.path().to_path_buf());
                let asset = make_asset("2.0.28", &pkg_bytes);

                // 1. Unsigned (no sidecar)
                std::fs::write(dir.join(&name), &pkg_bytes).unwrap();
                let dest = temp.path().join("dest.partial");
                assert!(feed.download_release_entry(&asset, &dest, None).is_err());

                // 2. Malformed sidecar
                std::fs::write(dir.join(format!("{name}.minisig")), b"garbage sidecar").unwrap();
                assert!(feed.download_release_entry(&asset, &dest, None).is_err());

                // 3. Wrong key
                std::fs::write(dir.join(format!("{name}.minisig")), &wrong_sig).unwrap();
                assert!(feed.download_release_entry(&asset, &dest, None).is_err());

                // 4. Tampered package byte
                let mut tampered = pkg_bytes.clone();
                tampered[10] ^= 0xff;
                std::fs::write(dir.join(&name), &tampered).unwrap();
                std::fs::write(dir.join(format!("{name}.minisig")), &valid_sig).unwrap();
                assert!(feed.download_release_entry(&asset, &dest, None).is_err());

                // 5. Signed id mismatch (id "Other" signed with primary key + PQ offer)
                let other_id_pkg = make_valid_nupkg("Other", "2.0.28", "bin/journal-app.exe");
                let other_id_sig = sign_package(&keys.primary_sec, &name, &other_id_pkg);
                let other_offer = make_default_offer(keys, 2, "2.0.28", &other_id_pkg);
                commit_pq_state(
                    temp.path(),
                    &keys.pq_pin1,
                    BASE_NOW,
                    &trust,
                    &other_offer,
                    None,
                );
                let other_asset = make_asset("2.0.28", &other_id_pkg);
                std::fs::write(dir.join(&name), &other_id_pkg).unwrap();
                std::fs::write(dir.join(format!("{name}.minisig")), &other_id_sig).unwrap();
                assert!(
                    feed.download_release_entry(&other_asset, &dest, None)
                        .is_err()
                );

                // 6. Signed version mismatch (version "2.0.29" vs asset "2.0.28")
                let other_ver_pkg =
                    make_valid_nupkg("SolstoneJournal", "2.0.29", "bin/journal-app.exe");
                let other_ver_sig = sign_package(&keys.primary_sec, &name, &other_ver_pkg);
                let ver_offer = make_default_offer(keys, 3, "2.0.28", &other_ver_pkg);
                commit_pq_state(
                    temp.path(),
                    &keys.pq_pin1,
                    BASE_NOW,
                    &trust,
                    &ver_offer,
                    None,
                );
                let ver_asset = make_asset("2.0.28", &other_ver_pkg);
                std::fs::write(dir.join(&name), &other_ver_pkg).unwrap();
                std::fs::write(dir.join(format!("{name}.minisig")), &other_ver_sig).unwrap();
                assert!(
                    feed.download_release_entry(&ver_asset, &dest, None)
                        .is_err()
                );
            });
        }

        #[test]
        fn bad_zip_shapes_signed_refuse_through_download() {
            let keys = get_test_keys();
            let temp = tempfile::Builder::new().prefix("badzip").tempdir().unwrap();
            with_test_env(temp.path(), || {
                let dir = temp.path().join("feed");
                std::fs::create_dir_all(&dir).unwrap();
                let feed = SignedFeed::new(FeedStore::Dir(dir.clone()), temp.path().to_path_buf());
                let dest = temp.path().join("dest.partial");
                let id = compiled_identity();
                let name = canon_name("2.0.28");

                // Two nuspec entries
                let nuspec1 = format!(
                    r#"<?xml version="1.0"?><package><metadata><id>SolstoneJournal</id><version>2.0.28</version><channel>{}</channel><os>win</os><rid>{}</rid><machineArchitecture>{}</machineArchitecture><mainExe>bin/journal-app.exe</mainExe></metadata></package>"#,
                    id.channel, id.rid, id.machine_architecture
                );
                let mut buf = Vec::new();
                let mut zip = ZipWriter::new(Cursor::new(&mut buf));
                zip.start_file("A.nuspec", SimpleFileOptions::default())
                    .unwrap();
                zip.write_all(nuspec1.as_bytes()).unwrap();
                zip.start_file("B.nuspec", SimpleFileOptions::default())
                    .unwrap();
                zip.write_all(nuspec1.as_bytes()).unwrap();
                zip.start_file("lib/net45/Squirrel.exe", SimpleFileOptions::default())
                    .unwrap();
                zip.write_all(b"helper").unwrap();
                zip.finish().unwrap();

                let sig = sign_package(&keys.primary_sec, &name, &buf);
                let trust = default_trust_bundle(keys);
                let offer = make_default_offer(keys, 1, "2.0.28", &buf);
                commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);
                let asset = make_asset("2.0.28", &buf);
                std::fs::write(dir.join(&name), &buf).unwrap();
                std::fs::write(dir.join(format!("{name}.minisig")), &sig).unwrap();
                assert!(feed.download_release_entry(&asset, &dest, None).is_err());
            });
        }

        struct AfterDownload {
            source: SignedFeed,
            corrupt: bool,
        }

        impl UpdateSource for AfterDownload {
            fn get_release_feed(
                &self,
                channel: &str,
                app: &velopack::bundle::Manifest,
                staged: &str,
            ) -> Result<velopack::VelopackAssetFeed, velopack::Error> {
                self.source.get_release_feed(channel, app, staged)
            }
            fn download_release_entry(
                &self,
                asset: &VelopackAsset,
                path: &Path,
                progress: Option<std::sync::mpsc::Sender<i16>>,
            ) -> Result<(), velopack::Error> {
                self.source.download_release_entry(asset, path, progress)?;
                if self.corrupt {
                    let mut bytes = std::fs::read(path)?;
                    bytes[10] ^= 1;
                    std::fs::write(path, bytes)?;
                }
                Ok(())
            }
            fn open_admitted_release_entry(
                &self,
                asset: &VelopackAsset,
                path: &Path,
            ) -> Result<Option<std::fs::File>, velopack::Error> {
                let guard = self.source.open_admitted_release_entry(asset, path)?;
                #[cfg(windows)]
                assert!(
                    std::fs::OpenOptions::new().write(true).open(path).is_err(),
                    "admitted file must deny writes through extraction"
                );
                Ok(guard)
            }
        }

        #[test]
        fn manager_reauthenticates_before_helper_extraction() {
            let keys = get_test_keys();
            let name = canon_name("2.0.28");
            for corrupt in [false, true] {
                let temp = tempfile::tempdir().unwrap();
                with_test_env(temp.path(), || {
                    let locator = create_test_locator(temp.path());
                    let helper = std::fs::read(&locator.UpdateExePath).unwrap();
                    let dir = temp.path().join("feed");
                    std::fs::create_dir(&dir).unwrap();
                    let bytes =
                        make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                    let trust = default_trust_bundle(keys);
                    let offer = make_default_offer(keys, 1, "2.0.28", &bytes);
                    std::fs::write(dir.join(&name), &bytes).unwrap();
                    std::fs::write(
                        dir.join(format!("{name}.minisig")),
                        sign_package(&keys.primary_sec, &name, &bytes),
                    )
                    .unwrap();
                    commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);
                    let asset = make_asset("2.0.28", &bytes);
                    let source = AfterDownload {
                        source: SignedFeed::new(FeedStore::Dir(dir), temp.path().to_path_buf()),
                        corrupt,
                    };
                    let manager =
                        velopack::UpdateManager::new(source, None, Some(locator.clone())).unwrap();
                    let info = velopack::UpdateInfo {
                        TargetFullRelease: asset,
                        BaseRelease: None,
                        DeltasToTarget: vec![],
                        IsDowngrade: false,
                    };
                    assert_eq!(manager.download_updates(&info, None).is_err(), corrupt);
                    assert_eq!(std::fs::read(&locator.UpdateExePath).unwrap(), helper);
                });
            }
        }

        #[cfg(windows)]
        #[test]
        fn interrupted_transfers_are_recovered_across_versions() {
            use std::fs;
            use std::os::windows::fs::OpenOptionsExt;

            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let log = crate::diagnostics::record_in(temp.path());
                let loc = create_test_locator(temp.path());
                let dir = &loc.PackagesDir;
                let feed = temp.path().join("feed");
                fs::create_dir(&feed).unwrap();
                let pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                let asset = write_dir_release(&feed, get_test_keys(), 1, "2.0.28", &pkg);
                let old = canon_name("2.0.17");
                let partial = dir.join(&old).with_extension("partial");
                let sig = dir.join(format!("{old}.minisig.partial"));
                let linked = dir.join(canon_name("2.0.18")).with_extension("partial");
                let folder = dir.join(canon_name("2.0.19")).with_extension("partial");
                let foreign = if CHANNEL == "win" {
                    "SolstoneJournal-2.0.17-win-arm64-full.partial"
                } else {
                    "SolstoneJournal-2.0.17-full.partial"
                };
                let keep = [
                    dir.join(format!("{old}.partial")),
                    dir.join(foreign),
                    dir.join("other.partial"),
                ];
                for path in keep.iter().chain([&partial, &sig]) {
                    fs::write(path, b"old").unwrap();
                }
                fs::hard_link(&keep[0], &linked).unwrap();
                fs::create_dir(&folder).unwrap();
                let busy = fs::OpenOptions::new()
                    .read(true)
                    .share_mode(1)
                    .open(&partial)
                    .unwrap();
                let updater =
                    Updater::new_with_locator(Some(feed.to_str().unwrap()), loc.clone(), |_| {});
                assert!(partial.exists() && !sig.exists());
                assert!(fs::read_to_string(&log).unwrap().contains("os=Some(32)"));
                updater.set_prefs(true, false, CheckInterval::Day);
                updater.check();
                drop(busy);
                fs::write(&sig, b"abandoned").unwrap();
                let target = dir.join(&asset.FileName).with_extension("partial");
                fs::write(&target, b"busy").unwrap();
                let busy = fs::OpenOptions::new()
                    .read(true)
                    .share_mode(1)
                    .open(&target)
                    .unwrap();
                updater.download();
                assert_eq!(updater.view()["phase"], "failed");
                assert!(!partial.exists() && !sig.exists());
                assert_eq!(fs::read(&target).unwrap(), b"busy");
                drop(busy);
                let retained = dir.join(&asset.FileName);
                fs::write(&retained, b"retained").unwrap();
                auth::write_staged_offer(temp.path(), &asset.FileName, b"prior").unwrap();
                let lock = fs::OpenOptions::new()
                    .read(true)
                    .share_mode(1)
                    .open(&retained)
                    .unwrap();
                let prior_events = fs::read_to_string(&log).unwrap();
                updater.download();
                // The handle would mask a mistaken attempt to delete the old
                // destination. Even a failed deletion would log a sharing error.
                let events = fs::read_to_string(&log).unwrap();
                assert!(!events[prior_events.len()..].contains("os=Some(32)"));
                assert_eq!(updater.view()["phase"], "failed");
                drop(lock);
                assert_eq!(fs::read(&retained).unwrap(), b"retained");
                assert_eq!(
                    auth::read_staged_offer(temp.path(), &asset.FileName)
                        .unwrap()
                        .unwrap(),
                    b"prior"
                );
                updater.download();
                assert_eq!(updater.view()["phase"], "ready");
                assert_eq!(fs::read(dir.join(&asset.FileName)).unwrap(), pkg);
                assert!(!target.exists() && folder.is_dir());
                for path in keep.iter().chain([&linked]) {
                    assert_eq!(fs::read(path).unwrap(), b"old");
                }
            });
        }

        #[cfg(windows)]
        #[test]
        fn interrupted_extraction_recovers_on_first_check() {
            use std::fs;
            use std::process::Command;
            const CHILD: &str = "TEST_INTERRUPT_EXTRACTION";
            if let Some(package) = std::env::var_os(CHILD) {
                let path = Path::new(&package);
                let _guard = super::super::cache_operation_lock(path.parent().unwrap()).unwrap();
                let bundle = velopack::bundle::load_bundle_from_file(path).unwrap();
                bundle
                    .extract_zip_predicate_to_path_with_progress(
                        velopack::bundle::is_squirrel_helper_entry,
                        path.parent().unwrap().parent().unwrap().join("Update.exe"),
                        |_| std::process::exit(71),
                    )
                    .unwrap();
                panic!("extraction never reported progress");
            }

            let temp = tempfile::tempdir().unwrap();
            let root = temp.path();
            with_test_env(root, || {
                let loc = create_test_locator(root);
                let feed = root.join("feed");
                fs::create_dir(&feed).unwrap();
                let pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                let name = write_dir_release(&feed, get_test_keys(), 1, "2.0.28", &pkg).FileName;
                let final_pkg = loc.PackagesDir.join(&name);
                let partial = final_pkg.with_extension("partial");
                let sig_name = format!("{name}.minisig");
                let sig_partial = loc.PackagesDir.join(format!("{sig_name}.partial"));
                fs::copy(feed.join(&name), &partial).unwrap();
                fs::copy(feed.join(&sig_name), &sig_partial).unwrap();
                fs::write(&loc.UpdateExePath, b"old helper").unwrap();
                let status = Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", std::thread::current().name().unwrap()])
                    .env(CHILD, &partial)
                    .status()
                    .unwrap();
                assert_eq!(status.code(), Some(71));
                let abandoned = fs::read_dir(root)
                    .unwrap()
                    .map(|entry| entry.unwrap().path())
                    .find(|path| {
                        path.file_name()
                            .unwrap()
                            .to_string_lossy()
                            .starts_with(".Update.exe.tmp.")
                    })
                    .unwrap();
                assert!(abandoned.metadata().unwrap().len() > 0);
                assert!(partial.exists() && sig_partial.exists());
                assert!(!final_pkg.exists() && read_pending_record().is_none());
                assert_eq!(fs::read(&loc.UpdateExePath).unwrap(), b"old helper");

                let busy = root.join(".Update.exe.tmp.42.123.0");
                let mut writer = fs::File::create(&busy).unwrap();
                writer.write_all(b"in progress").unwrap();
                let unrelated = root.join(".Update.exe.tmp.42.123.33");
                fs::write(&unrelated, b"other").unwrap();
                let linked = root.join(".Update.exe.tmp.42.123.2");
                let last_attempt = root.join(".Update.exe.tmp.42.123.32");
                fs::write(&last_attempt, b"abandoned").unwrap();
                fs::hard_link(&loc.UpdateExePath, &linked).unwrap();
                let directory = root.join(".Update.exe.tmp.42.123.3");
                fs::create_dir(&directory).unwrap();
                let updater =
                    Updater::new_with_locator(Some(feed.to_str().unwrap()), loc.clone(), |_| {});
                updater.set_prefs(true, true, CheckInterval::Day);
                updater.set_probe(Arc::new(|| ConnectionReport {
                    known: true,
                    unrestricted: true,
                    roaming: false,
                    over_data_limit: false,
                    background_restricted: false,
                }));
                updater.check();
                assert_eq!(updater.view()["phase"], "ready");
                assert_eq!(read_pending_record().unwrap().file, name);
                assert!(auth::read_staged_offer(root, &name).unwrap().is_some());
                assert_eq!(fs::read(&final_pkg).unwrap(), pkg);
                assert_eq!(
                    fs::read(loc.PackagesDir.join(&sig_name)).unwrap(),
                    fs::read(feed.join(&sig_name)).unwrap()
                );
                let helper = fs::read(get_test_recorder_binary()).unwrap();
                assert_eq!(fs::read(&loc.UpdateExePath).unwrap(), helper);
                assert!(!partial.exists() && !sig_partial.exists() && !abandoned.exists());
                drop(writer);
                assert_eq!(fs::read(&busy).unwrap(), b"in progress");
                assert_eq!(fs::read(unrelated).unwrap(), b"other");
                assert_eq!(fs::read(linked).unwrap(), b"old helper");
                assert!(!last_attempt.exists());
                assert!(directory.is_dir());

                fs::remove_file(feed.join(&name)).unwrap();
                fs::write(&loc.UpdateExePath, b"damaged").unwrap();
                updater.check();
                assert_eq!(updater.view()["phase"], "ready");
                assert_eq!(fs::read(&loc.UpdateExePath).unwrap(), helper);
                assert!(!busy.exists());
            });
        }

        #[test]
        fn partial_links_and_sidecar_failure_preserve_prior_pending() {
            let keys = get_test_keys();
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let dir = temp.path().join("feed");
                std::fs::create_dir(&dir).unwrap();
                let bytes = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                let name = canon_name("2.0.28");
                let sig = sign_package(&keys.primary_sec, &name, &bytes);
                let trust = default_trust_bundle(keys);
                let offer = make_default_offer(keys, 1, "2.0.28", &bytes);
                std::fs::write(dir.join(&name), &bytes).unwrap();
                std::fs::write(dir.join(format!("{name}.minisig")), &sig).unwrap();
                commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);
                let asset = make_asset("2.0.28", &bytes);
                let prior = locator.PackagesDir.join("SolstoneJournal-prior-full.nupkg");
                let prior_sig = prior.with_file_name("SolstoneJournal-prior-full.nupkg.minisig");
                std::fs::write(&prior, &bytes).unwrap();
                std::fs::write(&prior_sig, &sig).unwrap();
                let helper = std::fs::read(&locator.UpdateExePath).unwrap();
                let partial = locator.PackagesDir.join(format!("{name}.partial"));
                let sidecar_partial = locator.PackagesDir.join(format!("{name}.minisig.partial"));
                let feed = SignedFeed::new(FeedStore::Dir(dir.clone()), temp.path().to_path_buf());
                for path in [&partial, &sidecar_partial] {
                    std::fs::hard_link(&locator.UpdateExePath, path).unwrap();
                    assert!(feed.download_release_entry(&asset, &partial, None).is_err());
                    assert_eq!(std::fs::read(&locator.UpdateExePath).unwrap(), helper);
                    assert!(path.exists());
                    std::fs::remove_file(path).unwrap();
                }
                #[cfg(unix)]
                {
                    std::os::unix::fs::symlink(&locator.UpdateExePath, &partial).unwrap();
                    assert!(feed.download_release_entry(&asset, &partial, None).is_err());
                    assert_eq!(std::fs::read(&locator.UpdateExePath).unwrap(), helper);
                    std::fs::remove_file(&partial).unwrap();
                }
                let blocked = locator.PackagesDir.join(format!("{name}.minisig"));
                std::fs::create_dir(&blocked).unwrap();
                let manager =
                    velopack::UpdateManager::new(feed, None, Some(locator.clone())).unwrap();
                let info = velopack::UpdateInfo {
                    TargetFullRelease: asset.clone(),
                    BaseRelease: None,
                    DeltasToTarget: vec![],
                    IsDowngrade: false,
                };
                assert!(manager.download_updates(&info, None).is_err());
                assert!(
                    super::super::package_admission::admit_existing_package(
                        &prior, &prior_sig, &asset
                    )
                    .is_ok()
                );
                assert_eq!(std::fs::read(&locator.UpdateExePath).unwrap(), helper);
                std::fs::remove_dir(blocked).unwrap();
                assert!(manager.download_updates(&info, None).is_ok());
                assert!(
                    super::super::package_admission::admit_existing_package(
                        &locator.PackagesDir.join(&name),
                        &locator.PackagesDir.join(format!("{name}.minisig")),
                        &asset
                    )
                    .is_ok()
                );
            });
        }

        #[test]
        fn manager_check_skips_unsigned_cached_delta_base() {
            let keys = get_test_keys();
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let dir = temp.path().join("feed");
                std::fs::create_dir(&dir).unwrap();
                let cache = make_valid_nupkg("SolstoneJournal", "2.0.27", "bin/journal-app.exe");
                std::fs::write(locator.PackagesDir.join(canon_name("2.0.27")), cache).unwrap();
                let bytes = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                let full = make_asset("2.0.28", &bytes);
                let delta = VelopackAsset {
                    Type: "Delta".into(),
                    FileName: "SolstoneJournal-2.0.28-delta.nupkg".into(),
                    ..full.clone()
                };
                write_dir_pq(
                    &dir,
                    &default_trust_bundle(keys),
                    &make_default_offer(keys, 1, "2.0.28", &bytes),
                );
                std::fs::write(
                    dir.join(format!("releases.{CHANNEL}.json")),
                    serde_json::to_vec(&serde_json::json!({"Assets": [full, delta]})).unwrap(),
                )
                .unwrap();
                let source = SignedFeed::new(FeedStore::Dir(dir), temp.path().to_path_buf());
                let manager = velopack::UpdateManager::new(
                    source,
                    Some(velopack::UpdateOptions {
                        ExplicitChannel: Some(CHANNEL.into()),
                        MaximumDeltasBeforeFallback: -1,
                        ..Default::default()
                    }),
                    Some(locator),
                )
                .unwrap();
                let velopack::UpdateCheck::UpdateAvailable(info) =
                    manager.check_for_updates().unwrap()
                else {
                    panic!("new release expected")
                };
                assert!(info.BaseRelease.is_none());
                assert!(info.DeltasToTarget.is_empty());
            });
        }

        #[test]
        fn directory_feed_signed_admits_unsigned_refuses() {
            let keys = get_test_keys();
            let name_good = canon_name("2.0.28");
            let pkg_bytes = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let sig_bytes = sign_package(&keys.primary_sec, &name_good, &pkg_bytes);
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 1, "2.0.28", &pkg_bytes);

            let temp = tempfile::Builder::new()
                .prefix("dirfeed")
                .tempdir()
                .unwrap();
            with_test_env(temp.path(), || {
                let dir = temp.path().join("feed");
                std::fs::create_dir_all(&dir).unwrap();
                commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);

                std::fs::write(dir.join(&name_good), &pkg_bytes).unwrap();
                std::fs::write(dir.join(format!("{name_good}.minisig")), &sig_bytes).unwrap();

                let feed = SignedFeed::new(FeedStore::Dir(dir.clone()), temp.path().to_path_buf());
                let good_asset = make_asset("2.0.28", &pkg_bytes);

                let dest_good = temp.path().join("good.partial");
                assert!(
                    feed.download_release_entry(&good_asset, &dest_good, None)
                        .is_ok()
                );

                // Unsigned package fails even when PQ offer is valid.
                std::fs::remove_file(dir.join(format!("{name_good}.minisig"))).unwrap();
                let dest_unsigned = temp.path().join("unsigned.partial");
                assert!(
                    feed.download_release_entry(&good_asset, &dest_unsigned, None)
                        .is_err()
                );
            });
        }

        #[test]
        fn cached_bad_final_preflight_and_preservation_of_other() {
            let keys = get_test_keys();
            let good_pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let name = canon_name("2.0.28");

            let temp = tempfile::Builder::new().prefix("cached").tempdir().unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let trust = default_trust_bundle(keys);
                let offer = make_default_offer(keys, 1, "2.0.28", &good_pkg);
                commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);

                let helper_bytes = std::fs::read(&locator.UpdateExePath).unwrap();
                let other_path = locator.PackagesDir.join("Other-1.0.0-full.nupkg");
                std::fs::write(&other_path, b"other package bytes").unwrap();

                let bad_path = locator.PackagesDir.join(&name);
                std::fs::write(&bad_path, b"corrupted nupkg").unwrap();
                let bad_sig_path = locator.PackagesDir.join(format!("{name}.minisig"));
                std::fs::write(&bad_sig_path, b"bad signature").unwrap();

                let feed_dir = temp.path().join("feed");
                std::fs::create_dir_all(&feed_dir).unwrap();
                std::fs::write(feed_dir.join(&name), &good_pkg).unwrap();
                std::fs::write(
                    feed_dir.join(format!("{name}.minisig")),
                    b"bad feed signature",
                )
                .unwrap();

                let updater = Updater::new_with_locator(
                    Some(feed_dir.to_str().unwrap()),
                    locator.clone(),
                    |_| {},
                );

                let asset = make_asset("2.0.28", &good_pkg);
                {
                    let mut inner = updater.inner.lock().unwrap();
                    inner.info = Some(velopack::UpdateInfo {
                        TargetFullRelease: asset,
                        BaseRelease: None,
                        DeltasToTarget: Vec::new(),
                        IsDowngrade: false,
                    });
                    inner.phase = Phase::Available;
                }

                updater.download();
                assert_eq!(updater.view()["phase"], "failed");
                assert_eq!(std::fs::read(&locator.UpdateExePath).unwrap(), helper_bytes);
                assert_eq!(std::fs::read(&other_path).unwrap(), b"other package bytes");

                let _ = std::fs::remove_file(&bad_path);
                std::fs::create_dir_all(&bad_path).unwrap();
                {
                    let mut inner = updater.inner.lock().unwrap();
                    inner.phase = Phase::Available;
                }
                updater.download();

                assert_eq!(updater.view()["phase"], "failed");
                assert!(
                    bad_path.is_dir(),
                    "directory occupying target nupkg must still exist"
                );
                assert_eq!(std::fs::read(&other_path).unwrap(), b"other package bytes");
                std::fs::remove_dir(&bad_path).unwrap();
            });
        }

        #[test]
        fn apply_failure_and_spawn_verified_helper_argv_inspection() {
            let keys = get_test_keys();
            let pkg_name = canon_name("2.0.28");
            let good_pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let good_sig = sign_package(&keys.primary_sec, &pkg_name, &good_pkg);
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 1, "2.0.28", &good_pkg);

            let temp = tempfile::Builder::new().prefix("apply").tempdir().unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());

                let feed_dir = temp.path().join("feed");
                std::fs::create_dir_all(&feed_dir).unwrap();
                let pkg_path = locator.PackagesDir.join(&pkg_name);
                let sig_path = locator.PackagesDir.join(format!("{pkg_name}.minisig"));
                std::fs::write(&pkg_path, &good_pkg).unwrap();
                std::fs::write(&sig_path, &good_sig).unwrap();
                commit_pq_state(
                    temp.path(),
                    &keys.pq_pin1,
                    BASE_NOW,
                    &trust,
                    &offer,
                    Some(&pkg_name),
                );
                write_pending_record(&PendingRecord {
                    file: pkg_name.clone(),
                })
                .unwrap();

                let updater = Updater::new_with_locator(
                    Some(feed_dir.to_str().unwrap()),
                    locator.clone(),
                    |_| {},
                );

                let asset = make_asset("2.0.28", &good_pkg);
                updater.install_with_hooks(ApplyHooks {
                    stop_journal: Box::new(|| Ok(())),
                    resume_journal: Box::new(|| Ok(())),
                    spawn_helper: Box::new(|_, _| Err("simulated apply failure".into())),
                    exit_process: Box::new(|_| {}),
                });
                assert_eq!(updater.view()["phase"], "failed");

                let argv_file = locator.UpdateExePath.with_extension("argv");
                assert!(!argv_file.exists());

                // 2. Recreate updater, check + download valid files
                std::fs::remove_file(&pkg_path).unwrap();
                std::fs::remove_file(&sig_path).unwrap();
                let _ = auth::remove_staged_offer(temp.path(), &pkg_name);
                let _ = std::fs::remove_file(prefs::pending_update_path());
                write_dir_release(&feed_dir, keys, 2, "2.0.28", &good_pkg);

                let updater2 = Updater::new_with_locator(
                    Some(feed_dir.to_str().unwrap()),
                    locator.clone(),
                    |_| {},
                );

                updater2.set_probe(Arc::new(|| ConnectionReport {
                    known: false,
                    unrestricted: false,
                    roaming: false,
                    over_data_limit: false,
                    background_restricted: false,
                }));
                updater2.check();
                assert_eq!(updater2.view()["phase"], "available");

                updater2.download();
                assert_eq!(updater2.view()["phase"], "ready");

                let higher_unsigned_name = canon_name("3.0.0");
                let higher_unsigned = locator.PackagesDir.join(&higher_unsigned_name);
                std::fs::write(&higher_unsigned, b"unsigned higher package").unwrap();

                let inner = updater2.inner.lock().unwrap();
                let manager = inner.manager.as_ref().unwrap();
                let packages_dir = inner.packages_dir.as_ref().unwrap();
                spawn_verified_helper(
                    manager,
                    packages_dir,
                    &locator.UpdateExePath,
                    temp.path(),
                    &asset,
                )
                .expect("spawn succeeds");

                let deadline = Instant::now() + Duration::from_secs(5);
                while !argv_file.exists() && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(20));
                }
                assert!(argv_file.exists(), "recorder must have recorded argv");
                let recorded_argv = std::fs::read_to_string(&argv_file).unwrap();
                let args: Vec<&str> = recorded_argv.lines().collect();

                let pkg_flag_idx =
                    args.iter()
                        .position(|&a| a == "--package")
                        .unwrap_or_else(|| {
                            panic!("--package flag missing from recorder argv: {args:?}")
                        });
                let target_arg = args[pkg_flag_idx + 1];
                assert!(target_arg.ends_with(&pkg_name));
                assert!(!target_arg.contains(&higher_unsigned_name));

                let after_update_idx = args
                    .iter()
                    .position(|&a| a == "--after-update")
                    .expect("--after-update flag");
                assert!(after_update_idx > pkg_flag_idx);
            });
        }

        #[test]
        fn obsolete_pending_and_tampered_manual_install_recover_without_hooks() {
            let keys = get_test_keys();
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let current = UpdateManager::new(
                    SignedFeed::new(
                        FeedStore::Dir(temp.path().to_owned()),
                        temp.path().to_path_buf(),
                    ),
                    None,
                    Some(locator.clone()),
                )
                .unwrap()
                .get_current_version_as_string();
                let trust = default_trust_bundle(keys);
                for version in [&current, "0.0.1", "2.0.28"] {
                    let name = canon_name(version);
                    let bytes = make_valid_nupkg("SolstoneJournal", version, "bin/journal-app.exe");
                    let package = locator.PackagesDir.join(&name);
                    let sidecar = locator.PackagesDir.join(format!("{name}.minisig"));
                    std::fs::write(&package, &bytes).unwrap();
                    std::fs::write(&sidecar, sign_package(&keys.primary_sec, &name, &bytes))
                        .unwrap();
                    if is_newer_version(version, &current) {
                        let offer = make_default_offer(keys, 1, version, &bytes);
                        commit_pq_state(
                            temp.path(),
                            &keys.pq_pin1,
                            BASE_NOW,
                            &trust,
                            &offer,
                            Some(&name),
                        );
                    }
                    write_pending_record(&PendingRecord { file: name.clone() }).unwrap();
                    let updater = Updater::new_with_locator(None, locator.clone(), |_| {});
                    if !is_newer_version(version, &current) {
                        assert!(updater.view()["downloaded_version"].is_null());
                        assert_eq!(updater.view()["next_start"], false);
                        assert!(!prefs::pending_update_path().exists());
                        assert!(package.exists(), "<= current .nupkg must stay intact");
                        assert!(sidecar.exists(), "<= current .minisig must stay intact");
                    } else {
                        assert_eq!(updater.view()["phase"], "ready");
                        std::fs::write(&package, b"tampered after hydration").unwrap();
                        updater.install_with_hooks(ApplyHooks {
                            stop_journal: Box::new(|| panic!("tampering must precede quiesce")),
                            resume_journal: Box::new(|| panic!("no recovery hook needed")),
                            spawn_helper: Box::new(|_, _| panic!("tampering must precede helper")),
                            exit_process: Box::new(|_| panic!("tampering must not exit")),
                        });
                        assert_eq!(updater.view()["phase"], "failed");
                        assert_eq!(updater.view()["failure"], "install");
                        assert!(updater.view()["downloaded_version"].is_null());
                        assert!(!package.exists());
                        assert!(!sidecar.exists());
                        assert!(
                            auth::read_staged_offer(temp.path(), &name)
                                .unwrap()
                                .is_none()
                        );
                        assert!(!prefs::pending_update_path().exists());
                        assert!(updater.check_due());
                    }
                }
            });
        }

        #[cfg(windows)]
        #[test]
        fn admitted_temp_stays_write_locked_until_helper_extraction_finishes() {
            let keys = get_test_keys();
            let temp = tempfile::tempdir().unwrap();
            let canonical = canon_name("2.0.28");
            let bytes = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let package = temp.path().join(&canonical).with_extension("partial");
            let sidecar = temp.path().join(format!("{canonical}.minisig.partial"));
            let helper = temp.path().join("Update.exe");
            let alias = temp.path().join("same-package.partial");
            std::fs::write(&package, &bytes).unwrap();
            std::fs::write(
                &sidecar,
                sign_package(&keys.primary_sec, &canonical, &bytes),
            )
            .unwrap();
            std::fs::hard_link(&package, &alias).unwrap();
            let expected_sha = auth::sha256(&bytes);
            super::super::prepare_verified_helper(
                &package,
                &sidecar,
                bytes.len() as u64,
                &expected_sha,
                |path| {
                    for target in [path, alias.as_path()] {
                        assert!(
                            std::fs::OpenOptions::new()
                                .write(true)
                                .open(target)
                                .is_err()
                        );
                    }
                    assert!(std::fs::rename(path, temp.path().join("replaced.partial")).is_err());
                    extract_helper_to_path(&helper, path)
                },
            )
            .unwrap();
            assert_eq!(
                std::fs::read(&helper).unwrap(),
                std::fs::read(get_test_recorder_binary()).unwrap()
            );
            assert!(
                std::fs::OpenOptions::new()
                    .write(true)
                    .open(&package)
                    .is_ok()
            );
        }

        #[cfg(windows)]
        #[test]
        fn connection_probe_survives_successive_and_concurrent_worker_exits() {
            let probe_twice = || {
                let first = super::super::probe_connection();
                let second = super::super::probe_connection();
                eprintln!("native connection probes: {first:?}; {second:?}");
            };
            // The process-static factory outlives each of these MTA workers.
            for _ in 0..3 {
                std::thread::spawn(probe_twice).join().unwrap();
            }
            let workers: Vec<_> = (0..4).map(|_| std::thread::spawn(probe_twice)).collect();
            for worker in workers {
                worker.join().unwrap();
            }
            probe_twice();
        }

        #[test]
        fn eligible_failure_after_cost_deferral_observes_retry_delay() {
            let _keys = get_test_keys();
            let temp = tempfile::tempdir().unwrap();
            prefs::with_test_state_dir(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let updater = Updater::new_with_locator(None, locator, |_| {});
                let clock = Arc::new(std::sync::atomic::AtomicU64::new(100));
                let clock_read = clock.clone();
                updater.set_clock(Arc::new(move || {
                    clock_read.load(std::sync::atomic::Ordering::SeqCst)
                }));
                updater.set_probe(Arc::new(|| ConnectionReport {
                    known: true,
                    unrestricted: true,
                    roaming: false,
                    over_data_limit: false,
                    background_restricted: false,
                }));
                updater.set_prefs(false, true, CheckInterval::Day);
                {
                    let mut inner = updater.inner.lock().unwrap();
                    inner.phase = Phase::Available;
                    inner.deferral = Some("metered");
                    inner.feed_store = FeedStore::Dir(temp.path().join("missing-feed"));
                    inner.info = Some(UpdateInfo {
                        TargetFullRelease: VelopackAsset {
                            FileName: canon_name("2.0.28"),
                            Version: "2.0.28".into(),
                            Type: "Full".into(),
                            PackageId: "SolstoneJournal".into(),
                            ..Default::default()
                        },
                        BaseRelease: None,
                        DeltasToTarget: Vec::new(),
                        IsDowngrade: false,
                    });
                }
                updater.poll_tick();
                assert_eq!(updater.view()["failure"], "download");
                assert!(updater.view()["deferral"].is_null());
                assert_eq!(
                    updater.inner.lock().unwrap().last_download_failure_at,
                    Some(100)
                );
                clock.store(999, std::sync::atomic::Ordering::SeqCst);
                updater.poll_tick();
                assert_eq!(
                    updater.inner.lock().unwrap().last_download_failure_at,
                    Some(100)
                );
                clock.store(1000, std::sync::atomic::Ordering::SeqCst);
                updater.poll_tick();
                assert_eq!(
                    updater.inner.lock().unwrap().last_download_failure_at,
                    Some(1000)
                );
            });
        }

        #[test]
        fn failed_retirement_blocks_promotion_and_busy_install_preserves_transfer() {
            let temp = tempfile::tempdir().unwrap();
            let old = temp.path().join(canon_name("2.0.28"));
            let keep = canon_name("2.0.29");
            std::fs::create_dir(&old).unwrap();
            assert!(retire_other_pending(temp.path(), temp.path(), "2.0.27", Some(&keep)).is_err());
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let updater = Updater::new_with_locator(None, locator, |_| {});
                {
                    let mut inner = updater.inner.lock().unwrap();
                    inner.phase = Phase::Downloading(42);
                    inner.downloaded_version = Some("2.0.28".into());
                }
                updater.install_with_hooks(ApplyHooks {
                    stop_journal: Box::new(|| panic!("transfer is busy")),
                    resume_journal: Box::new(|| panic!("transfer is busy")),
                    spawn_helper: Box::new(|_, _| panic!("transfer is busy")),
                    exit_process: Box::new(|_| panic!("transfer is busy")),
                });
                assert_eq!(updater.view()["phase"], "downloading");
                assert_eq!(updater.view()["percent"], 42);
            });
        }

        #[test]
        fn scheduled_check_due_intervals_phases_and_settings_reloading() {
            let temp = tempfile::tempdir().unwrap();
            prefs::with_test_state_dir(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let clock = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1000));
                let clock_clone = clock.clone();

                let updater = Updater::new_with_locator(None, locator, |_| {});
                updater.set_clock(std::sync::Arc::new(move || {
                    clock_clone.load(std::sync::atomic::Ordering::SeqCst)
                }));

                prefs::update_last_checked_at(1000);
                updater.poll_tick();

                // Not due one second earlier (elapsed = 86399)
                clock.store(1000 + 86399, std::sync::atomic::Ordering::SeqCst);
                assert!(!updater.check_due());

                // Due when elapsed >= 86400 (including jump)
                clock.store(1000 + 86400, std::sync::atomic::Ordering::SeqCst);
                assert!(updater.check_due());

                // Available and Ready still due
                updater.set_phase(Phase::Available);
                assert!(updater.check_due());
                updater.set_phase(Phase::Ready);
                assert!(updater.check_due());

                // Checking, Downloading, Installing NOT due
                updater.set_phase(Phase::Checking);
                assert!(!updater.check_due());
                updater.set_phase(Phase::Downloading(50));
                assert!(!updater.check_due());
                updater.set_phase(Phase::Installing);
                assert!(!updater.check_due());

                // After test writes new interval or auto_check through update_settings,
                // next poll_tick uses the file, not the values from Updater::new
                updater.set_phase(Phase::Idle);
                prefs::update_settings(false, true, CheckInterval::Day);
                updater.poll_tick();
                assert!(!updater.check_due());

                prefs::update_settings(true, true, CheckInterval::Week);
                updater.poll_tick();
                // At 1000 + 86400, not due because interval is now Week (604800)
                assert!(!updater.check_due());
                clock.store(1000 + 604800, std::sync::atomic::Ordering::SeqCst);
                assert!(updater.check_due());
            });
        }

        #[test]
        fn automatic_download_failure_retry_math_and_deferral() {
            let temp = tempfile::tempdir().unwrap();
            prefs::with_test_state_dir(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let clock = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1000));
                let clock_clone = clock.clone();

                let eligible_probe = std::sync::Arc::new(|| ConnectionReport {
                    known: true,
                    unrestricted: true,
                    roaming: false,
                    over_data_limit: false,
                    background_restricted: false,
                });
                let metered_probe = std::sync::Arc::new(|| ConnectionReport {
                    known: true,
                    unrestricted: false,
                    roaming: false,
                    over_data_limit: false,
                    background_restricted: false,
                });

                let updater = Updater::new_with_locator(None, locator, |_| {});
                updater.set_clock(std::sync::Arc::new(move || {
                    clock_clone.load(std::sync::atomic::Ordering::SeqCst)
                }));
                updater.set_probe(eligible_probe.clone());

                prefs::update_last_checked_at(1000);
                updater.poll_tick();

                let asset = VelopackAsset {
                    PackageId: "SolstoneJournal".into(),
                    Version: "2.0.28".into(),
                    Type: "Full".into(),
                    FileName: canon_name("2.0.28"),
                    ..Default::default()
                };
                {
                    let mut inner = updater.inner.lock().unwrap();
                    inner.info = Some(velopack::UpdateInfo {
                        TargetFullRelease: asset,
                        BaseRelease: None,
                        DeltasToTarget: Vec::new(),
                        IsDowngrade: false,
                    });
                    inner.phase = Phase::Failed("dl err".into());
                    inner.failure = Some("download");
                    inner.last_download_failure_at = Some(1000);
                }

                // At 1000 + 899: poll_tick does not start another download
                clock.store(1000 + 899, std::sync::atomic::Ordering::SeqCst);
                updater.poll_tick();
                assert_eq!(updater.view()["phase"], "failed");
                assert_eq!(updater.view()["last_checked_at"], 1000);

                // At 1000 + 900: with probe eligible and auto_download still true, starts one download
                clock.store(1000 + 900, std::sync::atomic::Ordering::SeqCst);
                updater.poll_tick();
                assert_eq!(updater.view()["last_checked_at"], 1000);

                // auto_download false in the file stops that attempt
                {
                    let mut inner = updater.inner.lock().unwrap();
                    inner.phase = Phase::Failed("dl err".into());
                    inner.failure = Some("download");
                    inner.last_download_failure_at = Some(2000);
                }
                prefs::update_settings(true, false, CheckInterval::Day);
                clock.store(2000 + 900, std::sync::atomic::Ordering::SeqCst);
                updater.poll_tick();
                assert_eq!(updater.view()["phase"], "failed");

                // Cost deferral starts on a later tick when probe becomes eligible,
                // without waiting 900 seconds and without a new daily check.
                prefs::update_settings(true, true, CheckInterval::Day);
                updater.set_probe(metered_probe);
                {
                    let mut inner = updater.inner.lock().unwrap();
                    inner.deferral = Some("metered");
                    inner.phase = Phase::Available;
                    inner.failure = None;
                }
                clock.store(3000, std::sync::atomic::Ordering::SeqCst);
                updater.poll_tick();
                assert_eq!(updater.view()["deferral"], "metered");

                // Probe becomes eligible: starts on later tick without waiting 900s
                updater.set_probe(eligible_probe);
                clock.store(3005, std::sync::atomic::Ordering::SeqCst);
                updater.poll_tick();
                assert_eq!(updater.view()["last_checked_at"], 1000);
            });
        }

        #[test]
        fn directory_listing_at_most_one_nupkg_and_restart_admission() {
            let keys = get_test_keys();
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let feed_dir = temp.path().join("feed");
                std::fs::create_dir_all(&feed_dir).unwrap();

                let pkg_a = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                let asset_a = write_dir_release(&feed_dir, keys, 1, "2.0.28", &pkg_a);
                let name_a = asset_a.FileName.clone();

                let updater = Updater::new_with_locator(
                    Some(feed_dir.to_str().unwrap()),
                    locator.clone(),
                    |_| {},
                );
                updater.check();
                assert_eq!(updater.view()["phase"], "available");
                updater.download();
                assert_eq!(updater.view()["phase"], "ready");
                assert_eq!(updater.view()["downloaded_version"], "2.0.28");
                assert!(
                    auth::read_staged_offer(temp.path(), &name_a)
                        .unwrap()
                        .is_some()
                );

                let nupkgs: Vec<_> = std::fs::read_dir(&locator.PackagesDir)
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.path().extension().is_some_and(|ext| ext == "nupkg"))
                    .collect();
                assert_eq!(nupkgs.len(), 1);
                assert_eq!(nupkgs[0].file_name(), name_a.as_str());

                // Feed serves newer package B (2.0.29)
                let pkg_b = make_valid_nupkg("SolstoneJournal", "2.0.29", "bin/journal-app.exe");
                let asset_b = write_dir_release(&feed_dir, keys, 2, "2.0.29", &pkg_b);
                let name_b = asset_b.FileName.clone();

                updater.check();
                #[cfg(windows)]
                {
                    let partial = locator.PackagesDir.join(&name_b).with_extension("partial");
                    let mut writer = std::fs::File::create(&partial).unwrap();
                    writer.write_all(b"active").unwrap();
                    updater.download();
                    assert_eq!(updater.view()["phase"], "failed");
                    drop(writer);
                    assert_eq!(std::fs::read(partial).unwrap(), b"active");
                    let guard = super::super::cache_operation_lock(&locator.PackagesDir).unwrap();
                    let sidecar = locator
                        .PackagesDir
                        .join(format!("{name_b}.minisig.partial"));
                    std::fs::write(&sidecar, b"locked").unwrap();
                    updater.download();
                    assert_eq!(updater.view()["phase"], "failed");
                    assert_eq!(std::fs::read(sidecar).unwrap(), b"locked");
                    drop(guard);
                }
                let prior_offer = auth::read_staged_offer(temp.path(), &name_a).unwrap();
                let prior_helper = std::fs::read(&locator.UpdateExePath).unwrap();
                std::fs::write(feed_dir.join(&name_b), b"short").unwrap();
                updater.download();
                assert_eq!(updater.view()["phase"], "failed");
                assert_eq!(read_pending_record().unwrap().file, name_a);
                assert_eq!(
                    auth::read_staged_offer(temp.path(), &name_a).unwrap(),
                    prior_offer
                );
                assert_eq!(std::fs::read(&locator.UpdateExePath).unwrap(), prior_helper);
                assert_eq!(
                    std::fs::read(locator.PackagesDir.join(&name_a)).unwrap(),
                    pkg_a
                );
                let sig_a = format!("{name_a}.minisig");
                assert_eq!(
                    std::fs::read(locator.PackagesDir.join(&sig_a)).unwrap(),
                    std::fs::read(feed_dir.join(sig_a)).unwrap()
                );
                assert!(!locator.PackagesDir.join(&name_b).exists());
                assert!(
                    !locator
                        .PackagesDir
                        .join(&name_b)
                        .with_extension("partial")
                        .exists()
                );
                std::fs::write(feed_dir.join(&name_b), &pkg_b).unwrap();
                updater.download();
                assert_eq!(updater.view()["phase"], "ready");
                assert_eq!(updater.view()["downloaded_version"], "2.0.29");

                let nupkgs2: Vec<_> = std::fs::read_dir(&locator.PackagesDir)
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.path().extension().is_some_and(|ext| ext == "nupkg"))
                    .collect();
                assert_eq!(nupkgs2.len(), 1);
                assert_eq!(nupkgs2[0].file_name(), name_b.as_str());
                assert!(!locator.PackagesDir.join(&name_a).exists());
                assert!(
                    auth::read_staged_offer(temp.path(), &name_a)
                        .unwrap()
                        .is_none(),
                    "orphaned staged offer must be pruned on supersede"
                );
                assert!(
                    auth::read_staged_offer(temp.path(), &name_b)
                        .unwrap()
                        .is_some()
                );

                // Older feed target fails forward-only check without replacing valid pending package
                write_dir_release(&feed_dir, keys, 3, "2.0.28", &pkg_a);
                updater.check();
                assert_eq!(updater.view()["phase"], "failed");
                assert_eq!(updater.view()["downloaded_version"], "2.0.29");
                assert!(locator.PackagesDir.join(&name_b).exists());

                // Restart: new Updater::new_with_locator admits pending file
                let restarted = Updater::new_with_locator(
                    Some(feed_dir.to_str().unwrap()),
                    locator.clone(),
                    |_| {},
                );
                assert_eq!(restarted.view()["downloaded_version"], "2.0.29");
                assert_eq!(restarted.view()["phase"], "ready");

                // Replacement whose new bytes fail minisign admission leaves previous file intact
                let corrupted_pkg = b"corrupted nupkg bytes";
                let asset_c = make_asset("2.0.30", corrupted_pkg);
                let name_c = asset_c.FileName.clone();
                std::fs::write(feed_dir.join(&name_c), corrupted_pkg).unwrap();
                std::fs::write(feed_dir.join(format!("{name_c}.minisig")), b"corrupted sig")
                    .unwrap();
                write_dir_pq(
                    &feed_dir,
                    &default_trust_bundle(keys),
                    &make_default_offer(keys, 4, "2.0.30", corrupted_pkg),
                );
                std::fs::write(
                    feed_dir.join(format!("releases.{CHANNEL}.json")),
                    serde_json::to_vec(&serde_json::json!({ "Assets": [asset_c] })).unwrap(),
                )
                .unwrap();

                restarted.check();
                assert_eq!(restarted.view()["phase"], "available");
                restarted.download();
                assert_eq!(restarted.view()["phase"], "failed");
                assert_eq!(restarted.view()["downloaded_version"], "2.0.29");
                assert!(locator.PackagesDir.join(&name_b).exists());
                assert!(
                    auth::read_staged_offer(temp.path(), &name_c)
                        .unwrap()
                        .is_none()
                );
            });
        }

        #[test]
        fn automatic_transfer_probe_flip_and_explicit_download() {
            let keys = get_test_keys();
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());
                let name = canon_name("2.0.28");

                let package = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                let mut archive = ZipWriter::new_append(Cursor::new(package)).unwrap();
                archive
                    .start_file(
                        "lib/net45/transfer-fixture.bin",
                        SimpleFileOptions::default()
                            .compression_method(zip::CompressionMethod::Stored),
                    )
                    .unwrap();
                archive.write_all(&[0; 128 * 1024]).unwrap();
                let large_pkg = archive.finish().unwrap().into_inner();
                assert!(large_pkg.len() > 64 * 1024);
                let large_sig = sign_package(&keys.primary_sec, &name, &large_pkg);
                let trust = default_trust_bundle(keys);
                let offer = make_default_offer(keys, 1, "2.0.28", &large_pkg);
                commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);

                let listener = TcpListener::bind("127.0.0.1:0").unwrap();
                let addr = listener.local_addr().unwrap();
                listener.set_nonblocking(true).unwrap();

                let s_sig = large_sig.clone();
                let s_pkg = large_pkg.clone();
                let server = std::thread::spawn(move || {
                    let deadline = Instant::now() + Duration::from_secs(10);
                    while Instant::now() < deadline {
                        let Ok((mut stream, _)) = listener.accept() else {
                            std::thread::sleep(Duration::from_millis(10));
                            continue;
                        };
                        stream.set_nonblocking(false).unwrap();
                        let mut req = [0; 4096];
                        let n = stream.read(&mut req).unwrap_or(0);
                        let req_str = String::from_utf8_lossy(&req[..n]);
                        if req_str.contains(".minisig") {
                            write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", s_sig.len()).unwrap();
                            stream.write_all(&s_sig).unwrap();
                        } else {
                            write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", s_pkg.len()).unwrap();
                            stream.write_all(&s_pkg).unwrap();
                        }
                    }
                });

                let feed_base = format!("http://{addr}");
                let asset = make_asset("2.0.28", &large_pkg);

                let probe_allowed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
                let p_clone = probe_allowed.clone();

                let updater = Updater::new_with_locator(Some(&feed_base), locator.clone(), |_| {});
                updater.set_probe(std::sync::Arc::new(move || {
                    let allowed = p_clone.load(std::sync::atomic::Ordering::SeqCst);
                    ConnectionReport {
                        known: true,
                        unrestricted: allowed,
                        roaming: false,
                        over_data_limit: false,
                        background_restricted: false,
                    }
                }));

                let prior = locator.PackagesDir.join("prior.nupkg");
                std::fs::write(&prior, b"prior package bytes").unwrap();

                {
                    let mut inner = updater.inner.lock().unwrap();
                    inner.info = Some(velopack::UpdateInfo {
                        TargetFullRelease: asset.clone(),
                        BaseRelease: None,
                        DeltasToTarget: Vec::new(),
                        IsDowngrade: false,
                    });
                    inner.phase = Phase::Available;
                }

                probe_allowed.store(false, std::sync::atomic::Ordering::SeqCst);
                updater.download_background();

                assert!(!locator.PackagesDir.join(format!("{name}.partial")).exists());
                assert!(prior.exists());

                updater.download();
                assert_eq!(updater.view()["phase"], "ready");
                assert_eq!(updater.view()["downloaded_version"], "2.0.28");
                drop(server);
            });
        }

        #[test]
        fn apply_on_start_test_and_install_with_hooks_fakes() {
            let keys = get_test_keys();
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());

                let pkg_name = canon_name("2.0.28");
                let pkg_bytes =
                    make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                let sig_bytes = sign_package(&keys.primary_sec, &pkg_name, &pkg_bytes);
                let trust = default_trust_bundle(keys);
                let offer = make_default_offer(keys, 1, "2.0.28", &pkg_bytes);
                commit_pq_state(
                    temp.path(),
                    &keys.pq_pin1,
                    BASE_NOW,
                    &trust,
                    &offer,
                    Some(&pkg_name),
                );
                let pkg_path = locator.PackagesDir.join(&pkg_name);
                let sig_path = locator.PackagesDir.join(format!("{pkg_name}.minisig"));

                // 1. Tampered package or sidecar is deleted and spawn is not called
                std::fs::write(&pkg_path, b"tampered bytes").unwrap();
                std::fs::write(&sig_path, &sig_bytes).unwrap();
                write_pending_record(&PendingRecord {
                    file: pkg_name.clone(),
                })
                .unwrap();

                let spawn_called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                let sp = spawn_called.clone();
                let hooks = ApplyHooks {
                    stop_journal: Box::new(|| Ok(())),
                    resume_journal: Box::new(|| Ok(())),
                    spawn_helper: Box::new(move |_, _| {
                        sp.store(true, std::sync::atomic::Ordering::SeqCst);
                        Ok(())
                    }),
                    exit_process: Box::new(|_| {}),
                };
                let res = apply_on_start_test(
                    true,
                    LaunchKind::Plain,
                    &locator.PackagesDir,
                    "1.0.0",
                    hooks,
                );
                assert_eq!(res, StartApply::NotCandidate);
                assert!(!spawn_called.load(std::sync::atomic::Ordering::SeqCst));
                assert!(!pkg_path.exists());
                assert!(!sig_path.exists());
                assert!(
                    auth::read_staged_offer(temp.path(), &pkg_name)
                        .unwrap()
                        .is_none()
                );
                assert!(read_pending_record().is_none());

                // 2. Cached newer package: stop_journal is called once even when journal was not running
                std::fs::write(&pkg_path, &pkg_bytes).unwrap();
                std::fs::write(&sig_path, &sig_bytes).unwrap();
                auth::write_staged_offer(temp.path(), &pkg_name, &offer).unwrap();
                write_pending_record(&PendingRecord {
                    file: pkg_name.clone(),
                })
                .unwrap();

                let stop_called = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let sc = stop_called.clone();
                let exited = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                let ex = exited.clone();
                let hooks_ok = ApplyHooks {
                    stop_journal: Box::new(move || {
                        sc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        Ok(())
                    }),
                    resume_journal: Box::new(|| Ok(())),
                    spawn_helper: Box::new(|_, _| Ok(())),
                    exit_process: Box::new(move |code| {
                        assert_eq!(code, 0);
                        ex.store(true, std::sync::atomic::Ordering::SeqCst);
                    }),
                };
                let res_ok = apply_on_start_test(
                    true,
                    LaunchKind::Plain,
                    &locator.PackagesDir,
                    "1.0.0",
                    hooks_ok,
                );
                assert_eq!(res_ok, StartApply::AppliedExiting);
                assert_eq!(stop_called.load(std::sync::atomic::Ordering::SeqCst), 1);
                assert!(exited.load(std::sync::atomic::Ordering::SeqCst));

                // 3. Stop failure: spawn 0, resume 1, failure "stop"
                let stop_called2 = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let sc2 = stop_called2.clone();
                let resume_called = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let rc = resume_called.clone();
                let spawn_called2 = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let sp2 = spawn_called2.clone();
                let hooks_stop_fail = ApplyHooks {
                    stop_journal: Box::new(move || {
                        sc2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        Err("stop err".into())
                    }),
                    resume_journal: Box::new(move || {
                        rc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        Ok(())
                    }),
                    spawn_helper: Box::new(move |_, _| {
                        sp2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        panic!("spawn must not be called")
                    }),
                    exit_process: Box::new(|_| {}),
                };
                let res_stop_fail = apply_on_start_test(
                    true,
                    LaunchKind::Plain,
                    &locator.PackagesDir,
                    "1.0.0",
                    hooks_stop_fail,
                );
                assert_eq!(
                    res_stop_fail,
                    StartApply::Deferred {
                        failure: "stop",
                        detail: "stop err".into(),
                        stop_attempted: true,
                        restore_error: None
                    }
                );
                assert_eq!(stop_called2.load(std::sync::atomic::Ordering::SeqCst), 1);
                assert_eq!(spawn_called2.load(std::sync::atomic::Ordering::SeqCst), 0);
                assert_eq!(resume_called.load(std::sync::atomic::Ordering::SeqCst), 1);

                // 4. Helper failure: resume (restore) is called once whether or not journal was running
                let resume_called2 = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let rc2 = resume_called2.clone();
                let hooks_helper_fail_running = ApplyHooks {
                    stop_journal: Box::new(|| Ok(())),
                    resume_journal: Box::new(move || {
                        rc2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        Ok(())
                    }),
                    spawn_helper: Box::new(|_, _| Err("helper failed".into())),
                    exit_process: Box::new(|_| {}),
                };
                let res_hf = apply_on_start_test(
                    true,
                    LaunchKind::Plain,
                    &locator.PackagesDir,
                    "1.0.0",
                    hooks_helper_fail_running,
                );
                assert!(matches!(
                    res_hf,
                    StartApply::Deferred {
                        failure: "install",
                        ..
                    }
                ));
                assert_eq!(resume_called2.load(std::sync::atomic::Ordering::SeqCst), 1);

                // 5. Helper failure without journal running still calls resume once
                let resume_called3 = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let rc3 = resume_called3.clone();
                let hooks_helper_fail_not_running = ApplyHooks {
                    stop_journal: Box::new(|| Ok(())),
                    resume_journal: Box::new(move || {
                        rc3.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        Ok(())
                    }),
                    spawn_helper: Box::new(|_, _| Err("helper failed".into())),
                    exit_process: Box::new(|_| {}),
                };
                let res_hf_nr = apply_on_start_test(
                    true,
                    LaunchKind::Plain,
                    &locator.PackagesDir,
                    "1.0.0",
                    hooks_helper_fail_not_running,
                );
                assert!(matches!(
                    res_hf_nr,
                    StartApply::Deferred {
                        failure: "install",
                        ..
                    }
                ));
                assert_eq!(resume_called3.load(std::sync::atomic::Ordering::SeqCst), 1);

                // 6. install_with_hooks hits those same fakes
                let resume_called4 = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let rc4 = resume_called4.clone();
                let hooks_for_install = ApplyHooks {
                    stop_journal: Box::new(|| Ok(())),
                    resume_journal: Box::new(move || {
                        rc4.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        Ok(())
                    }),
                    spawn_helper: Box::new(|_, _| Err("helper failed".into())),
                    exit_process: Box::new(|_| {}),
                };
                let updater = Updater::new_with_locator(None, locator.clone(), |_| {});
                updater.install_with_hooks(ApplyHooks {
                    stop_journal: Box::new(|| Err("scheduler unavailable".into())),
                    resume_journal: Box::new(|| Err("restore refused".into())),
                    spawn_helper: Box::new(|_, _| panic!("must stop first")),
                    exit_process: Box::new(|_| panic!("must stay open")),
                });
                let failed = updater.view();
                assert_eq!(failed["failure"], "stop");
                assert_eq!(failed["detail"], "scheduler unavailable");
                assert_eq!(failed["restore_error"], "restore refused");
                assert_eq!(failed["next_start"], true);
                updater.install_with_hooks(hooks_for_install);
                assert_eq!(updater.view()["detail"], "helper failed");
                assert!(updater.view()["restore_error"].is_null());
                assert_eq!(updater.view()["phase"], "failed");
                assert_eq!(updater.view()["failure"], "install");
                assert_eq!(resume_called4.load(std::sync::atomic::Ordering::SeqCst), 1);
            });
        }

        #[test]
        fn delta_rejections_and_plan_clearing() {
            let keys = get_test_keys();
            let pkg_bytes = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let pkg_name = canon_name("2.0.28");
            let sig_bytes = sign_package(&keys.primary_sec, &pkg_name, &pkg_bytes);

            let temp = tempfile::Builder::new().prefix("delta").tempdir().unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());

                let feed_dir = temp.path().join("feed");
                std::fs::create_dir_all(&feed_dir).unwrap();
                std::fs::write(feed_dir.join(&pkg_name), &pkg_bytes).unwrap();
                std::fs::write(feed_dir.join(format!("{pkg_name}.minisig")), &sig_bytes).unwrap();
                write_dir_pq(
                    &feed_dir,
                    &default_trust_bundle(keys),
                    &make_default_offer(keys, 1, "2.0.28", &pkg_bytes),
                );

                let full_asset = make_asset("2.0.28", &pkg_bytes);
                let delta_asset = VelopackAsset {
                    PackageId: "SolstoneJournal".into(),
                    Version: "2.0.28".into(),
                    Type: "Delta".into(),
                    FileName: "SolstoneJournal-2.0.28-delta.nupkg".into(),
                    Size: 100,
                    SHA256: "abc".into(),
                    ..Default::default()
                };

                let release_feed = serde_json::json!({
                    "Assets": [full_asset, delta_asset]
                });
                std::fs::write(
                    feed_dir.join(format!("releases.{CHANNEL}.json")),
                    serde_json::to_string(&release_feed).unwrap(),
                )
                .unwrap();

                let updater = Updater::new_with_locator(
                    Some(feed_dir.to_str().unwrap()),
                    locator.clone(),
                    |_| {},
                );

                updater.check();
                {
                    let inner = updater.inner.lock().unwrap();
                    let info = inner.info.as_ref().unwrap();
                    assert!(info.BaseRelease.is_none());
                    assert!(info.DeltasToTarget.is_empty());
                }

                let feed = SignedFeed::new(FeedStore::Dir(feed_dir), temp.path().to_path_buf());
                let dummy_dest = temp.path().join("dummy.partial");
                assert!(
                    feed.download_release_entry(&delta_asset, &dummy_dest, None)
                        .is_err()
                );
            });
        }

        #[test]
        fn non_plain_filename_does_not_delete_outside_packages_dir() {
            let _keys = get_test_keys();
            let temp = tempfile::Builder::new()
                .prefix("outside")
                .tempdir()
                .unwrap();
            with_test_env(temp.path(), || {
                let locator = create_test_locator(temp.path());

                let outside_file = temp.path().join("victim.txt");
                std::fs::write(&outside_file, b"victim content").unwrap();

                let initial_helper_bytes = std::fs::read(&locator.UpdateExePath).unwrap();
                let updater = Updater::new_with_locator(None, locator.clone(), |_| {});

                let traversal_name =
                    format!("../{}", outside_file.file_name().unwrap().to_str().unwrap());
                let asset = VelopackAsset {
                    PackageId: "SolstoneJournal".into(),
                    Version: "2.0.28".into(),
                    Type: "Full".into(),
                    FileName: traversal_name,
                    Size: 100,
                    SHA256: "0".repeat(64),
                    ..Default::default()
                };

                {
                    let mut inner = updater.inner.lock().unwrap();
                    inner.info = Some(velopack::UpdateInfo {
                        TargetFullRelease: asset,
                        BaseRelease: None,
                        DeltasToTarget: Vec::new(),
                        IsDowngrade: false,
                    });
                    inner.phase = Phase::Available;
                }

                updater.download();
                assert_eq!(updater.view()["phase"], "failed");
                assert!(outside_file.exists());
                assert_eq!(std::fs::read(&outside_file).unwrap(), b"victim content");
                assert_eq!(
                    std::fs::read(&locator.UpdateExePath).unwrap(),
                    initial_helper_bytes
                );
                let argv_file = locator.UpdateExePath.with_extension("argv");
                assert!(!argv_file.exists());
            });
        }

        struct RecordedRequest {
            request_line: String,
            headers: Vec<(String, String)>,
        }

        struct MockHttpServer {
            base_url: String,
            stop: Arc<std::sync::atomic::AtomicBool>,
            recorded: Arc<std::sync::Mutex<Vec<RecordedRequest>>>,
            handle: Option<std::thread::JoinHandle<()>>,
        }

        impl MockHttpServer {
            fn start<F>(feed_prefix: &str, handler: F) -> Self
            where
                F: Fn(&str, &[(String, String)]) -> (u16, Vec<(String, String)>, Vec<u8>)
                    + Send
                    + 'static,
            {
                let listener = TcpListener::bind("127.0.0.1:0").unwrap();
                let addr = listener.local_addr().unwrap();
                listener.set_nonblocking(true).unwrap();
                let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let recorded = Arc::new(std::sync::Mutex::new(Vec::new()));
                let stop_c = stop.clone();
                let rec_c = recorded.clone();
                let handle = std::thread::spawn(move || {
                    let deadline = Instant::now() + Duration::from_secs(30);
                    while !stop_c.load(std::sync::atomic::Ordering::SeqCst)
                        && Instant::now() < deadline
                    {
                        let Ok((mut stream, _)) = listener.accept() else {
                            std::thread::sleep(Duration::from_millis(5));
                            continue;
                        };
                        stream.set_nonblocking(false).unwrap();
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                        let mut buf = Vec::new();
                        let mut chunk = [0u8; 4096];
                        while let Ok(n) = stream.read(&mut chunk) {
                            if n == 0 {
                                break;
                            }
                            buf.extend_from_slice(&chunk[..n]);
                            if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() > 32_768 {
                                break;
                            }
                        }
                        let text = String::from_utf8_lossy(&buf);
                        let mut lines = text.split("\r\n");
                        let request_line = lines.next().unwrap_or("").to_owned();
                        if request_line.is_empty() {
                            continue;
                        }
                        let mut headers = Vec::new();
                        for line in lines {
                            if line.is_empty() {
                                break;
                            }
                            if let Some((k, v)) = line.split_once(':') {
                                headers.push((k.trim().to_owned(), v.trim().to_owned()));
                            }
                        }
                        let target = request_line
                            .split_whitespace()
                            .nth(1)
                            .unwrap_or("")
                            .to_owned();
                        rec_c.lock().unwrap().push(RecordedRequest {
                            request_line,
                            headers: headers.clone(),
                        });
                        let (status, extra_headers, body) = handler(&target, &headers);
                        let reason = match status {
                            200 => "OK",
                            302 => "Found",
                            404 => "Not Found",
                            500 => "Internal Server Error",
                            _ => "Status",
                        };
                        let mut resp = format!(
                            "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n",
                            body.len()
                        );
                        for (k, v) in extra_headers {
                            resp.push_str(&format!("{k}: {v}\r\n"));
                        }
                        resp.push_str("\r\n");
                        let _ = stream.write_all(resp.as_bytes());
                        let _ = stream.write_all(&body);
                    }
                });
                let prefix = feed_prefix.trim_matches('/');
                let base_url = if prefix.is_empty() {
                    format!("http://{addr}")
                } else {
                    format!("http://{addr}/{prefix}")
                };
                Self {
                    base_url,
                    stop,
                    recorded,
                    handle: Some(handle),
                }
            }

            fn requests(&self) -> Vec<String> {
                self.recorded
                    .lock()
                    .unwrap()
                    .iter()
                    .map(|r| r.request_line.clone())
                    .collect()
            }
        }

        impl Drop for MockHttpServer {
            fn drop(&mut self) {
                self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
                if let Some(h) = self.handle.take() {
                    let _ = h.join();
                }
            }
        }

        fn make_locator_with_version(
            temp_dir: &Path,
            version: &str,
        ) -> velopack::locator::VelopackLocatorConfig {
            let loc = create_test_locator(temp_dir);
            std::fs::write(
                &loc.ManifestPath,
                format!(
                    r#"<?xml version="1.0" encoding="utf-8"?>
<package>
<metadata>
  <id>SolstoneJournal</id>
  <version>{version}</version>
  <mainExe>bin/journal-app.exe</mainExe>
</metadata>
</package>"#
                ),
            )
            .unwrap();
            loc
        }

        fn make_zip_with_entries(entries: &[(&str, &[u8])]) -> Vec<u8> {
            let mut buf = Vec::new();
            let mut zip = ZipWriter::new(Cursor::new(&mut buf));
            for (name, data) in entries {
                zip.start_file(*name, SimpleFileOptions::default()).unwrap();
                zip.write_all(data).unwrap();
            }
            zip.finish().unwrap();
            buf
        }

        fn valid_nuspec_xml(version: &str) -> String {
            let id = compiled_identity();
            format!(
                r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
<metadata>
  <id>SolstoneJournal</id>
  <version>{version}</version>
  <channel>{}</channel>
  <os>win</os>
  <rid>{}</rid>
  <machineArchitecture>{}</machineArchitecture>
  <mainExe>bin/journal-app.exe</mainExe>
</metadata>
</package>"#,
                id.channel, id.rid, id.machine_architecture
            )
        }

        #[test]
        fn pq_trust_before_offer_revocation_and_cached_bundle_rollback() {
            let keys = get_test_keys();
            let id = compiled_identity();
            let pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let name = canon_name("2.0.28");
            let sig = sign_package(&keys.primary_sec, &name, &pkg);
            let asset = make_asset("2.0.28", &pkg);
            let feed_json = serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap();

            let b1 = default_trust_bundle(keys);
            let b2_revoking = make_policy_bundle(
                &keys.pq_root1,
                1,
                2,
                &[&keys.pq_leaf2],
                &[keys.pq_leaf1.kid],
                vec![],
                BASE_NOW - 50,
                5 * DAY,
            );
            let offer_leaf1 = make_default_offer(keys, 1, "2.0.28", &pkg);

            // (a) Stage leaf-1 package under gen-1, then serve gen-2 revoking leaf-1 paired with
            //     either leaf-1 offer OR HTTP 500 on offer.cose.
            for offer_500 in [false, true] {
                let temp = tempfile::tempdir().unwrap();
                let clock = Arc::new(std::sync::atomic::AtomicU64::new(BASE_NOW));
                with_test_env_clock(temp.path(), clock.clone(), || {
                    let locator = create_test_locator(temp.path());
                    let mode = Arc::new(std::sync::atomic::AtomicU8::new(1));
                    let mode_c = mode.clone();
                    let b1_s = b1.clone();
                    let b2_s = b2_revoking.clone();
                    let o1_s = offer_leaf1.clone();
                    let fj_s = feed_json.clone();
                    let pkg_s = pkg.clone();
                    let sig_s = sig.clone();
                    let offer_path = auth::offer_origin_path_for(id.product, LANE_RELEASE);
                    let feed_rel =
                        format!("/solstone-journal/release/windows/releases.{CHANNEL}.json");
                    let pkg_rel = format!("/solstone-journal/release/windows/{name}");
                    let sig_rel = format!("/solstone-journal/release/windows/{name}.minisig");
                    let srv = MockHttpServer::start(
                        "solstone-journal/release/windows",
                        move |path, _| {
                            let m = mode_c.load(std::sync::atomic::Ordering::SeqCst);
                            if path == auth::TRUST_BUNDLE_PATH {
                                let body = if m == 1 { b1_s.clone() } else { b2_s.clone() };
                                (200, vec![], body)
                            } else if path == offer_path {
                                if m == 2 && offer_500 {
                                    (500, vec![], b"boom".to_vec())
                                } else {
                                    (200, vec![], o1_s.clone())
                                }
                            } else if path == feed_rel {
                                (200, vec![], fj_s.clone())
                            } else if path == pkg_rel {
                                (200, vec![], pkg_s.clone())
                            } else if path == sig_rel {
                                (200, vec![], sig_s.clone())
                            } else {
                                (404, vec![], vec![])
                            }
                        },
                    );

                    let updater =
                        Updater::new_with_locator(Some(&srv.base_url), locator.clone(), |_| {});
                    updater.set_prefs(true, false, CheckInterval::Day);
                    updater.check();
                    assert_eq!(updater.view()["phase"], "available");
                    updater.download();
                    assert_eq!(updater.view()["phase"], "ready");
                    assert_eq!(updater.view()["downloaded_version"], "2.0.28");

                    // Switch origin to gen-2 revoking leaf-1.
                    mode.store(2, std::sync::atomic::Ordering::SeqCst);
                    updater.check();
                    assert_eq!(updater.view()["phase"], "failed");
                    assert_eq!(updater.view()["failure"], "check");
                    assert!(
                        updater.view()["downloaded_version"].is_null(),
                        "Ready/downloaded_version must clear immediately on revocation"
                    );
                    assert_eq!(
                        auth::read_state(temp.path(), &keys.pq_pin1)
                            .unwrap()
                            .unwrap()
                            .policy_generation,
                        2,
                        "Stage 1 must persist gen-2 BEFORE offer failure (offer_500={offer_500})"
                    );
                    assert!(!locator.PackagesDir.join(&name).exists());
                    assert!(!locator.PackagesDir.join(format!("{name}.minisig")).exists());
                    assert!(
                        auth::read_staged_offer(temp.path(), &name)
                            .unwrap()
                            .is_none()
                    );

                    // Even if the gen-2 policy itself has ALSO expired offline, a staged leaf-1
                    // package MUST classify as RetireInvalid (signer-revoked), NOT DeferredExpired.
                    std::fs::write(locator.PackagesDir.join(&name), &pkg).unwrap();
                    std::fs::write(locator.PackagesDir.join(format!("{name}.minisig")), &sig)
                        .unwrap();
                    auth::write_staged_offer(temp.path(), &name, &offer_leaf1).unwrap();
                    write_pending_record(&PendingRecord { file: name.clone() }).unwrap();
                    clock.store(BASE_NOW + 20 * DAY, std::sync::atomic::Ordering::SeqCst);

                    let outcome = apply_on_start_test(
                        true,
                        LaunchKind::Plain,
                        &locator.PackagesDir,
                        "1.0.0",
                        ApplyHooks {
                            stop_journal: Box::new(|| panic!("revoked must not stop journal")),
                            resume_journal: Box::new(|| Ok(())),
                            spawn_helper: Box::new(|_, _| panic!("revoked must not spawn")),
                            exit_process: Box::new(|_| panic!("revoked must not exit")),
                        },
                    );
                    assert_eq!(outcome, StartApply::NotCandidate);
                    assert!(
                        !locator.PackagesDir.join(&name).exists(),
                        "revoked leaf-1 under expired gen-2 policy must retire, not defer"
                    );
                    assert!(
                        auth::read_staged_offer(temp.path(), &name)
                            .unwrap()
                            .is_none()
                    );
                    assert!(read_pending_record().is_none());

                    // (b) Swapping cache/trust.cbor back to valid unexpired gen-1 under gen-2 state.json
                    //     refuses offline hydration and apply with policy-rollback and retires > current.
                    clock.store(BASE_NOW, std::sync::atomic::Ordering::SeqCst);
                    std::fs::write(auth::cached_trust_path(temp.path()), &b1).unwrap();
                    assert_eq!(
                        auth::load_verified_cached_trust(temp.path(), &keys.pq_pin1, BASE_NOW)
                            .unwrap_err()
                            .code,
                        "policy-rollback"
                    );
                    std::fs::write(locator.PackagesDir.join(&name), &pkg).unwrap();
                    std::fs::write(locator.PackagesDir.join(format!("{name}.minisig")), &sig)
                        .unwrap();
                    auth::write_staged_offer(temp.path(), &name, &offer_leaf1).unwrap();
                    write_pending_record(&PendingRecord { file: name.clone() }).unwrap();
                    let restarted = Updater::new_with_locator(None, locator.clone(), |_| {});
                    assert_eq!(restarted.view()["phase"], "idle");
                    assert!(restarted.view()["downloaded_version"].is_null());
                    assert!(!locator.PackagesDir.join(&name).exists());
                    assert!(
                        auth::read_staged_offer(temp.path(), &name)
                            .unwrap()
                            .is_none()
                    );
                });
            }
        }

        #[test]
        fn pq_dual_key_trusted_comment_offer_scope_and_invalid_feed_url_refusals() {
            let keys = get_test_keys();
            let id = compiled_identity();
            let other_arch = match solstone_core_installed_payload::compiled_windows_architecture()
            {
                solstone_core_installed_payload::WindowsArchitecture::X86_64 => {
                    solstone_core_installed_payload::WindowsArchitecture::Aarch64
                }
                solstone_core_installed_payload::WindowsArchitecture::Aarch64 => {
                    solstone_core_installed_payload::WindowsArchitecture::X86_64
                }
            };
            let other_id = package_identity(other_arch);
            let pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let name = canon_name("2.0.28");
            let asset = make_asset("2.0.28", &pkg);
            let trust = default_trust_bundle(keys);

            let check_dir_err = |trust_opt: Option<&[u8]>, offer_opt: Option<&[u8]>| -> String {
                let temp = tempfile::tempdir().unwrap();
                with_test_env(temp.path(), || {
                    let feed_dir = temp.path().join("feed");
                    std::fs::create_dir_all(&feed_dir).unwrap();
                    if let Some(t) = trust_opt {
                        let p = feed_dir.join(auth::TRUST_BUNDLE_PATH.trim_start_matches('/'));
                        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                        std::fs::write(p, t).unwrap();
                    }
                    if let Some(o) = offer_opt {
                        let rel = auth::offer_origin_path_for(id.product, LANE_RELEASE);
                        let p = feed_dir.join(rel.trim_start_matches('/'));
                        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                        std::fs::write(p, o).unwrap();
                    }
                    std::fs::write(
                        feed_dir.join(format!("releases.{CHANNEL}.json")),
                        serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap(),
                    )
                    .unwrap();
                    let loc = create_test_locator(temp.path());
                    let mgr = UpdateManager::new(
                        SignedFeed::new(FeedStore::Dir(feed_dir), temp.path().to_path_buf()),
                        Some(velopack::UpdateOptions {
                            ExplicitChannel: Some(CHANNEL.to_owned()),
                            MaximumDeltasBeforeFallback: -1,
                            ..Default::default()
                        }),
                        Some(loc),
                    )
                    .unwrap();
                    match mgr.check_for_updates() {
                        Ok(_) => panic!("expected update check error"),
                        Err(e) => e.to_string(),
                    }
                })
            };

            // (a) Missing offer.cose (minisign-only) refused.
            let _ = check_dir_err(Some(&trust), None);

            // (c) PQ offer refusals:
            let wrong_leaf_offer = make_offer_for_identity(
                &keys.pq_wrong_leaf,
                id,
                1,
                1,
                "2.0.28",
                &pkg,
                BASE_NOW - 60,
                DAY,
            );
            assert!(
                check_dir_err(Some(&trust), Some(&wrong_leaf_offer)).contains("signer-unknown")
            );

            let root_signed_offer = make_offer_for_identity(
                &keys.pq_root1,
                id,
                1,
                1,
                "2.0.28",
                &pkg,
                BASE_NOW - 60,
                DAY,
            );
            assert!(
                check_dir_err(Some(&trust), Some(&root_signed_offer))
                    .contains("offer-signed-by-root")
            );

            // Cross-arch journal offer refused.
            let cross_arch_offer = make_offer_for_identity(
                &keys.pq_leaf1,
                other_id,
                1,
                1,
                "2.0.28",
                &pkg,
                BASE_NOW - 60,
                DAY,
            );
            assert!(check_dir_err(Some(&trust), Some(&cross_arch_offer)).contains("offer-scope"));

            // Cross-product desktop offer refused.
            let desktop_offer = sign_offer(
                &keys.pq_desktop_leaf,
                &Offer {
                    product: "solstone-windows-x86_64".to_owned(),
                    lane: LANE_RELEASE.to_owned(),
                    policy_generation: 1,
                    sequence: 1,
                    issued: BASE_NOW - 60,
                    expires: BASE_NOW + DAY,
                    release: Release::new([2, 0, 28], 0),
                    targets: vec![Target {
                        path: "solstone-windows/Solstone-2.0.28-full.nupkg".to_owned(),
                        kind: KIND_FULL_PACKAGE.to_owned(),
                        arch: "x86_64".to_owned(),
                        length: pkg.len() as u64,
                        sha256: auth::sha256(&pkg),
                    }],
                    advisories: vec![],
                },
            )
            .unwrap();
            assert!(check_dir_err(Some(&trust), Some(&desktop_offer)).contains("signer-unknown"));
            let desktop_offer_by_journal_leaf = sign_offer(
                &keys.pq_leaf1,
                &Offer {
                    product: "solstone-windows-x86_64".to_owned(),
                    lane: LANE_RELEASE.to_owned(),
                    policy_generation: 1,
                    sequence: 1,
                    issued: BASE_NOW - 60,
                    expires: BASE_NOW + DAY,
                    release: Release::new([2, 0, 28], 0),
                    targets: vec![Target {
                        path: "solstone-windows/Solstone-2.0.28-full.nupkg".to_owned(),
                        kind: KIND_FULL_PACKAGE.to_owned(),
                        arch: "x86_64".to_owned(),
                        length: pkg.len() as u64,
                        sha256: auth::sha256(&pkg),
                    }],
                    advisories: vec![],
                },
            )
            .unwrap();
            assert!(
                check_dir_err(Some(&trust), Some(&desktop_offer_by_journal_leaf))
                    .contains("offer-scope")
            );

            // Wrong lane refused.
            let wrong_lane_offer = sign_offer(
                &keys.pq_leaf1,
                &Offer {
                    product: id.product.to_owned(),
                    lane: "staging".to_owned(),
                    policy_generation: 1,
                    sequence: 1,
                    issued: BASE_NOW - 60,
                    expires: BASE_NOW + DAY,
                    release: Release::new([2, 0, 28], 0),
                    targets: vec![Target {
                        path: expected_target_path("2.0.28", id),
                        kind: KIND_FULL_PACKAGE.to_owned(),
                        arch: id.arch.to_owned(),
                        length: pkg.len() as u64,
                        sha256: auth::sha256(&pkg),
                    }],
                    advisories: vec![],
                },
            )
            .unwrap();
            assert!(check_dir_err(Some(&trust), Some(&wrong_lane_offer)).contains("offer-scope"));

            // revision != 0 refused.
            let bad_rev_offer = sign_offer(
                &keys.pq_leaf1,
                &Offer {
                    product: id.product.to_owned(),
                    lane: LANE_RELEASE.to_owned(),
                    policy_generation: 1,
                    sequence: 1,
                    issued: BASE_NOW - 60,
                    expires: BASE_NOW + DAY,
                    release: Release::new([2, 0, 28], 1),
                    targets: vec![Target {
                        path: expected_target_path("2.0.28", id),
                        kind: KIND_FULL_PACKAGE.to_owned(),
                        arch: id.arch.to_owned(),
                        length: pkg.len() as u64,
                        sha256: auth::sha256(&pkg),
                    }],
                    advisories: vec![],
                },
            )
            .unwrap();
            assert!(check_dir_err(Some(&trust), Some(&bad_rev_offer)).contains("offer-revision"));

            // Non-empty advisories refused.
            let adv_sha = auth::sha256(b"adv");
            let adv_offer = sign_offer(
                &keys.pq_leaf1,
                &Offer {
                    product: id.product.to_owned(),
                    lane: LANE_RELEASE.to_owned(),
                    policy_generation: 1,
                    sequence: 1,
                    issued: BASE_NOW - 60,
                    expires: BASE_NOW + DAY,
                    release: Release::new([2, 0, 28], 0),
                    targets: vec![Target {
                        path: expected_target_path("2.0.28", id),
                        kind: KIND_FULL_PACKAGE.to_owned(),
                        arch: id.arch.to_owned(),
                        length: pkg.len() as u64,
                        sha256: auth::sha256(&pkg),
                    }],
                    advisories: vec![AdvisoryRef {
                        path: format!("security/advisories/{}.json", auth::hex(&adv_sha)),
                        length: 3,
                        sha256: adv_sha,
                        sequence: 1,
                    }],
                },
            )
            .unwrap();
            assert!(check_dir_err(Some(&trust), Some(&adv_offer)).contains("offer-advisories"));

            // Extra target refused.
            let mut extra_targets = vec![
                Target {
                    path: expected_target_path("2.0.28", id),
                    kind: KIND_FULL_PACKAGE.to_owned(),
                    arch: id.arch.to_owned(),
                    length: pkg.len() as u64,
                    sha256: auth::sha256(&pkg),
                },
                Target {
                    path: format!("{}.extra", expected_target_path("2.0.28", id)),
                    kind: KIND_FULL_PACKAGE.to_owned(),
                    arch: id.arch.to_owned(),
                    length: 1,
                    sha256: auth::sha256(b"x"),
                },
            ];
            extra_targets.sort_by(|a, b| a.path.cmp(&b.path));
            let extra_target_offer = sign_offer(
                &keys.pq_leaf1,
                &Offer {
                    product: id.product.to_owned(),
                    lane: LANE_RELEASE.to_owned(),
                    policy_generation: 1,
                    sequence: 1,
                    issued: BASE_NOW - 60,
                    expires: BASE_NOW + DAY,
                    release: Release::new([2, 0, 28], 0),
                    targets: extra_targets,
                    advisories: vec![],
                },
            )
            .unwrap();
            assert!(
                check_dir_err(Some(&trust), Some(&extra_target_offer)).contains("offer-targets")
            );

            // target.length == 0 refused.
            let zero_len_offer = make_offer_for_identity(
                &keys.pq_leaf1,
                id,
                1,
                1,
                "2.0.28",
                b"",
                BASE_NOW - 60,
                DAY,
            );
            assert!(check_dir_err(Some(&trust), Some(&zero_len_offer)).contains("target-length"));

            // Expired policy, expired offer, and future offer > 300s refused.
            let expired_trust = make_policy_bundle(
                &keys.pq_root1,
                1,
                1,
                &[&keys.pq_leaf1],
                &[],
                vec![],
                BASE_NOW - 10 * DAY,
                5 * DAY,
            );
            let good_offer = make_default_offer(keys, 1, "2.0.28", &pkg);
            assert!(
                check_dir_err(Some(&expired_trust), Some(&good_offer)).contains("policy-expired")
            );
            let expired_offer = make_offer_for_identity(
                &keys.pq_leaf1,
                id,
                1,
                1,
                "2.0.28",
                &pkg,
                BASE_NOW - 2 * DAY,
                DAY,
            );
            assert!(check_dir_err(Some(&trust), Some(&expired_offer)).contains("offer-expired"));
            let future_offer = make_offer_for_identity(
                &keys.pq_leaf1,
                id,
                1,
                1,
                "2.0.28",
                &pkg,
                BASE_NOW + 301,
                DAY,
            );
            assert!(check_dir_err(Some(&trust), Some(&future_offer)).contains("offer-future"));

            // (b) Bad minisign trusted comments refused even with valid prehashed ED signature + valid PQ offer.
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let feed_dir = temp.path().join("feed");
                std::fs::create_dir_all(&feed_dir).unwrap();
                std::fs::write(feed_dir.join(&name), &pkg).unwrap();
                commit_pq_state(
                    temp.path(),
                    &keys.pq_pin1,
                    BASE_NOW,
                    &trust,
                    &good_offer,
                    None,
                );
                let feed =
                    SignedFeed::new(FeedStore::Dir(feed_dir.clone()), temp.path().to_path_buf());
                let dest = temp.path().join(format!("{name}.partial"));
                let partial_name = name.trim_end_matches(".nupkg");
                for bad_comment in [
                    "trusted comment".to_owned(),
                    format!("package {}", canon_name("2.0.27")),
                    format!("package {partial_name}.partial"),
                ] {
                    std::fs::write(
                        feed_dir.join(format!("{name}.minisig")),
                        sign_with_comment(&keys.primary_sec, &bad_comment, &pkg),
                    )
                    .unwrap();
                    assert!(
                        feed.download_release_entry(&asset, &dest, None).is_err(),
                        "must reject trusted comment {bad_comment:?}"
                    );
                }
                // 1-byte tampered .nupkg and wrong length refused.
                let good_sig = sign_package(&keys.primary_sec, &name, &pkg);
                std::fs::write(feed_dir.join(format!("{name}.minisig")), &good_sig).unwrap();
                let mut flipped = pkg.clone();
                flipped[0] ^= 0x01;
                std::fs::write(feed_dir.join(&name), &flipped).unwrap();
                assert!(feed.download_release_entry(&asset, &dest, None).is_err());
                let mut longer = pkg.clone();
                longer.push(0);
                std::fs::write(feed_dir.join(&name), &longer).unwrap();
                assert!(feed.download_release_entry(&asset, &dest, None).is_err());
            });

            // (e) Invalid --update-feed URLs refuse with zero network calls.
            for bad_url in [
                "ftp://127.0.0.1:9/feed",
                "http://user:pass@127.0.0.1:9/feed",
                "http://127.0.0.1:9/feed?track=1",
                "http://127.0.0.1:9/feed#frag",
            ] {
                let t = tempfile::tempdir().unwrap();
                with_test_env(t.path(), || {
                    let loc = create_test_locator(t.path());
                    let updater = Updater::new_with_locator(Some(bad_url), loc, |_| {});
                    updater.check();
                    assert_eq!(updater.view()["phase"], "failed");
                    assert_eq!(updater.view()["failure"], "check");
                });
            }
        }

        #[test]
        fn pq_http_stream_aborts_immediately_when_exceeding_target_length() {
            let keys = get_test_keys();
            let name = canon_name("2.0.28");
            let declared_len: u64 = 4096;
            let fake_body = vec![0x41u8; declared_len as usize];
            let sig = sign_package(&keys.primary_sec, &name, &fake_body);
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 1, "2.0.28", &fake_body);
            let asset = make_asset("2.0.28", &fake_body);

            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let total_sent = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let sent_c = total_sent.clone();
            let sig_s = sig.clone();
            let max_stream = 16 * 1024 * 1024usize;
            let server = std::thread::spawn(move || {
                for _ in 0..2 {
                    let (mut stream, _) = listener.accept().unwrap();
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                    let mut req = [0u8; 4096];
                    let n = stream.read(&mut req).unwrap_or(0);
                    let line = String::from_utf8_lossy(&req[..n]);
                    if line.contains(".minisig") {
                        write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            sig_s.len()
                        )
                        .unwrap();
                        let _ = stream.write_all(&sig_s);
                    } else {
                        // Stream far more than declared_len without Content-Length (close-delimited).
                        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
                        let chunk = vec![0x42u8; 64 * 1024];
                        let mut written = 0usize;
                        while written < max_stream {
                            match stream.write(&chunk) {
                                Ok(0) | Err(_) => break,
                                Ok(k) => {
                                    written += k;
                                    sent_c.store(written, std::sync::atomic::Ordering::SeqCst);
                                    std::thread::sleep(Duration::from_millis(2));
                                }
                            }
                        }
                    }
                }
            });

            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);
                let feed = SignedFeed::new(
                    FeedStore::Http(FirstPartyFeed {
                        base: format!("http://{addr}"),
                    }),
                    temp.path().to_path_buf(),
                );
                let dest = temp.path().join(format!("{name}.partial"));
                let err = feed
                    .download_release_entry(&asset, &dest, None)
                    .unwrap_err()
                    .to_string();
                assert!(err.contains("download size exceeded"), "got: {err}");
                assert!(!dest.exists(), "oversized partial file must be deleted");
            });
            server.join().unwrap();
            assert!(
                total_sent.load(std::sync::atomic::Ordering::SeqCst) < max_stream,
                "client must abort before draining the full 16 MiB stream"
            );
        }

        #[test]
        fn pq_forward_only_downgrade_rollback_conflict_and_policy_stale_retry() {
            let keys = get_test_keys();
            let id = compiled_identity();
            let trust1 = default_trust_bundle(keys);
            let pkg_99 = make_valid_nupkg("SolstoneJournal", "2.0.99", "bin/journal-app.exe");
            let pkg_101 = make_valid_nupkg("SolstoneJournal", "2.0.101", "bin/journal-app.exe");
            let pkg_102 = make_valid_nupkg("SolstoneJournal", "2.0.102", "bin/journal-app.exe");

            // (a) Fresh install running 2.0.100 seeing valid offer 2.0.99 -> downgrade-refused
            //     AND state.json must NOT record that offer's sequence or accepted_release!
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let loc = make_locator_with_version(temp.path(), "2.0.100");
                let feed_dir = temp.path().join("feed");
                std::fs::create_dir_all(&feed_dir).unwrap();
                write_dir_release(&feed_dir, keys, 7, "2.0.99", &pkg_99);
                let mgr = UpdateManager::new(
                    SignedFeed::new(FeedStore::Dir(feed_dir.clone()), temp.path().to_path_buf()),
                    Some(velopack::UpdateOptions {
                        ExplicitChannel: Some(CHANNEL.to_owned()),
                        MaximumDeltasBeforeFallback: -1,
                        ..Default::default()
                    }),
                    Some(loc.clone()),
                )
                .unwrap();
                let check_err = |res: Result<velopack::UpdateCheck, velopack::Error>| match res {
                    Ok(_) => panic!("expected update check error"),
                    Err(e) => e.to_string(),
                };
                let err = check_err(mgr.check_for_updates());
                assert!(err.contains("downgrade-refused"), "got: {err}");
                let st = auth::read_state(temp.path(), &keys.pq_pin1)
                    .unwrap()
                    .unwrap();
                assert_eq!(st.policy_generation, 1);
                let lane = st.lane_state(id.product, LANE_RELEASE);
                assert!(
                    lane.is_none_or(
                        |l| l.highest_offer_sequence == 0 && l.accepted_release.is_none()
                    ),
                    "downgrade offer must not commit sequence or accepted_release: {lane:?}"
                );

                // (b) Accept 2.0.102 at sequence 10, then refuse 2.0.101 at sequence 11 (downgrade-refused).
                write_dir_release(&feed_dir, keys, 10, "2.0.102", &pkg_102);
                assert!(matches!(
                    mgr.check_for_updates().unwrap(),
                    velopack::UpdateCheck::UpdateAvailable(_)
                ));
                write_dir_release(&feed_dir, keys, 11, "2.0.101", &pkg_101);
                assert!(check_err(mgr.check_for_updates()).contains("downgrade-refused"));

                // (c) sequence < highest_offer_sequence -> offer-rollback.
                write_dir_release(&feed_dir, keys, 9, "2.0.102", &pkg_102);
                assert!(check_err(mgr.check_for_updates()).contains("offer-rollback"));

                // (d) Equal sequence with differing bytes -> offer-conflict.
                let diff_offer = make_offer_for_identity(
                    &keys.pq_leaf1,
                    id,
                    1,
                    10,
                    "2.0.102",
                    &pkg_102,
                    BASE_NOW - 30,
                    11 * DAY,
                );
                write_dir_pq(&feed_dir, &trust1, &diff_offer);
                assert!(check_err(mgr.check_for_updates()).contains("offer-conflict"));

                // (f) Equal policy.generation with differing bytes -> policy-conflict.
                let diff_trust1 = make_policy_bundle(
                    &keys.pq_root1,
                    1,
                    1,
                    &[&keys.pq_leaf1],
                    &[],
                    vec![],
                    BASE_NOW - 90,
                    29 * DAY,
                );
                write_dir_pq(
                    &feed_dir,
                    &diff_trust1,
                    &make_default_offer(keys, 10, "2.0.102", &pkg_102),
                );
                assert!(check_err(mgr.check_for_updates()).contains("policy-conflict"));

                // (e) Advance to policy gen 2, then feed gen 1 -> policy-rollback.
                let trust2 = make_policy_bundle(
                    &keys.pq_root1,
                    1,
                    2,
                    &[&keys.pq_leaf1, &keys.pq_leaf2],
                    &[],
                    vec![],
                    BASE_NOW - 40,
                    30 * DAY,
                );
                let offer_g2 = make_offer_for_identity(
                    &keys.pq_leaf2,
                    id,
                    2,
                    12,
                    "2.0.102",
                    &pkg_102,
                    BASE_NOW - 20,
                    10 * DAY,
                );
                write_dir_pq(&feed_dir, &trust2, &offer_g2);
                assert!(mgr.check_for_updates().is_ok());
                write_dir_pq(&feed_dir, &trust1, &offer_g2);
                assert!(check_err(mgr.check_for_updates()).contains("policy-rollback"));
            });

            // (g) Concurrent policy-stale retries exactly ONCE from Stage 1 and succeeds;
            //     if both attempts are stale, refuses after exactly 2 trust.cbor fetches.
            for double_stale in [false, true] {
                let t = tempfile::tempdir().unwrap();
                with_test_env(t.path(), || {
                    let loc = make_locator_with_version(t.path(), "2.0.100");
                    let trust2 = make_policy_bundle(
                        &keys.pq_root1,
                        1,
                        2,
                        &[&keys.pq_leaf2],
                        &[keys.pq_leaf1.kid],
                        vec![],
                        BASE_NOW - 40,
                        30 * DAY,
                    );
                    let trust3 = make_policy_bundle(
                        &keys.pq_root1,
                        1,
                        3,
                        &[&keys.pq_leaf2],
                        &[keys.pq_leaf1.kid],
                        vec![],
                        BASE_NOW - 30,
                        30 * DAY,
                    );
                    let o1 = make_default_offer(keys, 1, "2.0.102", &pkg_102);
                    let o2 = make_offer_for_identity(
                        &keys.pq_leaf2,
                        id,
                        2,
                        2,
                        "2.0.102",
                        &pkg_102,
                        BASE_NOW - 20,
                        10 * DAY,
                    );
                    let asset = make_asset("2.0.102", &pkg_102);
                    let fj = serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap();
                    let state_dir_c = t.path().to_path_buf();
                    let pin_c = keys.pq_pin1.clone();
                    let stage = Arc::new(std::sync::atomic::AtomicU8::new(1));
                    let stage_c = stage.clone();
                    let t1_s = trust1.clone();
                    let t2_s = trust2.clone();
                    let t3_s = trust3.clone();
                    let offer_path = auth::offer_origin_path_for(id.product, LANE_RELEASE);
                    let feed_rel = format!("/feed/releases.{CHANNEL}.json");
                    let srv = MockHttpServer::start("feed", move |path, _| {
                        let s = stage_c.load(std::sync::atomic::Ordering::SeqCst);
                        if path == auth::TRUST_BUNDLE_PATH {
                            let body = if s == 1 { t1_s.clone() } else { t2_s.clone() };
                            (200, vec![], body)
                        } else if path == offer_path {
                            let body = if s == 1 { o1.clone() } else { o2.clone() };
                            (200, vec![], body)
                        } else if path == feed_rel {
                            if s == 1 {
                                let (vr, vp, vpb) =
                                    auth::verify_bundle_with_policy_bytes(&t2_s, &pin_c, BASE_NOW)
                                        .unwrap();
                                auth::commit_verified_trust(
                                    &state_dir_c,
                                    &pin_c,
                                    &t2_s,
                                    &vr,
                                    &vp,
                                    &vpb,
                                )
                                .unwrap();
                                stage_c.store(2, std::sync::atomic::Ordering::SeqCst);
                            } else if s == 2 && double_stale {
                                let (vr, vp, vpb) =
                                    auth::verify_bundle_with_policy_bytes(&t3_s, &pin_c, BASE_NOW)
                                        .unwrap();
                                auth::commit_verified_trust(
                                    &state_dir_c,
                                    &pin_c,
                                    &t3_s,
                                    &vr,
                                    &vp,
                                    &vpb,
                                )
                                .unwrap();
                                stage_c.store(3, std::sync::atomic::Ordering::SeqCst);
                            }
                            (200, vec![], fj.clone())
                        } else {
                            (404, vec![], vec![])
                        }
                    });
                    let mgr = UpdateManager::new(
                        SignedFeed::new(
                            FeedStore::Http(FirstPartyFeed {
                                base: srv.base_url.clone(),
                            }),
                            t.path().to_path_buf(),
                        ),
                        Some(velopack::UpdateOptions {
                            ExplicitChannel: Some(CHANNEL.to_owned()),
                            MaximumDeltasBeforeFallback: -1,
                            ..Default::default()
                        }),
                        Some(loc),
                    )
                    .unwrap();
                    let res = mgr.check_for_updates();
                    let trust_gets = srv
                        .requests()
                        .iter()
                        .filter(|r| r.starts_with(&format!("GET {} ", auth::TRUST_BUNDLE_PATH)))
                        .count();
                    assert_eq!(trust_gets, 2, "must retry Stage 1 exactly once");
                    if double_stale {
                        let err = match res {
                            Ok(_) => panic!("expected policy-stale failure"),
                            Err(e) => e.to_string(),
                        };
                        assert!(err.contains("policy-stale"), "got: {err}");
                    } else {
                        assert!(matches!(
                            res.unwrap(),
                            velopack::UpdateCheck::UpdateAvailable(_)
                        ));
                    }
                });
            }
        }

        #[test]
        fn pq_root_transition_gen1_to_gen2_and_bad_transitions() {
            let keys = get_test_keys();
            let id = compiled_identity();
            let pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let asset = make_asset("2.0.28", &pkg);
            let offer_g2 = make_offer_for_identity(
                &keys.pq_leaf2,
                id,
                2,
                2,
                "2.0.28",
                &pkg,
                BASE_NOW - 20,
                10 * DAY,
            );

            let t12 = sign_transition(
                &keys.pq_root1,
                &keys.pq_root2,
                &Transition {
                    from_generation: 1,
                    to_generation: 2,
                    from_kid: keys.pq_root1.kid,
                    to_kid: keys.pq_root2.kid,
                    to_public_key: keys.pq_root2.public_key.clone(),
                    issued: BASE_NOW - 200,
                },
            )
            .unwrap();
            let bundle_g2 = make_policy_bundle(
                &keys.pq_root2,
                2,
                2,
                &[&keys.pq_leaf2],
                &[],
                vec![t12],
                BASE_NOW - 50,
                30 * DAY,
            );

            // Valid sequential gen-1 -> gen-2 transition advances root_generation = 2.
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let feed_dir = temp.path().join("feed");
                std::fs::create_dir_all(&feed_dir).unwrap();
                write_dir_pq(&feed_dir, &bundle_g2, &offer_g2);
                std::fs::write(
                    feed_dir.join(format!("releases.{CHANNEL}.json")),
                    serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap(),
                )
                .unwrap();
                let loc = create_test_locator(temp.path());
                let mgr = UpdateManager::new(
                    SignedFeed::new(FeedStore::Dir(feed_dir), temp.path().to_path_buf()),
                    Some(velopack::UpdateOptions {
                        ExplicitChannel: Some(CHANNEL.to_owned()),
                        MaximumDeltasBeforeFallback: -1,
                        ..Default::default()
                    }),
                    Some(loc),
                )
                .unwrap();
                assert!(matches!(
                    mgr.check_for_updates().unwrap(),
                    velopack::UpdateCheck::UpdateAvailable(_)
                ));
                let st = auth::read_state(temp.path(), &keys.pq_pin1)
                    .unwrap()
                    .unwrap();
                assert_eq!(st.root_generation, 2);
                assert_eq!(st.root_kid, auth::hex(&keys.pq_root2.kid));
                // Cached trust reload verifies full transition chain from pin1.
                let cached =
                    auth::load_verified_cached_trust(temp.path(), &keys.pq_pin1, BASE_NOW).unwrap();
                assert_eq!(cached.root.generation, 2);
            });

            // Skipped gen-1 -> gen-3 transition refused.
            let skip_t13 = sign_transition(
                &keys.pq_root1,
                &keys.pq_root3,
                &Transition {
                    from_generation: 1,
                    to_generation: 3,
                    from_kid: keys.pq_root1.kid,
                    to_kid: keys.pq_root3.kid,
                    to_public_key: keys.pq_root3.public_key.clone(),
                    issued: BASE_NOW - 200,
                },
            )
            .unwrap();
            let bad_skip_bundle = make_policy_bundle(
                &keys.pq_root3,
                3,
                2,
                &[&keys.pq_leaf2],
                &[],
                vec![skip_t13],
                BASE_NOW - 50,
                30 * DAY,
            );
            // Single-signed transition refused.
            let t12_payload = Transition {
                from_generation: 1,
                to_generation: 2,
                from_kid: keys.pq_root1.kid,
                to_kid: keys.pq_root2.kid,
                to_public_key: keys.pq_root2.public_key.clone(),
                issued: BASE_NOW - 200,
            }
            .to_payload();
            let single_sig = auth::cbor::encode(&auth::cbor::Value::Array(vec![
                auth::cbor::decode(&sign1(&keys.pq_root1, TYP_TRANSITION, &t12_payload).unwrap())
                    .unwrap(),
            ]));
            let bad_single_bundle = make_policy_bundle(
                &keys.pq_root2,
                2,
                2,
                &[&keys.pq_leaf2],
                &[],
                vec![single_sig],
                BASE_NOW - 50,
                30 * DAY,
            );
            for bad_bundle in [bad_skip_bundle, bad_single_bundle] {
                let t = tempfile::tempdir().unwrap();
                with_test_env(t.path(), || {
                    let feed_dir = t.path().join("feed");
                    std::fs::create_dir_all(&feed_dir).unwrap();
                    write_dir_pq(&feed_dir, &bad_bundle, &offer_g2);
                    std::fs::write(
                        feed_dir.join(format!("releases.{CHANNEL}.json")),
                        serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap(),
                    )
                    .unwrap();
                    let loc = create_test_locator(t.path());
                    let mgr = UpdateManager::new(
                        SignedFeed::new(FeedStore::Dir(feed_dir), t.path().to_path_buf()),
                        Some(velopack::UpdateOptions {
                            ExplicitChannel: Some(CHANNEL.to_owned()),
                            MaximumDeltasBeforeFallback: -1,
                            ..Default::default()
                        }),
                        Some(loc),
                    )
                    .unwrap();
                    assert!(mgr.check_for_updates().is_err());
                    assert!(auth::read_state(t.path(), &keys.pq_pin1).unwrap().is_none());
                });
            }
        }

        #[test]
        fn pq_helper_sha256_pre_spawn_and_d2_fail_closed() {
            let keys = get_test_keys();
            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let loc = create_test_locator(temp.path());
                let good_pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                let name = canon_name("2.0.28");
                let asset = make_asset("2.0.28", &good_pkg);
                let trust = default_trust_bundle(keys);
                let offer = make_default_offer(keys, 1, "2.0.28", &good_pkg);
                commit_pq_state(
                    temp.path(),
                    &keys.pq_pin1,
                    BASE_NOW,
                    &trust,
                    &offer,
                    Some(&name),
                );
                std::fs::write(loc.PackagesDir.join(&name), &good_pkg).unwrap();
                std::fs::write(
                    loc.PackagesDir.join(format!("{name}.minisig")),
                    sign_package(&keys.primary_sec, &name, &good_pkg),
                )
                .unwrap();

                let mgr = UpdateManager::new(
                    SignedFeed::new(
                        FeedStore::Dir(temp.path().to_path_buf()),
                        temp.path().to_path_buf(),
                    ),
                    None,
                    Some(loc.clone()),
                )
                .unwrap();
                let original_helper = std::fs::read(&loc.UpdateExePath).unwrap();
                let argv_file = loc.UpdateExePath.with_extension("argv");

                // 1. 1-byte tampered Update.exe refuses pre-spawn with 0 spawned children.
                let mut flipped_helper = original_helper.clone();
                flipped_helper[0] ^= 0x01;
                std::fs::write(&loc.UpdateExePath, &flipped_helper).unwrap();
                assert!(
                    spawn_verified_helper(
                        &mgr,
                        &loc.PackagesDir,
                        &loc.UpdateExePath,
                        temp.path(),
                        &asset
                    )
                    .is_err()
                );
                assert!(!argv_file.exists());

                // 2. Missing Update.exe refuses pre-spawn.
                std::fs::remove_file(&loc.UpdateExePath).unwrap();
                assert!(
                    spawn_verified_helper(
                        &mgr,
                        &loc.PackagesDir,
                        &loc.UpdateExePath,
                        temp.path(),
                        &asset
                    )
                    .is_err()
                );
                assert!(!argv_file.exists());

                // 3. Symlink Update.exe refuses pre-spawn (Unix).
                #[cfg(unix)]
                {
                    let real_helper = temp.path().join("real-helper");
                    std::fs::write(&real_helper, &original_helper).unwrap();
                    std::os::unix::fs::symlink(&real_helper, &loc.UpdateExePath).unwrap();
                    assert!(
                        spawn_verified_helper(
                            &mgr,
                            &loc.PackagesDir,
                            &loc.UpdateExePath,
                            temp.path(),
                            &asset
                        )
                        .is_err()
                    );
                    assert!(!argv_file.exists());
                    std::fs::remove_file(&loc.UpdateExePath).unwrap();
                }

                // 4. D2: 0 Squirrel.exe (only EvilSquirrel.exe), 2 Squirrel.exe, and corrupt zip
                //    all fail extract_helper_to_path WITHOUT truncating existing helper,
                //    AND fail download admission.
                std::fs::write(&loc.UpdateExePath, &original_helper).unwrap();
                let nuspec = valid_nuspec_xml("2.0.29");
                let bad_zips = [
                    make_zip_with_entries(&[
                        ("SolstoneJournal.nuspec", nuspec.as_bytes()),
                        ("lib/net45/EvilSquirrel.exe", b"evil"),
                    ]),
                    make_zip_with_entries(&[
                        ("SolstoneJournal.nuspec", nuspec.as_bytes()),
                        ("Squirrel.exe", b"one"),
                        ("lib/net45/Squirrel.exe", b"two"),
                    ]),
                    b"not-a-zip-archive".to_vec(),
                ];
                let feed_dir = temp.path().join("bad-helper-feed");
                std::fs::create_dir_all(&feed_dir).unwrap();
                let name29 = canon_name("2.0.29");
                for (i, bad_zip) in bad_zips.iter().enumerate() {
                    let bad_path = temp.path().join(format!("bad-{i}.nupkg"));
                    std::fs::write(&bad_path, bad_zip).unwrap();
                    assert!(extract_helper_to_path(&loc.UpdateExePath, &bad_path).is_err());
                    assert_eq!(
                        std::fs::read(&loc.UpdateExePath).unwrap(),
                        original_helper,
                        "existing helper must not be truncated on failure"
                    );
                    let seq = 2 + i as u64;
                    let bad_offer = make_default_offer(keys, seq, "2.0.29", bad_zip);
                    commit_pq_state(
                        temp.path(),
                        &keys.pq_pin1,
                        BASE_NOW,
                        &trust,
                        &bad_offer,
                        None,
                    );
                    std::fs::write(feed_dir.join(&name29), bad_zip).unwrap();
                    std::fs::write(
                        feed_dir.join(format!("{name29}.minisig")),
                        sign_package(&keys.primary_sec, &name29, bad_zip),
                    )
                    .unwrap();
                    let bad_asset = make_asset("2.0.29", bad_zip);
                    let sf = SignedFeed::new(
                        FeedStore::Dir(feed_dir.clone()),
                        temp.path().to_path_buf(),
                    );
                    let dest = temp.path().join(format!("bad-dl-{i}.partial"));
                    assert!(sf.download_release_entry(&bad_asset, &dest, None).is_err());
                }

                // 5. Restored matching Update.exe spawns helper cleanly.
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mut p = std::fs::metadata(&loc.UpdateExePath).unwrap().permissions();
                    p.set_mode(0o755);
                    std::fs::set_permissions(&loc.UpdateExePath, p).unwrap();
                }
                spawn_verified_helper(
                    &mgr,
                    &loc.PackagesDir,
                    &loc.UpdateExePath,
                    temp.path(),
                    &asset,
                )
                .unwrap();
                let deadline = Instant::now() + Duration::from_secs(5);
                while !argv_file.exists() && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(20));
                }
                assert!(argv_file.exists());
            });
        }

        #[test]
        fn pq_pre_bridge_cache_equal_version_retention_and_offline_expiry_zero_get_renewal() {
            let keys = get_test_keys();
            let id = compiled_identity();

            // (a) Pre-bridge staged cache: > running retired; == running & < running preserved (D5).
            let t_pre = tempfile::tempdir().unwrap();
            with_test_env(t_pre.path(), || {
                let loc = make_locator_with_version(t_pre.path(), "2.0.100");
                for (ver, should_delete) in
                    [("2.0.100", false), ("2.0.99", false), ("2.0.101", true)]
                {
                    let name = canon_name(ver);
                    let pkg = make_valid_nupkg("SolstoneJournal", ver, "bin/journal-app.exe");
                    let sig = sign_package(&keys.primary_sec, &name, &pkg);
                    let p_path = loc.PackagesDir.join(&name);
                    let s_path = loc.PackagesDir.join(format!("{name}.minisig"));
                    std::fs::write(&p_path, &pkg).unwrap();
                    std::fs::write(&s_path, &sig).unwrap();
                    write_pending_record(&PendingRecord { file: name }).unwrap();
                    let outcome = apply_on_start_test(
                        true,
                        LaunchKind::Plain,
                        &loc.PackagesDir,
                        "2.0.100",
                        ApplyHooks {
                            stop_journal: Box::new(|| panic!("must not apply without PQ offer")),
                            resume_journal: Box::new(|| Ok(())),
                            spawn_helper: Box::new(|_, _| panic!("must not spawn")),
                            exit_process: Box::new(|_| panic!("must not exit")),
                        },
                    );
                    assert_eq!(outcome, StartApply::NotCandidate);
                    assert!(read_pending_record().is_none());
                    assert_eq!(p_path.exists(), !should_delete, "ver={ver}");
                    assert_eq!(s_path.exists(), !should_delete, "ver={ver}");
                }
            });

            // (b) Expired staged offer across offline restart -> DeferredExpired retains files,
            //     then online renewed offer restores Ready with 0 .nupkg GETs for BOTH
            //     auto_download = false and auto_download = true.
            for auto_dl in [false, true] {
                let temp = tempfile::tempdir().unwrap();
                let clock = Arc::new(std::sync::atomic::AtomicU64::new(BASE_NOW));
                with_test_env_clock(temp.path(), clock.clone(), || {
                    let loc = create_test_locator(temp.path());
                    let pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
                    let name = canon_name("2.0.28");
                    let sig = sign_package(&keys.primary_sec, &name, &pkg);
                    let asset = make_asset("2.0.28", &pkg);
                    let fj = serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap();

                    let trust1 = make_policy_bundle(
                        &keys.pq_root1,
                        1,
                        1,
                        &[&keys.pq_leaf1],
                        &[],
                        vec![],
                        BASE_NOW - 100,
                        40 * DAY,
                    );
                    let offer1 = make_offer_for_identity(
                        &keys.pq_leaf1,
                        id,
                        1,
                        1,
                        "2.0.28",
                        &pkg,
                        BASE_NOW - 60,
                        5 * DAY,
                    );
                    let t_renew = BASE_NOW + 6 * DAY;
                    let offer2 = make_offer_for_identity(
                        &keys.pq_leaf1,
                        id,
                        1,
                        2,
                        "2.0.28",
                        &pkg,
                        t_renew - 60,
                        10 * DAY,
                    );

                    // Seed staged 2.0.28 at BASE_NOW.
                    commit_pq_state(
                        temp.path(),
                        &keys.pq_pin1,
                        BASE_NOW,
                        &trust1,
                        &offer1,
                        Some(&name),
                    );
                    std::fs::write(loc.PackagesDir.join(&name), &pkg).unwrap();
                    std::fs::write(loc.PackagesDir.join(format!("{name}.minisig")), &sig).unwrap();
                    write_pending_record(&PendingRecord { file: name.clone() }).unwrap();

                    // Advance past offer1 expiry (offline).
                    clock.store(t_renew, std::sync::atomic::Ordering::SeqCst);
                    let outcome = apply_on_start_test(
                        true,
                        LaunchKind::Plain,
                        &loc.PackagesDir,
                        "1.0.0",
                        ApplyHooks {
                            stop_journal: Box::new(|| panic!("expired must not apply")),
                            resume_journal: Box::new(|| Ok(())),
                            spawn_helper: Box::new(|_, _| panic!("expired must not spawn")),
                            exit_process: Box::new(|_| panic!("expired must not exit")),
                        },
                    );
                    assert_eq!(outcome, StartApply::NotCandidate);
                    assert!(loc.PackagesDir.join(&name).exists());
                    assert!(loc.PackagesDir.join(format!("{name}.minisig")).exists());
                    assert!(
                        auth::read_staged_offer(temp.path(), &name)
                            .unwrap()
                            .is_some()
                    );
                    assert!(read_pending_record().is_some());

                    let offer_path = auth::offer_origin_path_for(id.product, LANE_RELEASE);
                    let feed_rel = format!("/feed/releases.{CHANNEL}.json");
                    let nupkg_gets = Arc::new(std::sync::atomic::AtomicUsize::new(0));
                    let nupkg_gets_c = nupkg_gets.clone();
                    let t1_s = trust1.clone();
                    let o2_s = offer2.clone();
                    let srv = MockHttpServer::start("feed", move |path, _| {
                        if path == auth::TRUST_BUNDLE_PATH {
                            (200, vec![], t1_s.clone())
                        } else if path == offer_path {
                            (200, vec![], o2_s.clone())
                        } else if path == feed_rel {
                            (200, vec![], fj.clone())
                        } else {
                            nupkg_gets_c.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                            (500, vec![], b"unexpected package fetch".to_vec())
                        }
                    });

                    // Offline restart under DeferredExpired: not Ready, files retained!
                    let updater =
                        Updater::new_with_locator(Some(&srv.base_url), loc.clone(), |_| {});
                    assert_eq!(updater.view()["phase"], "idle");
                    assert!(updater.view()["downloaded_version"].is_null());
                    assert!(loc.PackagesDir.join(&name).exists());
                    assert!(
                        auth::read_staged_offer(temp.path(), &name)
                            .unwrap()
                            .is_some()
                    );
                    assert!(read_pending_record().is_some());

                    updater.set_prefs(true, auto_dl, CheckInterval::Day);
                    updater.set_probe(Arc::new(|| ConnectionReport {
                        known: true,
                        unrestricted: true,
                        roaming: false,
                        over_data_limit: false,
                        background_restricted: false,
                    }));

                    // Online check with renewed offer restores Ready with ZERO .nupkg/.minisig GETs!
                    updater.check();
                    assert_eq!(
                        updater.view()["phase"],
                        "ready",
                        "auto_download={auto_dl} must restore Ready"
                    );
                    assert_eq!(updater.view()["downloaded_version"], "2.0.28");
                    assert_eq!(nupkg_gets.load(std::sync::atomic::Ordering::SeqCst), 0);
                    assert_eq!(
                        auth::read_staged_offer(temp.path(), &name).unwrap(),
                        Some(offer2)
                    );

                    // Also verify policy-expired (with valid non-revoked leaf) retains files as DeferredExpired.
                    clock.store(BASE_NOW + 45 * DAY, std::sync::atomic::Ordering::SeqCst);
                    let restarted_pol_exp = Updater::new_with_locator(None, loc.clone(), |_| {});
                    assert_eq!(restarted_pol_exp.view()["phase"], "idle");
                    assert!(restarted_pol_exp.view()["downloaded_version"].is_null());
                    assert!(loc.PackagesDir.join(&name).exists());
                    assert!(
                        auth::read_staged_offer(temp.path(), &name)
                            .unwrap()
                            .is_some()
                    );
                    assert!(read_pending_record().is_some());
                });
            }
        }

        #[test]
        fn pq_bare_http_covenant_and_background_thread_state_dir() {
            let keys = get_test_keys();
            let id = compiled_identity();
            let pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let name = canon_name("2.0.28");
            let sig = sign_package(&keys.primary_sec, &name, &pkg);
            let full = make_asset("2.0.28", &pkg);
            let older = VelopackAsset {
                Version: "2.0.27".into(),
                FileName: canon_name("2.0.27"),
                ..full.clone()
            };
            let delta = VelopackAsset {
                Type: "Delta".into(),
                FileName: "SolstoneJournal-2.0.28-delta.nupkg".into(),
                ..full.clone()
            };
            let fj =
                serde_json::to_vec(&serde_json::json!({"Assets": [older, delta, full]})).unwrap();
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 1, "2.0.28", &pkg);
            let offer_path = auth::offer_origin_path_for(id.product, LANE_RELEASE);
            let feed_rel = format!("/solstone-journal/release/windows/releases.{CHANNEL}.json");
            let pkg_rel = format!("/solstone-journal/release/windows/{name}");
            let sig_rel = format!("/solstone-journal/release/windows/{name}.minisig");

            let offer_path_s = offer_path.clone();
            let feed_rel_s = feed_rel.clone();
            let pkg_rel_s = pkg_rel.clone();
            let sig_rel_s = sig_rel.clone();
            let srv = MockHttpServer::start("solstone-journal/release/windows", move |path, _| {
                if path == auth::TRUST_BUNDLE_PATH {
                    (200, vec![], trust.clone())
                } else if path == offer_path_s {
                    (200, vec![], offer.clone())
                } else if path == feed_rel_s {
                    (200, vec![], fj.clone())
                } else if path == sig_rel_s {
                    (200, vec![], sig.clone())
                } else if path == pkg_rel_s {
                    (200, vec![], pkg.clone())
                } else {
                    (404, vec![], vec![])
                }
            });

            let temp = tempfile::tempdir().unwrap();
            // Construct SignedFeed + UpdateManager inside with_test_env, then execute
            // on a fresh thread where TEST_STATE_DIR thread-local is NOT set.
            let mgr = with_test_env(temp.path(), || {
                let loc = create_test_locator(temp.path());
                let sf = SignedFeed::new(
                    FeedStore::Http(FirstPartyFeed {
                        base: srv.base_url.clone(),
                    }),
                    temp.path().to_path_buf(),
                );
                UpdateManager::new(
                    sf,
                    Some(velopack::UpdateOptions {
                        ExplicitChannel: Some(CHANNEL.to_owned()),
                        MaximumDeltasBeforeFallback: -1,
                        ..Default::default()
                    }),
                    Some(loc),
                )
                .unwrap()
            });

            std::thread::spawn(move || {
                let velopack::UpdateCheck::UpdateAvailable(info) =
                    mgr.check_for_updates().expect("check on worker thread")
                else {
                    panic!("expected UpdateAvailable");
                };
                assert!(info.BaseRelease.is_none());
                assert!(info.DeltasToTarget.is_empty());
                mgr.download_updates(&info, None)
                    .expect("download on worker thread");
            })
            .join()
            .unwrap();

            // State persisted to the captured temp dir (not default LOCALAPPDATA/temp).
            assert_eq!(
                auth::read_state(temp.path(), &keys.pq_pin1)
                    .unwrap()
                    .unwrap()
                    .policy_generation,
                1
            );

            let reqs = srv.recorded.lock().unwrap();
            let paths: Vec<String> = reqs
                .iter()
                .map(|r| {
                    r.request_line
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or("")
                        .to_owned()
                })
                .collect();
            assert_eq!(
                paths,
                vec![
                    auth::TRUST_BUNDLE_PATH.to_owned(),
                    offer_path,
                    feed_rel,
                    sig_rel,
                    pkg_rel,
                ]
            );
            for r in reqs.iter() {
                assert!(
                    !r.request_line.contains('?'),
                    "query string forbidden: {}",
                    r.request_line
                );
                assert!(
                    !r.request_line.contains("delta"),
                    "delta fetch forbidden: {}",
                    r.request_line
                );
                for (k, _) in &r.headers {
                    let lower = k.to_ascii_lowercase();
                    assert!(
                        !matches!(
                            lower.as_str(),
                            "cookie"
                                | "authorization"
                                | "x-client-id"
                                | "x-install-id"
                                | "x-device-id"
                                | "x-staging-id"
                        ),
                        "forbidden tracking header {k:?}"
                    );
                }
            }
        }

        #[test]
        fn pq_mid_download_revocation_aborts_before_promotion() {
            let keys = get_test_keys();
            let id = compiled_identity();
            let pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let name = canon_name("2.0.28");
            let sig = sign_package(&keys.primary_sec, &name, &pkg);
            let asset = make_asset("2.0.28", &pkg);
            let fj = serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap();
            let trust1 = default_trust_bundle(keys);
            let trust2_revoking = make_policy_bundle(
                &keys.pq_root1,
                1,
                2,
                &[&keys.pq_leaf2],
                &[keys.pq_leaf1.kid],
                vec![],
                BASE_NOW - 30,
                30 * DAY,
            );
            let offer1 = make_default_offer(keys, 1, "2.0.28", &pkg);

            let temp = tempfile::tempdir().unwrap();
            with_test_env(temp.path(), || {
                let loc = create_test_locator(temp.path());
                let state_dir_c = temp.path().to_path_buf();
                let pin_c = keys.pq_pin1.clone();
                let offer_path = auth::offer_origin_path_for(id.product, LANE_RELEASE);
                let feed_rel = format!("/feed/releases.{CHANNEL}.json");
                let pkg_rel = format!("/feed/{name}");
                let sig_rel = format!("/feed/{name}.minisig");
                let srv = MockHttpServer::start("feed", move |path, _| {
                    if path == auth::TRUST_BUNDLE_PATH {
                        (200, vec![], trust1.clone())
                    } else if path == offer_path {
                        (200, vec![], offer1.clone())
                    } else if path == feed_rel {
                        (200, vec![], fj.clone())
                    } else if path == sig_rel {
                        (200, vec![], sig.clone())
                    } else if path == pkg_rel {
                        // Simulate a concurrent check committing a revoking gen-2 policy
                        // while the .nupkg is streaming.
                        let (vr, vp, vpb) = auth::verify_bundle_with_policy_bytes(
                            &trust2_revoking,
                            &pin_c,
                            BASE_NOW,
                        )
                        .unwrap();
                        auth::commit_verified_trust(
                            &state_dir_c,
                            &pin_c,
                            &trust2_revoking,
                            &vr,
                            &vp,
                            &vpb,
                        )
                        .unwrap();
                        (200, vec![], pkg.clone())
                    } else {
                        (404, vec![], vec![])
                    }
                });

                let updater = Updater::new_with_locator(Some(&srv.base_url), loc.clone(), |_| {});
                updater.set_prefs(true, false, CheckInterval::Day);
                updater.check();
                assert_eq!(updater.view()["phase"], "available");
                updater.download();
                assert_eq!(updater.view()["phase"], "failed");
                assert_eq!(updater.view()["failure"], "download");
                assert!(updater.view()["downloaded_version"].is_null());
                assert!(!loc.PackagesDir.join(&name).exists());
                assert!(
                    auth::read_staged_offer(temp.path(), &name)
                        .unwrap()
                        .is_none()
                );
                assert!(read_pending_record().is_none());
            });
        }

        fn make_large_valid_nupkg(version: &str, stored_bytes: usize) -> Vec<u8> {
            let base = make_valid_nupkg("SolstoneJournal", version, "bin/journal-app.exe");
            let mut archive = ZipWriter::new_append(Cursor::new(base)).unwrap();
            archive
                .start_file(
                    "lib/net45/transfer-fixture.bin",
                    SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
                )
                .unwrap();
            archive.write_all(&vec![0x4B_u8; stored_bytes]).unwrap();
            archive.finish().unwrap().into_inner()
        }

        fn make_missing_helper_nupkg(version: &str) -> Vec<u8> {
            let id = compiled_identity();
            let nuspec = format!(
                r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
<metadata>
  <id>SolstoneJournal</id>
  <version>{version}</version>
  <channel>{}</channel>
  <os>win</os>
  <rid>{}</rid>
  <machineArchitecture>{}</machineArchitecture>
  <mainExe>bin/journal-app.exe</mainExe>
</metadata>
</package>"#,
                id.channel, id.rid, id.machine_architecture
            );
            let mut buf = Vec::new();
            let mut zip = ZipWriter::new(Cursor::new(&mut buf));
            zip.start_file("SolstoneJournal.nuspec", SimpleFileOptions::default())
                .unwrap();
            zip.write_all(nuspec.as_bytes()).unwrap();
            zip.finish().unwrap();
            buf
        }

        struct PriorPendingSnapshot {
            state_dir: PathBuf,
            pkg_name: String,
            pkg_path: PathBuf,
            pkg_bytes: Vec<u8>,
            sig_path: PathBuf,
            sig_bytes: Vec<u8>,
            offer_bytes: Vec<u8>,
            helper_path: PathBuf,
            helper_bytes: Vec<u8>,
        }

        impl PriorPendingSnapshot {
            fn seed(
                state_dir: &Path,
                locator: &velopack::locator::VelopackLocatorConfig,
                keys: &TestKeys,
            ) -> Self {
                let pkg_name = canon_name("2.0.27");
                let pkg_bytes =
                    make_valid_nupkg("SolstoneJournal", "2.0.27", "bin/journal-app.exe");
                let sig_bytes = sign_package(&keys.primary_sec, &pkg_name, &pkg_bytes);
                let trust_bytes = default_trust_bundle(keys);
                let offer_bytes = make_default_offer(keys, 1, "2.0.27", &pkg_bytes);
                let pkg_path = locator.PackagesDir.join(&pkg_name);
                let sig_path = locator.PackagesDir.join(format!("{pkg_name}.minisig"));
                std::fs::write(&pkg_path, &pkg_bytes).unwrap();
                std::fs::write(&sig_path, &sig_bytes).unwrap();
                commit_pq_state(
                    state_dir,
                    &keys.pq_pin1,
                    BASE_NOW,
                    &trust_bytes,
                    &offer_bytes,
                    Some(&pkg_name),
                );
                write_pending_record(&PendingRecord {
                    file: pkg_name.clone(),
                })
                .unwrap();
                let helper_bytes = std::fs::read(&locator.UpdateExePath).unwrap();
                Self {
                    state_dir: state_dir.to_path_buf(),
                    pkg_name,
                    pkg_path,
                    pkg_bytes,
                    sig_path,
                    sig_bytes,
                    offer_bytes,
                    helper_path: locator.UpdateExePath.clone(),
                    helper_bytes,
                }
            }

            fn assert_unchanged(&self) {
                assert_eq!(std::fs::read(&self.pkg_path).unwrap(), self.pkg_bytes);
                assert_eq!(std::fs::read(&self.sig_path).unwrap(), self.sig_bytes);
                assert_eq!(
                    auth::read_staged_offer(&self.state_dir, &self.pkg_name)
                        .unwrap()
                        .as_deref(),
                    Some(self.offer_bytes.as_slice())
                );
                assert_eq!(
                    read_pending_record().map(|r| r.file),
                    Some(self.pkg_name.clone())
                );
                assert_eq!(std::fs::read(&self.helper_path).unwrap(), self.helper_bytes);
            }
        }

        struct RawStreamServer {
            base_url: String,
            sent_bytes: Arc<std::sync::atomic::AtomicUsize>,
            stop: Arc<std::sync::atomic::AtomicBool>,
            handle: Option<std::thread::JoinHandle<()>>,
        }

        impl RawStreamServer {
            fn start(sig: Vec<u8>, pkg_mode: &'static str, pkg_bytes: Vec<u8>) -> Self {
                let listener = TcpListener::bind("127.0.0.1:0").unwrap();
                let addr = listener.local_addr().unwrap();
                listener.set_nonblocking(true).unwrap();
                let sent_bytes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let sent_c = sent_bytes.clone();
                let stop_c = stop.clone();
                let handle = std::thread::spawn(move || {
                    let deadline = Instant::now() + Duration::from_secs(30);
                    let mut served = 0usize;
                    while served < 2
                        && !stop_c.load(std::sync::atomic::Ordering::SeqCst)
                        && Instant::now() < deadline
                    {
                        let Ok((mut stream, _)) = listener.accept() else {
                            std::thread::sleep(Duration::from_millis(5));
                            continue;
                        };
                        served += 1;
                        stream.set_nonblocking(false).unwrap();
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                        let mut req = [0u8; 4096];
                        let n = stream.read(&mut req).unwrap_or(0);
                        let line = String::from_utf8_lossy(&req[..n]);
                        if line.contains(".minisig") {
                            let _ = write!(
                                stream,
                                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                sig.len()
                            );
                            let _ = stream.write_all(&sig);
                        } else if pkg_mode == "short" {
                            let cut = pkg_bytes.len() / 2;
                            let _ =
                                stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
                            let _ = stream.write_all(&pkg_bytes[..cut]);
                            sent_c.store(cut, std::sync::atomic::Ordering::SeqCst);
                        } else if pkg_mode == "overlong" {
                            let _ =
                                stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
                            let chunk = vec![0x42_u8; 64 * 1024];
                            let max_stream = 8 * 1024 * 1024;
                            let mut written = 0usize;
                            while written < max_stream
                                && !stop_c.load(std::sync::atomic::Ordering::SeqCst)
                            {
                                match stream.write(&chunk) {
                                    Ok(0) | Err(_) => break,
                                    Ok(k) => {
                                        written += k;
                                        sent_c.store(written, std::sync::atomic::Ordering::SeqCst);
                                        std::thread::sleep(Duration::from_millis(2));
                                    }
                                }
                            }
                        }
                    }
                });
                Self {
                    base_url: format!("http://{addr}"),
                    sent_bytes,
                    stop,
                    handle: Some(handle),
                }
            }

            fn finish(mut self) -> usize {
                self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
                if let Some(h) = self.handle.take() {
                    h.join().unwrap();
                }
                self.sent_bytes.load(std::sync::atomic::Ordering::SeqCst)
            }
        }

        impl Drop for RawStreamServer {
            fn drop(&mut self) {
                self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
                if let Some(h) = self.handle.take() {
                    let _ = h.join();
                }
            }
        }

        #[test]
        fn http_package_transfer_refuses_redirects_and_oversized_sidecar() {
            let keys = get_test_keys();
            let name = canon_name("2.0.28");
            let pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "bin/journal-app.exe");
            let sig = sign_package(&keys.primary_sec, &name, &pkg);
            let asset = make_asset("2.0.28", &pkg);
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 1, "2.0.28", &pkg);
            let sig_rel = format!("/feed/{name}.minisig");
            let pkg_rel = format!("/feed/{name}");

            for mode in ["redirect-sidecar", "redirect-package", "oversized-sidecar"] {
                let temp = tempfile::tempdir().unwrap();
                with_test_env(temp.path(), || {
                    commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);
                    let sig_c = sig.clone();
                    let pkg_c = pkg.clone();
                    let sig_rel_c = sig_rel.clone();
                    let pkg_rel_c = pkg_rel.clone();
                    let srv = MockHttpServer::start("feed", move |path, _| {
                        if path == sig_rel_c {
                            match mode {
                                "redirect-sidecar" => {
                                    (302, vec![("Location".into(), "/redirected".into())], vec![])
                                }
                                "oversized-sidecar" => (200, vec![], vec![b'A'; 5000]),
                                _ => (200, vec![], sig_c.clone()),
                            }
                        } else if path == pkg_rel_c {
                            if mode == "redirect-package" {
                                (302, vec![("Location".into(), "/redirected".into())], vec![])
                            } else {
                                (200, vec![], pkg_c.clone())
                            }
                        } else {
                            (404, vec![], vec![])
                        }
                    });

                    let feed = SignedFeed::new(
                        FeedStore::Http(FirstPartyFeed {
                            base: srv.base_url.clone(),
                        }),
                        temp.path().to_path_buf(),
                    );
                    let dest = temp.path().join(&name).with_extension("partial");
                    let err = feed
                        .download_release_entry(&asset, &dest, None)
                        .unwrap_err()
                        .to_string();
                    match mode {
                        "oversized-sidecar" => {
                            assert!(err.contains("sidecar exceeds size limit"), "got: {err}");
                        }
                        "redirect-sidecar" | "redirect-package" => {
                            assert!(
                                err.contains("302"),
                                "expected HTTP 302 refusal in mode {mode}, got: {err}"
                            );
                        }
                        _ => unreachable!(),
                    }
                    assert!(!dest.exists());
                    assert!(!temp.path().join(format!("{name}.minisig")).exists());
                    assert!(!temp.path().join(format!("{name}.minisig.partial")).exists());

                    let reqs = srv.requests();
                    assert!(
                        reqs.iter().any(|r| r.contains(&format!(" {sig_rel} "))),
                        "expected sidecar request in mode {mode}: {reqs:?}"
                    );
                    assert!(
                        !reqs.iter().any(|r| r.contains("/redirected")),
                        "must never follow redirect in mode {mode}: {reqs:?}"
                    );
                    if mode == "redirect-package" {
                        assert!(
                            reqs.iter().any(|r| r.contains(&format!(" {pkg_rel} "))),
                            "expected package request in mode {mode}: {reqs:?}"
                        );
                    } else {
                        assert!(
                            !reqs.iter().any(|r| r.contains(&format!(" {pkg_rel} "))),
                            "must not fetch package after sidecar refusal in mode {mode}: {reqs:?}"
                        );
                    }
                });
            }
        }

        #[test]
        fn signed_feed_download_release_entry_both_sources_cover_success_damage_and_collisions() {
            let keys = get_test_keys();
            let name = canon_name("2.0.28");
            let pkg = make_large_valid_nupkg("2.0.28", 128 * 1024);
            let sig = sign_package(&keys.primary_sec, &name, &pkg);
            let asset = make_asset("2.0.28", &pkg);
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 2, "2.0.28", &pkg);

            for is_http in [true, false] {
                let expected_past = if is_http { "downloaded" } else { "copied" };

                // 1. Success path for both Http and Dir.
                {
                    let temp = tempfile::tempdir().unwrap();
                    with_test_env(temp.path(), || {
                        commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);
                        let (store, _srv_guard) = if is_http {
                            let sig_c = sig.clone();
                            let pkg_c = pkg.clone();
                            let sig_rel = format!("/feed/{name}.minisig");
                            let pkg_rel = format!("/feed/{name}");
                            let srv = MockHttpServer::start("feed", move |path, _| {
                                if path == sig_rel {
                                    (200, vec![], sig_c.clone())
                                } else if path == pkg_rel {
                                    (200, vec![], pkg_c.clone())
                                } else {
                                    (404, vec![], vec![])
                                }
                            });
                            (
                                FeedStore::Http(FirstPartyFeed {
                                    base: srv.base_url.clone(),
                                }),
                                Some(srv),
                            )
                        } else {
                            let feed_dir = temp.path().join("feed");
                            std::fs::create_dir_all(&feed_dir).unwrap();
                            std::fs::write(feed_dir.join(&name), &pkg).unwrap();
                            std::fs::write(feed_dir.join(format!("{name}.minisig")), &sig).unwrap();
                            (FeedStore::Dir(feed_dir), None)
                        };

                        let feed = SignedFeed::new(store, temp.path().to_path_buf());
                        let dest_dir = temp.path().join("dest");
                        std::fs::create_dir_all(&dest_dir).unwrap();
                        let dest = dest_dir.join(&name).with_extension("partial");
                        let (tx, rx) = std::sync::mpsc::channel();
                        feed.download_release_entry(&asset, &dest, Some(tx))
                            .unwrap();
                        let percents: Vec<i16> = rx.iter().collect();
                        assert!(percents.iter().any(|&p| p > 0 && p < 100));
                        assert_eq!(percents.last().copied(), Some(100));
                        assert_eq!(std::fs::read(&dest).unwrap(), pkg);
                        assert_eq!(
                            std::fs::read(dest_dir.join(format!("{name}.minisig"))).unwrap(),
                            sig
                        );
                        assert!(!dest_dir.join(format!("{name}.minisig.partial")).exists());
                        assert_eq!(
                            auth::read_staged_offer(temp.path(), &name)
                                .unwrap()
                                .as_deref(),
                            Some(offer.as_slice())
                        );
                    });
                }

                // 2. Size/stream failures (Http short/overlong stream; Dir static short/overlong).
                for size_mode in ["short", "overlong"] {
                    let temp = tempfile::tempdir().unwrap();
                    with_test_env(temp.path(), || {
                        let locator = create_test_locator(temp.path());
                        let prior = PriorPendingSnapshot::seed(temp.path(), &locator, keys);
                        commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);
                        let dest = locator.PackagesDir.join(&name).with_extension("partial");

                        if is_http {
                            let srv = RawStreamServer::start(sig.clone(), size_mode, pkg.clone());
                            let feed = SignedFeed::new(
                                FeedStore::Http(FirstPartyFeed {
                                    base: srv.base_url.clone(),
                                }),
                                temp.path().to_path_buf(),
                            );
                            let err = feed
                                .download_release_entry(&asset, &dest, None)
                                .unwrap_err()
                                .to_string();
                            let sent = srv.finish();
                            if size_mode == "short" {
                                assert!(err.contains("download size mismatch"), "got: {err}");
                                assert_eq!(sent, pkg.len() / 2);
                            } else {
                                assert!(err.contains("download size exceeded"), "got: {err}");
                                assert!(
                                    sent > pkg.len() && sent < 8 * 1024 * 1024,
                                    "expected overlong HTTP stream to cross declared size and abort early, sent={sent}"
                                );
                            }
                        } else {
                            let feed_dir = temp.path().join("feed");
                            std::fs::create_dir_all(&feed_dir).unwrap();
                            let mutated = if size_mode == "short" {
                                pkg[..pkg.len() - 13].to_vec()
                            } else {
                                let mut v = pkg.clone();
                                v.extend_from_slice(&[0xEE; 128]);
                                v
                            };
                            std::fs::write(feed_dir.join(&name), &mutated).unwrap();
                            std::fs::write(feed_dir.join(format!("{name}.minisig")), &sig).unwrap();
                            let feed = SignedFeed::new(
                                FeedStore::Dir(feed_dir),
                                temp.path().to_path_buf(),
                            );
                            let err = feed
                                .download_release_entry(&asset, &dest, None)
                                .unwrap_err()
                                .to_string();
                            assert!(err.contains("source package size mismatch"), "got: {err}");
                        }

                        assert!(!dest.exists());
                        assert!(!locator.PackagesDir.join(format!("{name}.minisig")).exists());
                        assert!(
                            !locator
                                .PackagesDir
                                .join(format!("{name}.minisig.partial"))
                                .exists()
                        );
                        prior.assert_unchanged();
                    });
                }

                // 3. Damaged fixtures (1-byte flip, bad minisig, bad nuspec, missing Squirrel.exe).
                let bad_nuspec_pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "solstone.exe");
                let missing_helper_pkg = make_missing_helper_nupkg("2.0.28");
                let mut flipped_pkg = pkg.clone();
                flipped_pkg[0] ^= 0xFF;

                struct FeedDamageCase {
                    label: &'static str,
                    served_pkg: Vec<u8>,
                    served_sig: Vec<u8>,
                    offer: Vec<u8>,
                    asset_pkg: Vec<u8>,
                    expected_err: String,
                }
                let cases = [
                    FeedDamageCase {
                        label: "flip",
                        served_pkg: flipped_pkg,
                        served_sig: sig.clone(),
                        offer: offer.clone(),
                        asset_pkg: pkg.clone(),
                        expected_err: format!("{expected_past} package digest mismatch"),
                    },
                    FeedDamageCase {
                        label: "badsig",
                        served_pkg: pkg.clone(),
                        served_sig: sign_package(&keys.wrong_sec, &name, &pkg),
                        offer: offer.clone(),
                        asset_pkg: pkg.clone(),
                        expected_err: "signature verification failed".into(),
                    },
                    FeedDamageCase {
                        label: "badnuspec",
                        served_pkg: bad_nuspec_pkg.clone(),
                        served_sig: sign_package(&keys.primary_sec, &name, &bad_nuspec_pkg),
                        offer: make_default_offer(keys, 2, "2.0.28", &bad_nuspec_pkg),
                        asset_pkg: bad_nuspec_pkg,
                        expected_err: "invalid or duplicate mainExe".into(),
                    },
                    FeedDamageCase {
                        label: "missing-helper",
                        served_pkg: missing_helper_pkg.clone(),
                        served_sig: sign_package(&keys.primary_sec, &name, &missing_helper_pkg),
                        offer: make_default_offer(keys, 2, "2.0.28", &missing_helper_pkg),
                        asset_pkg: missing_helper_pkg,
                        expected_err: "no Squirrel.exe entry found in package zip".into(),
                    },
                ];

                for case in cases {
                    let FeedDamageCase {
                        label,
                        served_pkg: case_pkg,
                        served_sig: case_sig,
                        offer: case_offer,
                        asset_pkg,
                        expected_err,
                    } = case;
                    let temp = tempfile::tempdir().unwrap();
                    with_test_env(temp.path(), || {
                        let locator = create_test_locator(temp.path());
                        let prior = PriorPendingSnapshot::seed(temp.path(), &locator, keys);
                        commit_pq_state(
                            temp.path(),
                            &keys.pq_pin1,
                            BASE_NOW,
                            &trust,
                            &case_offer,
                            None,
                        );
                        let case_asset = make_asset("2.0.28", &asset_pkg);
                        let (store, _srv_guard) = if is_http {
                            let s = case_sig.clone();
                            let p = case_pkg.clone();
                            let sig_rel = format!("/feed/{name}.minisig");
                            let pkg_rel = format!("/feed/{name}");
                            let srv = MockHttpServer::start("feed", move |path, _| {
                                if path == sig_rel {
                                    (200, vec![], s.clone())
                                } else if path == pkg_rel {
                                    (200, vec![], p.clone())
                                } else {
                                    (404, vec![], vec![])
                                }
                            });
                            (
                                FeedStore::Http(FirstPartyFeed {
                                    base: srv.base_url.clone(),
                                }),
                                Some(srv),
                            )
                        } else {
                            let feed_dir = temp.path().join("feed");
                            std::fs::create_dir_all(&feed_dir).unwrap();
                            std::fs::write(feed_dir.join(&name), &case_pkg).unwrap();
                            std::fs::write(feed_dir.join(format!("{name}.minisig")), &case_sig)
                                .unwrap();
                            (FeedStore::Dir(feed_dir), None)
                        };

                        let feed = SignedFeed::new(store, temp.path().to_path_buf());
                        let dest = locator.PackagesDir.join(&name).with_extension("partial");
                        let err = feed
                            .download_release_entry(&case_asset, &dest, None)
                            .unwrap_err()
                            .to_string();
                        assert!(
                            err.contains(&expected_err),
                            "case {label} (http={is_http}) expected {expected_err:?}, got: {err}"
                        );
                        assert!(!dest.exists());
                        assert!(!locator.PackagesDir.join(format!("{name}.minisig")).exists());
                        assert!(
                            !locator
                                .PackagesDir
                                .join(format!("{name}.minisig.partial"))
                                .exists()
                        );
                        prior.assert_unchanged();
                    });
                }

                // 4. Collisions: preexisting local_file, preexisting sidecar_partial (regular + hard link),
                //    and blocked sidecar_final directory.
                for collision in [
                    "local-regular",
                    "local-hardlink",
                    "sidecar-partial-regular",
                    "sidecar-partial-hardlink",
                    "sidecar-final-dir",
                ] {
                    let temp = tempfile::tempdir().unwrap();
                    with_test_env(temp.path(), || {
                        let locator = create_test_locator(temp.path());
                        let prior = PriorPendingSnapshot::seed(temp.path(), &locator, keys);
                        commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);
                        let (store, _srv_guard) = if is_http {
                            let s = sig.clone();
                            let p = pkg.clone();
                            let sig_rel = format!("/feed/{name}.minisig");
                            let pkg_rel = format!("/feed/{name}");
                            let srv = MockHttpServer::start("feed", move |path, _| {
                                if path == sig_rel {
                                    (200, vec![], s.clone())
                                } else if path == pkg_rel {
                                    (200, vec![], p.clone())
                                } else {
                                    (404, vec![], vec![])
                                }
                            });
                            (
                                FeedStore::Http(FirstPartyFeed {
                                    base: srv.base_url.clone(),
                                }),
                                Some(srv),
                            )
                        } else {
                            let feed_dir = temp.path().join("feed");
                            std::fs::create_dir_all(&feed_dir).unwrap();
                            std::fs::write(feed_dir.join(&name), &pkg).unwrap();
                            std::fs::write(feed_dir.join(format!("{name}.minisig")), &sig).unwrap();
                            (FeedStore::Dir(feed_dir), None)
                        };

                        let dest = locator.PackagesDir.join(&name).with_extension("partial");
                        let sidecar_partial =
                            locator.PackagesDir.join(format!("{name}.minisig.partial"));
                        let sidecar_final = locator.PackagesDir.join(format!("{name}.minisig"));
                        let sentinel = temp.path().join("sentinel.dat");

                        match collision {
                            "local-regular" => std::fs::write(&dest, b"keep-local").unwrap(),
                            "local-hardlink" => {
                                std::fs::write(&sentinel, b"keep-local").unwrap();
                                std::fs::hard_link(&sentinel, &dest).unwrap();
                            }
                            "sidecar-partial-regular" => {
                                std::fs::write(&sidecar_partial, b"keep-sidecar").unwrap();
                            }
                            "sidecar-partial-hardlink" => {
                                std::fs::write(&sentinel, b"keep-sidecar").unwrap();
                                std::fs::hard_link(&sentinel, &sidecar_partial).unwrap();
                            }
                            "sidecar-final-dir" => std::fs::create_dir(&sidecar_final).unwrap(),
                            _ => unreachable!(),
                        }

                        let feed = SignedFeed::new(store, temp.path().to_path_buf());
                        assert!(feed.download_release_entry(&asset, &dest, None).is_err());

                        match collision {
                            "local-regular" | "local-hardlink" => {
                                assert_eq!(std::fs::read(&dest).unwrap(), b"keep-local");
                                assert!(!sidecar_partial.exists());
                                assert!(!sidecar_final.exists());
                            }
                            "sidecar-partial-regular" | "sidecar-partial-hardlink" => {
                                assert!(!dest.exists());
                                assert_eq!(
                                    std::fs::read(&sidecar_partial).unwrap(),
                                    b"keep-sidecar"
                                );
                                assert!(!sidecar_final.exists());
                            }
                            "sidecar-final-dir" => {
                                assert!(!dest.exists());
                                assert!(!sidecar_partial.exists());
                                assert!(sidecar_final.is_dir());
                            }
                            _ => unreachable!(),
                        }
                        prior.assert_unchanged();
                    });
                }
            }
        }

        #[test]
        fn updater_download_impl_both_sources_cover_success_damage_and_post_cleanup_collisions() {
            let keys = get_test_keys();
            let id = compiled_identity();
            let name = canon_name("2.0.28");
            let pkg = make_large_valid_nupkg("2.0.28", 128 * 1024);
            let sig = sign_package(&keys.primary_sec, &name, &pkg);
            let asset = make_asset("2.0.28", &pkg);
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 2, "2.0.28", &pkg);
            let offer_path = auth::offer_origin_path_for(id.product, LANE_RELEASE);
            let feed_rel = format!("/feed/releases.{CHANNEL}.json");
            let sig_rel = format!("/feed/{name}.minisig");
            let pkg_rel = format!("/feed/{name}");

            for is_http in [true, false] {
                // 1. Success path for both Http and Dir through Updater::download_impl.
                {
                    let temp = tempfile::tempdir().unwrap();
                    with_test_env(temp.path(), || {
                        let locator = create_test_locator(temp.path());
                        let (feed_arg, expected_sig, _srv_guard) = if is_http {
                            let fj = serde_json::to_vec(&serde_json::json!({"Assets": [asset]}))
                                .unwrap();
                            let t = trust.clone();
                            let o = offer.clone();
                            let s = sig.clone();
                            let p = pkg.clone();
                            let op = offer_path.clone();
                            let fr = feed_rel.clone();
                            let sr = sig_rel.clone();
                            let pr = pkg_rel.clone();
                            let srv = MockHttpServer::start("feed", move |path, _| {
                                if path == auth::TRUST_BUNDLE_PATH {
                                    (200, vec![], t.clone())
                                } else if path == op {
                                    (200, vec![], o.clone())
                                } else if path == fr {
                                    (200, vec![], fj.clone())
                                } else if path == sr {
                                    (200, vec![], s.clone())
                                } else if path == pr {
                                    (200, vec![], p.clone())
                                } else {
                                    (404, vec![], vec![])
                                }
                            });
                            (srv.base_url.clone(), sig.clone(), Some(srv))
                        } else {
                            let feed_dir = temp.path().join("feed");
                            std::fs::create_dir_all(&feed_dir).unwrap();
                            write_dir_release(&feed_dir, keys, 2, "2.0.28", &pkg);
                            let dir_sig =
                                std::fs::read(feed_dir.join(format!("{name}.minisig"))).unwrap();
                            (feed_dir.to_string_lossy().into_owned(), dir_sig, None)
                        };

                        let observed_percents = Arc::new(std::sync::Mutex::new(Vec::<i64>::new()));
                        let obs_c = observed_percents.clone();
                        let updater =
                            Updater::new_with_locator(Some(&feed_arg), locator.clone(), move |v| {
                                if v["phase"] == "downloading"
                                    && let Some(p) = v["percent"].as_i64()
                                {
                                    obs_c.lock().unwrap().push(p);
                                }
                            });
                        updater.set_prefs(true, false, CheckInterval::Day);
                        updater.check();
                        assert_eq!(updater.view()["phase"], "available");

                        updater.download();
                        assert_eq!(updater.view()["phase"], "ready");
                        assert_eq!(updater.view()["downloaded_version"], "2.0.28");
                        assert!(observed_percents.lock().unwrap().iter().any(|&p| p > 0));
                        assert_eq!(std::fs::read(locator.PackagesDir.join(&name)).unwrap(), pkg);
                        assert_eq!(
                            std::fs::read(locator.PackagesDir.join(format!("{name}.minisig")))
                                .unwrap(),
                            expected_sig
                        );
                        assert!(
                            !locator
                                .PackagesDir
                                .join(&name)
                                .with_extension("partial")
                                .exists()
                        );
                        assert!(
                            !locator
                                .PackagesDir
                                .join(format!("{name}.minisig.partial"))
                                .exists()
                        );
                        assert_eq!(read_pending_record().map(|r| r.file), Some(name.clone()));
                    });
                }

                // 2. Damaged fixtures & size mismatches through Updater::download_impl preserve prior pending.
                let mut flipped = pkg.clone();
                flipped[0] ^= 0xFF;
                let bad_nuspec_pkg = make_valid_nupkg("SolstoneJournal", "2.0.28", "solstone.exe");
                let missing_helper_pkg = make_missing_helper_nupkg("2.0.28");
                let dir_short_pkg = pkg[..pkg.len() - 17].to_vec();
                let mut dir_long_pkg = pkg.clone();
                dir_long_pkg.extend_from_slice(&[0xCC; 64]);

                struct UpdaterDamageCase {
                    label: &'static str,
                    served_pkg: Vec<u8>,
                    served_sig: Vec<u8>,
                    offer: Vec<u8>,
                    asset_pkg: Vec<u8>,
                }
                let damage_cases = [
                    UpdaterDamageCase {
                        label: "flip",
                        served_pkg: flipped,
                        served_sig: sig.clone(),
                        offer: offer.clone(),
                        asset_pkg: pkg.clone(),
                    },
                    UpdaterDamageCase {
                        label: "badsig",
                        served_pkg: pkg.clone(),
                        served_sig: sign_package(&keys.wrong_sec, &name, &pkg),
                        offer: offer.clone(),
                        asset_pkg: pkg.clone(),
                    },
                    UpdaterDamageCase {
                        label: "badnuspec",
                        served_pkg: bad_nuspec_pkg.clone(),
                        served_sig: sign_package(&keys.primary_sec, &name, &bad_nuspec_pkg),
                        offer: make_default_offer(keys, 2, "2.0.28", &bad_nuspec_pkg),
                        asset_pkg: bad_nuspec_pkg,
                    },
                    UpdaterDamageCase {
                        label: "missing-helper",
                        served_pkg: missing_helper_pkg.clone(),
                        served_sig: sign_package(&keys.primary_sec, &name, &missing_helper_pkg),
                        offer: make_default_offer(keys, 2, "2.0.28", &missing_helper_pkg),
                        asset_pkg: missing_helper_pkg,
                    },
                ];

                for case in damage_cases {
                    let UpdaterDamageCase {
                        label,
                        served_pkg,
                        served_sig,
                        offer: case_offer,
                        asset_pkg,
                    } = case;
                    let temp = tempfile::tempdir().unwrap();
                    with_test_env(temp.path(), || {
                        let locator = create_test_locator(temp.path());
                        let prior = PriorPendingSnapshot::seed(temp.path(), &locator, keys);
                        let diagnostic = crate::diagnostics::record_in(temp.path());
                        let case_asset = make_asset("2.0.28", &asset_pkg);
                        let fj = serde_json::to_vec(&serde_json::json!({"Assets": [case_asset]}))
                            .unwrap();
                        let (feed_arg, _srv_guard) = if is_http {
                            let t = trust.clone();
                            let o = case_offer.clone();
                            let s = served_sig.clone();
                            let p = served_pkg.clone();
                            let op = offer_path.clone();
                            let fr = feed_rel.clone();
                            let sr = sig_rel.clone();
                            let pr = pkg_rel.clone();
                            let srv = MockHttpServer::start("feed", move |path, _| {
                                if path == auth::TRUST_BUNDLE_PATH {
                                    (200, vec![], t.clone())
                                } else if path == op {
                                    (200, vec![], o.clone())
                                } else if path == fr {
                                    (200, vec![], fj.clone())
                                } else if path == sr {
                                    (200, vec![], s.clone())
                                } else if path == pr {
                                    (200, vec![], p.clone())
                                } else {
                                    (404, vec![], vec![])
                                }
                            });
                            (srv.base_url.clone(), Some(srv))
                        } else {
                            let feed_dir = temp.path().join("feed");
                            std::fs::create_dir_all(&feed_dir).unwrap();
                            std::fs::write(feed_dir.join(&name), &served_pkg).unwrap();
                            std::fs::write(feed_dir.join(format!("{name}.minisig")), &served_sig)
                                .unwrap();
                            write_dir_pq(&feed_dir, &trust, &case_offer);
                            std::fs::write(feed_dir.join(format!("releases.{CHANNEL}.json")), &fj)
                                .unwrap();
                            (feed_dir.to_string_lossy().into_owned(), None)
                        };

                        let updater =
                            Updater::new_with_locator(Some(&feed_arg), locator.clone(), |_| {});
                        updater.set_prefs(true, false, CheckInterval::Day);
                        updater.check();
                        assert_eq!(updater.view()["phase"], "available", "case {label}");
                        updater.download();
                        assert_eq!(updater.view()["phase"], "failed", "case {label}");
                        assert_eq!(updater.view()["failure"], "download", "case {label}");
                        if label == "flip" {
                            let events = std::fs::read_to_string(diagnostic).unwrap();
                            let (_, verifying) = events.split_once("verify_start").unwrap();
                            let (_, refused) = verifying.split_once("digest_refused").unwrap();
                            assert!(refused.contains("cleanup_complete"));
                            assert!(!events.contains(&name));
                        }
                        assert!(
                            !locator
                                .PackagesDir
                                .join(&name)
                                .with_extension("partial")
                                .exists()
                        );
                        assert!(
                            !locator
                                .PackagesDir
                                .join(format!("{name}.minisig.partial"))
                                .exists()
                        );
                        assert!(!locator.PackagesDir.join(&name).exists());
                        assert!(!locator.PackagesDir.join(format!("{name}.minisig")).exists());
                        prior.assert_unchanged();
                    });
                }

                // 3. Size/stream mismatches through Updater::download_impl.
                for size_mode in ["short", "overlong"] {
                    let temp = tempfile::tempdir().unwrap();
                    with_test_env(temp.path(), || {
                        let locator = create_test_locator(temp.path());
                        let prior = PriorPendingSnapshot::seed(temp.path(), &locator, keys);
                        commit_pq_state(temp.path(), &keys.pq_pin1, BASE_NOW, &trust, &offer, None);

                        let (feed_arg, srv_opt) = if is_http {
                            let srv = RawStreamServer::start(sig.clone(), size_mode, pkg.clone());
                            (srv.base_url.clone(), Some(srv))
                        } else {
                            let feed_dir = temp.path().join("feed");
                            std::fs::create_dir_all(&feed_dir).unwrap();
                            let mutated = if size_mode == "short" {
                                &dir_short_pkg
                            } else {
                                &dir_long_pkg
                            };
                            std::fs::write(feed_dir.join(&name), mutated).unwrap();
                            std::fs::write(feed_dir.join(format!("{name}.minisig")), &sig).unwrap();
                            (feed_dir.to_string_lossy().into_owned(), None)
                        };

                        let updater =
                            Updater::new_with_locator(Some(&feed_arg), locator.clone(), |_| {});
                        {
                            let mut inner = updater.inner.lock().unwrap();
                            inner.info = Some(UpdateInfo {
                                TargetFullRelease: asset.clone(),
                                BaseRelease: None,
                                DeltasToTarget: Vec::new(),
                                IsDowngrade: false,
                            });
                            inner.phase = Phase::Available;
                        }
                        updater.download();
                        if let Some(srv) = srv_opt {
                            let sent = srv.finish();
                            if size_mode == "short" {
                                assert_eq!(sent, pkg.len() / 2);
                            } else {
                                assert!(
                                    sent > pkg.len() && sent < 8 * 1024 * 1024,
                                    "expected overlong HTTP stream to cross declared size and abort early, sent={sent}"
                                );
                            }
                        }
                        assert_eq!(updater.view()["phase"], "failed");
                        assert_eq!(updater.view()["failure"], "download");
                        assert!(
                            !locator
                                .PackagesDir
                                .join(&name)
                                .with_extension("partial")
                                .exists()
                        );
                        assert!(
                            !locator
                                .PackagesDir
                                .join(format!("{name}.minisig.partial"))
                                .exists()
                        );
                        prior.assert_unchanged();
                    });
                }
            }

            // 4. HTTP Updater::download_impl post-cleanup AlreadyExists collisions:
            // inject colliding temp_nupkg or temp_sidecar inside the mock HTTP server
            // AFTER Windows remove_abandoned_file has already completed.
            for (target_kind, use_hard_link) in [
                ("temp-nupkg", false),
                ("temp-nupkg", true),
                ("temp-sidecar", false),
                ("temp-sidecar", true),
            ] {
                let temp = tempfile::tempdir().unwrap();
                with_test_env(temp.path(), || {
                    let locator = create_test_locator(temp.path());
                    let prior = PriorPendingSnapshot::seed(temp.path(), &locator, keys);
                    let temp_nupkg = locator.PackagesDir.join(&name).with_extension("partial");
                    let temp_sidecar = locator.PackagesDir.join(format!("{name}.minisig.partial"));
                    let sentinel = temp.path().join("collision-sentinel.dat");
                    std::fs::write(&sentinel, b"do-not-delete-me").unwrap();

                    let fj = serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap();
                    let t = trust.clone();
                    let o = offer.clone();
                    let s = sig.clone();
                    let p = pkg.clone();
                    let op = offer_path.clone();
                    let fr = feed_rel.clone();
                    let sr = sig_rel.clone();
                    let pr = pkg_rel.clone();
                    let temp_nupkg_c = temp_nupkg.clone();
                    let temp_sidecar_c = temp_sidecar.clone();
                    let sentinel_c = sentinel.clone();

                    let srv = MockHttpServer::start("feed", move |path, _| {
                        if path == auth::TRUST_BUNDLE_PATH {
                            (200, vec![], t.clone())
                        } else if path == op {
                            (200, vec![], o.clone())
                        } else if path == fr {
                            (200, vec![], fj.clone())
                        } else if path == sr {
                            if target_kind == "temp-nupkg" {
                                if use_hard_link {
                                    std::fs::hard_link(&sentinel_c, &temp_nupkg_c).unwrap();
                                } else {
                                    std::fs::write(&temp_nupkg_c, b"do-not-delete-me").unwrap();
                                }
                            }
                            (200, vec![], s.clone())
                        } else if path == pr {
                            if target_kind == "temp-sidecar" {
                                if use_hard_link {
                                    std::fs::hard_link(&sentinel_c, &temp_sidecar_c).unwrap();
                                } else {
                                    std::fs::write(&temp_sidecar_c, b"do-not-delete-me").unwrap();
                                }
                            }
                            (200, vec![], p.clone())
                        } else {
                            (404, vec![], vec![])
                        }
                    });

                    let updater =
                        Updater::new_with_locator(Some(&srv.base_url), locator.clone(), |_| {});
                    updater.set_prefs(true, false, CheckInterval::Day);
                    updater.check();
                    assert_eq!(updater.view()["phase"], "available");
                    updater.download();
                    assert_eq!(updater.view()["phase"], "failed");
                    assert_eq!(updater.view()["failure"], "download");

                    if target_kind == "temp-nupkg" {
                        assert_eq!(std::fs::read(&temp_nupkg).unwrap(), b"do-not-delete-me");
                        assert!(!temp_sidecar.exists());
                    } else {
                        assert!(
                            !temp_nupkg.exists(),
                            "owned temp_nupkg must be deleted when temp_sidecar collides"
                        );
                        assert_eq!(std::fs::read(&temp_sidecar).unwrap(), b"do-not-delete-me");
                    }
                    assert_eq!(std::fs::read(&sentinel).unwrap(), b"do-not-delete-me");
                    prior.assert_unchanged();
                });
            }
        }

        #[test]
        fn updater_background_download_defers_mid_stream_for_http_and_dir_then_explicit_succeeds() {
            let keys = get_test_keys();
            let id = compiled_identity();
            let name = canon_name("2.0.28");
            let pkg = make_large_valid_nupkg("2.0.28", 192 * 1024);
            assert!(pkg.len() > 192 * 1024);
            let sig = sign_package(&keys.primary_sec, &name, &pkg);
            let asset = make_asset("2.0.28", &pkg);
            let trust = default_trust_bundle(keys);
            let offer = make_default_offer(keys, 2, "2.0.28", &pkg);
            let offer_path = auth::offer_origin_path_for(id.product, LANE_RELEASE);
            let feed_rel = format!("/feed/releases.{CHANNEL}.json");
            let sig_rel = format!("/feed/{name}.minisig");
            let pkg_rel = format!("/feed/{name}");

            for is_http in [true, false] {
                let temp = tempfile::tempdir().unwrap();
                with_test_env(temp.path(), || {
                    let locator = create_test_locator(temp.path());
                    let prior = PriorPendingSnapshot::seed(temp.path(), &locator, keys);
                    let pkg_hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
                    let (feed_arg, expected_sig, _srv_guard) = if is_http {
                        let fj =
                            serde_json::to_vec(&serde_json::json!({"Assets": [asset]})).unwrap();
                        let t = trust.clone();
                        let o = offer.clone();
                        let s = sig.clone();
                        let p = pkg.clone();
                        let op = offer_path.clone();
                        let fr = feed_rel.clone();
                        let sr = sig_rel.clone();
                        let pr = pkg_rel.clone();
                        let hits_c = pkg_hits.clone();
                        let srv = MockHttpServer::start("feed", move |path, _| {
                            if path == auth::TRUST_BUNDLE_PATH {
                                (200, vec![], t.clone())
                            } else if path == op {
                                (200, vec![], o.clone())
                            } else if path == fr {
                                (200, vec![], fj.clone())
                            } else if path == sr {
                                (200, vec![], s.clone())
                            } else if path == pr {
                                hits_c.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                (200, vec![], p.clone())
                            } else {
                                (404, vec![], vec![])
                            }
                        });
                        (srv.base_url.clone(), sig.clone(), Some(srv))
                    } else {
                        let feed_dir = temp.path().join("feed");
                        std::fs::create_dir_all(&feed_dir).unwrap();
                        write_dir_release(&feed_dir, keys, 2, "2.0.28", &pkg);
                        let dir_sig =
                            std::fs::read(feed_dir.join(format!("{name}.minisig"))).unwrap();
                        (feed_dir.to_string_lossy().into_owned(), dir_sig, None)
                    };

                    let downloading_percents = Arc::new(std::sync::Mutex::new(Vec::<i64>::new()));
                    let dp_c = downloading_percents.clone();
                    let updater =
                        Updater::new_with_locator(Some(&feed_arg), locator.clone(), move |v| {
                            if v["phase"] == "downloading"
                                && let Some(p) = v["percent"].as_i64()
                            {
                                dp_c.lock().unwrap().push(p);
                            }
                        });
                    updater.set_prefs(true, false, CheckInterval::Day);
                    updater.check();
                    assert_eq!(updater.view()["phase"], "available");

                    // Now enable background downloads and flip the cost probe mid-stream:
                    // calls 0 (pre-check) and 1 (before chunk 1) are allowed; calls 2+ are metered.
                    updater.set_prefs(true, true, CheckInterval::Day);
                    let probe_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
                    let pc_c = probe_calls.clone();
                    updater.set_probe(Arc::new(move || {
                        let n = pc_c.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        ConnectionReport {
                            known: true,
                            unrestricted: n < 2,
                            roaming: false,
                            over_data_limit: false,
                            background_restricted: false,
                        }
                    }));
                    downloading_percents.lock().unwrap().clear();

                    updater.download_background();

                    assert!(
                        probe_calls.load(std::sync::atomic::Ordering::SeqCst) >= 4,
                        "must probe pre-check, chunk 1, chunk 2 (flip), and deferral_reason (http={is_http})"
                    );
                    let percents = downloading_percents.lock().unwrap().clone();
                    assert!(
                        percents.len() >= 2,
                        "expected initial 0% plus at least one transferred chunk before deferral (http={is_http}), got {percents:?}"
                    );
                    assert!(
                        percents.iter().all(|&p| p < 100),
                        "must defer before 100% (http={is_http}), got {percents:?}"
                    );
                    if is_http {
                        assert_eq!(pkg_hits.load(std::sync::atomic::Ordering::SeqCst), 1);
                    }

                    let view = updater.view();
                    assert_eq!(view["phase"], "available");
                    assert!(
                        !view["deferral"].is_null(),
                        "expected non-null deferral reason, got {view}"
                    );
                    assert!(view["failure"].is_null());
                    assert!(
                        !locator
                            .PackagesDir
                            .join(&name)
                            .with_extension("partial")
                            .exists()
                    );
                    assert!(
                        !locator
                            .PackagesDir
                            .join(format!("{name}.minisig.partial"))
                            .exists()
                    );
                    assert!(!locator.PackagesDir.join(&name).exists());
                    prior.assert_unchanged();

                    // Explicit download succeeds while probe remains disallowed.
                    updater.download();
                    assert_eq!(updater.view()["phase"], "ready");
                    assert_eq!(updater.view()["downloaded_version"], "2.0.28");
                    assert_eq!(std::fs::read(locator.PackagesDir.join(&name)).unwrap(), pkg);
                    assert_eq!(
                        std::fs::read(locator.PackagesDir.join(format!("{name}.minisig"))).unwrap(),
                        expected_sig
                    );
                });
            }
        }
    }
}
