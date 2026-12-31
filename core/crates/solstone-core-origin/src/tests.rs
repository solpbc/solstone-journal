// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::gate::assert_head_targets_correspond;
use crate::guard::{
    APPROVED_PRE_V2_DEPUBLICATION, GuardError, PinOwner, PruneAssessment, assess_prune,
    assess_prune_from_inputs, assess_prune_with_current_support,
    filter_supported_for_current_policy, require_prunable,
};
use crate::mirror::{
    MULTIPART_THRESHOLD_BYTES, MirrorError, MirrorTarget, PublishMode, UpstreamHostPolicy,
    UpstreamMetadataKind, UpstreamVerification, consume_upstream_body_for_test,
    current_mirror_targets, github_release_digest_verification_for_test,
    huggingface_etag_verification_for_test, is_direct_publish_artifact,
    parse_absolute_url_for_test, provenance_row_for_test, resolve_location_for_test,
    select_publish_mode, validate_url_for_test,
};
use crate::pins::{
    OriginPin, PinsError, authority_origin_pins_from_test_path, historical_origin_pins,
    parse_snapshots, snapshot_versions, supported_release_versions,
    supported_release_versions_from_test_path, supported_release_versions_from_test_paths,
};
use crate::snapshot_index::{
    SnapshotFile, discover_snapshots, parse_canonical_version, render_snapshots_module,
};

const OWNER_EXPECTATIONS_SCHEMA: &str = "solstone-journal/origin-pin-owner-expectations/v1";
const PIN_OWNER_EXPECTATIONS: &str = include_str!("../pin-owner-expectations.json");

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnerExpectations {
    schema: String,
    entries: Vec<OwnerExpectation>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnerExpectation {
    origin_key: String,
    head_unreleased: bool,
    releases: Vec<String>,
}

fn parse_owner_expectations(raw: &str) -> Result<OwnerExpectations, String> {
    let doc = serde_json::from_str::<OwnerExpectations>(raw)
        .map_err(|error| format!("cannot parse owner expectations: {error}"))?;
    if doc.schema != OWNER_EXPECTATIONS_SCHEMA {
        return Err(format!("unsupported expectations schema {:?}", doc.schema));
    }
    if doc.entries.is_empty() {
        return Err("owner expectations must contain at least one entry".to_owned());
    }
    let mut seen_keys = BTreeSet::new();
    for entry in &doc.entries {
        if entry.origin_key.is_empty() || entry.origin_key.trim() != entry.origin_key {
            return Err(format!(
                "owner expectation origin_key {:?} must be non-empty and trimmed",
                entry.origin_key
            ));
        }
        if !seen_keys.insert(entry.origin_key.as_str()) {
            return Err(format!(
                "duplicate owner expectation origin_key {:?}",
                entry.origin_key
            ));
        }
        if entry.releases.is_empty() && !entry.head_unreleased {
            return Err(format!(
                "owner expectation for {:?} must declare at least one release or head_unreleased",
                entry.origin_key
            ));
        }
        let mut previous: Option<&str> = None;
        for release in &entry.releases {
            parse_canonical_version(release)?;
            if let Some(prev) = previous
                && prev >= release.as_str()
            {
                return Err(format!(
                    "owner expectation releases for {:?} must be strictly ascending lexicographically ({prev:?} >= {release:?})",
                    entry.origin_key
                ));
            }
            previous = Some(release.as_str());
        }
    }
    Ok(doc)
}

fn expected_assessment(entry: &OwnerExpectation) -> PruneAssessment {
    let mut owners = entry
        .releases
        .iter()
        .cloned()
        .map(PinOwner::Release)
        .collect::<Vec<_>>();
    if entry.head_unreleased {
        owners.push(PinOwner::HeadUnreleased);
    }
    PruneAssessment::PinnedBy { owners }
}

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "solstone-origin-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn upstream_policy() -> UpstreamHostPolicy<'static> {
    UpstreamHostPolicy {
        allowed_hosts: &["127.0.0.1"],
        allow_http: true,
    }
}

fn mirror_target(base: &str, bytes: &[u8], kind: UpstreamMetadataKind) -> MirrorTarget {
    MirrorTarget {
        origin_key: "assets/fixture/file.bin".to_owned(),
        sha256: sha256(bytes),
        size_bytes: bytes.len() as u64,
        upstream_url: format!("{base}/upstream"),
        unit: "fixture".to_owned(),
        version: "fixture".to_owned(),
        filename: "file.bin".to_owned(),
        metadata_kind: kind,
        metadata_url: format!("{base}/metadata"),
    }
}

#[test]
fn head_target_derivation_corresponds_without_a_growing_count() {
    assert_head_targets_correspond().unwrap();
}

#[test]
fn snapshot_files_and_transparency_log_are_bijective() {
    assert_eq!(
        snapshot_versions().unwrap(),
        supported_release_versions().unwrap()
    );
}

#[test]
fn mlx_shaped_unknown_key_refuses_by_default() {
    assert_eq!(
        assess_prune_with_current_support("assets/mlx-model/snapshot/weights.safetensors").unwrap(),
        PruneAssessment::Unknown
    );
}

#[test]
fn current_key_names_release_and_head_owners() {
    let expectations = parse_owner_expectations(PIN_OWNER_EXPECTATIONS).unwrap();
    for entry in &expectations.entries {
        let assessment = assess_prune_with_current_support(&entry.origin_key).unwrap();
        assert_eq!(
            assessment,
            expected_assessment(entry),
            "independent owner expectation mismatch for {}",
            entry.origin_key
        );
    }
}

#[test]
fn github_release_digest_matches_named_asset() {
    let target = mirror_target(
        "http://127.0.0.1:1",
        b"mirror-body",
        UpstreamMetadataKind::GithubRelease,
    );
    let body = format!(
        r#"{{"assets":[{{"name":"file.bin","digest":"sha256:{}"}}]}}"#,
        target.sha256
    );
    assert_eq!(
        github_release_digest_verification_for_test(&target, &body).unwrap(),
        UpstreamVerification::UpstreamSha256
    );
}

#[test]
fn github_release_digest_rejects_wrong_digest() {
    let target = mirror_target(
        "http://127.0.0.1:1",
        b"mirror-body",
        UpstreamMetadataKind::GithubRelease,
    );
    let body = r#"{"assets":[{"name":"file.bin","digest":"sha256:0000000000000000000000000000000000000000000000000000000000000000"}]}"#;
    assert!(matches!(
        github_release_digest_verification_for_test(&target, body),
        Err(MirrorError::UnverifiedUpstream { .. })
    ));
}

#[test]
fn github_release_digest_rejects_wrong_filename() {
    let target = mirror_target(
        "http://127.0.0.1:1",
        b"mirror-body",
        UpstreamMetadataKind::GithubRelease,
    );
    let body = format!(
        r#"{{"assets":[{{"name":"other.bin","digest":"sha256:{}"}}]}}"#,
        target.sha256
    );
    assert!(matches!(
        github_release_digest_verification_for_test(&target, &body),
        Err(MirrorError::UnverifiedUpstream { .. })
    ));
}

#[test]
fn github_release_digest_rejects_non_json_body() {
    let target = mirror_target(
        "http://127.0.0.1:1",
        b"mirror-body",
        UpstreamMetadataKind::GithubRelease,
    );
    assert!(matches!(
        github_release_digest_verification_for_test(&target, "not json"),
        Err(MirrorError::UnverifiedUpstream { .. })
    ));
}

#[test]
fn huggingface_etag_sha256_matches_pin() {
    let target = mirror_target(
        "http://127.0.0.1:1",
        b"lfs-hf",
        UpstreamMetadataKind::HuggingFace,
    );
    let (verification, expected_blob_oid) =
        huggingface_etag_verification_for_test(&target, &format!("sha256:{}", target.sha256))
            .unwrap();
    assert_eq!(verification, UpstreamVerification::UpstreamSha256);
    assert_eq!(expected_blob_oid, None);
}

#[test]
fn huggingface_git_blob_metadata_routes_without_upstream_bytes() {
    const BLOB_OID: &str = "688882a700000000000000000000000000000000";
    let target = mirror_target(
        "http://127.0.0.1:1",
        b"synthetic",
        UpstreamMetadataKind::HuggingFace,
    );
    let (verification, expected_blob_oid) =
        huggingface_etag_verification_for_test(&target, BLOB_OID).unwrap();
    assert_eq!(verification, UpstreamVerification::UpstreamGitBlobSha1);
    assert_eq!(expected_blob_oid.as_deref(), Some(BLOB_OID));
}

#[test]
fn huggingface_etag_rejects_neither_form() {
    let target = mirror_target(
        "http://127.0.0.1:1",
        b"lfs-hf",
        UpstreamMetadataKind::HuggingFace,
    );
    assert!(matches!(
        huggingface_etag_verification_for_test(&target, "not-a-digest"),
        Err(MirrorError::UnverifiedUpstream { .. })
    ));
}

#[test]
fn validate_url_accepts_loopback_when_allowed() {
    assert_eq!(
        validate_url_for_test("http://127.0.0.1:9/upstream", &upstream_policy()).unwrap(),
        "http://127.0.0.1:9/upstream"
    );
}

#[test]
fn validate_url_refuses_disallowed_host() {
    assert!(matches!(
        validate_url_for_test("http://127.0.0.2:9/object", &upstream_policy()),
        Err(MirrorError::UpstreamHostRefused { .. })
    ));
}

#[test]
fn resolve_location_accepts_root_relative_path() {
    assert_eq!(
        parse_absolute_url_for_test("http://127.0.0.1:9/upstream").unwrap(),
        "http://127.0.0.1:9/upstream"
    );
    assert_eq!(
        resolve_location_for_test("http://127.0.0.1:9/upstream", "/object").unwrap(),
        "http://127.0.0.1:9/object"
    );
}

#[test]
fn provenance_row_fields_are_stable_for_a_fixed_timestamp() {
    let target = mirror_target(
        "http://127.0.0.1:1",
        b"shared-read-back",
        UpstreamMetadataKind::GithubRelease,
    );
    let first = provenance_row_for_test(
        &target,
        UpstreamVerification::UpstreamSha256,
        "2026-01-01T00:00:00Z",
    )
    .unwrap();
    let second = provenance_row_for_test(
        &target,
        UpstreamVerification::UpstreamSha256,
        "2026-01-01T00:00:00Z",
    )
    .unwrap();
    assert_eq!(first, second);
    assert_eq!(first["origin_key"], target.origin_key);
    assert_eq!(first["pin_sha256"], target.sha256);
    assert_eq!(first["read_back"], "sha256");
    assert_eq!(first["size_bytes"], target.size_bytes);
    assert_eq!(first["timestamp"], "2026-01-01T00:00:00Z");
    assert_eq!(first["unit"], target.unit);
    assert_eq!(first["upstream_url"], target.upstream_url);
    assert_eq!(first["verified"], "upstream-sha256");
    assert_eq!(first["version"], target.version);
}

#[test]
fn provenance_row_verified_serializes_git_blob_kebab_case() {
    let target = mirror_target(
        "http://127.0.0.1:1",
        b"{}",
        UpstreamMetadataKind::HuggingFace,
    );
    let sha256_row = provenance_row_for_test(
        &target,
        UpstreamVerification::UpstreamSha256,
        "2026-01-01T00:00:00Z",
    )
    .unwrap();
    let git_blob_row = provenance_row_for_test(
        &target,
        UpstreamVerification::UpstreamGitBlobSha1,
        "2026-01-01T00:00:00Z",
    )
    .unwrap();
    assert_eq!(sha256_row["verified"], "upstream-sha256");
    assert_eq!(git_blob_row["verified"], "upstream-git-blob-sha1");
}

#[test]
fn consume_upstream_body_accepts_matching_git_blob() {
    const CONFIG_JSON_BLOB_OID: &str = "9e26dfeeb6e641a33dae4961196235bdb965b21b";
    let body = b"{}";
    let mut target = mirror_target(
        "http://127.0.0.1:1",
        body,
        UpstreamMetadataKind::HuggingFace,
    );
    target.origin_key =
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/config.json".to_owned();
    consume_upstream_body_for_test(
        &target,
        &temp("consume-match").join("body"),
        body,
        Some(CONFIG_JSON_BLOB_OID),
    )
    .unwrap();
}

#[test]
fn consume_upstream_body_rejects_git_blob_oid_that_does_not_match_bytes() {
    // consume_upstream_body is called from download_upstream, which mirror_one
    // reaches before backend.publish. An Err here is therefore the same
    // reject-before-publish point as the real-boundary counterpart.
    let body = b"unlisted-hf";
    let target = mirror_target(
        "http://127.0.0.1:1",
        body,
        UpstreamMetadataKind::HuggingFace,
    );
    assert!(matches!(
        consume_upstream_body_for_test(
            &target,
            &temp("consume-mismatch").join("body"),
            body,
            Some("688882a700000000000000000000000000000000"),
        ),
        Err(MirrorError::UpstreamGitBlobDigestMismatch { .. })
    ));
}

#[test]
fn current_mirror_targets_exclude_direct_publish_origin_rows_and_keep_ordinary_upstreams() {
    let mirrored = current_mirror_targets()
        .unwrap()
        .into_iter()
        .map(|target| target.origin_key)
        .collect::<std::collections::BTreeSet<_>>();
    for unit in [
        "llama-server-cuda",
        "restic-erase",
        "parakeet-lib",
        "speech-indic-600m-ext2",
        "speech-x-asr-zh-en-ext2",
        "speech-pathumma-0.6b-ext2",
        "speech-nara-sar-ext2",
        "speech-perkutut-0.6b-ext2",
        "speech-cohere-nano-ext",
        "speech-ko-nano-ext",
        "speech-vi-nano-ext",
        "speech-ja-haas",
        "speech-worker",
        "speech-worker-ko",
        "ocr-ppocrv5-devanagari",
        "ocr-ppocrv5-korean",
        "ocr-ppocrv5-te",
        "ocr-ppocrv5-th",
        "ocr-ppocrv6-japanese",
        "ocr-solstone-burmese",
        "ocr-solstone-vietnamese",
    ] {
        let rows: Vec<_> = solstone_core_assets::catalog()
            .iter()
            .filter(|artifact| artifact.unit == unit)
            .collect();
        assert!(!rows.is_empty(), "expected catalog rows for {unit}");
        for artifact in rows {
            assert!(
                is_direct_publish_artifact(artifact),
                "{}",
                artifact.origin_key
            );
            assert!(
                !mirrored.contains(artifact.origin_key),
                "direct-publish row {} must not appear in current_mirror_targets",
                artifact.origin_key
            );
        }
    }
    let ordinary_count = solstone_core_assets::catalog()
        .iter()
        .filter(|artifact| !is_direct_publish_artifact(artifact))
        .count();
    assert!(ordinary_count > 0);
    for artifact in solstone_core_assets::catalog()
        .iter()
        .filter(|artifact| !is_direct_publish_artifact(artifact))
    {
        assert!(
            mirrored.contains(artifact.origin_key),
            "ordinary upstream row {} must remain in current_mirror_targets",
            artifact.origin_key
        );
    }

    // Previous speech-worker-v1 objects remain protected by release 2.0.106 pins for rollback.
    for v1_key in [
        "assets/speech-worker/d936094cdb2271d20abe28a7ea5eb665ba93d34b4843320da68b7db2c00dc962/speech-worker-v1-linux-x86_64.tar.zst",
        "assets/speech-worker/90456adeb08ebdd082b94ebd765526e053535d8fd92f29685d8647631299ca26/speech-worker-v1-linux-aarch64.tar.zst",
        "assets/speech-worker/b638e5549df7b2e388d5e54983fb04a0d97f7ace11f00bfa017c29bf28bf876e/speech-worker-v1-macos-arm64.tar.zst",
        "assets/speech-worker/79c11e5ac5a4746b10ef9ed9fc0198823140ef8b09c9b97853ee5bab93e4c7fb/speech-worker-v1-windows-x86_64.zip",
        "assets/speech-worker/ceef0d86d0916fde46eef08bcc079d684d37f13d36a36fc0ac4df56557df842b/speech-worker-v1-windows-aarch64.zip",
    ] {
        match assess_prune_with_current_support(v1_key).unwrap() {
            PruneAssessment::PinnedBy { owners } => {
                assert!(
                    owners.contains(&PinOwner::Release("2.0.106".to_owned())),
                    "{v1_key} must remain pinned by release 2.0.106: {owners:?}"
                );
            }
            other => panic!("{v1_key} must remain protected for rollback, got {other:?}"),
        }
    }
}

#[test]
fn guard_allows_only_approved_sol1_archive_depublication() {
    let key = "providers/nvattest/libnvat-linux-x86_64-1.2.2-sol.1-archive.tar.xz";
    assert_eq!(
        assess_prune_with_current_support(key).unwrap(),
        PruneAssessment::Prunable
    );
    require_prunable(key).unwrap();

    let other_pre_v2_key = "providers/nvattest/libnvat-macos-aarch64-1.2.2-sol.2-archive.tar.xz";
    assert!(matches!(
        require_prunable(other_pre_v2_key),
        Err(GuardError::Refused {
            assessment: PruneAssessment::PinnedBy { .. },
            ..
        })
    ));
    for supported_key in [
        "providers/nvattest/libnvat-linux-x86_64-1.2.2-sol.2-archive.tar.xz",
        "providers/nvattest/libnvat-linux-x86_64-1.2.2-sol.3-archive.tar.xz",
    ] {
        assert!(matches!(
            require_prunable(supported_key),
            Err(GuardError::Refused {
                assessment: PruneAssessment::PinnedBy { .. },
                ..
            })
        ));
    }
}

#[test]
fn guard_keeps_sol1_pin_history_when_all_releases_are_considered() {
    let key = "providers/nvattest/libnvat-linux-x86_64-1.2.2-sol.1-archive.tar.xz";
    let expected = historical_origin_pins()
        .unwrap()
        .into_iter()
        .filter(|(_, pins)| pins.iter().any(|pin| pin.origin_key == key))
        .map(|(version, _)| PinOwner::Release(version))
        .collect::<Vec<_>>();
    assert_eq!(
        assess_prune(key, &supported_release_versions().unwrap()).unwrap(),
        PruneAssessment::PinnedBy { owners: expected }
    );
}

#[test]
fn guard_names_all_pinning_releases_and_head_for_a_cuda_key() {
    let key = "runtimes/llama-cuda13/b10068/llama-b10068-bin-linux-cuda13-arm64-sol1.tar.gz";
    let expected = historical_origin_pins()
        .unwrap()
        .into_iter()
        .filter(|(_, pins)| pins.iter().any(|pin| pin.origin_key == key))
        .map(|(version, _)| PinOwner::Release(version))
        .collect::<Vec<_>>();
    assert!(!expected.is_empty());
    assert_eq!(
        assess_prune_with_current_support(key).unwrap(),
        PruneAssessment::PinnedBy { owners: expected }
    );
}

#[test]
fn guard_refusal_display_names_releases_and_head_for_operators() {
    let key = "runtimes/llama-cuda13/b10068/llama-b10068-bin-linux-cuda13-arm64-sol1.tar.gz";
    let owners = historical_origin_pins()
        .unwrap()
        .into_iter()
        .filter(|(_, pins)| pins.iter().any(|pin| pin.origin_key == key))
        .map(|(version, _)| version)
        .collect::<Vec<_>>()
        .join(", ");
    assert_eq!(
        require_prunable(key).unwrap_err().to_string(),
        format!("refusing to prune {key}: pinned by {owners}")
    );
}

#[test]
fn guard_outgoing_cuda_key_pinned_by_historical_releases_not_head() {
    for key in [
        "runtimes/llama-cuda13/b10068/llama-b10068-bin-linux-cuda13-amd64-sol1.tar.gz",
        "runtimes/llama-cuda13/b11429/llama-b11429-bin-linux-cuda13-amd64-sol1.tar.gz",
        "runtimes/llama-cuda13/b11429/llama-b11429-bin-linux-cuda13-arm64-sol1.tar.gz",
    ] {
        let expected = historical_origin_pins()
            .unwrap()
            .into_iter()
            .filter(|(_, pins)| pins.iter().any(|pin| pin.origin_key == key))
            .map(|(version, _)| PinOwner::Release(version))
            .collect::<Vec<_>>();
        assert!(!expected.is_empty());
        assert_eq!(
            assess_prune_with_current_support(key).unwrap(),
            PruneAssessment::PinnedBy { owners: expected }
        );
    }
}

#[test]
fn guard_outgoing_vulkan_keys_pinned_by_historical_releases_not_head() {
    let outgoing_keys = [
        "assets/llama-server-vulkan/b10068/llama-b10068-bin-ubuntu-vulkan-x64.tar.gz",
        "assets/llama-server-vulkan/b10068/llama-b10068-bin-macos-arm64.tar.gz",
        "assets/llama-server-vulkan/b10068/llama-b10068-bin-ubuntu-vulkan-arm64.tar.gz",
        "assets/llama-server-vulkan/b11429/llama-b11429-bin-macos-arm64.tar.gz",
        "assets/llama-server-vulkan/b11429/llama-b11429-bin-ubuntu-vulkan-arm64.tar.gz",
        "assets/llama-server-vulkan/b11429/llama-b11429-bin-ubuntu-vulkan-x64.tar.gz",
    ];
    for key in outgoing_keys {
        let expected = historical_origin_pins()
            .unwrap()
            .into_iter()
            .filter(|(_, pins)| pins.iter().any(|pin| pin.origin_key == key))
            .map(|(version, _)| PinOwner::Release(version))
            .collect::<Vec<_>>();
        assert!(!expected.is_empty(), "expected release owners for {key}");
        assert_eq!(
            assess_prune_with_current_support(key).unwrap(),
            PruneAssessment::PinnedBy { owners: expected }
        );
    }
}

#[test]
fn guard_b11669_keys_keep_release_owners_and_head_when_selected() {
    let head = crate::pins::head_origin_pins().unwrap();
    // 2.0.48 shipped these two and 2.0.49 all five. Their snapshots are closed,
    // so their ownership is required here rather than derived from the
    // snapshot under test.
    let released_in_2_0_48 = [
        "assets/llama-server-vulkan/b11669/llama-b11669-bin-macos-arm64.tar.gz",
        "runtimes/llama-cuda13/b11669/llama-b11669-bin-linux-cuda13-arm64-sol1.tar.gz",
    ];
    for key in [
        "assets/llama-server-vulkan/b11669/llama-b11669-bin-macos-arm64.tar.gz",
        "assets/llama-server-vulkan/b11669/llama-b11669-bin-ubuntu-vulkan-arm64.tar.gz",
        "assets/llama-server-vulkan/b11669/llama-b11669-bin-ubuntu-vulkan-x64.tar.gz",
        "runtimes/llama-cuda13/b11669/llama-b11669-bin-linux-cuda13-amd64-sol1.tar.gz",
        "runtimes/llama-cuda13/b11669/llama-b11669-bin-linux-cuda13-arm64-sol1.tar.gz",
    ] {
        let mut owners = historical_origin_pins()
            .unwrap()
            .into_iter()
            .filter(|(_, pins)| pins.iter().any(|pin| pin.origin_key == key))
            .map(|(version, _)| PinOwner::Release(version))
            .collect::<Vec<_>>();
        if released_in_2_0_48.contains(&key) {
            assert!(
                owners.contains(&PinOwner::Release("2.0.48".to_owned())),
                "2.0.48 must retain its b11669 key: {key}"
            );
        }
        assert!(
            owners.contains(&PinOwner::Release("2.0.49".to_owned())),
            "2.0.49 must retain its b11669 key: {key}"
        );
        if head.iter().any(|pin| pin.origin_key == key) {
            owners.push(PinOwner::HeadUnreleased);
        }
        assert_eq!(
            assess_prune_with_current_support(key).unwrap(),
            PruneAssessment::PinnedBy { owners }
        );
    }
}

#[test]
fn guard_sol6_nvattest_keys_pinned_by_their_releases_and_head() {
    // These are the release-bound keys, independent of the snapshot under test.
    // Deriving them from that snapshot would let a stale row erase its own witness.
    let head = crate::pins::head_origin_pins().unwrap();
    let history = historical_origin_pins().unwrap();
    for target in ["linux-aarch64", "linux-x86_64", "macos-arm64"] {
        for suffix in ["tar.xz", "manifest.json"] {
            let key = format!("providers/nvattest/libnvat-{target}-1.2.2-sol.6-archive.{suffix}");
            let mut owners = history
                .iter()
                .filter(|(_, pins)| pins.iter().any(|pin| pin.origin_key == key))
                .map(|(version, _)| PinOwner::Release(version.clone()))
                .collect::<Vec<_>>();
            assert!(!owners.is_empty(), "expected release owners for {key}");
            assert!(
                owners.contains(&PinOwner::Release("2.0.37".to_owned())),
                "2.0.37 must retain its sol.6 nvattest key: {key}"
            );
            if head.iter().any(|pin| pin.origin_key == key) {
                owners.push(PinOwner::HeadUnreleased);
            }
            assert_eq!(
                assess_prune_with_current_support(&key).unwrap(),
                PruneAssessment::PinnedBy { owners }
            );
        }
    }
}

#[test]
fn guard_unknown_is_not_convertible_to_permission() {
    let unknown: Result<(), GuardError> = require_prunable("assets/mlx-model/unknown");
    assert!(matches!(unknown, Err(GuardError::Refused { .. })));
    let pinned: Result<(), GuardError> =
        require_prunable("providers/nvattest/libnvat-linux-x86_64-1.2.2-sol.2-archive.tar.xz");
    assert!(matches!(pinned, Err(GuardError::Refused { .. })));
}

#[test]
fn mirror_selects_single_shot_at_threshold_and_multipart_one_byte_above() {
    assert_eq!(
        select_publish_mode(MULTIPART_THRESHOLD_BYTES),
        PublishMode::SingleShot
    );
    assert_eq!(
        select_publish_mode(MULTIPART_THRESHOLD_BYTES + 1),
        PublishMode::Multipart
    );
}

#[test]
fn pins_fail_loudly_when_the_authority_is_missing_or_malformed() {
    let root = temp("authority-errors");
    let missing = root.join("missing.json");
    let missing_result = authority_origin_pins_from_test_path(&missing);
    assert!(matches!(
        missing_result,
        Err(PinsError::AuthorityRead { .. })
    ));
    let malformed = root.join("malformed.json");
    fs::write(&malformed, "not json").unwrap();
    let malformed_result = authority_origin_pins_from_test_path(&malformed);
    assert!(matches!(
        malformed_result,
        Err(PinsError::AuthorityTargetInvalid { .. })
    ));
}

#[test]
fn pins_fail_loudly_when_the_authority_has_no_targets() {
    let path = temp("authority-empty").join("authority.json");
    fs::write(&path, r#"{"schema_version":1,"targets":{}}"#).unwrap();
    assert!(matches!(
        authority_origin_pins_from_test_path(&path),
        Err(PinsError::AuthorityTargetsEmpty { .. })
    ));
}

#[test]
fn pins_fail_loudly_when_the_transparency_log_is_missing_or_malformed() {
    let root = temp("transparency-errors");
    let missing = root.join("missing.jsonl");
    let missing_result = supported_release_versions_from_test_path(&missing);
    assert!(matches!(
        missing_result,
        Err(PinsError::TransparencyLogRead { .. })
    ));
    let malformed = root.join("malformed.jsonl");
    fs::write(&malformed, "not json\n").unwrap();
    let malformed_result = supported_release_versions_from_test_path(&malformed);
    assert!(matches!(
        malformed_result,
        Err(PinsError::TransparencyLogParse { .. })
    ));
}

#[test]
fn pins_fail_loudly_when_the_transparency_log_has_no_release_rows() {
    let path = temp("transparency-empty").join("log.jsonl");
    fs::write(&path, "\n").unwrap();
    assert!(matches!(
        supported_release_versions_from_test_path(&path),
        Err(PinsError::TransparencyLogEmpty { .. })
    ));
}

#[test]
fn supported_versions_combine_closed_v1_log_with_offline_v2_registry() {
    let root = temp("combined-release-sources");
    let v1 = root.join("v1.jsonl");
    let v2 = root.join("v2.json");
    fs::write(&v1, "{\"version\":\"1.0.22\"}\n").unwrap();
    fs::write(
        &v2,
        format!(
            "{{\"schema\":\"{}\",\"releases\":[{{\"version\":\"2.0.0\",\"logical_target\":\"software/journal/2.0.0/release-record.json\",\"record_sha256\":\"{}\"}}]}}",
            crate::v2_registry::REGISTRY_SCHEMA,
            "a".repeat(64)
        ),
    )
    .unwrap();
    assert_eq!(
        supported_release_versions_from_test_paths(&v1, &v2).unwrap(),
        std::collections::BTreeSet::from(["1.0.22".to_owned(), "2.0.0".to_owned()])
    );
    fs::write(&v2, "not json").unwrap();
    assert!(matches!(
        supported_release_versions_from_test_paths(&v1, &v2),
        Err(PinsError::V2Registry(_))
    ));
}

#[test]
fn pin_snapshots_old_nvattest_is_x86_64_only() {
    let old_key = "providers/nvattest/libnvat-linux-x86_64-1.2.2-sol.1-archive.tar.xz";
    for pins in historical_origin_pins()
        .unwrap()
        .into_values()
        .filter(|pins| pins.iter().any(|pin| pin.origin_key == old_key))
    {
        assert!(
            pins.iter()
                .filter(|pin| pin.unit == "nvattest")
                .all(|pin| pin.origin_key == old_key)
        );
    }
}

#[test]
fn pin_snapshots_record_sol1_nvattest_for_exactly_its_measured_releases() {
    let key = "providers/nvattest/libnvat-linux-x86_64-1.2.2-sol.1-archive.tar.xz";
    let recorded = historical_origin_pins()
        .unwrap()
        .into_iter()
        .filter(|(_, pins)| pins.iter().any(|pin| pin.origin_key == key))
        .map(|(version, _)| version)
        .collect::<std::collections::BTreeSet<_>>();
    // These immutable release tags were measured from
    // `git show <tag>:solstone/think/providers/nvattest_install.py`; this is
    // historical transcription fidelity, not a growing-value snapshot.
    let measured = ["1.0.12", "1.0.13", "1.0.15", "1.0.16", "1.0.17"]
        .into_iter()
        .map(str::to_owned)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(recorded, measured);
}

#[test]
fn pin_snapshots_declare_non_origin_upstream_hosts() {
    let pins_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("pins");
    let filenames = fs::read_dir(&pins_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect::<std::collections::BTreeSet<_>>();
    let expected = snapshot_versions()
        .unwrap()
        .into_iter()
        .map(|version| pins_dir.join(format!("v{version}.json")))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(filenames, expected);
    for path in expected {
        let snapshot: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert!(
            snapshot
                .get("non_origin_upstream_hosts")
                .and_then(Value::as_array)
                .is_some_and(|hosts| !hosts.is_empty())
        );
    }
}

fn synthetic_pin(origin_key: &str) -> OriginPin {
    OriginPin {
        origin_key: origin_key.to_owned(),
        sha256: "a".repeat(64),
        unit: "fixture".to_owned(),
        version: Some("1.0.0".to_owned()),
        size_bytes: None,
        upstream_url: None,
    }
}

fn valid_snapshot_json(version: &str, origin_key: &str) -> String {
    format!(
        r#"{{"schema_version":1,"release_version":"{version}","non_origin_upstream_hosts":["github.com"],"origin_pins":[{{"origin_key":"{origin_key}","sha256":"{}","unit":"fixture"}}]}}"#,
        "a".repeat(64)
    )
}

#[test]
fn compiled_snapshots_retain_immutable_history_floor_without_runtime_pins_lookup() {
    let versions = snapshot_versions().unwrap();
    assert!(
        versions.contains("1.0.12"),
        "immutable pre-v2 snapshot floor 1.0.12 must remain compiled in"
    );
    assert_eq!(versions, supported_release_versions().unwrap());
}

#[test]
fn snapshot_index_discovers_sorts_and_renders_compile_time_includes() {
    let dir = temp("snapshot-index-ok");
    for name in ["v2.0.10.json", "v1.0.12.json", "v2.0.2.json"] {
        fs::write(dir.join(name), "{}").unwrap();
    }
    let discovered = discover_snapshots(&dir).unwrap();
    assert_eq!(
        discovered,
        vec![
            SnapshotFile {
                version: "1.0.12".to_owned(),
                file_name: "v1.0.12.json".to_owned(),
            },
            SnapshotFile {
                version: "2.0.2".to_owned(),
                file_name: "v2.0.2.json".to_owned(),
            },
            SnapshotFile {
                version: "2.0.10".to_owned(),
                file_name: "v2.0.10.json".to_owned(),
            },
        ]
    );
    let rendered = render_snapshots_module(&discovered).unwrap();
    assert!(rendered.contains("const SNAPSHOTS: &[(&str, &str)] = &["));
    assert!(rendered.contains(
        r#"("1.0.12", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/pins/", "v1.0.12.json")))"#
    ));
    assert!(rendered.contains(
        r#"("2.0.10", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/pins/", "v2.0.10.json")))"#
    ));
    assert!(!rendered.contains("read_to_string"));
    assert!(!rendered.contains("read_dir"));
}

#[test]
fn snapshot_index_rejects_missing_empty_malformed_nested_and_duplicate_entries() {
    let missing = temp("snapshot-index-missing").join("does-not-exist");
    assert!(discover_snapshots(&missing).is_err());

    let empty = temp("snapshot-index-empty");
    assert!(discover_snapshots(&empty).is_err());

    for bad_name in [
        "README.md",
        "2.0.1.json",
        "v2.0.json",
        "v2.0.1.0.json",
        "v2.0.01.json",
        "v02.0.1.json",
        "v2.0.1-rc1.json",
        "V2.0.1.json",
    ] {
        let dir = temp("snapshot-index-bad-name");
        fs::write(dir.join("v2.0.0.json"), "{}").unwrap();
        fs::write(dir.join(bad_name), "{}").unwrap();
        assert!(
            discover_snapshots(&dir).is_err(),
            "expected rejection for {bad_name}"
        );
    }

    let nested = temp("snapshot-index-subdir");
    fs::write(nested.join("v2.0.0.json"), "{}").unwrap();
    fs::create_dir(nested.join("v2.0.1.json")).unwrap();
    assert!(discover_snapshots(&nested).is_err());

    #[cfg(unix)]
    {
        let target_dir = temp("snapshot-index-symlink-target");
        let target_file = target_dir.join("real.json");
        fs::write(&target_file, "{}").unwrap();
        let link_dir = temp("snapshot-index-symlink");
        std::os::unix::fs::symlink(&target_file, link_dir.join("v2.0.0.json")).unwrap();
        assert!(discover_snapshots(&link_dir).is_err());
    }

    assert!(render_snapshots_module(&[]).is_err());
    let duplicate = vec![
        SnapshotFile {
            version: "2.0.0".to_owned(),
            file_name: "v2.0.0.json".to_owned(),
        },
        SnapshotFile {
            version: "2.0.0".to_owned(),
            file_name: "v2.0.0.json".to_owned(),
        },
    ];
    assert!(render_snapshots_module(&duplicate).is_err());

    let mismatched = vec![SnapshotFile {
        version: "2.0.0".to_owned(),
        file_name: "v2.0.1.json".to_owned(),
    }];
    assert!(render_snapshots_module(&mismatched).is_err());
}

#[test]
fn parse_snapshots_rejects_empty_duplicate_and_malformed_snapshots() {
    let good = valid_snapshot_json("2.0.0", "assets/fixture/file.bin");
    let parsed = parse_snapshots(&[("2.0.0", &good)]).unwrap();
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed["2.0.0"][0].origin_key, "assets/fixture/file.bin");

    assert!(matches!(
        parse_snapshots(&[]),
        Err(PinsError::SnapshotsEmpty)
    ));
    assert!(matches!(
        parse_snapshots(&[("2.0.0", &good), ("2.0.0", &good)]),
        Err(PinsError::SnapshotDuplicateRelease { .. })
    ));
    assert!(matches!(
        parse_snapshots(&[("2.0.0", "not json")]),
        Err(PinsError::SnapshotParse { .. })
    ));
    assert!(matches!(
        parse_snapshots(&[("2.0.1", &good)]),
        Err(PinsError::SnapshotVersionMismatch { .. })
    ));

    let bad_schema = good.replace(r#""schema_version":1"#, r#""schema_version":2"#);
    assert!(matches!(
        parse_snapshots(&[("2.0.0", &bad_schema)]),
        Err(PinsError::SnapshotSchemaVersion { .. })
    ));

    let extra_field = good.replace(
        r#""schema_version":1"#,
        r#""schema_version":1,"unexpected":true"#,
    );
    assert!(matches!(
        parse_snapshots(&[("2.0.0", &extra_field)]),
        Err(PinsError::SnapshotParse { .. })
    ));

    let empty_hosts = good.replace(r#"["github.com"]"#, "[]");
    assert!(matches!(
        parse_snapshots(&[("2.0.0", &empty_hosts)]),
        Err(PinsError::SnapshotInvalid { .. })
    ));

    let blank_host = good.replace(r#"["github.com"]"#, r#"[" github.com "]"#);
    assert!(matches!(
        parse_snapshots(&[("2.0.0", &blank_host)]),
        Err(PinsError::SnapshotInvalid { .. })
    ));

    let empty_pins = r#"{"schema_version":1,"release_version":"2.0.0","non_origin_upstream_hosts":["github.com"],"origin_pins":[]}"#;
    assert!(matches!(
        parse_snapshots(&[("2.0.0", empty_pins)]),
        Err(PinsError::SnapshotInvalid { .. })
    ));

    let bad_sha = good.replace(&"a".repeat(64), "NOT-HEX");
    assert!(matches!(
        parse_snapshots(&[("2.0.0", &bad_sha)]),
        Err(PinsError::SnapshotInvalid { .. })
    ));

    let blank_key = good.replace("assets/fixture/file.bin", " ");
    assert!(matches!(
        parse_snapshots(&[("2.0.0", &blank_key)]),
        Err(PinsError::SnapshotInvalid { .. })
    ));

    let dup_key = format!(
        r#"{{"schema_version":1,"release_version":"2.0.0","non_origin_upstream_hosts":["github.com"],"origin_pins":[{{"origin_key":"assets/a","sha256":"{}","unit":"u"}},{{"origin_key":"assets/a","sha256":"{}","unit":"u"}}]}}"#,
        "a".repeat(64),
        "b".repeat(64)
    );
    assert!(matches!(
        parse_snapshots(&[("2.0.0", &dup_key)]),
        Err(PinsError::SnapshotDuplicateOriginKey { .. })
    ));
}

#[test]
fn owner_expectations_parser_rejects_malformed_duplicate_and_unsorted_inputs() {
    let valid = format!(
        r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":"assets/k","head_unreleased":true,"releases":["2.0.0","2.0.10","2.0.2"]}}]}}"#
    );
    assert!(parse_owner_expectations(&valid).is_ok());

    for bad in [
        "not json".to_owned(),
        r#"{"schema":"wrong/v1","entries":[{"origin_key":"assets/k","head_unreleased":true,"releases":["2.0.0"]}]}"#.to_owned(),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","extra":1,"entries":[{{"origin_key":"assets/k","head_unreleased":true,"releases":["2.0.0"]}}]}}"#
        ),
        format!(r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[]}}"#),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":"assets/k","head_unreleased":true,"releases":["2.0.0"]}},{{"origin_key":"assets/k","head_unreleased":false,"releases":["2.0.1"]}}]}}"#
        ),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":" assets/k ","head_unreleased":true,"releases":["2.0.0"]}}]}}"#
        ),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":"","head_unreleased":true,"releases":["2.0.0"]}}]}}"#
        ),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":"assets/k","releases":["2.0.0"]}}]}}"#
        ),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":"assets/k","head_unreleased":"yes","releases":["2.0.0"]}}]}}"#
        ),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":"assets/k","head_unreleased":false,"releases":[]}}]}}"#
        ),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":"assets/k","head_unreleased":true,"releases":["2.0.0","2.0.0"]}}]}}"#
        ),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":"assets/k","head_unreleased":true,"releases":["2.0.2","2.0.10"]}}]}}"#
        ),
        format!(
            r#"{{"schema":"{OWNER_EXPECTATIONS_SCHEMA}","entries":[{{"origin_key":"assets/k","head_unreleased":true,"releases":["2.0.01"]}}]}}"#
        ),
    ] {
        assert!(
            parse_owner_expectations(&bad).is_err(),
            "expected rejection for {bad}"
        );
    }
}

#[test]
fn owner_expectations_catch_missing_extra_head_and_future_without_key_cases() {
    let key = "assets/example/model.gguf";
    let other_key = "assets/example/other.bin";
    let historical = BTreeMap::from([
        ("2.0.0".to_owned(), vec![synthetic_pin(key)]),
        ("2.0.1".to_owned(), vec![synthetic_pin(key)]),
        // Future release without the tracked key.
        ("9.9.9".to_owned(), vec![synthetic_pin(other_key)]),
    ]);
    let supported = BTreeSet::from(["2.0.0".to_owned(), "2.0.1".to_owned(), "9.9.9".to_owned()]);

    // Future release without key while HEAD still pins key.
    let head_with_key = vec![synthetic_pin(key)];
    let actual_with_head = assess_prune_from_inputs(key, &supported, &historical, &head_with_key);
    let exact_with_head = OwnerExpectation {
        origin_key: key.to_owned(),
        head_unreleased: true,
        releases: vec!["2.0.0".to_owned(), "2.0.1".to_owned()],
    };
    assert_eq!(actual_with_head, expected_assessment(&exact_with_head));

    // Missing release owner in expectations fails comparison.
    let missing_release = OwnerExpectation {
        origin_key: key.to_owned(),
        head_unreleased: true,
        releases: vec!["2.0.0".to_owned()],
    };
    assert_ne!(actual_with_head, expected_assessment(&missing_release));

    // Extra release owner (wrongly listing future release without key) fails comparison.
    let extra_release = OwnerExpectation {
        origin_key: key.to_owned(),
        head_unreleased: true,
        releases: vec!["2.0.0".to_owned(), "2.0.1".to_owned(), "9.9.9".to_owned()],
    };
    assert_ne!(actual_with_head, expected_assessment(&extra_release));

    // HEAD expectation flipped false while HEAD pins key fails comparison.
    let missing_head = OwnerExpectation {
        origin_key: key.to_owned(),
        head_unreleased: false,
        releases: vec!["2.0.0".to_owned(), "2.0.1".to_owned()],
    };
    assert_ne!(actual_with_head, expected_assessment(&missing_head));

    // Future release without key after HEAD also dropped key.
    let head_without_key = vec![synthetic_pin(other_key)];
    let actual_without_head =
        assess_prune_from_inputs(key, &supported, &historical, &head_without_key);
    assert_eq!(actual_without_head, expected_assessment(&missing_head));
    assert_ne!(actual_without_head, expected_assessment(&exact_with_head));

    // HEAD-only key (not in any release) stays distinct from release owners.
    let head_only_key = "assets/example/unreleased.bin";
    let head_only = vec![synthetic_pin(head_only_key)];
    let actual_head_only =
        assess_prune_from_inputs(head_only_key, &supported, &historical, &head_only);
    let expect_head_only = OwnerExpectation {
        origin_key: head_only_key.to_owned(),
        head_unreleased: true,
        releases: Vec::new(),
    };
    assert_eq!(actual_head_only, expected_assessment(&expect_head_only));
    assert_ne!(actual_head_only, PruneAssessment::Prunable);
}

#[test]
fn pre_v2_depublication_exception_stays_distinct_from_v2_and_head_ownership() {
    let key = APPROVED_PRE_V2_DEPUBLICATION;
    let v1_only_history = BTreeMap::from([("1.0.12".to_owned(), vec![synthetic_pin(key)])]);
    let supported_v1 = BTreeSet::from(["1.0.12".to_owned()]);
    let filtered_v1 = filter_supported_for_current_policy(key, &supported_v1);
    assert_eq!(
        assess_prune_from_inputs(key, &filtered_v1, &v1_only_history, &[]),
        PruneAssessment::Prunable
    );
    assert_eq!(
        assess_prune_from_inputs(key, &supported_v1, &v1_only_history, &[]),
        PruneAssessment::PinnedBy {
            owners: vec![PinOwner::Release("1.0.12".to_owned())],
        }
    );

    // Any v2+ release pinning the archive remains protected under current policy.
    let v1_and_v2_history = BTreeMap::from([
        ("1.0.12".to_owned(), vec![synthetic_pin(key)]),
        ("2.0.0".to_owned(), vec![synthetic_pin(key)]),
    ]);
    let supported_v1_v2 = BTreeSet::from(["1.0.12".to_owned(), "2.0.0".to_owned()]);
    let filtered_v1_v2 = filter_supported_for_current_policy(key, &supported_v1_v2);
    assert_eq!(
        assess_prune_from_inputs(key, &filtered_v1_v2, &v1_and_v2_history, &[]),
        PruneAssessment::PinnedBy {
            owners: vec![PinOwner::Release("2.0.0".to_owned())],
        }
    );

    // HEAD pinning the archive remains protected as HeadUnreleased.
    let head = vec![synthetic_pin(key)];
    assert_eq!(
        assess_prune_from_inputs(key, &filtered_v1, &v1_only_history, &head),
        PruneAssessment::PinnedBy {
            owners: vec![PinOwner::HeadUnreleased],
        }
    );
}
