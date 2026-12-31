// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sha2::{Digest, Sha256};
use tempfile::TempDir;

use crate::catalog::{
    AdapterKind, CatalogError, FamilyDescriptor, HelperProtocol, INDIC_600M_EXT2_FAMILY_ID,
    INDIC_600M_EXT2_R1_HI_PROFILE_ID, INDIC_600M_EXT2_R1_NOTICE_BYTES,
    INDIC_600M_EXT2_R1_RECIPE_TOML, INDIC_600M_EXT2_R1_TE_PROFILE_ID, MemberRole,
    NARA_SAR_EXT2_FAMILY_ID, PATHUMMA_0_6B_EXT2_FAMILY_ID, PackMember, ProfileDescriptor,
    SpeechPackCatalog, X_ASR_ZH_EN_EXT2_FAMILY_ID,
};
use crate::disk::{DiskSpaceProvider, compute_pack_plan};
use crate::installer::{
    ActiveJob, ActiveJobPhase, ActiveJobProgress, FetchAuthority, HostSpeechPackConfig,
    HostSpeechPackManager, JOB_PROGRESS_PERSIST_INTERVAL, JobOrigin, JobProgressTracker,
    ProductionFetchAuthority, SpeechPackError, StaticMeteredProvider,
};
use crate::paths::SpeechPackPaths;
use crate::policy::{StoreError, parse_state_bytes};
use crate::types::{
    HostPackReadinessState, JournalScope, JournalSpeechIntent, MeteredConnectionState,
    MeteredOverride, NoticeSource, PackDemand, format_operation_id, journal_binding_id_for_path,
    parse_operation_id,
};

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn te_demand() -> PackDemand {
    PackDemand::new(
        "te",
        INDIC_600M_EXT2_FAMILY_ID,
        INDIC_600M_EXT2_R1_TE_PROFILE_ID,
    )
}

#[cfg(all(feature = "full-tests", feature = "runtime-fetch-test"))]
fn hi_demand() -> PackDemand {
    PackDemand::new(
        "hi",
        INDIC_600M_EXT2_FAMILY_ID,
        INDIC_600M_EXT2_R1_HI_PROFILE_ID,
    )
}

fn scope(inst: &str, journal: &str) -> JournalScope {
    JournalScope::new(inst, journal)
}

fn auto_intent() -> JournalSpeechIntent {
    JournalSpeechIntent {
        auto_download: true,
        opted_out: false,
    }
}

fn manual_intent() -> JournalSpeechIntent {
    JournalSpeechIntent {
        auto_download: false,
        opted_out: false,
    }
}

fn opted_out_intent() -> JournalSpeechIntent {
    JournalSpeechIntent {
        auto_download: true,
        opted_out: true,
    }
}

fn snapshot_tree(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    if !root.exists() {
        return out;
    }
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let rel = path.strip_prefix(base).unwrap_or(&path).to_path_buf();
            if path.is_dir() {
                out.insert(rel, None);
                walk(base, &path, out);
            } else {
                out.insert(rel, fs::read(&path).ok());
            }
        }
    }
    out.insert(PathBuf::from("."), None);
    walk(root, root, &mut out);
    out
}

#[derive(Clone, Copy)]
struct FixedDisk {
    available: u64,
    same_vol: bool,
}

impl DiskSpaceProvider for FixedDisk {
    fn available_bytes(&self, _path: &Path) -> io::Result<u64> {
        Ok(self.available)
    }

    fn same_volume(&self, _a: &Path, _b: &Path) -> io::Result<bool> {
        Ok(self.same_vol)
    }
}

// -----------------------------------------------------------------------------
// Pure unit tests (default `cargo test` — ZERO sockets, ZERO child processes)
// -----------------------------------------------------------------------------

#[test]
fn compiled_indic_catalog_validates_with_derived_subtotal_notice_and_deterministic_digest() {
    let catalog = SpeechPackCatalog::compiled().expect("compiled catalog valid");
    let indic = catalog
        .family(INDIC_600M_EXT2_FAMILY_ID)
        .expect("indic family present");

    assert_eq!(indic.unit, "speech-indic-600m-ext2");
    assert_eq!(indic.revision, "r1");
    assert_eq!(indic.adapter, AdapterKind::SherpaNemoCtcV1);
    assert_eq!(indic.helper_protocol, HelperProtocol::SpeechWorkerV1);
    assert_eq!(indic.members.len(), 5);

    // Derive expected model subtotal from non-notice members (no brittle pin-echo).
    let expected_model_sum: u64 = indic
        .members
        .iter()
        .filter(|m| m.role != MemberRole::Notice)
        .map(|m| m.size_bytes)
        .sum();
    assert_eq!(indic.model_bytes(), expected_model_sum);
    assert_eq!(
        indic.notices_bytes(),
        INDIC_600M_EXT2_R1_NOTICE_BYTES.len() as u64
    );

    let notice_member = indic
        .members
        .iter()
        .find(|m| m.filename == "NOTICE.txt" && m.role == MemberRole::Notice)
        .expect("NOTICE.txt member");
    assert_eq!(
        notice_member.sha256,
        sha256_hex(INDIC_600M_EXT2_R1_NOTICE_BYTES)
    );

    assert!(
        indic
            .profile_for_demand(INDIC_600M_EXT2_R1_HI_PROFILE_ID, "hi")
            .is_some()
    );
    assert!(
        indic
            .profile_for_demand(INDIC_600M_EXT2_R1_TE_PROFILE_ID, "te")
            .is_some()
    );

    let d1 = indic.descriptor_digest();
    let mut reordered = indic.clone();
    reordered.members.reverse();
    reordered.profiles.reverse();
    assert_eq!(d1.len(), 64);
    assert!(d1.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
    assert_eq!(d1, reordered.descriptor_digest());

    let gen_inv = indic.to_artifact_generation().expect("generation");
    assert_eq!(gen_inv.files.len(), 5);
    assert_eq!(gen_inv.identity["descriptor_digest"], d1);
}

#[test]
fn catalog_validation_rejects_unsafe_filenames_digests_roles_and_unknown_fields() {
    let base = FamilyDescriptor::from_toml_str(INDIC_600M_EXT2_R1_RECIPE_TOML).expect("base");

    let mut bad = base.clone();
    bad.schema = 2;
    assert!(matches!(
        bad.validate(),
        Err(CatalogError::UnsupportedSchema(2))
    ));

    let unknown_field = format!("{INDIC_600M_EXT2_R1_RECIPE_TOML}\nextra_unknown = 42\n");
    assert!(matches!(
        FamilyDescriptor::from_toml_str(&unknown_field),
        Err(CatalogError::ParseToml(_))
    ));

    for unsafe_name in [
        "../escape.onnx",
        "/etc/passwd",
        "sub/file.onnx",
        "sub\\file.onnx",
        "C:evil.onnx",
        ".hidden",
        "trailing.",
        "trailing ",
    ] {
        let mut bad = base.clone();
        bad.members[0].filename = unsafe_name.to_owned();
        bad.members[0].origin_key = format!("assets/{}/{}/{}", bad.unit, bad.revision, unsafe_name);
        assert!(
            bad.validate().is_err(),
            "must reject filename {unsafe_name:?}"
        );
    }

    let mut dup = base.clone();
    dup.members.push(dup.members[3].clone());
    assert!(dup.validate().is_err());

    let mut case_collide = base.clone();
    let mut collided = case_collide.members[4].clone();
    collided.filename = "notice.txt".to_owned();
    collided.origin_key = format!("assets/{}/{}/notice.txt", base.unit, base.revision);
    case_collide.members.push(collided);
    assert!(case_collide.validate().is_err());

    let mut upper_sha = base.clone();
    upper_sha.members[0].sha256 = upper_sha.members[0].sha256.to_ascii_uppercase();
    assert!(upper_sha.validate().is_err());

    let mut short_sha = base.clone();
    short_sha.members[0].sha256 = "abcd".to_owned();
    assert!(short_sha.validate().is_err());

    let mut zero = base.clone();
    zero.members[0].size_bytes = 0;
    assert!(zero.validate().is_err());

    let mut no_notice = base.clone();
    no_notice.members.retain(|m| m.role != MemberRole::Notice);
    assert!(no_notice.validate().is_err());

    let mut no_tok = base.clone();
    no_tok.members.retain(|m| m.role != MemberRole::Tokenizer);
    assert!(no_tok.validate().is_err());

    let mut bad_profile = base.clone();
    bad_profile.profiles[0].graph_member = "missing.onnx".to_owned();
    assert!(bad_profile.validate().is_err());

    let mut dup_prof = base.clone();
    dup_prof.profiles.push(ProfileDescriptor {
        profile_id: base.profiles[0].profile_id.clone(),
        language_tag: "mr".to_owned(),
        graph_member: "hi.int8.onnx".to_owned(),
        decoder_member: None,
        joiner_member: None,
    });
    assert!(dup_prof.validate().is_err());

    let mut dup_lang = base.clone();
    dup_lang.profiles.push(ProfileDescriptor {
        profile_id: "indic-600m-ext2-r1-hi-alt".to_owned(),
        language_tag: "hi".to_owned(),
        graph_member: "hi.int8.onnx".to_owned(),
        decoder_member: None,
        joiner_member: None,
    });
    assert!(dup_lang.validate().is_err());

    let mut bad_key = base.clone();
    bad_key.members[0].origin_key = "other/path/weights.bin".to_owned();
    assert!(bad_key.validate().is_err());

    // This pack's helper isn't told the language, so only the two made for it are admitted.
    let mut other_language =
        FamilyDescriptor::from_toml_str(crate::VI_NANO_EXT_R1_RECIPE_TOML).expect("vi");
    other_language.profiles[0].language_tag = "tr".to_owned();
    assert!(other_language.validate().is_err());
}

#[test]
fn os_account_paths_separate_cache_from_state_and_journal_scope_normalizes_paths() {
    let linux_default = SpeechPackPaths::for_linux_env(Path::new("/home/alice"), None, None);
    assert_eq!(
        linux_default.cache_root,
        PathBuf::from("/home/alice/.cache/solstone-journal/speech-packs")
    );
    assert_eq!(
        linux_default.state_root,
        PathBuf::from("/home/alice/.local/share/solstone-journal/speech-packs")
    );
    assert_ne!(linux_default.cache_root, linux_default.state_root);

    let linux_xdg = SpeechPackPaths::for_linux_env(
        Path::new("/home/alice"),
        Some(Path::new("/var/cache/alice")),
        Some(Path::new("/var/data/alice")),
    );
    assert_eq!(
        linux_xdg.cache_root,
        PathBuf::from("/var/cache/alice/solstone-journal/speech-packs")
    );
    assert_eq!(
        linux_xdg.state_root,
        PathBuf::from("/var/data/alice/solstone-journal/speech-packs")
    );

    let mac = SpeechPackPaths::for_macos_home(Path::new("/Users/alice"));
    assert_eq!(
        mac.cache_root,
        PathBuf::from("/Users/alice/Library/Caches/solstone-journal/speech-packs")
    );
    assert_eq!(
        mac.state_root,
        PathBuf::from("/Users/alice/Library/Application Support/solstone-journal/speech-packs")
    );

    let win_base = Path::new("C:/Users/alice/AppData/Local/solstone-journal");
    let win = SpeechPackPaths::for_windows_journal_root(win_base);
    assert_eq!(win.cache_root, win_base.join("cache").join("speech-packs"));
    assert_eq!(win.state_root, win_base.join("speech-packs"));
    assert!(
        !win.cache_root
            .components()
            .any(|c| c.as_os_str() == "solstone")
    );
    assert!(
        !win.state_root
            .components()
            .any(|c| c.as_os_str() == "solstone")
    );

    let fetch = win.fetch_member_destination(
        "27dfadda9f0c738eae113128054a8be5f278786f34544ef6be1c2b731a567a52",
        "indic-conformer-600m.int8.weights",
    );
    assert!(
        fetch.ends_with(
            Path::new(".fetch")
                .join("27dfadda9f0c")
                .join("indic-conformer-600m.int8.weights")
        )
    );

    // JournalScope::from_journal_path produces identical opaque 64-hex IDs across
    // trailing slashes, symlinks (Unix), and Windows verbatim prefixes, with zero raw path bytes.
    let tmp = TempDir::new().expect("tempdir");
    let real_journal = tmp.path().join("my-private-journal-dir");
    fs::create_dir_all(&real_journal).expect("mkdir");
    let scope_a = JournalScope::from_journal_path("inst-1", &real_journal).expect("scope a");
    assert_eq!(scope_a.journal_id.len(), 64);
    assert!(
        scope_a
            .journal_id
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    );
    assert!(!scope_a.journal_id.contains("my-private-journal-dir"));

    let with_trailing = PathBuf::from(format!(
        "{}{}",
        real_journal.display(),
        std::path::MAIN_SEPARATOR
    ));
    let scope_trailing =
        JournalScope::from_journal_path("inst-1", &with_trailing).expect("scope trailing");
    assert_eq!(scope_a, scope_trailing);

    let other_journal = tmp.path().join("other-journal");
    fs::create_dir_all(&other_journal).expect("mkdir other");
    let scope_other =
        JournalScope::from_journal_path("inst-1", &other_journal).expect("scope other");
    assert_ne!(scope_a.journal_id, scope_other.journal_id);

    #[cfg(unix)]
    {
        let link = tmp.path().join("journal-symlink");
        std::os::unix::fs::symlink(&real_journal, &link).expect("symlink");
        let scope_link = JournalScope::from_journal_path("inst-1", &link).expect("scope link");
        assert_eq!(scope_a, scope_link);
        let binding_via_link = journal_binding_id_for_path(&link).expect("binding via link");
        assert_eq!(
            JournalScope::new("inst-1", binding_via_link),
            scope_a,
            "1B journal_binding_id_for_path and 2A JournalScope::from_journal_path must match bit-for-bit"
        );
    }
    #[cfg(windows)]
    {
        let canonical = fs::canonicalize(&real_journal).expect("canonicalize");
        let scope_verbatim =
            JournalScope::from_journal_path("inst-1", &canonical).expect("scope verbatim");
        assert_eq!(scope_a, scope_verbatim);
        let binding_verbatim = journal_binding_id_for_path(&canonical).expect("binding verbatim");
        assert_eq!(JournalScope::new("inst-1", binding_verbatim), scope_a);
    }

    // Wire operation_id formatting/parsing validation.
    assert_eq!(format_operation_id(42), "op:42");
    assert_eq!(parse_operation_id("op:42"), Some(42));
    assert_eq!(parse_operation_id(""), None);
    assert_eq!(parse_operation_id("   "), None);
    assert_eq!(parse_operation_id("op:0"), None);
    assert_eq!(parse_operation_id("op:-1"), None);
    assert_eq!(parse_operation_id("42"), None);
}

fn current_host_is_speech_pack_qualified() -> bool {
    matches!(
        (std::env::consts::OS, std::env::consts::ARCH),
        ("linux", "x86_64" | "aarch64") | ("macos", "aarch64") | ("windows", "x86_64" | "aarch64")
    )
}

/// Whether this computer downloads the pack. The Cohere model has one pack for Apple silicon and
/// another for everything else.
fn this_host_downloads(family_id: &str) -> bool {
    let fits = match family_id {
        crate::COHERE_NANO_COREML_FAMILY_ID => cfg!(target_os = "macos"),
        crate::COHERE_NANO_EXT_FAMILY_ID => !cfg!(target_os = "macos"),
        _ => true,
    };
    fits && current_host_is_speech_pack_qualified()
}

#[test]
fn production_authority_admits_only_qualified_hosts_and_rejects_unadmitted_keys_and_pin_mismatches()
{
    let catalog = SpeechPackCatalog::compiled().expect("compiled");
    let auth = ProductionFetchAuthority;
    for family_id in [
        INDIC_600M_EXT2_FAMILY_ID,
        X_ASR_ZH_EN_EXT2_FAMILY_ID,
        PATHUMMA_0_6B_EXT2_FAMILY_ID,
        NARA_SAR_EXT2_FAMILY_ID,
        crate::PERKUTUT_0_6B_EXT2_FAMILY_ID,
        crate::COHERE_NANO_EXT_FAMILY_ID,
        crate::COHERE_NANO_COREML_FAMILY_ID,
        crate::JA_HAAS_FAMILY_ID,
    ] {
        let family = catalog
            .family(family_id)
            .unwrap_or_else(|| panic!("missing compiled family {family_id}"));
        for member in &family.members {
            if this_host_downloads(family_id) {
                let handle = auth.mint_member(&family.unit, member).unwrap_or_else(|e| {
                    panic!(
                        "qualified host must mint pinned {family_id} member {}: {e}",
                        member.filename
                    )
                });
                assert_eq!(handle.unit(), family.unit);
                assert_eq!(handle.origin_key(), member.origin_key);
                assert_eq!(handle.sha256(), member.sha256);
                assert_eq!(handle.size_bytes(), member.size_bytes);
            } else {
                let err = auth
                    .mint_member(&family.unit, member)
                    .expect_err("a host that doesn't use the pack must fail closed");
                assert!(matches!(
                    err,
                    SpeechPackError::MintRefused(solstone_core_assets::FetchMintError::NotFetched)
                ));
            }
        }
    }

    let unadmitted = PackMember {
        filename: "unadmitted.bin".to_owned(),
        role: MemberRole::Weights,
        origin_key: "assets/speech-unadmitted/r1/unadmitted.bin".to_owned(),
        size_bytes: 16,
        sha256: "0".repeat(64),
    };
    let err = auth
        .mint_member("speech-unadmitted", &unadmitted)
        .expect_err("unadmitted key must always fail closed");
    assert!(matches!(
        err,
        SpeechPackError::MintRefused(solstone_core_assets::FetchMintError::NotFetched)
    ));

    if let Some(admitted) = solstone_core_assets::catalog().iter().find(|row| {
        solstone_core_assets::mint_runtime_fetch(&solstone_core_assets::RuntimeFetchQuery {
            origin_key: Some(row.origin_key),
            ..Default::default()
        })
        .is_ok()
    }) {
        let tampered = PackMember {
            filename: admitted.filename.to_owned(),
            role: MemberRole::Weights,
            origin_key: admitted.origin_key.to_owned(),
            size_bytes: admitted.size_bytes + 1,
            sha256: admitted.sha256.to_owned(),
        };
        let err = auth
            .mint_member(admitted.unit, &tampered)
            .expect_err("mismatched size must fail with MintPinMismatch");
        assert!(matches!(err, SpeechPackError::MintPinMismatch { .. }));
    }
}

#[test]
fn offline_plan_reports_nullable_totals_until_runtime_bytes_known() {
    let tmp = TempDir::new().expect("tempdir");
    let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
    let catalog = SpeechPackCatalog::compiled().expect("compiled");
    let indic = catalog.family(INDIC_600M_EXT2_FAMILY_ID).expect("indic");
    let disk = FixedDisk {
        available: 20_000_000_000,
        same_vol: true,
    };

    let unknown_rt = compute_pack_plan(&paths, indic, None, 512 * 1024 * 1024, false, &disk, None);
    assert_eq!(unknown_rt.transfer.model_bytes, Some(indic.model_bytes()));
    assert_eq!(
        unknown_rt.transfer.notices_bytes,
        Some(INDIC_600M_EXT2_R1_NOTICE_BYTES.len() as u64)
    );
    assert_eq!(unknown_rt.transfer.runtime_bytes, None);
    assert_eq!(unknown_rt.transfer.incremental_bytes, None);
    assert_eq!(unknown_rt.transfer.bytes_total, None);
    assert!(!unknown_rt.transfer.total_bytes_complete);
    assert!(unknown_rt.has_enough_disk_space());

    let known_rt = compute_pack_plan(
        &paths,
        indic,
        Some(7_321_275),
        512 * 1024 * 1024,
        false,
        &disk,
        None,
    );
    assert_eq!(known_rt.transfer.runtime_bytes, Some(7_321_275));
    assert_eq!(
        known_rt.transfer.incremental_bytes,
        Some(indic.total_member_bytes() + 7_321_275)
    );
    assert_eq!(
        known_rt.transfer.bytes_total,
        Some(indic.total_member_bytes() + 7_321_275)
    );
    assert!(known_rt.transfer.total_bytes_complete);
    assert!(!paths.cache_root.exists());
    assert!(!paths.state_root.exists());
}

#[test]
fn constructor_and_read_only_apis_perform_zero_fs_mutations_and_clean_host_intent_applies() {
    let tmp = TempDir::new().expect("tempdir");
    let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
    let before = snapshot_tree(tmp.path());

    let catalog = SpeechPackCatalog::compiled().expect("compiled");
    let mgr = HostSpeechPackManager::new(HostSpeechPackConfig::new(
        paths.clone(),
        scope("inst-ro", "journal-a"),
        catalog,
    ));

    // Read-only verbs create zero files/dirs/.lock sidecars on missing roots.
    let snap_auto = mgr.probe(&te_demand(), auto_intent());
    if current_host_is_speech_pack_qualified() {
        assert_eq!(snap_auto.state, HostPackReadinessState::NotInstalledAuto);
        assert_eq!(snap_auto.reason_code, None);
    } else {
        assert_eq!(snap_auto.state, HostPackReadinessState::TargetUnsupported);
        assert_eq!(
            snap_auto.reason_code.as_deref(),
            Some("component_not_fetched")
        );
    }
    assert_eq!(snap_auto.disk_used_bytes, 0);
    assert_eq!(snap_auto.reclaimable_bytes, 0);
    assert!(!snap_auto.shared_with_other_languages);
    assert!(!snap_auto.shared_with_other_journals);
    assert!(!snap_auto.rollback_available);
    assert!(snap_auto.notices_available);

    let snap_opted_out = mgr.probe(&te_demand(), opted_out_intent());
    assert_eq!(snap_opted_out.state, HostPackReadinessState::Suppressed);
    assert_eq!(
        snap_opted_out.reason_code.as_deref(),
        Some("journal_opted_out")
    );

    let _ = mgr.plan(&te_demand()).expect("plan");
    let acct = mgr.storage_accounting(&te_demand()).expect("accounting");
    assert_eq!(acct.installed_bytes, 0);
    assert_eq!(acct.reclaimable_bytes, 0);
    assert!(!acct.shared_with_other_journals);
    assert_eq!(mgr.total_disk_used_bytes().expect("total"), 0);
    assert!(
        mgr.pending_cold_cancel_receipts()
            .expect("pending")
            .is_empty()
    );
    let notice = mgr.read_notices(&te_demand()).expect("catalog notice");
    assert_eq!(notice.source, NoticeSource::CatalogEmbedded);
    assert_eq!(
        notice.size_bytes,
        INDIC_600M_EXT2_R1_NOTICE_BYTES.len() as u64
    );

    // Refused ensure_demand (either by opt-out or an unadmitted target authority) leaves zero
    // phantom claimants and zero filesystem writes.
    for request in [
        HostSpeechPackManager::ensure_demand,
        HostSpeechPackManager::claim_demand,
    ] {
        let refused_optout = request(&mgr, &te_demand(), opted_out_intent(), "unit-2");
        assert_eq!(refused_optout.state, HostPackReadinessState::Suppressed);
        assert_eq!(
            mgr.active_family_claimant_count(INDIC_600M_EXT2_FAMILY_ID),
            0
        );
        let refused_manual = request(&mgr, &te_demand(), manual_intent(), "unit-3");
        assert_eq!(
            refused_manual.state,
            if current_host_is_speech_pack_qualified() {
                HostPackReadinessState::NotInstalledManual
            } else {
                HostPackReadinessState::TargetUnsupported
            }
        );
        assert_eq!(
            mgr.active_family_claimant_count(INDIC_600M_EXT2_FAMILY_ID),
            0
        );
    }

    struct UnadmittedFetchAuthority;
    impl FetchAuthority for UnadmittedFetchAuthority {
        fn mint_member(
            &self,
            _unit: &str,
            _member: &PackMember,
        ) -> Result<solstone_core_assets::RuntimeFetchHandle, SpeechPackError> {
            Err(SpeechPackError::MintRefused(
                solstone_core_assets::FetchMintError::NotFetched,
            ))
        }
    }
    let mut refused_cfg = HostSpeechPackConfig::new(
        paths.clone(),
        scope("inst-ro", "journal-a"),
        SpeechPackCatalog::compiled().expect("compiled"),
    );
    refused_cfg.fetch_authority = Arc::new(UnadmittedFetchAuthority);
    let refused_mgr = HostSpeechPackManager::new(refused_cfg);
    for request in [
        HostSpeechPackManager::ensure_demand,
        HostSpeechPackManager::claim_demand,
    ] {
        let refused = request(&refused_mgr, &te_demand(), auto_intent(), "unit-1");
        assert_eq!(refused.state, HostPackReadinessState::TargetUnsupported);
        assert_eq!(
            refused_mgr.active_family_claimant_count(INDIC_600M_EXT2_FAMILY_ID),
            0
        );
    }

    // Unknown withdraw_demand is idempotent and never underflows.
    mgr.withdraw_demand(&te_demand(), "never-registered");
    mgr.withdraw_demand(&te_demand(), "never-registered");
    assert_eq!(
        mgr.active_claimant_count(INDIC_600M_EXT2_FAMILY_ID, INDIC_600M_EXT2_R1_TE_PROFILE_ID),
        0
    );

    assert_eq!(snapshot_tree(tmp.path()), before);
}

#[test]
fn future_schema_with_unknown_fields_and_corrupt_state_fail_closed_with_zero_writes() {
    let future_payload = br#"{"schema_version": 2, "brand_new_future_field": true}"#;
    assert!(matches!(
        parse_state_bytes(Path::new("state.json"), future_payload),
        Err(StoreError::UnsupportedFutureSchema(2))
    ));

    for (label, payload, expected_reason) in [
        (
            "future-schema-with-unknown-fields",
            br#"{"schema_version": 99, "future_feature": {"nested": 1}}"#.as_slice(),
            "unsupported_future_schema",
        ),
        ("empty-file", b"".as_slice(), "corrupt_state"),
        (
            "malformed-json",
            b"{not valid json".as_slice(),
            "corrupt_state",
        ),
        (
            "unknown-v1-field",
            br#"{"schema_version": 1, "legacy_host_policy": true}"#.as_slice(),
            "corrupt_state",
        ),
    ] {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        fs::create_dir_all(&paths.state_root).expect("mkdir state");
        fs::write(paths.state_file(), payload).expect("write state");
        let before = snapshot_tree(tmp.path());

        let mgr = HostSpeechPackManager::new(HostSpeechPackConfig::new(
            paths.clone(),
            scope("inst-1", "journal-1"),
            SpeechPackCatalog::compiled().expect("compiled"),
        ));

        let snap = mgr.probe(&te_demand(), auto_intent());
        assert_eq!(snap.state, HostPackReadinessState::Unknown, "{label}");
        assert_eq!(
            snap.reason_code.as_deref(),
            Some(expected_reason),
            "{label}"
        );

        for request in [
            HostSpeechPackManager::ensure_demand,
            HostSpeechPackManager::claim_demand,
        ] {
            let refused = request(&mgr, &te_demand(), auto_intent(), "c1");
            assert_eq!(refused.state, HostPackReadinessState::Unknown, "{label}");
            assert_eq!(
                mgr.active_family_claimant_count(INDIC_600M_EXT2_FAMILY_ID),
                0,
                "{label}"
            );
        }

        assert!(
            mgr.start_install(&te_demand(), MeteredOverride::DeferOnMetered)
                .is_err(),
            "{label}"
        );
        assert!(mgr.cancel_download(&te_demand(), None).is_err(), "{label}");
        assert!(mgr.remove_pack(&te_demand()).is_err(), "{label}");
        assert!(mgr.gc().is_err(), "{label}");
        assert!(mgr.reclaim_failed_partials().is_err(), "{label}");
        assert!(mgr.reconcile_startup().is_err(), "{label}");
        assert!(
            mgr.acquire_generation_lease(&te_demand(), auto_intent())
                .is_err(),
            "{label}"
        );
        assert!(mgr.storage_accounting(&te_demand()).is_err(), "{label}");
        assert!(mgr.total_disk_used_bytes().is_err(), "{label}");
        assert!(mgr.pending_cold_cancel_receipts().is_err(), "{label}");
        assert!(mgr.acknowledge_cancel_receipt("te", 1).is_err(), "{label}");
        assert!(mgr.read_notices(&te_demand()).is_err(), "{label}");

        // Zero bytes modified and zero lock sidecars created!
        assert_eq!(snapshot_tree(tmp.path()), before, "{label}");
    }
}

#[test]
fn metered_and_manual_clean_host_import_states_refuse_without_writes() {
    let tmp = TempDir::new().expect("tempdir");
    let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
    let mut cfg = HostSpeechPackConfig::new(
        paths,
        scope("inst-clean", "journal-imported"),
        SpeechPackCatalog::compiled().expect("compiled"),
    );
    cfg.metered_provider = Arc::new(StaticMeteredProvider(MeteredConnectionState::Metered));
    let mgr = HostSpeechPackManager::new(cfg);

    let snap = mgr.probe(&te_demand(), opted_out_intent());
    assert_eq!(snap.state, HostPackReadinessState::Suppressed);
    assert!(snap.metered_detection_supported);
    assert_eq!(snap.metered_connection, MeteredConnectionState::Metered);

    let snap_manual = mgr.probe(&te_demand(), manual_intent());
    if current_host_is_speech_pack_qualified() {
        assert_eq!(
            snap_manual.state,
            HostPackReadinessState::NotInstalledManual
        );
    } else {
        assert_eq!(snap_manual.state, HostPackReadinessState::TargetUnsupported);
    }
}

#[test]
fn job_progress_tracker_enforces_cadence_reset_completion_and_backoff() {
    use std::time::{Duration, Instant};

    let t0 = Instant::now();
    let interval = JOB_PROGRESS_PERSIST_INTERVAL;
    assert_eq!(interval, Duration::from_secs(1));

    // Successful job-start write at 256 KiB.
    let mut tracker = JobProgressTracker::new(interval, t0, 256 * 1024, true);

    // Suppresses repeated increasing chunks within < 1 s (both small and large deltas).
    assert!(!tracker.should_persist(t0 + Duration::from_millis(10), 320 * 1024, false));
    assert!(!tracker.should_persist(t0 + Duration::from_millis(999), 8 * 1024 * 1024, false));

    // Suppresses duplicate bytes even after >= 1 s or on member completion.
    assert!(!tracker.should_persist(t0 + Duration::from_secs(2), 256 * 1024, false));
    assert!(!tracker.should_persist(t0 + Duration::from_millis(50), 256 * 1024, true));

    // Permits once >= 1 s has elapsed and bytes advanced.
    let t1 = t0 + Duration::from_secs(1);
    assert!(tracker.should_persist(t1, 512 * 1024, false));
    tracker.record_attempt(t1, 512 * 1024, true);
    assert!(!tracker.should_persist(t1 + Duration::from_millis(100), 576 * 1024, false));

    // Permits member completion immediately (< 1 s) when bytes changed, then suppresses duplicate.
    let t2 = t1 + Duration::from_millis(200);
    assert!(tracker.should_persist(t2, 1024 * 1024, true));
    tracker.record_attempt(t2, 1024 * 1024, true);
    assert!(!tracker.should_persist(t2 + Duration::from_millis(1), 1024 * 1024, true));

    // Genuine prefix drop (e.g. HTTP 200 OK fallback) persists immediately once, then resumes
    // 1 s throttling on subsequent increasing chunks (including while still below prior peak).
    let t3 = t2 + Duration::from_millis(5);
    assert!(tracker.should_persist(t3, 64 * 1024, false));
    tracker.record_attempt(t3, 64 * 1024, true);
    assert!(!tracker.should_persist(t3 + Duration::from_millis(10), 128 * 1024, false));
    assert!(!tracker.should_persist(t3 + Duration::from_millis(500), 512 * 1024, false));

    // Failed prefix-drop reset write backs off for < 1 s on subsequent still-lower chunks,
    // then retries once >= 1 s elapses or on member completion.
    let t4 = t3 + Duration::from_secs(1);
    assert!(tracker.should_persist(t4, 512 * 1024, false));
    tracker.record_attempt(t4, 512 * 1024, true);
    let t5 = t4 + Duration::from_millis(5);
    assert!(tracker.should_persist(t5, 64 * 1024, false));
    tracker.record_attempt(t5, 64 * 1024, false);
    assert!(!tracker.should_persist(t5 + Duration::from_millis(50), 128 * 1024, false));
    assert!(!tracker.should_persist(t5 + Duration::from_millis(999), 192 * 1024, false));
    assert!(tracker.should_persist(t5 + Duration::from_secs(1), 192 * 1024, false));
    assert!(tracker.should_persist(t5 + Duration::from_millis(10), 256 * 1024, true));

    // Mid-transfer write failure keeps prior persisted bytes dirty, suppresses per-chunk retries
    // for < 1 s, and retries at >= 1 s or member completion (even with unchanged byte count).
    let t6 = t5 + Duration::from_secs(2);
    tracker.record_attempt(t6, 512 * 1024, true);
    let t7 = t6 + Duration::from_secs(1);
    assert!(tracker.should_persist(t7, 640 * 1024, false));
    tracker.record_attempt(t7, 640 * 1024, false);
    assert!(!tracker.should_persist(t7 + Duration::from_millis(50), 704 * 1024, false));
    assert!(tracker.should_persist(t7 + Duration::from_secs(1), 640 * 1024, false));
    assert!(tracker.should_persist(t7 + Duration::from_millis(10), 512 * 1024, true));

    // Job-start write failure leaves persisted bytes unset, suppresses immediate retries for
    // < 1 s, and retries at >= 1 s or member completion even if bytes equal the initial offset.
    let mut start_failed = JobProgressTracker::new(interval, t0, 256 * 1024, false);
    assert!(!start_failed.should_persist(t0 + Duration::from_millis(50), 256 * 1024, false));
    assert!(!start_failed.should_persist(t0 + Duration::from_millis(50), 320 * 1024, false));
    assert!(start_failed.should_persist(t0 + Duration::from_secs(1), 256 * 1024, false));
    assert!(start_failed.should_persist(t0 + Duration::from_millis(10), 256 * 1024, true));
    start_failed.record_attempt(t0 + Duration::from_secs(1), 256 * 1024, true);
    assert!(!start_failed.should_persist(t0 + Duration::from_secs(2), 256 * 1024, false));
}

#[test]
fn active_job_progress_starts_unset_and_transitions_atomically() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    let job = Arc::new(ActiveJob::new(JobOrigin::ExplicitInstall));
    assert_eq!(
        job.snapshot_progress(),
        ActiveJobProgress {
            phase: ActiveJobPhase::Downloading,
            bytes_received: None,
        }
    );

    job.set_downloading(128 * 1024);
    assert_eq!(
        job.snapshot_progress(),
        ActiveJobProgress {
            phase: ActiveJobPhase::Downloading,
            bytes_received: Some(128 * 1024),
        }
    );

    let done = Arc::new(AtomicBool::new(false));
    let writer_job = Arc::clone(&job);
    let writer_done = Arc::clone(&done);
    let writer = thread::spawn(move || {
        for _ in 0..10_000 {
            writer_job.set_downloading(64 * 1024);
            writer_job.set_verifying(1024 * 1024);
        }
        writer_done.store(true, Ordering::Release);
    });

    while !done.load(Ordering::Acquire) {
        let snap = job.snapshot_progress();
        match snap.phase {
            ActiveJobPhase::Downloading => {
                assert!(matches!(snap.bytes_received, Some(65536 | 131072)));
            }
            ActiveJobPhase::Verifying => {
                assert_eq!(
                    snap.bytes_received,
                    Some(1024 * 1024),
                    "in-process job progress must never tear phase against bytes_received"
                );
            }
        }
    }
    writer.join().expect("join writer");
    assert_eq!(
        job.snapshot_progress(),
        ActiveJobProgress {
            phase: ActiveJobPhase::Verifying,
            bytes_received: Some(1024 * 1024),
        }
    );
}

// -----------------------------------------------------------------------------
// Full-tests + runtime-fetch-test suite: loopback HTTP, resume, corruption,
// per-journal fencing on one installation, multi-release isolation, stale-op
// cancel receipts, update-cancel vs cold-cancel, paired-disconnect durability,
// one-shot metered override expiration, storage accounting, verified notices,
// rollback invariants, RAII leases, crash recovery, and spawned child processes.
// -----------------------------------------------------------------------------
#[cfg(all(test, feature = "full-tests"))]
#[cfg(feature = "runtime-fetch-test")]
mod full_suite {
    use super::*;

    use std::io::{BufRead, BufReader, Write};
    use std::net::{TcpListener, TcpStream};
    use std::process::Command;
    use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
    use std::sync::{Barrier, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use solstone_core_artifact_download::retained_prefix_bytes;
    use solstone_core_journal_io::{LockOptions, hold_lock};

    use crate::installer::{
        FileStageOps, FixtureFetchAuthority, LoopbackFetchTransport, NetworkMeteredProvider,
        PackReadinessProbe, WakeEvent, WakeSink, read_family_record,
    };
    use crate::policy::{JobRecord, read_job_read_only, read_state_read_only, write_job};
    use crate::types::{CancelOutcome, OperationKind, PackUpdateStatus};

    struct AtomicMeteredProvider {
        state: AtomicU8,
    }

    impl AtomicMeteredProvider {
        fn new(initial: MeteredConnectionState) -> Self {
            Self {
                state: AtomicU8::new(Self::encode(initial)),
            }
        }

        fn set(&self, state: MeteredConnectionState) {
            self.state.store(Self::encode(state), Ordering::Release);
        }

        fn encode(state: MeteredConnectionState) -> u8 {
            match state {
                MeteredConnectionState::Unmetered => 0,
                MeteredConnectionState::Metered => 1,
                MeteredConnectionState::Unknown => 2,
            }
        }
    }

    impl NetworkMeteredProvider for AtomicMeteredProvider {
        fn metered_state(&self) -> MeteredConnectionState {
            match self.state.load(Ordering::Acquire) {
                0 => MeteredConnectionState::Unmetered,
                1 => MeteredConnectionState::Metered,
                _ => MeteredConnectionState::Unknown,
            }
        }
    }

    #[derive(Clone)]
    enum KeyFault {
        Normal,
        TruncateFirst {
            limit: usize,
        },
        IgnoreRange200,
        InvalidContentRange,
        CorruptBody,
        OversizedBody,
        Status500,
        BarrierAndDrip {
            chunk_before_wait: usize,
            barrier: Arc<Barrier>,
            drip_delay: Duration,
        },
        SlowDrip {
            chunk_size: usize,
            delay: Duration,
            signal_file: Option<PathBuf>,
        },
        /// Switch a live `AtomicMeteredProvider` to `Metered` right after serving this key!
        FlipMeteredAfterServe {
            provider: Arc<AtomicMeteredProvider>,
        },
        /// Serve `200 OK` (ignoring `Range`), send `first_chunk`, signal `entered`, wait for
        /// `release`, and then stream the remainder at full speed.
        Barrier200IgnoreRange {
            first_chunk: usize,
            entered: Arc<Barrier>,
            release: Arc<Barrier>,
        },
        /// Honor `Range` (`206`) or `200`, send `prefix_bytes`, signal `entered`, wait for
        /// `release`, and then stream the remainder at full speed.
        BarrierAfterPrefix {
            prefix_bytes: usize,
            entered: Arc<Barrier>,
            release: Arc<Barrier>,
        },
        /// Send `chunk_before_sleep`, sleep `sleep_duration` to cross a periodic persistence tick,
        /// send `chunk_after_sleep`, signal `entered`, wait for `release`, then finish the body.
        PeriodicTickAndPause {
            chunk_before_sleep: usize,
            sleep_duration: Duration,
            chunk_after_sleep: usize,
            entered: Arc<Barrier>,
            release: Arc<Barrier>,
        },
    }

    struct LoopbackOriginServer {
        base_url: String,
        _blobs: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
        faults: Arc<Mutex<BTreeMap<String, KeyFault>>>,
        hits: Arc<Mutex<BTreeMap<String, usize>>>,
        range_headers: Arc<Mutex<Vec<(String, String)>>>,
        shutdown: Arc<AtomicBool>,
        addr: std::net::SocketAddr,
        handle: Option<thread::JoinHandle<()>>,
    }

    impl LoopbackOriginServer {
        fn start(blobs: BTreeMap<String, Vec<u8>>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
            let addr = listener.local_addr().expect("local_addr");
            let blobs = Arc::new(Mutex::new(blobs));
            let faults = Arc::new(Mutex::new(BTreeMap::new()));
            let hits = Arc::new(Mutex::new(BTreeMap::new()));
            let range_headers = Arc::new(Mutex::new(Vec::new()));
            let shutdown = Arc::new(AtomicBool::new(false));

            let b = Arc::clone(&blobs);
            let f = Arc::clone(&faults);
            let h = Arc::clone(&hits);
            let r = Arc::clone(&range_headers);
            let s = Arc::clone(&shutdown);
            let handle = thread::spawn(move || {
                for incoming in listener.incoming() {
                    if s.load(Ordering::Acquire) {
                        break;
                    }
                    let Ok(stream) = incoming else {
                        continue;
                    };
                    let b2 = Arc::clone(&b);
                    let f2 = Arc::clone(&f);
                    let h2 = Arc::clone(&h);
                    let r2 = Arc::clone(&r);
                    thread::spawn(move || serve_one(stream, b2, f2, h2, r2));
                }
            });

            Self {
                base_url: format!("http://127.0.0.1:{}", addr.port()),
                _blobs: blobs,
                faults,
                hits,
                range_headers,
                shutdown,
                addr,
                handle: Some(handle),
            }
        }

        fn set_fault(&self, origin_key: &str, fault: KeyFault) {
            self.faults
                .lock()
                .expect("faults")
                .insert(origin_key.to_owned(), fault);
        }

        fn clear_fault(&self, origin_key: &str) {
            self.faults.lock().expect("faults").remove(origin_key);
        }

        fn total_hits(&self) -> usize {
            self.hits.lock().expect("hits").values().sum()
        }

        fn hits_for(&self, origin_key: &str) -> usize {
            *self
                .hits
                .lock()
                .expect("hits")
                .get(origin_key)
                .unwrap_or(&0)
        }

        fn reset_hits(&self) {
            self.hits.lock().expect("hits").clear();
        }

        fn range_headers_for(&self, origin_key: &str) -> Vec<String> {
            self.range_headers
                .lock()
                .expect("ranges")
                .iter()
                .filter(|(k, _)| k == origin_key)
                .map(|(_, v)| v.clone())
                .collect()
        }
    }

    impl Drop for LoopbackOriginServer {
        fn drop(&mut self) {
            self.shutdown.store(true, Ordering::Release);
            let _ = TcpStream::connect(self.addr);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    fn serve_one(
        mut stream: TcpStream,
        blobs: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
        faults: Arc<Mutex<BTreeMap<String, KeyFault>>>,
        hits: Arc<Mutex<BTreeMap<String, usize>>>,
        range_headers: Arc<Mutex<Vec<(String, String)>>>,
    ) {
        let mut reader = BufReader::new(match stream.try_clone() {
            Ok(s) => s,
            Err(_) => return,
        });
        let mut req_line = String::new();
        if reader.read_line(&mut req_line).is_err() {
            return;
        }
        let path = req_line
            .split_whitespace()
            .nth(1)
            .unwrap_or("/")
            .trim_start_matches('/')
            .to_owned();
        let mut range_start: Option<usize> = None;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
                break;
            }
            if let Some((k, v)) = line.split_once(':')
                && k.trim().eq_ignore_ascii_case("range")
            {
                let v = v.trim().to_owned();
                range_headers
                    .lock()
                    .expect("ranges")
                    .push((path.clone(), v.clone()));
                if let Some(rest) = v.strip_prefix("bytes=")
                    && let Some((start, _)) = rest.split_once('-')
                    && let Ok(parsed) = start.parse::<usize>()
                {
                    range_start = Some(parsed);
                }
            }
        }

        let hit_no = {
            let mut h = hits.lock().expect("hits");
            let entry = h.entry(path.clone()).or_insert(0);
            *entry += 1;
            *entry
        };

        let body = {
            let guard = blobs.lock().expect("blobs");
            guard.get(&path).cloned()
        };
        let Some(body) = body else {
            let _ = write!(
                stream,
                "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            let _ = stream.flush();
            return;
        };

        let fault = faults
            .lock()
            .expect("faults")
            .get(&path)
            .cloned()
            .unwrap_or(KeyFault::Normal);

        match fault {
            KeyFault::Status500 => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
            }
            KeyFault::CorruptBody => {
                let mut bad = body;
                if let Some(first) = bad.first_mut() {
                    *first ^= 0xFF;
                }
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    bad.len()
                );
                let _ = stream.write_all(&bad);
            }
            KeyFault::OversizedBody => {
                let mut extra = body;
                extra.extend_from_slice(b"EXTRA-BYTES");
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    extra.len()
                );
                let _ = stream.write_all(&extra);
            }
            KeyFault::InvalidContentRange if range_start.is_some() => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 999-1000/1001\r\nContent-Length: 2\r\nConnection: close\r\n\r\nXX"
                );
            }
            KeyFault::TruncateFirst { limit } if hit_no == 1 => {
                let send = limit.min(body.len());
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&body[..send]);
                let _ = stream.flush();
            }
            KeyFault::IgnoreRange200 => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&body);
            }
            KeyFault::BarrierAndDrip {
                chunk_before_wait,
                barrier,
                drip_delay,
            } => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let first = chunk_before_wait.min(body.len());
                let _ = stream.write_all(&body[..first]);
                let _ = stream.flush();
                barrier.wait();
                for chunk in body[first..].chunks(1024) {
                    thread::sleep(drip_delay);
                    if stream.write_all(chunk).is_err() {
                        return;
                    }
                    let _ = stream.flush();
                }
            }
            KeyFault::SlowDrip {
                chunk_size,
                delay,
                signal_file,
            } => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let mut wrote_signal = false;
                for chunk in body.chunks(chunk_size.max(1)) {
                    if stream.write_all(chunk).is_err() {
                        return;
                    }
                    let _ = stream.flush();
                    if !wrote_signal && let Some(sig) = &signal_file {
                        let _ = fs::write(sig, b"streaming");
                        wrote_signal = true;
                    }
                    thread::sleep(delay);
                }
            }
            KeyFault::FlipMeteredAfterServe { provider } => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&body);
                let _ = stream.flush();
                provider.set(MeteredConnectionState::Metered);
            }
            KeyFault::Barrier200IgnoreRange {
                first_chunk,
                entered,
                release,
            } => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let first = first_chunk.min(body.len());
                let _ = stream.write_all(&body[..first]);
                let _ = stream.flush();
                entered.wait();
                release.wait();
                let _ = stream.write_all(&body[first..]);
            }
            KeyFault::BarrierAfterPrefix {
                prefix_bytes,
                entered,
                release,
            } => {
                let slice = if let Some(start) = range_start
                    && start < body.len()
                {
                    let s = &body[start..];
                    let _ = write!(
                        stream,
                        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len() - 1,
                        body.len(),
                        s.len()
                    );
                    s
                } else {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    &body[..]
                };
                let first = prefix_bytes.min(slice.len());
                let _ = stream.write_all(&slice[..first]);
                let _ = stream.flush();
                entered.wait();
                release.wait();
                let _ = stream.write_all(&slice[first..]);
            }
            KeyFault::PeriodicTickAndPause {
                chunk_before_sleep,
                sleep_duration,
                chunk_after_sleep,
                entered,
                release,
            } => {
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let first_end = chunk_before_sleep.min(body.len());
                let _ = stream.write_all(&body[..first_end]);
                let _ = stream.flush();
                thread::sleep(sleep_duration);
                let second_end = first_end.saturating_add(chunk_after_sleep).min(body.len());
                let _ = stream.write_all(&body[first_end..second_end]);
                let _ = stream.flush();
                entered.wait();
                release.wait();
                let _ = stream.write_all(&body[second_end..]);
            }
            KeyFault::Normal | KeyFault::TruncateFirst { .. } | KeyFault::InvalidContentRange => {
                if let Some(start) = range_start
                    && start < body.len()
                {
                    let slice = &body[start..];
                    let _ = write!(
                        stream,
                        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len() - 1,
                        body.len(),
                        slice.len()
                    );
                    let _ = stream.write_all(slice);
                } else {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(&body);
                }
            }
        }
        let _ = stream.flush();
    }

    struct FixturePack {
        descriptor: FamilyDescriptor,
        blobs: BTreeMap<String, Vec<u8>>,
        weights_key: String,
        hi_key: String,
        te_key: String,
    }

    fn build_fixture_pack(
        revision: &str,
        weights_bytes: Vec<u8>,
        hi_bytes: Vec<u8>,
        te_bytes: Vec<u8>,
        tokens_bytes: Vec<u8>,
    ) -> FixturePack {
        build_fixture_pack_with_notice(
            revision,
            weights_bytes,
            hi_bytes,
            te_bytes,
            tokens_bytes,
            INDIC_600M_EXT2_R1_NOTICE_BYTES.to_vec(),
        )
    }

    fn build_fixture_pack_with_notice(
        revision: &str,
        weights_bytes: Vec<u8>,
        hi_bytes: Vec<u8>,
        te_bytes: Vec<u8>,
        tokens_bytes: Vec<u8>,
        notice_bytes: Vec<u8>,
    ) -> FixturePack {
        let unit = "speech-indic-600m-ext2";
        let key = |f: &str| format!("assets/{unit}/{revision}/{f}");
        let weights_key = key("indic-conformer-600m.int8.weights");
        let hi_key = key("hi.int8.onnx");
        let te_key = key("te.int8.onnx");
        let tokens_key = key("tokens.txt");
        let notice_key = key("NOTICE.txt");

        let members = vec![
            PackMember {
                filename: "indic-conformer-600m.int8.weights".to_owned(),
                role: MemberRole::Weights,
                origin_key: weights_key.clone(),
                size_bytes: weights_bytes.len() as u64,
                sha256: sha256_hex(&weights_bytes),
            },
            PackMember {
                filename: "hi.int8.onnx".to_owned(),
                role: MemberRole::ModelGraph,
                origin_key: hi_key.clone(),
                size_bytes: hi_bytes.len() as u64,
                sha256: sha256_hex(&hi_bytes),
            },
            PackMember {
                filename: "te.int8.onnx".to_owned(),
                role: MemberRole::ModelGraph,
                origin_key: te_key.clone(),
                size_bytes: te_bytes.len() as u64,
                sha256: sha256_hex(&te_bytes),
            },
            PackMember {
                filename: "tokens.txt".to_owned(),
                role: MemberRole::Tokenizer,
                origin_key: tokens_key.clone(),
                size_bytes: tokens_bytes.len() as u64,
                sha256: sha256_hex(&tokens_bytes),
            },
            PackMember {
                filename: "NOTICE.txt".to_owned(),
                role: MemberRole::Notice,
                origin_key: notice_key.clone(),
                size_bytes: notice_bytes.len() as u64,
                sha256: sha256_hex(&notice_bytes),
            },
        ];

        let descriptor = FamilyDescriptor {
            schema: 1,
            family_id: INDIC_600M_EXT2_FAMILY_ID.to_owned(),
            unit: unit.to_owned(),
            revision: revision.to_owned(),
            upstream_repo: "Docglasses-AI/indic-conformer-600m-sherpa-onnx-int8".to_owned(),
            upstream_revision: "9fa6d9a76a863c4449935086f56155d3bc3994c1".to_owned(),
            upstream_base_repo: Some("ai4bharat/indic-conformer-600m-multilingual".to_owned()),
            upstream_base_revision: Some("2a77d305".to_owned()),
            adapter: AdapterKind::SherpaNemoCtcV1,
            helper_protocol: HelperProtocol::SpeechWorkerV1,
            sample_rate_hz: 16_000,
            max_window_samples: 240_000,
            expected_vocab_size: Some(257),
            expected_subsampling_factor: Some(8),
            profiles: vec![
                ProfileDescriptor {
                    profile_id: INDIC_600M_EXT2_R1_HI_PROFILE_ID.to_owned(),
                    language_tag: "hi".to_owned(),
                    graph_member: "hi.int8.onnx".to_owned(),
                    decoder_member: None,
                    joiner_member: None,
                },
                ProfileDescriptor {
                    profile_id: INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
                    language_tag: "te".to_owned(),
                    graph_member: "te.int8.onnx".to_owned(),
                    decoder_member: None,
                    joiner_member: None,
                },
            ],
            members,
        };
        descriptor.validate().expect("fixture descriptor valid");

        let mut blobs = BTreeMap::new();
        blobs.insert(weights_key.clone(), weights_bytes);
        blobs.insert(hi_key.clone(), hi_bytes);
        blobs.insert(te_key.clone(), te_bytes);
        blobs.insert(tokens_key, tokens_bytes);
        blobs.insert(notice_key, notice_bytes);

        FixturePack {
            descriptor,
            blobs,
            weights_key,
            hi_key,
            te_key,
        }
    }

    fn standard_r1() -> FixturePack {
        build_fixture_pack(
            "r1",
            vec![0x5Au8; 64 * 1024],
            vec![0x11u8; 8 * 1024],
            vec![0x22u8; 8 * 1024],
            b"tok0\ntok1\ntok2\n".to_vec(),
        )
    }

    fn standard_r2_shared_weights(r1_weights: Vec<u8>) -> FixturePack {
        build_fixture_pack(
            "r2",
            r1_weights,
            vec![0x33u8; 9 * 1024],
            vec![0x44u8; 9 * 1024],
            b"tok0\ntok1\ntok2\ntok3\n".to_vec(),
        )
    }

    struct TrackingProbe {
        calls: AtomicUsize,
        fail: AtomicBool,
        seen_paths: Mutex<Vec<PathBuf>>,
    }

    impl TrackingProbe {
        fn ok() -> Self {
            Self {
                calls: AtomicUsize::new(0),
                fail: AtomicBool::new(false),
                seen_paths: Mutex::new(Vec::new()),
            }
        }

        fn failing() -> Self {
            Self {
                calls: AtomicUsize::new(0),
                fail: AtomicBool::new(true),
                seen_paths: Mutex::new(Vec::new()),
            }
        }

        fn call_count(&self) -> usize {
            self.calls.load(Ordering::Acquire)
        }

        fn seen_paths(&self) -> Vec<PathBuf> {
            self.seen_paths.lock().expect("paths").clone()
        }
    }

    impl PackReadinessProbe for TrackingProbe {
        fn verify_staged(
            &self,
            descriptor: &FamilyDescriptor,
            staged_dir: &Path,
        ) -> Result<(), String> {
            self.calls.fetch_add(1, Ordering::AcqRel);
            self.seen_paths
                .lock()
                .expect("paths")
                .push(staged_dir.to_path_buf());
            if self.fail.load(Ordering::Acquire) {
                return Err("injected fake component probe failure".to_owned());
            }
            crate::installer::StructuralNoticeProbe.verify_staged(descriptor, staged_dir)
        }
    }

    struct RecordingWakeSink {
        events: Mutex<Vec<WakeEvent>>,
        fail: AtomicBool,
    }

    impl RecordingWakeSink {
        fn new() -> Self {
            Self {
                events: Mutex::new(Vec::new()),
                fail: AtomicBool::new(false),
            }
        }

        fn set_fail(&self, fail: bool) {
            self.fail.store(fail, Ordering::Release);
        }

        fn events(&self) -> Vec<WakeEvent> {
            self.events.lock().expect("events").clone()
        }
    }

    impl WakeSink for RecordingWakeSink {
        fn notify_route_ready(&self, event: &WakeEvent) -> Result<(), String> {
            if self.fail.load(Ordering::Acquire) {
                return Err("injected wake failure".to_owned());
            }
            self.events.lock().expect("events").push(event.clone());
            Ok(())
        }
    }

    struct FaultStageOps {
        fail_hard_link: bool,
        fail_move_enospc: bool,
        copy_calls: AtomicUsize,
    }

    impl FileStageOps for FaultStageOps {
        fn hard_link(&self, src: &Path, dst: &Path) -> io::Result<()> {
            if self.fail_hard_link {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "injected hard-link unsupported",
                ));
            }
            fs::hard_link(src, dst)
        }

        fn copy_file(&self, src: &Path, dst: &Path) -> io::Result<u64> {
            self.copy_calls.fetch_add(1, Ordering::AcqRel);
            if self.fail_move_enospc {
                return Err(io::Error::new(
                    io::ErrorKind::StorageFull,
                    "injected ENOSPC on copy",
                ));
            }
            fs::copy(src, dst)
        }

        fn move_retained(&self, src: &Path, dst: &Path) -> io::Result<()> {
            if self.fail_move_enospc {
                return Err(io::Error::new(
                    io::ErrorKind::StorageFull,
                    "injected ENOSPC on move",
                ));
            }
            crate::installer::OsFileStageOps.move_retained(src, dst)
        }
    }

    fn make_manager(
        paths: SpeechPackPaths,
        scope: JournalScope,
        descriptor: FamilyDescriptor,
        server_url: &str,
        probe: Arc<dyn PackReadinessProbe>,
        wake: Arc<dyn WakeSink>,
        disk: Arc<dyn DiskSpaceProvider>,
    ) -> HostSpeechPackManager {
        let catalog = SpeechPackCatalog::from_families(vec![descriptor]).expect("catalog");
        let mut cfg = HostSpeechPackConfig::new(paths, scope, catalog);
        cfg.headroom_bytes = 4096;
        cfg.fetch_authority = Arc::new(FixtureFetchAuthority::allow_all());
        cfg.fetch_transport = Arc::new(LoopbackFetchTransport::new(server_url));
        cfg.readiness_probe = probe;
        cfg.wake_sink = wake;
        cfg.disk_provider = disk;
        cfg.metered_provider = Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered));
        HostSpeechPackManager::new(cfg)
    }

    fn fetch_payload_files_exist(fetch_root: &Path) -> bool {
        if !fetch_root.exists() {
            return false;
        }
        fn walk(dir: &Path) -> bool {
            let Ok(entries) = fs::read_dir(dir) else {
                return false;
            };
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if walk(&p) {
                        return true;
                    }
                } else if !p.extension().is_some_and(|e| e == "lock") {
                    return true;
                }
            }
            false
        }
        walk(fetch_root)
    }

    #[test]
    fn first_transfer_sibling_claim_eviction_guard_and_verified_installed_notices() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let custom_notice = b"MIT License\nInstalled generation custom notice v1.\n".to_vec();
        let pack = build_fixture_pack_with_notice(
            "r1",
            vec![0x5Au8; 64 * 1024],
            vec![0x11u8; 8 * 1024],
            vec![0x22u8; 8 * 1024],
            b"tok0\ntok1\n".to_vec(),
            custom_notice.clone(),
        );
        let total_unique = pack.descriptor.total_member_bytes();
        let server = LoopbackOriginServer::start(pack.blobs.clone());
        let probe = Arc::new(TrackingProbe::ok());
        let wake = Arc::new(RecordingWakeSink::new());
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let mgr = make_manager(
            paths.clone(),
            scope("inst-1", "journal-a"),
            pack.descriptor.clone(),
            &server.base_url,
            probe.clone(),
            wake.clone(),
            disk,
        );

        // Install Telugu over loopback.
        let snap_te = mgr
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("install te");
        assert_eq!(snap_te.state, HostPackReadinessState::Ready);
        assert!(snap_te.usable_generation.is_some());
        assert_eq!(snap_te.disk_used_bytes, total_unique);
        assert_eq!(snap_te.reclaimable_bytes, total_unique);
        assert!(!snap_te.shared_with_other_languages);
        assert!(!snap_te.shared_with_other_journals);
        assert_eq!(server.total_hits(), 5);
        assert_eq!(probe.call_count(), 1);
        assert_eq!(probe.seen_paths().len(), 1);
        assert_eq!(wake.events().len(), 1);
        assert!(!fetch_payload_files_exist(&paths.fetch_root()));

        // Verified installed NOTICE.txt returns the actual installed custom notice (NOT compiled-in!).
        let notice_doc = mgr.read_notices(&te_demand()).expect("installed notice");
        assert_eq!(notice_doc.source, NoticeSource::InstalledGeneration);
        assert_eq!(notice_doc.text.as_bytes(), custom_notice.as_slice());

        // Sibling-language eviction guard: `hi` has NOT been claimed yet!
        let hi_before_claim = mgr.probe(&hi_demand(), auto_intent());
        assert_eq!(
            hi_before_claim.state,
            HostPackReadinessState::NotInstalledAuto
        );
        assert!(hi_before_claim.usable_generation.is_none());
        assert_eq!(hi_before_claim.disk_used_bytes, 0);
        assert_eq!(hi_before_claim.reclaimable_bytes, 0);
        assert!(
            mgr.acquire_generation_lease(&hi_demand(), auto_intent())
                .is_err()
        );

        // Bind `hi` locally via ensure_demand: 0 extra network requests!
        let hi_bound = mgr.ensure_demand(&hi_demand(), auto_intent(), "hi-unit-1");
        assert_eq!(hi_bound.state, HostPackReadinessState::Ready);
        assert_eq!(server.total_hits(), 5);
        assert!(hi_bound.shared_with_other_languages);
        assert_eq!(hi_bound.reclaimable_bytes, 0);
        assert_eq!(mgr.total_disk_used_bytes().expect("total"), total_unique);

        // Remove `te` while `hi` remains claimed -> 0 bytes freed, `hi` stays Ready, `te` opted-out is Suppressed.
        let rm_te = mgr.remove_pack(&te_demand()).expect("remove te");
        assert_eq!(rm_te.remaining_languages_on_journal, 1);
        assert!(rm_te.shared_with_other_languages);
        assert_eq!(rm_te.reclaimed_unique_bytes, 0);
        assert_eq!(
            mgr.probe(&hi_demand(), auto_intent()).state,
            HostPackReadinessState::Ready
        );
        assert_eq!(
            mgr.probe(&te_demand(), opted_out_intent()).state,
            HostPackReadinessState::Suppressed
        );
        assert!(
            mgr.acquire_generation_lease(&te_demand(), opted_out_intent())
                .is_err()
        );

        // Tamper installed NOTICE.txt by 1 byte -> `read_notices` MUST fail closed (refuse tampered bytes).
        let gen_dir = mgr
            .acquire_generation_lease(&hi_demand(), auto_intent())
            .expect("lease hi")
            .generation_dir()
            .to_path_buf();
        let notice_path = gen_dir.join("NOTICE.txt");
        let orig_notice = fs::read(&notice_path).expect("read notice");
        let mut tampered_notice = orig_notice.clone();
        tampered_notice[0] ^= 0x01;
        fs::write(&notice_path, &tampered_notice).expect("tamper notice");
        assert!(matches!(
            mgr.read_notices(&hi_demand()),
            Err(SpeechPackError::Integrity(_))
        ));
        fs::write(&notice_path, &orig_notice).expect("restore notice");

        // Remove `hi` too -> reclaims exact unique bytes and leaves zero `.fetch/` payload files.
        let rm_hi = mgr.remove_pack(&hi_demand()).expect("remove hi");
        assert_eq!(rm_hi.remaining_languages_on_journal, 0);
        assert_eq!(rm_hi.remaining_journals_claiming_family, 0);
        assert_eq!(rm_hi.reclaimed_unique_bytes, total_unique);
        assert!(!rm_hi.deferred_reclaim);
        assert!(!fetch_payload_files_exist(&paths.fetch_root()));
        assert_eq!(mgr.total_disk_used_bytes().expect("total after rm"), 0);

        // Negative twin: installing ONLY `te` without binding `hi` then removing `te` reclaims immediately.
        let _ = mgr
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("reinstall te");
        let rm_solo = mgr.remove_pack(&te_demand()).expect("remove solo te");
        assert_eq!(rm_solo.reclaimed_unique_bytes, total_unique);
    }

    #[test]
    fn independent_journal_fencing_on_one_installation_storage_accounting_and_privacy() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let r1_bytes = r1.descriptor.total_member_bytes();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let journal_a_dir = tmp.path().join("secret-journal-alpha");
        let journal_b_dir = tmp.path().join("secret-journal-beta");
        let journal_c_dir = tmp.path().join("secret-journal-gamma");
        fs::create_dir_all(&journal_a_dir).expect("mkdir a");
        fs::create_dir_all(&journal_b_dir).expect("mkdir b");
        fs::create_dir_all(&journal_c_dir).expect("mkdir c");

        let scope_a = JournalScope::from_journal_path("inst-shared", &journal_a_dir).expect("a");
        let scope_b = JournalScope::from_journal_path("inst-shared", &journal_b_dir).expect("b");
        let scope_c = JournalScope::from_journal_path("inst-shared", &journal_c_dir).expect("c");

        let mgr_a = make_manager(
            paths.clone(),
            scope_a.clone(),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let mgr_b = mgr_a.with_journal_scope(scope_b.clone());
        let mgr_c = mgr_a.with_journal_scope(scope_c.clone());

        // Journal A installs r1.
        let _ = mgr_a
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("a install r1");
        // Both entry points (path alias -> journal_binding_id_for_path vs JournalScope::from_journal_path)
        // MUST resolve to the exact same claim in state.json!
        let trailing_a = PathBuf::from(format!(
            "{}{}",
            journal_a_dir.display(),
            std::path::MAIN_SEPARATOR
        ));
        let alias_binding_id = journal_binding_id_for_path(&trailing_a).expect("alias binding");
        let mgr_a_via_alias =
            mgr_a.with_journal_scope(JournalScope::new("inst-shared", alias_binding_id));
        assert_eq!(
            mgr_a_via_alias.probe(&te_demand(), auto_intent()).state,
            HostPackReadinessState::Ready
        );
        // Verify raw journal names/paths NEVER appear in `state.json`.
        let raw_state = fs::read_to_string(paths.state_file()).expect("read state.json");
        assert!(!raw_state.contains("secret-journal-alpha"));
        assert!(!raw_state.contains("secret-journal-beta"));

        // Privacy: unclaimed Journal C on a populated host MUST see 0 installed bytes & shared=false!
        let acct_c = mgr_c.storage_accounting(&te_demand()).expect("acct c");
        assert_eq!(acct_c.installed_bytes, 0);
        assert_eq!(acct_c.reclaimable_bytes, 0);
        assert!(!acct_c.shared_with_other_journals);
        assert!(!acct_c.rollback_available);
        assert_eq!(mgr_c.total_disk_used_bytes().expect("total c"), 0);

        // Clean-host / opted-out check: Journal C with opted_out=true sees Suppressed & cannot lease
        // even though Journal A already sealed r1 on this host!
        assert_eq!(
            mgr_c.probe(&te_demand(), opted_out_intent()).state,
            HostPackReadinessState::Suppressed
        );
        assert!(
            mgr_c
                .acquire_generation_lease(&te_demand(), opted_out_intent())
                .is_err()
        );

        // Journal B on the SAME installation binds r1 locally (0 extra network calls!).
        let hits_before_b = server.total_hits();
        let snap_b = mgr_b
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("b bind r1");
        assert_eq!(snap_b.state, HostPackReadinessState::Ready);
        assert_eq!(server.total_hits(), hits_before_b);
        assert!(snap_b.shared_with_other_journals);
        assert_eq!(snap_b.reclaimable_bytes, 0);
        assert_eq!(snap_b.disk_used_bytes, r1_bytes);

        // Accounting on A also reflects shared_with_other_journals == true, reclaimable == 0.
        let acct_a = mgr_a.storage_accounting(&te_demand()).expect("acct a");
        assert_eq!(acct_a.installed_bytes, r1_bytes);
        assert_eq!(acct_a.reclaimable_bytes, 0);
        assert!(acct_a.shared_with_other_journals);

        // Removing Journal A on the SAME installation MUST NOT evict Journal B's shared pack!
        let rm_a = mgr_a.remove_pack(&te_demand()).expect("remove a");
        assert_eq!(rm_a.reclaimed_unique_bytes, 0);
        assert!(rm_a.shared_with_other_journals);
        assert_eq!(rm_a.remaining_journals_claiming_family, 1);

        // Post-remove on A: installed_bytes == 0, rollback_available == false; B stays Ready & leaseable!
        let acct_a_after = mgr_a
            .storage_accounting(&te_demand())
            .expect("acct a after");
        assert_eq!(acct_a_after.installed_bytes, 0);
        assert!(!acct_a_after.rollback_available);
        assert!(!acct_a_after.shared_with_other_journals);

        let snap_b_after = mgr_b.probe(&te_demand(), manual_intent());
        // Already-installed pack with auto_download=false stays Ready & leaseable offline!
        assert_eq!(snap_b_after.state, HostPackReadinessState::Ready);
        assert_eq!(snap_b_after.reclaimable_bytes, r1_bytes);
        assert!(!snap_b_after.shared_with_other_journals);
        let lease_b = mgr_b
            .acquire_generation_lease(&te_demand(), manual_intent())
            .expect("lease b survives a removal");
        drop(lease_b);

        // Upgrade B to r2 (sharing weights with predecessor r1) and verify accounting deduplicates shared weights!
        let mgr_b_r2 = make_manager(
            paths.clone(),
            scope_b.clone(),
            r2.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );
        let _ = mgr_b_r2
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("b upgrade r2");
        let acct_b_r2 = mgr_b_r2
            .storage_accounting(&te_demand())
            .expect("acct b r2");
        let expected_dedup = r1_bytes + r2.descriptor.total_member_bytes()
            - r1.blobs[&r1.weights_key].len() as u64
            - INDIC_600M_EXT2_R1_NOTICE_BYTES.len() as u64;
        assert_eq!(acct_b_r2.installed_bytes, expected_dedup);
        assert_eq!(acct_b_r2.reclaimable_bytes, expected_dedup);
        assert!(acct_b_r2.rollback_available);
        assert_eq!(
            mgr_b_r2.total_disk_used_bytes().expect("total b r2"),
            expected_dedup
        );
    }

    #[test]
    fn cross_journal_job_isolation_multi_release_fencing_stale_op_and_update_cancel() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let scope_a = scope("inst-1", "journal-a");
        let scope_b = scope("inst-1", "journal-b");
        let scope_c = scope("inst-1", "journal-c");

        // Both A and B install r1 first.
        let mgr_a_r1 = make_manager(
            paths.clone(),
            scope_a.clone(),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let mgr_b_r1 = mgr_a_r1.with_journal_scope(scope_b.clone());
        let mgr_c_r1 = mgr_a_r1.with_journal_scope(scope_c.clone());
        mgr_a_r1
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("a r1");
        mgr_b_r1
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("b r1");

        // Now Journal A upgrades to r2 behind a barrier while Journal B stays on r1
        // and Journal C is an unclaimed manual-mode journal!
        let barrier = Arc::new(Barrier::new(2));
        server.set_fault(
            &r2.hi_key,
            KeyFault::BarrierAndDrip {
                chunk_before_wait: 1024,
                barrier: Arc::clone(&barrier),
                drip_delay: Duration::from_millis(60),
            },
        );
        let mgr_a_r2 = make_manager(
            paths.clone(),
            scope_a.clone(),
            r2.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );

        let started = mgr_a_r2
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("start r2 upgrade");
        let op_epoch_r2_1 = started.operation_epoch;
        assert!(op_epoch_r2_1 > 0);
        assert_eq!(
            started.operation_id.as_deref(),
            Some(format_operation_id(op_epoch_r2_1).as_str())
        );
        assert_eq!(
            started.active_operation.as_ref().map(|op| op.kind),
            Some(OperationKind::Update)
        );
        // Blank/malformed expected_operation_id fails closed with InvalidOperationId.
        assert!(matches!(
            mgr_a_r2.cancel_download_by_operation_id(&te_demand(), "   ", None),
            Err(SpeechPackError::InvalidOperationId(_))
        ));
        // Wrong OperationKind (Install on an Update) returns StaleOperation with zero mutation.
        let wrong_kind = mgr_a_r2
            .cancel_download_by_operation_id(
                &te_demand(),
                &format_operation_id(op_epoch_r2_1),
                Some(OperationKind::Install),
            )
            .expect("wrong kind stale");
        assert!(matches!(wrong_kind, CancelOutcome::StaleOperation { .. }));
        // Journal A MUST stay state=Ready (usable_generation=Some(r1)) with update_status=Downloading!
        assert_eq!(started.state, HostPackReadinessState::Ready);
        assert_eq!(
            started
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r1.descriptor.descriptor_digest().as_str())
        );
        assert_eq!(started.update_status, PackUpdateStatus::Downloading);

        // Release barrier so r2 is actively mid-transfer.
        barrier.wait();

        // Cross-journal job.json isolation:
        // (1) Unclaimed manual-mode Journal C MUST see NotInstalledManual (NEVER Downloading!).
        assert_eq!(
            mgr_c_r1.probe(&te_demand(), manual_intent()).state,
            HostPackReadinessState::NotInstalledManual
        );
        // (2) Journal B holding r1 (different digest) MUST see Ready + update_status=None!
        let snap_b_during = mgr_b_r1.probe(&te_demand(), auto_intent());
        assert_eq!(snap_b_during.state, HostPackReadinessState::Ready);
        assert_eq!(snap_b_during.update_status, PackUpdateStatus::None);
        assert!(snap_b_during.operation_id.is_none());

        // Update-cancel on Journal A via wire operation_id + OperationKind::Update:
        // MUST cancel r2 promptly, return CancelledUpdate (kept_usable_active=true),
        // and keep Journal A's r1 Ready, leaseable, unsuppressed, and GC-protected!
        let cancel_res = mgr_a_r2
            .cancel_download_by_operation_id(
                &te_demand(),
                &format_operation_id(op_epoch_r2_1),
                Some(OperationKind::Update),
            )
            .expect("cancel r2 update");
        let receipt = match cancel_res {
            CancelOutcome::CancelledUpdate(r) => r,
            other => panic!("expected CancelledUpdate, got {other:?}"),
        };
        assert!(receipt.kept_usable_active);
        assert!(receipt.cancelled_shared_transfer);
        assert_eq!(receipt.operation_epoch, op_epoch_r2_1);

        // Wait for r2 worker to abort promptly.
        mgr_a_r2.join_background_workers();

        // Exact duplicate retry of cancel for op_epoch_r2_1 returns DuplicateReceipt with zero mutation.
        let dup_res = mgr_a_r2
            .cancel_download(&te_demand(), Some(op_epoch_r2_1))
            .expect("dup cancel");
        assert_eq!(dup_res, CancelOutcome::DuplicateReceipt(receipt.clone()));

        // r1 stays Ready, leaseable, and protected across GC on Journal A!
        let gc_after_cancel = mgr_a_r2.gc().expect("gc");
        assert!(gc_after_cancel.retired_generations.is_empty());
        let lease_a_r1 = mgr_a_r2
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect("a r1 still leaseable after update cancel");
        assert_eq!(
            lease_a_r1.generation.generation_id,
            r1.descriptor.descriptor_digest()
        );
        drop(lease_a_r1);

        // Now start a NEW upgrade Job B (op_epoch_r2_2 > op_epoch_r2_1) on Journal A!
        server.clear_fault(&r2.hi_key);
        let barrier2 = Arc::new(Barrier::new(2));
        server.set_fault(
            &r2.te_key,
            KeyFault::BarrierAndDrip {
                chunk_before_wait: 1024,
                barrier: Arc::clone(&barrier2),
                drip_delay: Duration::from_millis(5),
            },
        );
        let started_job_b = mgr_a_r2
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("start job b");
        let op_epoch_r2_2 = started_job_b.operation_epoch;
        assert!(op_epoch_r2_2 > op_epoch_r2_1);

        // Stale cancel for old Job A (`op_epoch_r2_1`) MUST return StaleOperation and NOT cancel Job B!
        let stale = mgr_a_r2
            .cancel_download(&te_demand(), Some(op_epoch_r2_1))
            .expect("stale cancel");
        assert_eq!(
            stale,
            CancelOutcome::StaleOperation {
                expected_epoch: op_epoch_r2_1,
                current_epoch: op_epoch_r2_2,
            }
        );

        // Release barrier2 -> Job B finishes and publishes r2 to Journal A ONLY!
        barrier2.wait();
        mgr_a_r2.join_background_workers();

        let snap_a_done = mgr_a_r2.probe(&te_demand(), auto_intent());
        assert_eq!(snap_a_done.state, HostPackReadinessState::Ready);
        assert_eq!(
            snap_a_done
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r2.descriptor.descriptor_digest().as_str())
        );

        // Late stale cancel for Job B (`op_epoch_r2_2`) AFTER Job B published MUST ALSO return StaleOperation!
        let post_pub_stale = mgr_a_r2
            .cancel_download(&te_demand(), Some(op_epoch_r2_2))
            .expect("post publish stale cancel");
        assert!(matches!(
            post_pub_stale,
            CancelOutcome::StaleOperation {
                expected_epoch,
                current_epoch,
            } if expected_epoch == op_epoch_r2_2 && current_epoch > op_epoch_r2_2
        ));

        // Multi-release isolation: Journal B MUST STILL be pinned to r1 (NEVER force-upgraded to r2!).
        let snap_b_after = mgr_b_r1.probe(&te_demand(), auto_intent());
        assert_eq!(
            snap_b_after
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r1.descriptor.descriptor_digest().as_str())
        );
    }

    #[test]
    fn paired_disconnect_durability_async_failure_visibility_and_same_journal_sibling_cancel() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let server = LoopbackOriginServer::start(r1.blobs.clone());
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        // 1. Detached start_install failing with bad SHA-256 persists FailedIntegrity across manager recreation!
        server.set_fault(&r1.weights_key, KeyFault::CorruptBody);
        {
            let mgr = make_manager(
                paths.clone(),
                scope("inst-1", "journal-pair"),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let started = mgr
                .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("start_install");
            // Durable claim committed synchronously BEFORE start_install returns!
            let persisted = read_state_read_only(&paths).expect("state");
            assert!(
                persisted
                    .journal(&scope("inst-1", "journal-pair"))
                    .is_some_and(|j| j.claims.contains_key("te"))
            );
            assert!(started.operation_epoch > 0);
            mgr.join_background_workers();
            // Drop manager simulating paired phone disconnect & server restart.
        }
        let mgr_restarted = make_manager(
            paths.clone(),
            scope("inst-1", "journal-pair"),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        assert_eq!(
            mgr_restarted.probe(&te_demand(), manual_intent()).state,
            HostPackReadinessState::FailedIntegrity
        );

        // 2. Detached start_install failing with HTTP 500 persists OfflineRetrying.
        server.set_fault(&r1.weights_key, KeyFault::Status500);
        let _ = mgr_restarted
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("retry 500");
        mgr_restarted.join_background_workers();
        assert_eq!(
            mgr_restarted.probe(&te_demand(), manual_intent()).state,
            HostPackReadinessState::OfflineRetrying
        );

        // 3. Detached start_install failing readiness probe persists FailedRuntime.
        server.clear_fault(&r1.weights_key);
        let mgr_bad_probe = make_manager(
            paths.clone(),
            scope("inst-1", "journal-pair"),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::failing()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let _ = mgr_bad_probe
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("retry bad probe");
        mgr_bad_probe.join_background_workers();
        assert_eq!(
            mgr_bad_probe.probe(&te_demand(), manual_intent()).state,
            HostPackReadinessState::FailedRuntime
        );

        // 4. Same-journal sibling cancel: Journal claims BOTH `te` and `hi` during download,
        //    then cancels ONLY `te` -> `hi` MUST NOT be fenced and finishes Ready!
        let _ = mgr_bad_probe.remove_pack(&te_demand());
        let _ = mgr_bad_probe.reclaim_failed_partials();
        let barrier = Arc::new(Barrier::new(2));
        server.set_fault(
            &r1.weights_key,
            KeyFault::BarrierAndDrip {
                chunk_before_wait: 1024,
                barrier: Arc::clone(&barrier),
                drip_delay: Duration::from_millis(5),
            },
        );
        let mgr_sib = make_manager(
            paths.clone(),
            scope("inst-1", "journal-sib"),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );
        let te_start = mgr_sib
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("start te");
        assert_eq!(
            te_start.active_operation.as_ref().map(|op| op.kind),
            Some(OperationKind::Install)
        );
        let _hi_start = mgr_sib
            .start_install(&hi_demand(), MeteredOverride::DeferOnMetered)
            .expect("attach hi");

        let te_op_id = format_operation_id(te_start.operation_epoch);
        let cancel_te = mgr_sib
            .cancel_download_by_operation_id(&te_demand(), &te_op_id, Some(OperationKind::Install))
            .expect("cancel te only");
        let cold_receipt = match cancel_te {
            CancelOutcome::CancelledColdDownload(r) => {
                assert!(!r.kept_usable_active);
                assert!(!r.cancelled_shared_transfer);
                r
            }
            other => panic!("expected CancelledColdDownload(shared=false), got {other:?}"),
        };
        // Duplicate cold-cancel replay preserves original `kept_usable_active == false` receipt
        // so 2B can recover a failed portable config write without replaying against a newer op!
        let dup_cold = mgr_sib
            .cancel_download_by_operation_id(&te_demand(), &te_op_id, None)
            .expect("dup cold cancel");
        assert_eq!(
            dup_cold,
            CancelOutcome::DuplicateReceipt(cold_receipt.clone())
        );

        // Crash-before-portable-suppression recovery (NO phone retry):
        // Unacked cold-cancel receipt surfaces in pending_cold_cancel_receipts() on startup,
        // disappears permanently once acknowledged (never re-suppresses on later restarts!),
        // and is also cleared if a newer explicit install wins!
        let pending = mgr_sib
            .pending_cold_cancel_receipts()
            .expect("pending cold cancels");
        assert_eq!(pending, vec![cold_receipt.clone()]);
        assert!(
            mgr_sib
                .acknowledge_cancel_receipt("te", cold_receipt.operation_epoch)
                .expect("ack receipt")
        );
        assert!(
            mgr_sib
                .pending_cold_cancel_receipts()
                .expect("empty after ack")
                .is_empty()
        );
        // Duplicate phone retry AFTER ack STILL returns DuplicateReceipt (with portable_policy_acked=true).
        let dup_after_ack = mgr_sib
            .cancel_download_by_operation_id(&te_demand(), &te_op_id, None)
            .expect("dup after ack");
        assert!(matches!(
            dup_after_ack,
            CancelOutcome::DuplicateReceipt(ref r) if !r.kept_usable_active && r.portable_policy_acked
        ));
        // Wrong/stale epoch ack returns Ok(false) without mutating anything.
        assert!(
            !mgr_sib
                .acknowledge_cancel_receipt("te", cold_receipt.operation_epoch + 99)
                .expect("stale ack false")
        );

        barrier.wait();
        mgr_sib.join_background_workers();

        // Update-only cancels are pre-acked (`kept_usable_active == true`) and NEVER appear in pending_cold_cancel_receipts(),
        // and starting a newer explicit install clears any prior unacked cold-cancel receipt so newer installs always win!
        let tmp_win = TempDir::new().expect("tmp_win");
        let paths_win =
            SpeechPackPaths::new(tmp_win.path().join("cache"), tmp_win.path().join("state"));
        let barrier_w = Arc::new(Barrier::new(2));
        server.set_fault(
            &r1.weights_key,
            KeyFault::BarrierAndDrip {
                chunk_before_wait: 1024,
                barrier: Arc::clone(&barrier_w),
                drip_delay: Duration::from_millis(60),
            },
        );
        let mgr_win = make_manager(
            paths_win,
            scope("inst-1", "j-win"),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            Arc::new(FixedDisk {
                available: 50 * 1024 * 1024,
                same_vol: true,
            }),
        );
        let s_cold = mgr_win
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("start cold");
        barrier_w.wait();
        let _ = mgr_win
            .cancel_download(&te_demand(), Some(s_cold.operation_epoch))
            .expect("cold cancel");
        mgr_win.join_background_workers();
        assert_eq!(
            mgr_win
                .pending_cold_cancel_receipts()
                .expect("unacked")
                .len(),
            1
        );
        // Newer explicit install wins and immediately clears the prior unacked cold-cancel receipt!
        server.clear_fault(&r1.weights_key);
        let _ = mgr_win
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("newer explicit install wins");
        assert!(
            mgr_win
                .pending_cold_cancel_receipts()
                .expect("cleared by newer install")
                .is_empty()
        );
        assert!(
            !mgr_win
                .acknowledge_cancel_receipt("te", s_cold.operation_epoch)
                .expect("old ack returns false after newer install")
        );

        assert_eq!(
            mgr_sib.probe(&hi_demand(), auto_intent()).state,
            HostPackReadinessState::Ready
        );
        assert_eq!(
            mgr_sib.probe(&te_demand(), opted_out_intent()).state,
            HostPackReadinessState::Suppressed
        );
    }

    #[test]
    fn one_shot_metered_override_expiration_mid_transfer_switch_and_local_sealed_fast_path() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let metered = Arc::new(AtomicMeteredProvider::new(MeteredConnectionState::Metered));
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let make_m = |sc: JournalScope, desc: FamilyDescriptor| {
            let catalog = SpeechPackCatalog::from_families(vec![desc]).expect("cat");
            let mut cfg = HostSpeechPackConfig::new(paths.clone(), sc, catalog);
            cfg.headroom_bytes = 4096;
            cfg.fetch_authority = Arc::new(FixtureFetchAuthority::allow_all());
            cfg.fetch_transport = Arc::new(LoopbackFetchTransport::new(&server.base_url));
            cfg.readiness_probe = Arc::new(TrackingProbe::ok());
            cfg.wake_sink = Arc::new(RecordingWakeSink::new());
            cfg.disk_provider = disk.clone();
            cfg.metered_provider = metered.clone();
            HostSpeechPackManager::new(cfg)
        };

        let mgr_a = make_m(scope("inst-1", "journal-a"), r1.descriptor.clone());
        let mgr_b = make_m(scope("inst-1", "journal-b"), r1.descriptor.clone());

        // 1. On Metered: ensure_demand -> MeteredHold, install_blocking(DeferOnMetered) -> MeteredBlocked (0 network).
        assert_eq!(
            mgr_a.ensure_demand(&te_demand(), auto_intent(), "u1").state,
            HostPackReadinessState::MeteredHold
        );
        assert!(matches!(
            mgr_a.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered),
            Err(SpeechPackError::MeteredBlocked)
        ));
        assert_eq!(server.total_hits(), 0);

        // 2. AllowOnce expires after failure: inject 500 -> AllowOnce fails -> subsequent ensure_demand/Defer STILL defers!
        server.set_fault(&r1.weights_key, KeyFault::Status500);
        assert!(
            mgr_a
                .install_blocking(&te_demand(), MeteredOverride::AllowOnce)
                .is_err()
        );
        server.clear_fault(&r1.weights_key);
        server.reset_hits();
        assert!(matches!(
            mgr_a.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered),
            Err(SpeechPackError::MeteredBlocked)
        ));
        assert_eq!(server.total_hits(), 0);

        // 3. Cross-journal AllowOnce cancel safety: Journal B has a DeferOnMetered pending claim,
        //    Journal A starts AllowOnce on Metered, then Journal A cancels -> transfer MUST abort promptly!
        let _ = crate::policy::update_state(&paths, |st| {
            let ep = st.bump_epoch();
            let jb = st.journal_mut(&scope("inst-1", "journal-b"));
            jb.claims.insert(
                "te".to_owned(),
                crate::policy::LanguageClaim {
                    family_id: INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                    profile_id: INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
                    desired: true,
                    pending_target_digest: Some(r1.descriptor.descriptor_digest()),
                    operation_epoch: ep,
                    pending_allow_metered_once: false,
                    claim_epoch: ep,
                    activated_generation_digest: None,
                    pending_rollback_activation: None,
                },
            );
            Ok(())
        });
        let barrier = Arc::new(Barrier::new(2));
        server.set_fault(
            &r1.weights_key,
            KeyFault::BarrierAndDrip {
                chunk_before_wait: 1024,
                barrier: Arc::clone(&barrier),
                drip_delay: Duration::from_millis(60),
            },
        );
        let started_a = mgr_a
            .start_install(&te_demand(), MeteredOverride::AllowOnce)
            .expect("a start allow_once");
        barrier.wait();
        let cancelled = mgr_a
            .cancel_download(&te_demand(), Some(started_a.operation_epoch))
            .expect("a cancel allow_once");
        assert!(matches!(
            cancelled,
            CancelOutcome::CancelledColdDownload(ref r) if r.cancelled_shared_transfer
        ));
        mgr_a.join_background_workers();
        assert_ne!(
            mgr_b.probe(&te_demand(), auto_intent()).state,
            HostPackReadinessState::Ready
        );
        // Clean B's synthetic parked claim before next check.
        let _ = mgr_b.remove_pack(&te_demand());
        server.clear_fault(&r1.weights_key);

        // 4. AllowOnce succeeds for THIS single operation, and expires immediately afterwards!
        let ready_a = mgr_a
            .install_blocking(&te_demand(), MeteredOverride::AllowOnce)
            .expect("a download anyway");
        assert_eq!(ready_a.state, HostPackReadinessState::Ready);

        // Upgrade to r2 on Metered with DeferOnMetered MUST STILL fail with MeteredBlocked!
        let mgr_a_r2 = make_m(scope("inst-1", "journal-a"), r2.descriptor.clone());
        server.reset_hits();
        assert!(matches!(
            mgr_a_r2.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered),
            Err(SpeechPackError::MeteredBlocked)
        ));
        assert_eq!(server.total_hits(), 0);

        // 5. Local-already-sealed fast path on Metered: Journal B binds sealed r1 with DeferOnMetered & 0 network!
        server.reset_hits();
        let ready_b = mgr_b
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("b local sealed bind on metered");
        assert_eq!(ready_b.state, HostPackReadinessState::Ready);
        assert_eq!(server.total_hits(), 0);

        // Negative twin: tamper local sealed generation -> Journal C with DeferOnMetered refuses MeteredBlocked with 0 network!
        let gen_dir = mgr_b
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect("lease b")
            .generation_dir()
            .to_path_buf();
        let weights_path = gen_dir.join("indic-conformer-600m.int8.weights");
        let orig_w = fs::read(&weights_path).expect("read weights");
        let mut bad_w = orig_w.clone();
        bad_w[0] ^= 0x55;
        fs::write(&weights_path, &bad_w).expect("tamper weights");

        let mgr_c = make_m(scope("inst-1", "journal-c"), r1.descriptor.clone());
        server.reset_hits();
        assert!(matches!(
            mgr_c.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered),
            Err(SpeechPackError::MeteredBlocked)
        ));
        assert_eq!(server.total_hits(), 0);
        fs::write(&weights_path, &orig_w).expect("restore weights");

        // 6. Mid-transfer Unmetered -> Metered switch between members pauses cleanly with MeteredBlocked!
        let tmp2 = TempDir::new().expect("tempdir2");
        let paths2 = SpeechPackPaths::new(tmp2.path().join("cache"), tmp2.path().join("state"));
        metered.set(MeteredConnectionState::Unmetered);
        server.set_fault(
            &r1.hi_key,
            KeyFault::FlipMeteredAfterServe {
                provider: Arc::clone(&metered),
            },
        );
        let cat = SpeechPackCatalog::from_families(vec![r1.descriptor.clone()]).expect("cat");
        let mut cfg_mid = HostSpeechPackConfig::new(paths2.clone(), scope("inst-2", "j-mid"), cat);
        cfg_mid.headroom_bytes = 4096;
        cfg_mid.fetch_authority = Arc::new(FixtureFetchAuthority::allow_all());
        cfg_mid.fetch_transport = Arc::new(LoopbackFetchTransport::new(&server.base_url));
        cfg_mid.readiness_probe = Arc::new(TrackingProbe::ok());
        cfg_mid.disk_provider = disk;
        cfg_mid.metered_provider = metered.clone();
        let mgr_mid = HostSpeechPackManager::new(cfg_mid);
        let mid_err = mgr_mid
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect_err("mid-transfer switch to Metered must pause");
        assert!(matches!(mid_err, SpeechPackError::MeteredBlocked));
        let before = server.hits_for(&r1.weights_key);
        assert!(mgr_mid.plan(&te_demand()).unwrap().retained_partial_bytes > 0);
        mgr_mid.reconcile_startup().unwrap();
        assert_eq!(
            mgr_mid.probe(&te_demand(), auto_intent()).state,
            HostPackReadinessState::MeteredHold
        );
        server.clear_fault(&r1.hi_key);
        metered.set(MeteredConnectionState::Unmetered);
        mgr_mid
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .unwrap();
        assert_eq!(server.hits_for(&r1.weights_key), before);
    }

    #[test]
    fn pause_automatic_family_pauses_auto_but_protects_explicit_and_other_journals() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let server = LoopbackOriginServer::start(r1.blobs.clone());
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let barrier = Arc::new(Barrier::new(2));
        server.set_fault(
            &r1.weights_key,
            KeyFault::BarrierAndDrip {
                chunk_before_wait: 1024,
                barrier: Arc::clone(&barrier),
                drip_delay: Duration::from_millis(60),
            },
        );
        let mgr = make_manager(
            paths.clone(),
            scope("inst-1", "j-pause"),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let _ = mgr.ensure_demand(&te_demand(), auto_intent(), "u1");
        barrier.wait();
        assert!(
            mgr.pause_automatic_family(&te_demand())
                .expect("pause auto")
        );
        mgr.join_background_workers();
        assert_eq!(
            mgr.probe(&te_demand(), manual_intent()).state,
            HostPackReadinessState::NotInstalledManual
        );

        // ExplicitInstall MUST NOT be paused by pause_automatic_family!
        let barrier2 = Arc::new(Barrier::new(2));
        server.set_fault(
            &r1.weights_key,
            KeyFault::BarrierAndDrip {
                chunk_before_wait: 1024,
                barrier: Arc::clone(&barrier2),
                drip_delay: Duration::from_millis(5),
            },
        );
        let _ = mgr
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("explicit install");
        assert!(
            !mgr.pause_automatic_family(&te_demand())
                .expect("no pause on explicit")
        );
        barrier2.wait();
        mgr.join_background_workers();
        assert_eq!(
            mgr.probe(&te_demand(), manual_intent()).state,
            HostPackReadinessState::Ready
        );
    }

    #[test]
    fn partial_resume_multi_member_interruption_corruption_same_size_tamper_and_repair() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let pack = standard_r1();
        let server = LoopbackOriginServer::start(pack.blobs.clone());
        let probe = Arc::new(TrackingProbe::ok());
        let wake = Arc::new(RecordingWakeSink::new());
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let mgr = make_manager(
            paths.clone(),
            scope("inst-1", "j-resume"),
            pack.descriptor.clone(),
            &server.base_url,
            probe.clone(),
            wake.clone(),
            disk.clone(),
        );

        // 1. Single-file truncate + 206 resume.
        server.set_fault(
            &pack.weights_key,
            KeyFault::TruncateFirst { limit: 16 * 1024 },
        );
        assert!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .is_err()
        );
        mgr.reconcile_startup().unwrap();
        let plan_mid = mgr.plan(&te_demand()).expect("plan");
        assert!(plan_mid.retained_partial_bytes > 0);
        server.clear_fault(&pack.weights_key);
        let snap = mgr
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("resume 206");
        assert_eq!(snap.state, HostPackReadinessState::Ready);
        assert!(
            server
                .range_headers_for(&pack.weights_key)
                .iter()
                .any(|h| h.starts_with("bytes="))
        );

        // 2. Ignored Range (200 OK) restarts cleanly.
        let _ = mgr.remove_pack(&te_demand()).expect("rm");
        server.reset_hits();
        server.set_fault(&pack.weights_key, KeyFault::TruncateFirst { limit: 8192 });
        assert!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .is_err()
        );
        server.set_fault(&pack.weights_key, KeyFault::IgnoreRange200);
        assert_eq!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("ignore range 200")
                .state,
            HostPackReadinessState::Ready
        );
        server.clear_fault(&pack.weights_key);

        // 3. Multi-member interruption: weights + hi finish, te fails -> retry skips re-fetching weights & hi!
        let _ = mgr.remove_pack(&te_demand()).expect("rm");
        server.reset_hits();
        server.set_fault(&pack.te_key, KeyFault::Status500);
        assert!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .is_err()
        );
        let plan_multi = mgr.plan(&te_demand()).expect("plan multi");
        assert!(
            plan_multi.retained_partial_bytes
                >= (pack.blobs[&pack.weights_key].len() + pack.blobs[&pack.hi_key].len()) as u64
        );
        server.clear_fault(&pack.te_key);
        assert_eq!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("resume multi")
                .state,
            HostPackReadinessState::Ready
        );
        assert_eq!(server.hits_for(&pack.weights_key), 1);
        assert_eq!(server.hits_for(&pack.hi_key), 1);

        // 4. Same-size single-byte tamper: lease refuses with FailedIntegrity AND sets fault so probe() reports FailedIntegrity!
        let lease = mgr
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect("lease");
        let gen_dir = lease.generation_dir().to_path_buf();
        drop(lease);

        let weights_file = gen_dir.join("indic-conformer-600m.int8.weights");
        let mut bytes = fs::read(&weights_file).expect("read");
        bytes[100] ^= 0xFF;
        fs::write(&weights_file, &bytes).expect("tamper same size");

        let err_snap = mgr
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect_err("same-size tamper refused");
        assert_eq!(err_snap.state, HostPackReadinessState::FailedIntegrity);
        // Subsequent read-only probe() MUST surface FailedIntegrity (no green-Ready wake spin loop!).
        assert_eq!(
            mgr.probe(&te_demand(), auto_intent()).state,
            HostPackReadinessState::FailedIntegrity
        );

        // 5. Repair returns Busy while another holder holds a use lock, then quarantines & re-fetches once released.
        let extra_unrelated = paths.damaged_root().join("unrelated-keep.txt");
        fs::create_dir_all(paths.damaged_root()).expect("mkdir damaged");
        fs::write(&extra_unrelated, b"keep-me").expect("write keep");

        let held_use =
            solstone_core_artifact_download::generation::hold_use(&gen_dir).expect("hold_use");
        assert!(matches!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered),
            Err(SpeechPackError::Busy(_))
        ));
        drop(held_use);

        let repaired = mgr
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("repair");
        assert_eq!(repaired.state, HostPackReadinessState::Ready);
        assert!(mgr.verify_generation(&te_demand()).expect("verify"));
        assert!(extra_unrelated.exists());
    }

    #[test]
    fn hard_link_fallback_enospc_upgrade_failure_preservation_and_rollback_invariants() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let sc = scope("inst-1", "j-up");
        let wake = Arc::new(RecordingWakeSink::new());
        let mgr_r1 = make_manager(
            paths.clone(),
            sc.clone(),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            wake.clone(),
            disk.clone(),
        );
        mgr_r1
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("r1");

        // Failed r1 -> r2 upgrade (mid-write ENOSPC) MUST preserve usable r1!
        let cat_r2 = SpeechPackCatalog::from_families(vec![r2.descriptor.clone()]).expect("r2");
        let mut cfg_enospc = HostSpeechPackConfig::new(paths.clone(), sc.clone(), cat_r2.clone());
        cfg_enospc.headroom_bytes = 4096;
        cfg_enospc.fetch_authority = Arc::new(FixtureFetchAuthority::allow_all());
        cfg_enospc.fetch_transport = Arc::new(LoopbackFetchTransport::new(&server.base_url));
        cfg_enospc.disk_provider = disk.clone();
        cfg_enospc.metered_provider =
            Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered));
        cfg_enospc.stage_ops = Arc::new(FaultStageOps {
            fail_hard_link: true,
            fail_move_enospc: true,
            copy_calls: AtomicUsize::new(0),
        });
        let mgr_enospc = HostSpeechPackManager::new(cfg_enospc);
        assert!(matches!(
            mgr_enospc.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered),
            Err(SpeechPackError::LowDisk { .. })
        ));
        let snap_after_fail = mgr_enospc.probe(&te_demand(), auto_intent());
        assert_eq!(snap_after_fail.state, HostPackReadinessState::Ready);
        assert!(snap_after_fail.predecessor_usable);
        assert_eq!(snap_after_fail.update_status, PackUpdateStatus::Failed);
        assert_eq!(
            snap_after_fail.upgrade_error_code.as_deref(),
            Some("low_disk")
        );
        let lease_r1 = mgr_enospc
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect("r1 still leaseable after failed upgrade");
        assert_eq!(
            lease_r1.generation.generation_id,
            r1.descriptor.descriptor_digest()
        );
        drop(lease_r1);

        // Hard-link Unsupported fallback succeeds via copy_file and completes upgrade r1 -> r2!
        let stage_copy = Arc::new(FaultStageOps {
            fail_hard_link: true,
            fail_move_enospc: false,
            copy_calls: AtomicUsize::new(0),
        });
        let mut cfg_copy = HostSpeechPackConfig::new(paths.clone(), sc.clone(), cat_r2);
        cfg_copy.headroom_bytes = 4096;
        cfg_copy.fetch_authority = Arc::new(FixtureFetchAuthority::allow_all());
        cfg_copy.fetch_transport = Arc::new(LoopbackFetchTransport::new(&server.base_url));
        cfg_copy.wake_sink = wake.clone();
        cfg_copy.disk_provider = disk.clone();
        cfg_copy.metered_provider =
            Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered));
        cfg_copy.stage_ops = stage_copy.clone();
        let mgr_r2 = HostSpeechPackManager::new(cfg_copy);
        let snap_r2 = mgr_r2
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("r2 via copy fallback");
        assert_eq!(snap_r2.state, HostPackReadinessState::Ready);
        assert!(stage_copy.copy_calls.load(Ordering::Acquire) >= 1);
        assert!(snap_r2.rollback_available);

        // Rollback refuses when intent.opted_out == true!
        assert!(matches!(
            mgr_r2.rollback_family(&te_demand(), opted_out_intent()),
            Err(SpeechPackError::Suppressed)
        ));

        // Rollback succeeds under non-opted-out intent, bumps published_epoch, emits wake,
        // and prevents immediate ensure_demand auto-re-upgrade back to r2!
        let wakes_before = wake.events().len();
        let rolled = mgr_r2
            .rollback_family(&te_demand(), auto_intent())
            .expect("rollback to r1");
        assert_eq!(rolled.state, HostPackReadinessState::Ready);
        assert_eq!(
            rolled
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r1.descriptor.descriptor_digest().as_str())
        );
        assert_eq!(wake.events().len(), wakes_before + 1);
        server.reset_hits();
        let after_rb_demand = mgr_r2.ensure_demand(&te_demand(), auto_intent(), "u-rb");
        assert_eq!(after_rb_demand.state, HostPackReadinessState::Ready);
        assert_eq!(after_rb_demand.update_status, PackUpdateStatus::None);
        assert_eq!(server.total_hits(), 0);

        // Post-remove rollback refusal even if Journal B keeps predecessor generation sealed on disk!
        let mgr_b = make_manager(
            paths.clone(),
            scope("inst-1", "j-keeper"),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );
        mgr_b
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("b keeps r1");
        let _ = mgr_r2
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("re-upgrade r2 so predecessor exists");
        let _ = mgr_r2.remove_pack(&te_demand()).expect("remove a");
        assert!(matches!(
            mgr_r2.rollback_family(&te_demand(), auto_intent()),
            Err(SpeechPackError::NoCompatiblePredecessor { .. })
        ));
    }

    #[test]
    fn crash_recovery_gc_catalog_dropped_r1_lease_deferred_remove_and_partials_cleanup() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let r3 = build_fixture_pack(
            "r3",
            vec![0x77u8; 64 * 1024],
            vec![0x88u8; 8 * 1024],
            vec![0x99u8; 8 * 1024],
            b"tok-r3\n".to_vec(),
        );
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        blobs.extend(r3.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let sc_a = scope("inst-a", "j1");
        let sc_b = scope("inst-a", "j2");
        let wake_a = Arc::new(RecordingWakeSink::new());
        wake_a.set_fail(true); // Simulate crash between commit and wake!

        let mgr_a_r1 = make_manager(
            paths.clone(),
            sc_a.clone(),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            wake_a.clone(),
            disk.clone(),
        );
        mgr_a_r1
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("a r1");
        let fam_a = read_family_record(&paths, &sc_a, INDIC_600M_EXT2_FAMILY_ID).expect("fam a");
        assert!(fam_a.published_epoch > fam_a.notified_epoch);

        // Stale job.json + stale pending_allow_metered_once cleared by reconcile_startup.
        write_job(
            &paths,
            &JobRecord {
                family_id: INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                descriptor_digest: r1.descriptor.descriptor_digest(),
                phase: "downloading".to_owned(),
                bytes_received: Some(100),
                bytes_total: None,
                pid: 999_999,
            },
        )
        .expect("stale job");
        let _ = crate::policy::update_state(&paths, |st| {
            if let Some(c) = st.journal_mut(&sc_a).claims.get_mut("te") {
                c.pending_allow_metered_once = true;
            }
            Ok(())
        });

        // Reconcile while wake still fails -> does not advance notified_epoch.
        let r_fail = mgr_a_r1.reconcile_startup().expect("reconcile fail");
        assert!(r_fail.cleared_stale_job);
        assert_eq!(r_fail.cleared_stale_metered_overrides, 1);
        assert_eq!(r_fail.wakes_failed, 1);

        // Reconcile once wake recovers -> emits wake once and advances notified_epoch.
        wake_a.set_fail(false);
        let r_ok = mgr_a_r1.reconcile_startup().expect("reconcile ok");
        assert_eq!(r_ok.wakes_emitted.len(), 1);
        let r_second = mgr_a_r1.reconcile_startup().expect("reconcile idempotent");
        assert!(r_second.wakes_emitted.is_empty());

        // Journal B installs r2 then upgrades to r3 (so B holds active=r3 + predecessor=r2).
        let mgr_b_r2 = make_manager(
            paths.clone(),
            sc_b.clone(),
            r2.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        mgr_b_r2
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("b r2");
        let mgr_b_r3 = make_manager(
            paths.clone(),
            sc_b.clone(),
            r3.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        mgr_b_r3
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("b r3");

        // GC running with a catalog containing ONLY r3 protects inst-a/j1's r1 AND inst-a/j2's r3+r2!
        // A sealed target awaiting activation is still in use even if this
        // installation no longer has its descriptor in the current catalog.
        let active = crate::policy::update_state(&paths, |state| {
            let journal = state.journal_mut(&sc_a);
            let claim = journal.claims.get_mut("te").unwrap();
            claim.pending_target_digest = Some(r1.descriptor.descriptor_digest());
            Ok(journal
                .families
                .get_mut(INDIC_600M_EXT2_FAMILY_ID)
                .unwrap()
                .active
                .take())
        })
        .unwrap();
        mgr_b_r2.reconcile_startup().unwrap();
        assert!(
            paths
                .generations_root()
                .join(&active.as_ref().unwrap().generation_key)
                .exists()
        );
        crate::policy::update_state(&paths, |state| {
            let journal = state.journal_mut(&sc_a);
            journal.claims.get_mut("te").unwrap().pending_target_digest = None;
            journal
                .families
                .get_mut(INDIC_600M_EXT2_FAMILY_ID)
                .unwrap()
                .active = active;
            Ok(())
        })
        .unwrap();
        let gc_keep = mgr_b_r3.gc().expect("gc protect all");
        assert!(gc_keep.retired_generations.is_empty());

        // remove_pack while a GenerationUseLease is held returns Ok (deferred_reclaim=true, 0 freed),
        // clears Journal A's claim/pointers, and allows later gc() after drop to reclaim!
        let lease_a = mgr_a_r1
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect("lease a");
        let rm_b = mgr_b_r3.remove_pack(&te_demand()).expect("remove b");
        assert_eq!(rm_b.remaining_journals_claiming_family, 1);
        let rm_a_leased = mgr_a_r1
            .remove_pack(&te_demand())
            .expect("remove a while leased");
        assert!(rm_a_leased.deferred_reclaim);
        assert_eq!(rm_a_leased.remaining_journals_claiming_family, 0);
        // Journal A's claim & pointers are already cleared!
        assert!(
            mgr_a_r1
                .storage_accounting(&te_demand())
                .expect("acct a")
                .installed_bytes
                == 0
        );
        drop(lease_a);
        let old = paths
            .generations_root()
            .join(&fam_a.active.unwrap().generation_key);
        assert!(old.is_dir());
        mgr_b_r3.reconcile_startup().unwrap();
        assert!(!old.exists(), "startup left the removed language on disk");

        // Partial reclaim preserves unknown files and refuses while install.lock is held.
        let unknown_file = paths.fetch_root().join("unknown-keep.part");
        fs::create_dir_all(paths.fetch_root()).expect("mkdir fetch");
        fs::write(&unknown_file, b"do-not-delete").expect("write unknown");

        let lock_held = hold_lock(
            paths.install_lock_target(),
            LockOptions {
                timeout: Duration::from_secs(2),
                ..LockOptions::default()
            },
        )
        .expect("hold install lock");
        assert!(matches!(
            mgr_b_r3.reclaim_failed_partials(),
            Err(SpeechPackError::Busy(_))
        ));
        drop(lock_held);

        let _ = mgr_b_r3
            .reclaim_failed_partials()
            .expect("reclaim partials");
        assert!(unknown_file.exists());
    }

    /// Child process helper invoked by the real cross-process test below.
    #[test]
    #[ignore = "invoked exclusively as a child process by cross_process_fencing_and_cancel_suite"]
    fn cross_process_child_entrypoint() {
        let mode = std::env::var("SPEECH_PACK_CHILD_MODE").expect("mode env");
        let cache = PathBuf::from(std::env::var("SPEECH_PACK_CHILD_CACHE").expect("cache env"));
        let state = PathBuf::from(std::env::var("SPEECH_PACK_CHILD_STATE").expect("state env"));
        let inst = std::env::var("SPEECH_PACK_CHILD_INST").expect("inst env");
        let journal = std::env::var("SPEECH_PACK_CHILD_JOURNAL").expect("journal env");
        let base_url = std::env::var("SPEECH_PACK_CHILD_URL").expect("url env");

        let r1 = build_fixture_pack(
            "r1",
            vec![0x5Au8; 128 * 1024],
            vec![0x11u8; 8 * 1024],
            vec![0x22u8; 8 * 1024],
            b"tok0\ntok1\n".to_vec(),
        );
        let paths = SpeechPackPaths::new(cache, state);
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });
        let mgr = make_manager(
            paths,
            scope(&inst, &journal),
            r1.descriptor,
            &base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );

        match mode.as_str() {
            "withdraw" => {
                mgr.withdraw_demand(&te_demand(), "peer-claimant");
            }
            "cancel_sole" => {
                let outcome = mgr
                    .cancel_download(&te_demand(), None)
                    .expect("child cancel_sole");
                assert!(matches!(
                    outcome,
                    CancelOutcome::CancelledColdDownload(ref r) if r.cancelled_shared_transfer
                ));
            }
            "claim_and_let_a_cancel" => {
                // Journal B (peer process on SAME installation!) records its durable claim for r1!
                let _ = mgr
                    .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
                    .expect("child b claim r1");
                // Drop without waiting (simulating peer process registering claim while A holds install.lock).
                mgr.shutdown_and_join();
            }
            "ensure_and_shutdown" => {
                let _ = mgr.ensure_demand(&te_demand(), auto_intent(), "peer-unit");
                mgr.shutdown_and_join();
            }
            other => panic!("unexpected child mode {other}"),
        }
    }

    fn spawn_child_action(
        mode: &str,
        paths: &SpeechPackPaths,
        sc: &JournalScope,
        base_url: &str,
    ) -> std::process::ExitStatus {
        let exe = std::env::current_exe().expect("current_exe");
        Command::new(exe)
            .arg("--exact")
            .arg("tests::full_suite::cross_process_child_entrypoint")
            .arg("--ignored")
            .arg("--nocapture")
            .env("SPEECH_PACK_CHILD_MODE", mode)
            .env("SPEECH_PACK_CHILD_CACHE", &paths.cache_root)
            .env("SPEECH_PACK_CHILD_STATE", &paths.state_root)
            .env("SPEECH_PACK_CHILD_INST", &sc.installation_id)
            .env("SPEECH_PACK_CHILD_JOURNAL", &sc.journal_id)
            .env("SPEECH_PACK_CHILD_URL", base_url)
            .status()
            .expect("spawn child process")
    }

    fn wait_for_retained_prefix(paths: &SpeechPackPaths, member: &PackMember, timeout: Duration) {
        let dest = paths.fetch_member_destination(&member.sha256, &member.filename);
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if retained_prefix_bytes(&dest, &member.sha256, member.size_bytes) > 0 {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        panic!(
            "timed out waiting for non-zero retained prefix at {}",
            dest.display()
        );
    }

    #[test]
    fn cross_process_fencing_and_cancel_suite() {
        let r1 = build_fixture_pack(
            "r1",
            vec![0x5Au8; 128 * 1024],
            vec![0x11u8; 8 * 1024],
            vec![0x22u8; 8 * 1024],
            b"tok0\ntok1\n".to_vec(),
        );
        let weights_member = &r1.descriptor.members[0];
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        // Case 1: Peer process withdrawing/exiting NEVER cancels Process A's shared transfer.
        {
            let tmp = TempDir::new().expect("tempdir1");
            let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
            let server = LoopbackOriginServer::start(r1.blobs.clone());
            server.set_fault(
                &r1.weights_key,
                KeyFault::SlowDrip {
                    chunk_size: 8 * 1024,
                    delay: Duration::from_millis(20),
                    signal_file: None,
                },
            );
            let mgr = make_manager(
                paths.clone(),
                scope("inst-x", "journal-a"),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = mgr.ensure_demand(&te_demand(), auto_intent(), "parent-u1");
            wait_for_retained_prefix(&paths, weights_member, Duration::from_secs(10));
            let st = spawn_child_action(
                "withdraw",
                &paths,
                &scope("inst-x", "journal-a"),
                &server.base_url,
            );
            assert!(st.success());
            mgr.join_background_workers();
            assert_eq!(
                mgr.probe(&te_demand(), auto_intent()).state,
                HostPackReadinessState::Ready
            );
        }

        // Case 2: Sole-claimant cross-process cancel_download aborts Process A promptly retaining `.part`!
        {
            let tmp = TempDir::new().expect("tempdir2");
            let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
            let server = LoopbackOriginServer::start(r1.blobs.clone());
            server.set_fault(
                &r1.weights_key,
                KeyFault::SlowDrip {
                    chunk_size: 4 * 1024,
                    delay: Duration::from_millis(80),
                    signal_file: None,
                },
            );
            let mgr = make_manager(
                paths.clone(),
                scope("inst-x", "journal-sole"),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = mgr.ensure_demand(&te_demand(), auto_intent(), "sole-u1");
            wait_for_retained_prefix(&paths, weights_member, Duration::from_secs(10));

            let started_cancel = Instant::now();
            let st = spawn_child_action(
                "cancel_sole",
                &paths,
                &scope("inst-x", "journal-sole"),
                &server.base_url,
            );
            assert!(st.success());
            mgr.join_background_workers();
            assert!(
                started_cancel.elapsed() < Duration::from_secs(10),
                "cross-process cancel must abort promptly"
            );
            let retained = retained_prefix_bytes(
                &paths.fetch_member_destination(&weights_member.sha256, &weights_member.filename),
                &weights_member.sha256,
                weights_member.size_bytes,
            );
            assert!(retained > 0 && retained < weights_member.size_bytes);
            mgr.reconcile_startup().unwrap();
            assert_eq!(mgr.plan(&te_demand()).unwrap().retained_partial_bytes, 0);
            assert_ne!(
                mgr.probe(&te_demand(), auto_intent()).state,
                HostPackReadinessState::Ready
            );
        }

        // A shutdown leaves a durable claim. Even a different journal's
        // startup must preserve the exact offset until the download resumes.
        {
            let tmp = TempDir::new().unwrap();
            let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
            let server = LoopbackOriginServer::start(r1.blobs.clone());
            let manager = |name: &str| {
                make_manager(
                    paths.clone(),
                    scope("inst-x", name),
                    r1.descriptor.clone(),
                    &server.base_url,
                    Arc::new(TrackingProbe::ok()),
                    Arc::new(RecordingWakeSink::new()),
                    disk.clone(),
                )
            };
            server.set_fault(
                &r1.weights_key,
                KeyFault::SlowDrip {
                    chunk_size: 4096,
                    delay: Duration::from_millis(80),
                    signal_file: None,
                },
            );
            let first = manager("first");
            first
                .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
                .unwrap();
            wait_for_retained_prefix(&paths, weights_member, Duration::from_secs(10));
            first.shutdown_and_join();
            let retained = retained_prefix_bytes(
                &paths.fetch_member_destination(&weights_member.sha256, &weights_member.filename),
                &weights_member.sha256,
                weights_member.size_bytes,
            );
            assert!(retained > 0 && retained < weights_member.size_bytes);
            server.clear_fault(&r1.weights_key);
            manager("other").reconcile_startup().unwrap();
            let restart = manager("first");
            restart.reconcile_startup().unwrap();
            restart
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .unwrap();
            assert_eq!(
                server.range_headers_for(&r1.weights_key),
                vec![format!("bytes={retained}-")]
            );
        }

        // Case 3: Cross-process SAME-INSTALLATION Journal A vs Journal B!
        // Process A (Journal A) starts downloading r1; peer Process B (Journal B, SAME inst-x!)
        // claims r1; then Journal A calls cancel_download -> shared transfer MUST finish cleanly,
        // publish to Journal B (leaving Journal B's published_epoch > notified_epoch so Process A's
        // WakeSink NEVER swallows Journal B's wake!), and skip cancelled Journal A!
        {
            let tmp = TempDir::new().expect("tempdir3");
            let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
            let server = LoopbackOriginServer::start(r1.blobs.clone());
            server.set_fault(
                &r1.weights_key,
                KeyFault::SlowDrip {
                    chunk_size: 8 * 1024,
                    delay: Duration::from_millis(40),
                    signal_file: None,
                },
            );
            let wake_a = Arc::new(RecordingWakeSink::new());
            let scope_a = scope("inst-x", "journal-a");
            let scope_b = scope("inst-x", "journal-b");
            let mgr_a = make_manager(
                paths.clone(),
                scope_a.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                wake_a.clone(),
                disk.clone(),
            );

            let started_a = mgr_a
                .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("a start");
            wait_for_retained_prefix(&paths, weights_member, Duration::from_secs(10));

            // Spawn peer process for Journal B on the SAME installation to claim r1!
            let st_b =
                spawn_child_action("claim_and_let_a_cancel", &paths, &scope_b, &server.base_url);
            assert!(st_b.success());

            // Now Journal A cancels while Journal B still wants r1!
            let cancel_a = mgr_a
                .cancel_download(&te_demand(), Some(started_a.operation_epoch))
                .expect("a cancel");
            assert!(matches!(
                cancel_a,
                CancelOutcome::CancelledColdDownload(ref r) if !r.cancelled_shared_transfer
            ));

            // Process A's worker finishes sealing and publishes to Journal B (skipping Journal A).
            mgr_a.join_background_workers();

            assert!(
                wake_a.events().is_empty(),
                "Journal A cancelled — zero wakes for A!"
            );
            assert_eq!(
                mgr_a.probe(&te_demand(), opted_out_intent()).state,
                HostPackReadinessState::Suppressed
            );

            // Journal B MUST be Ready, leaseable, AND have published_epoch > notified_epoch!
            let fam_b = read_family_record(&paths, &scope_b, INDIC_600M_EXT2_FAMILY_ID)
                .expect("journal b family published");
            assert!(fam_b.published_epoch > fam_b.notified_epoch);

            let wake_b = Arc::new(RecordingWakeSink::new());
            let mgr_b = make_manager(
                paths.clone(),
                scope_b.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                wake_b.clone(),
                disk.clone(),
            );
            assert_eq!(
                mgr_b.probe(&te_demand(), auto_intent()).state,
                HostPackReadinessState::Ready
            );
            let rec_b = mgr_b.reconcile_startup().expect("b reconcile");
            assert_eq!(rec_b.wakes_emitted.len(), 1);
            assert_eq!(rec_b.wakes_emitted[0].scope, scope_b);
            assert_eq!(wake_b.events().len(), 1);
        }

        // Case 4: Held install.lock + peer shutdown_and_join exits promptly without 10s lock-timeout hang.
        {
            let tmp = TempDir::new().expect("tempdir4");
            let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
            fs::create_dir_all(&paths.cache_root).expect("mkdir");
            let _held = hold_lock(
                paths.install_lock_target(),
                LockOptions {
                    timeout: Duration::from_secs(2),
                    ..LockOptions::default()
                },
            )
            .expect("hold lock");
            let server = LoopbackOriginServer::start(r1.blobs.clone());
            let t0 = Instant::now();
            let st = spawn_child_action(
                "ensure_and_shutdown",
                &paths,
                &scope("inst-x", "journal-waiter"),
                &server.base_url,
            );
            assert!(st.success());
            assert!(t0.elapsed() < Duration::from_secs(8));
        }
    }

    #[test]
    fn withdrawn_post_seal_reuse_oversized_invalid_range_extra_file_and_concurrent_dedup() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let mgr = make_manager(
            paths.clone(),
            scope("inst-1", "j-edge"),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );

        // 1. OversizedBody and InvalidContentRange fail closed.
        server.set_fault(&r1.weights_key, KeyFault::OversizedBody);
        assert!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .is_err()
        );
        server.reset_hits();
        server.set_fault(&r1.weights_key, KeyFault::TruncateFirst { limit: 4096 });
        assert!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .is_err()
        );
        server.set_fault(&r1.weights_key, KeyFault::InvalidContentRange);
        assert!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .is_err()
        );
        server.clear_fault(&r1.weights_key);
        let _ = mgr.reclaim_failed_partials();

        // 2. Concurrent callers + replay idempotency deduplicate to 1 network transfer.
        server.reset_hits();
        let barrier = Arc::new(Barrier::new(2));
        server.set_fault(
            &r1.weights_key,
            KeyFault::BarrierAndDrip {
                chunk_before_wait: 1024,
                barrier: Arc::clone(&barrier),
                drip_delay: Duration::from_millis(5),
            },
        );
        let s1 = mgr.ensure_demand(&te_demand(), auto_intent(), "dup-unit");
        assert_eq!(s1.state, HostPackReadinessState::Downloading);
        let _ = mgr.ensure_demand(&te_demand(), auto_intent(), "dup-unit");
        assert_eq!(
            mgr.active_claimant_count(INDIC_600M_EXT2_FAMILY_ID, INDIC_600M_EXT2_R1_TE_PROFILE_ID),
            1
        );
        let _ = mgr.ensure_demand(&te_demand(), auto_intent(), "second-unit");
        assert_eq!(
            mgr.active_claimant_count(INDIC_600M_EXT2_FAMILY_ID, INDIC_600M_EXT2_R1_TE_PROFILE_ID),
            2
        );
        mgr.withdraw_demand(&te_demand(), "dup-unit");
        assert_eq!(
            mgr.active_claimant_count(INDIC_600M_EXT2_FAMILY_ID, INDIC_600M_EXT2_R1_TE_PROFILE_ID),
            1
        );
        let waiter_mgr = mgr.clone();
        let join_waiter = thread::spawn(move || {
            waiter_mgr
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("attached concurrent caller")
        });
        barrier.wait();
        let waited_snap = join_waiter.join().expect("join waiter");
        mgr.join_background_workers();
        assert_eq!(waited_snap.state, HostPackReadinessState::Ready);
        assert_eq!(server.hits_for(&r1.weights_key), 1);
        server.clear_fault(&r1.weights_key);

        // 3. Extra unknown file inside sealed generation dir rejected by acquire_generation_lease.
        let gen_dir = mgr
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect("lease")
            .generation_dir()
            .to_path_buf();
        let rogue = gen_dir.join("rogue-extra.bin");
        fs::write(&rogue, b"rogue").expect("write rogue");
        let err_extra = mgr
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect_err("extra unknown file must fail integrity");
        assert_eq!(err_extra.state, HostPackReadinessState::FailedIntegrity);
        fs::remove_file(&rogue).expect("remove rogue");
        // Clear fault via explicit install_blocking (local sealed reuse).
        assert_eq!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("rebind clean")
                .state,
            HostPackReadinessState::Ready
        );

        // 4. Post-seal pre-commit candidate reuse (0 network fetches) when state.json lost the pointer.
        let _ = crate::policy::update_state(&paths, |st| {
            st.journal_mut(&scope("inst-1", "j-edge")).families.clear();
            st.journal_mut(&scope("inst-1", "j-edge")).claims.clear();
            Ok(())
        });
        server.reset_hits();
        let reused = mgr
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("reuse pre-sealed candidate");
        assert_eq!(reused.state, HostPackReadinessState::Ready);
        assert_eq!(server.total_hits(), 0);

        // 5. Withdrawn catalog family refuses fresh install, lease, and rollback.
        let mgr_r2 = make_manager(
            paths.clone(),
            scope("inst-1", "j-edge"),
            r2.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        mgr_r2
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("upgrade to r2");

        let mut withdrawn_cat =
            SpeechPackCatalog::from_families(vec![r2.descriptor.clone()]).expect("cat");
        withdrawn_cat.withdraw_family_revision(INDIC_600M_EXT2_FAMILY_ID, "r1");
        withdrawn_cat.withdraw_family_revision(INDIC_600M_EXT2_FAMILY_ID, "r2");
        let mut cfg_w = HostSpeechPackConfig::new(paths, scope("inst-1", "j-edge"), withdrawn_cat);
        cfg_w.fetch_authority = Arc::new(FixtureFetchAuthority::allow_all());
        cfg_w.fetch_transport = Arc::new(LoopbackFetchTransport::new(&server.base_url));
        cfg_w.disk_provider = disk;
        let mgr_w = HostSpeechPackManager::new(cfg_w);

        assert!(matches!(
            mgr_w.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered),
            Err(SpeechPackError::Withdrawn { .. })
        ));
        assert!(matches!(
            mgr_w.rollback_family(&te_demand(), auto_intent()),
            Err(SpeechPackError::Withdrawn { .. })
        ));
        let w_lease_err = mgr_w
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect_err("withdrawn lease refused");
        assert_eq!(w_lease_err.state, HostPackReadinessState::TargetUnsupported);
    }

    /// Counts launches and attaches on `mgr`, so a transfer that makes no request is still seen.
    fn count_job_launches(mgr: &HostSpeechPackManager) -> Arc<AtomicUsize> {
        let launches = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&launches);
        mgr.set_after_spawn_hook(Some(Arc::new(move || {
            seen.fetch_add(1, Ordering::AcqRel);
        })));
        launches
    }

    fn saved_claim(
        paths: &SpeechPackPaths,
        sc: &JournalScope,
    ) -> Option<crate::policy::LanguageClaim> {
        read_state_read_only(paths)
            .expect("state")
            .journal(sc)
            .and_then(|journal| journal.claims.get("te").cloned())
    }

    #[test]
    fn claim_demand_saves_the_claim_and_leaves_the_transfer_to_a_host() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let digest = r1.descriptor.descriptor_digest();
        let server = LoopbackOriginServer::start(r1.blobs.clone());
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });
        let make = |journal: &str, wake: Arc<RecordingWakeSink>| {
            make_manager(
                paths.clone(),
                scope("inst-claim", journal),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                wake,
                disk.clone(),
            )
        };

        // 1. An eligible request is durable, and starts nothing.
        let short_a = make("journal-a", Arc::new(RecordingWakeSink::new()));
        let launches_a = count_job_launches(&short_a);
        let snap = short_a.claim_demand(&te_demand(), auto_intent(), "unit-a");
        short_a.join_background_workers();
        assert_eq!(snap.state, HostPackReadinessState::NotInstalledAuto);
        assert!(snap.active_operation.is_none());
        assert!(snap.operation_id.is_none());
        assert_eq!(launches_a.load(Ordering::Acquire), 0);
        assert_eq!(server.total_hits(), 0);
        assert!(!paths.cache_root.exists());
        let claim_a = saved_claim(&paths, &scope("inst-claim", "journal-a")).expect("claim a");
        assert!(claim_a.desired);
        assert_eq!(
            claim_a.pending_target_digest.as_deref(),
            Some(digest.as_str())
        );
        drop(short_a);

        // 2. The host path launches exactly one transfer for the same request.
        let entered = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        server.set_fault(
            &r1.weights_key,
            KeyFault::BarrierAfterPrefix {
                prefix_bytes: 1024,
                entered: Arc::clone(&entered),
                release: Arc::clone(&release),
            },
        );
        let wake_a = Arc::new(RecordingWakeSink::new());
        let host_a = make("journal-a", wake_a.clone());
        let host_launches = count_job_launches(&host_a);
        let _ = host_a.ensure_demand(&te_demand(), auto_intent(), "unit-a");
        assert_eq!(host_launches.load(Ordering::Acquire), 1);
        entered.wait();

        // 3. Mid-transfer, another journal's request is saved for itself and joins no job.
        let short_b = make("journal-b", Arc::new(RecordingWakeSink::new()));
        let launches_b = count_job_launches(&short_b);
        let _ = short_b.claim_demand(&te_demand(), auto_intent(), "unit-b");
        assert_eq!(launches_b.load(Ordering::Acquire), 0);
        let claim_b = saved_claim(&paths, &scope("inst-claim", "journal-b")).expect("claim b");
        assert!(claim_b.desired);
        assert_eq!(
            claim_b.pending_target_digest.as_deref(),
            Some(digest.as_str())
        );

        // 4. The one transfer publishes to both.
        release.wait();
        host_a.join_background_workers();
        assert_eq!(server.hits_for(&r1.weights_key), 1);
        for mgr in [&host_a, &short_b] {
            assert_eq!(
                mgr.probe(&te_demand(), auto_intent()).state,
                HostPackReadinessState::Ready
            );
        }
        assert_eq!(wake_a.events().len(), 1);

        // 5. A third journal binds the sealed pack in place: no job, no request.
        let hits = server.total_hits();
        let short_c = make("journal-c", Arc::new(RecordingWakeSink::new()));
        let launches_c = count_job_launches(&short_c);
        let bound = short_c.claim_demand(&te_demand(), auto_intent(), "unit-c");
        assert_eq!(bound.state, HostPackReadinessState::Ready);
        assert_eq!(launches_c.load(Ordering::Acquire), 0);
        assert_eq!(server.total_hits(), hits);
    }

    #[test]
    fn claim_demand_refusals_save_no_claim_and_register_no_claimant() {
        let r1 = standard_r1();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let sc = scope("inst-refuse", "journal-a");
        let make = |paths: &SpeechPackPaths,
                    descriptor: &FamilyDescriptor,
                    available: u64,
                    metered: MeteredConnectionState| {
            let catalog =
                SpeechPackCatalog::from_families(vec![descriptor.clone()]).expect("catalog");
            let mut cfg = HostSpeechPackConfig::new(paths.clone(), sc.clone(), catalog);
            cfg.headroom_bytes = 4096;
            cfg.fetch_authority = Arc::new(FixtureFetchAuthority::allow_all());
            cfg.fetch_transport = Arc::new(LoopbackFetchTransport::new(&server.base_url));
            cfg.readiness_probe = Arc::new(TrackingProbe::ok());
            cfg.disk_provider = Arc::new(FixedDisk {
                available,
                same_vol: true,
            });
            cfg.metered_provider = Arc::new(StaticMeteredProvider(metered));
            HostSpeechPackManager::new(cfg)
        };
        // Refused means: the state file is byte-identical, nobody is registered, nothing launched
        // and nothing requested.
        let refused = |label: &str,
                       paths: &SpeechPackPaths,
                       mgr: &HostSpeechPackManager,
                       demand: PackDemand,
                       expected: HostPackReadinessState| {
            let before = fs::read(paths.state_file()).ok();
            let launches = count_job_launches(mgr);
            server.reset_hits();
            let snap = mgr.claim_demand(&demand, auto_intent(), "unit-refused");
            assert_eq!(snap.state, expected, "{label}");
            assert_eq!(fs::read(paths.state_file()).ok(), before, "{label}");
            assert_eq!(
                mgr.active_family_claimant_count(INDIC_600M_EXT2_FAMILY_ID),
                0,
                "{label}"
            );
            assert_eq!(launches.load(Ordering::Acquire), 0, "{label}");
            assert_eq!(server.total_hits(), 0, "{label}");
        };
        const ROOM: u64 = 50 * 1024 * 1024;
        let fresh = |tmp: &TempDir| {
            SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"))
        };

        let tmp = TempDir::new().expect("tempdir");
        let paths = fresh(&tmp);
        refused(
            "metered",
            &paths,
            &make(
                &paths,
                &r1.descriptor,
                ROOM,
                MeteredConnectionState::Metered,
            ),
            te_demand(),
            HostPackReadinessState::MeteredHold,
        );
        refused(
            "low disk",
            &paths,
            &make(
                &paths,
                &r1.descriptor,
                1024,
                MeteredConnectionState::Unmetered,
            ),
            te_demand(),
            HostPackReadinessState::LowDisk,
        );

        // An earlier install that failed its integrity check still stands.
        server.set_fault(&r1.weights_key, KeyFault::CorruptBody);
        let mgr = make(
            &paths,
            &r1.descriptor,
            ROOM,
            MeteredConnectionState::Unmetered,
        );
        assert!(
            mgr.install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .is_err()
        );
        server.clear_fault(&r1.weights_key);
        refused(
            "earlier integrity failure",
            &paths,
            &mgr,
            te_demand(),
            HostPackReadinessState::FailedIntegrity,
        );

        // A revision this journal rolled back from is not asked for again, by this language or by
        // another in its family. r2 is still sealed on disk, so binding it for `hi` would undo the
        // rollback for `te` too.
        let tmp = TempDir::new().expect("tempdir");
        let paths = fresh(&tmp);
        for descriptor in [&r1.descriptor, &r2.descriptor] {
            make(&paths, descriptor, ROOM, MeteredConnectionState::Unmetered)
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("install");
        }
        let mgr = make(
            &paths,
            &r2.descriptor,
            ROOM,
            MeteredConnectionState::Unmetered,
        );
        mgr.rollback_family(&te_demand(), auto_intent())
            .expect("roll back to r1");
        refused(
            "rolled back, same language",
            &paths,
            &mgr,
            te_demand(),
            HostPackReadinessState::Ready,
        );
        refused(
            "rolled back, sibling language",
            &paths,
            &mgr,
            hi_demand(),
            HostPackReadinessState::NotInstalledAuto,
        );

        // Metered, with a sealed copy on disk that no longer verifies: the reason stays the
        // connection, not "not installed yet".
        let tmp = TempDir::new().expect("tempdir");
        let paths = fresh(&tmp);
        let other = make_manager(
            paths.clone(),
            scope("inst-refuse", "journal-other"),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            Arc::new(FixedDisk {
                available: ROOM,
                same_vol: true,
            }),
        );
        other
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("other journal installs r1");
        let weights = other
            .acquire_generation_lease(&te_demand(), auto_intent())
            .expect("lease")
            .generation_dir()
            .join("indic-conformer-600m.int8.weights");
        let mut bytes = fs::read(&weights).expect("read weights");
        bytes[0] ^= 0x55;
        fs::write(&weights, &bytes).expect("tamper weights");
        refused(
            "metered with a damaged sealed copy",
            &paths,
            &make(
                &paths,
                &r1.descriptor,
                ROOM,
                MeteredConnectionState::Metered,
            ),
            te_demand(),
            HostPackReadinessState::MeteredHold,
        );
    }

    #[test]
    fn spawn_to_probe_fast_publish_and_fast_failure_respect_terminal_state() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });

        let sc = scope("inst-race", "j-race");
        let mgr_r1 = make_manager(
            paths.clone(),
            sc.clone(),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );

        // Hook forces background worker to finish COMPLETELY between spawn and probe!
        let joiner_r1 = mgr_r1.clone();
        mgr_r1.set_after_spawn_hook(Some(Arc::new(move || {
            joiner_r1.join_background_workers();
        })));

        // 1. Cold start_install fast failure (CorruptBody) before probe MUST return FailedIntegrity
        //    with operation_id == None (NEVER overwritten as Downloading!).
        server.set_fault(&r1.weights_key, KeyFault::CorruptBody);
        let fast_fail_start = mgr_r1
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("start_install fast fail");
        assert_eq!(
            fast_fail_start.state,
            HostPackReadinessState::FailedIntegrity
        );
        assert!(fast_fail_start.operation_id.is_none());
        assert!(fast_fail_start.active_operation.is_none());
        // A delayed cancel arriving after fast failure MUST return StaleOperation with
        // zero state.json mutation and MUST NOT create a bogus cold-cancel receipt.
        let state_before_stale = fs::read(paths.state_file()).expect("read state before stale");
        let stale_after_fail = mgr_r1
            .cancel_download(&te_demand(), Some(fast_fail_start.operation_epoch))
            .expect("stale cancel after fast fail");
        assert!(matches!(
            stale_after_fail,
            CancelOutcome::StaleOperation { .. }
        ));
        assert_eq!(
            fs::read(paths.state_file()).expect("read state after stale"),
            state_before_stale
        );
        assert!(
            mgr_r1
                .pending_cold_cancel_receipts()
                .expect("pending receipts")
                .is_empty()
        );

        // 2. Cold ensure_demand fast failure (Status500) before probe MUST return OfflineRetrying
        //    with operation_id == None (NEVER overwritten as Downloading!).
        let _ = mgr_r1.remove_pack(&te_demand());
        server.set_fault(&r1.weights_key, KeyFault::Status500);
        let fast_fail_demand = mgr_r1.ensure_demand(&te_demand(), auto_intent(), "fast-u1");
        assert_eq!(
            fast_fail_demand.state,
            HostPackReadinessState::OfflineRetrying
        );
        assert!(fast_fail_demand.operation_id.is_none());
        assert!(fast_fail_demand.active_operation.is_none());

        // 3. Cold ensure_demand fast publish before probe MUST return Ready with operation_id == None!
        server.clear_fault(&r1.weights_key);
        let fast_pub_cold = mgr_r1.ensure_demand(&te_demand(), auto_intent(), "fast-u2");
        assert_eq!(fast_pub_cold.state, HostPackReadinessState::Ready);
        assert_eq!(
            fast_pub_cold
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r1.descriptor.descriptor_digest().as_str())
        );
        assert_eq!(fast_pub_cold.update_status, PackUpdateStatus::None);
        assert!(fast_pub_cold.operation_id.is_none());
        assert!(fast_pub_cold.active_operation.is_none());

        // 4. Upgrade r1 -> r2 start_install fast failure before probe MUST preserve Ready(r1)
        //    with update_status == Failed and operation_id == None!
        let mgr_r2 = make_manager(
            paths.clone(),
            sc,
            r2.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );
        let joiner_r2 = mgr_r2.clone();
        mgr_r2.set_after_spawn_hook(Some(Arc::new(move || {
            joiner_r2.join_background_workers();
        })));
        server.set_fault(&r2.te_key, KeyFault::CorruptBody);
        let fast_fail_upgrade = mgr_r2
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("upgrade fast fail");
        assert_eq!(fast_fail_upgrade.state, HostPackReadinessState::Ready);
        assert_eq!(
            fast_fail_upgrade
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r1.descriptor.descriptor_digest().as_str())
        );
        assert_eq!(fast_fail_upgrade.update_status, PackUpdateStatus::Failed);
        assert_eq!(
            fast_fail_upgrade.upgrade_error_code.as_deref(),
            Some("hash_mismatch")
        );
        assert!(fast_fail_upgrade.operation_id.is_none());
        assert!(fast_fail_upgrade.active_operation.is_none());

        // 5. Upgrade r1 -> r2 start_install fast publish before probe MUST return Ready(r2)
        //    with update_status == None and operation_id == None (ZERO phantom update/cancel)!
        server.clear_fault(&r2.te_key);
        let fast_pub_upgrade = mgr_r2
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("upgrade fast publish");
        assert_eq!(fast_pub_upgrade.state, HostPackReadinessState::Ready);
        assert_eq!(
            fast_pub_upgrade
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r2.descriptor.descriptor_digest().as_str())
        );
        assert_eq!(fast_pub_upgrade.update_status, PackUpdateStatus::None);
        assert!(fast_pub_upgrade.operation_id.is_none());
        assert!(fast_pub_upgrade.active_operation.is_none());
    }

    #[test]
    fn compensate_uncommitted_install_is_atomic_zero_receipt_and_survives_fast_publish_and_supersession()
     {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });
        let sc_a = scope("inst-comp", "j-a");
        let sc_b = scope("inst-comp", "j-b");

        let mgr_a = make_manager(
            paths.clone(),
            sc_a.clone(),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let mgr_b = make_manager(
            paths.clone(),
            sc_b,
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );

        // 1. Cold in-flight admission + compensation: atomically drops claim, cancels unshared
        //    transfer, writes ZERO owner-cancel outbox receipts (so a crash/restart never creates
        //    a ghost opt-out!).
        let barrier = Arc::new(Barrier::new(2));
        server.set_fault(
            &r1.weights_key,
            KeyFault::BarrierAndDrip {
                chunk_before_wait: 1024,
                barrier: Arc::clone(&barrier),
                drip_delay: Duration::from_millis(50),
            },
        );
        let (snap_cold, epoch_cold) = mgr_a
            .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("cold start");
        assert_eq!(snap_cold.state, HostPackReadinessState::Downloading);
        barrier.wait();

        let undone = mgr_a
            .compensate_uncommitted_install(&te_demand(), epoch_cold, false)
            .expect("compensate cold");
        assert!(undone);
        mgr_a.join_background_workers();
        assert!(
            mgr_a
                .pending_cold_cancel_receipts()
                .expect("receipts")
                .is_empty(),
            "internal compensation must NEVER record an owner-cancel receipt"
        );
        let st_after_cold = crate::policy::read_state_read_only(&paths).expect("state");
        assert!(
            st_after_cold
                .journal(&sc_a)
                .is_none_or(|j| !j.claims.contains_key("te") && j.last_cancel_receipts.is_empty())
        );

        // 2. Cold fast-publish before start_install_with_claim_epoch returns: returns the exact
        //    minted admission epoch; compensation atomically removes fast-published claim + active
        //    with ZERO owner-cancel receipts.
        server.clear_fault(&r1.weights_key);
        let joiner = mgr_a.clone();
        mgr_a.set_after_spawn_hook(Some(Arc::new(move || {
            joiner.join_background_workers();
        })));
        let (fast_snap, fast_epoch) = mgr_a
            .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("fast publish start");
        assert_eq!(fast_snap.state, HostPackReadinessState::Ready);
        let undone_fast = mgr_a
            .compensate_uncommitted_install(&te_demand(), fast_epoch, false)
            .expect("compensate fast publish");
        assert!(undone_fast);
        assert_ne!(
            mgr_a.probe(&te_demand(), auto_intent()).state,
            HostPackReadinessState::Ready
        );
        assert!(
            mgr_a
                .pending_cold_cancel_receipts()
                .expect("receipts")
                .is_empty()
        );

        // 3. Concurrent admission supersession BEFORE start_install_with_claim_epoch returns:
        //    Admission #1 still returns its OWN minted epoch E1 (never re-sampling E2!), and
        //    compensating E1 returns Ok(false) leaving E2 intact.
        let mgr_a2 = mgr_a.clone();
        let e2_slot = Arc::new(std::sync::Mutex::new(None::<u64>));
        let e2_slot_hook = Arc::clone(&e2_slot);
        let hooked_once = Arc::new(AtomicBool::new(false));
        let hooked_once_inner = Arc::clone(&hooked_once);
        mgr_a.set_after_spawn_hook(Some(Arc::new(move || {
            if !hooked_once_inner.swap(true, Ordering::SeqCst) {
                mgr_a2.join_background_workers();
                let (_s2, e2) = mgr_a2
                    .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                    .expect("superseding admission");
                mgr_a2.join_background_workers();
                *e2_slot_hook.lock().expect("lock e2") = Some(e2);
            }
        })));
        let (_s1, e1) = mgr_a
            .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("original admission");
        mgr_a.set_after_spawn_hook(None);
        mgr_a.join_background_workers();
        let e2 = e2_slot.lock().expect("lock e2").expect("e2 recorded");
        assert_ne!(
            e1, e2,
            "admission #1 must return its own minted epoch, not E2"
        );
        assert!(
            !mgr_a
                .compensate_uncommitted_install(&te_demand(), e1, false)
                .expect("stale compensation must be Ok(false)"),
            "superseded E1 compensation must be a no-op"
        );
        assert_eq!(
            mgr_a.probe(&te_demand(), auto_intent()).state,
            HostPackReadinessState::Ready,
            "newer E2 claim must survive E1's compensation"
        );

        // 4. True in-lock contention atomicity: hold `state.json.lock`, spawn compensation for E2
        //    so it blocks trying to acquire the lock, supersede E2 -> E3 while holding the lock,
        //    then release the lock -> blocked compensation wakes up INSIDE state.json.lock, sees
        //    claim_epoch == E3 != E2, returns Ok(false), and E3 survives untouched!
        {
            let lock = crate::policy::lock_state(&paths).expect("hold state.json.lock");
            let mgr_bg = mgr_a.clone();
            let comp_thread = std::thread::spawn(move || {
                mgr_bg.compensate_uncommitted_install(&te_demand(), e2, false)
            });
            std::thread::sleep(Duration::from_millis(60));
            let mut st = crate::policy::read_state_read_only(&paths).expect("read locked state");
            let e3 = st.bump_epoch();
            {
                let claim = st
                    .journal_mut(&sc_a)
                    .claims
                    .get_mut("te")
                    .expect("te claim exists");
                assert_eq!(claim.claim_epoch, e2);
                claim.claim_epoch = e3;
                claim.operation_epoch = e3;
            }
            crate::policy::write_state_locked(&paths, &lock, &st).expect("write E3");
            drop(lock);
            let res = comp_thread.join().expect("join comp").expect("comp ok");
            assert!(
                !res,
                "blocked compensation must observe E3 atomically under state.json.lock and no-op"
            );
            assert_eq!(
                mgr_a.probe(&te_demand(), auto_intent()).state,
                HostPackReadinessState::Ready
            );
        }

        // 5. Sibling-journal isolation + upgrade over usable r1 (`pre_existing_usable = true`):
        //    Journal B also installs r1; Journal A starts r2 upgrade (fast-published) and
        //    compensates with `pre_existing_usable = true` -> r1 restored cleanly on A, zero
        //    owner-cancel receipts, Journal B untouched!
        let _ = mgr_b
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("b install r1");
        let mgr_a_r2 = make_manager(
            paths.clone(),
            sc_a,
            r2.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );
        let joiner_r2 = mgr_a_r2.clone();
        mgr_a_r2.set_after_spawn_hook(Some(Arc::new(move || {
            joiner_r2.join_background_workers();
        })));
        let (upg_snap, upg_epoch) = mgr_a_r2
            .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("fast publish upgrade");
        assert_eq!(
            upg_snap
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r2.descriptor.descriptor_digest().as_str())
        );
        let undone_upg = mgr_a_r2
            .compensate_uncommitted_install(&te_demand(), upg_epoch, true)
            .expect("compensate upgrade");
        assert!(undone_upg);
        let post_upg = mgr_a_r2.probe(&te_demand(), auto_intent());
        assert_eq!(post_upg.state, HostPackReadinessState::Ready);
        assert_eq!(
            post_upg
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r1.descriptor.descriptor_digest().as_str()),
            "compensating uncommitted fast-published upgrade must restore usable r1"
        );
        assert!(
            mgr_a_r2
                .pending_cold_cancel_receipts()
                .expect("receipts")
                .is_empty()
        );
        assert_eq!(
            mgr_b.probe(&te_demand(), auto_intent()).state,
            HostPackReadinessState::Ready
        );
    }

    #[test]
    fn compensate_uncommitted_install_preserves_other_language_update_on_same_journal() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let r1 = standard_r1();
        let r2 = standard_r2_shared_weights(r1.blobs[&r1.weights_key].clone());
        let mut blobs = r1.blobs.clone();
        blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(blobs);
        let disk = Arc::new(FixedDisk {
            available: 50 * 1024 * 1024,
            same_vol: true,
        });
        let sc = scope("inst-same-journal-multi-lang", "journal-shared");
        let hi_demand = || {
            PackDemand::new(
                "hi",
                INDIC_600M_EXT2_FAMILY_ID,
                crate::catalog::INDIC_600M_EXT2_R1_HI_PROFILE_ID,
            )
        };

        // Case A: Telugu installs r1; catalog advances to r2; Hindi starts update (E_hi),
        // Telugu ALSO starts & commits update (E_te > E_hi), r2 publishes; Hindi's Settings
        // save fails and compensates (E_hi, pre_existing_usable=true) -> Telugu's r2 MUST stay active!
        {
            let mgr_r1 = make_manager(
                paths.clone(),
                sc.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1");
            let _ = mgr_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r1");

            let mgr_r2 = make_manager(
                paths.clone(),
                sc.clone(),
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            // Hold install.lock so r2 does not publish before both languages admit claims.
            let install_lock = hold_lock(
                paths.install_lock_target(),
                LockOptions {
                    timeout: Duration::from_secs(2),
                    ..LockOptions::default()
                },
            )
            .expect("hold install lock");
            let (_hi_snap, hi_epoch) = mgr_r2
                .start_install_with_claim_epoch(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r2 admit");
            let (_te_snap, te_epoch) = mgr_r2
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r2 admit");
            assert!(te_epoch > hi_epoch);
            drop(install_lock);
            mgr_r2.join_background_workers();

            assert_eq!(
                mgr_r2
                    .probe(&te_demand(), auto_intent())
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2.descriptor.descriptor_digest().as_str())
            );

            // Hindi's Settings save fails and compensates E_hi -> MUST preserve Telugu's r2!
            let undone = mgr_r2
                .compensate_uncommitted_install(&hi_demand(), hi_epoch, true)
                .expect("compensate hi");
            assert!(undone);
            let te_after = mgr_r2.probe(&te_demand(), auto_intent());
            assert_eq!(te_after.state, HostPackReadinessState::Ready);
            assert_eq!(
                te_after
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2.descriptor.descriptor_digest().as_str()),
                "failed Hindi save must preserve Telugu's committed r2 update (E_te > E_hi)"
            );
            assert!(
                mgr_r2
                    .pending_cold_cancel_receipts()
                    .expect("receipts")
                    .is_empty()
            );
        }

        // Case B: Reverse ordering (E_te < E_hi): Telugu starts & commits r2 first, then Hindi
        // joins r2 while downloading, r2 publishes, Hindi's Settings save fails -> Telugu's r2
        // MUST STILL stay active!
        {
            let tmp_b = TempDir::new().expect("tempdir b");
            let paths_b =
                SpeechPackPaths::new(tmp_b.path().join("cache"), tmp_b.path().join("state"));
            let mgr_r1 = make_manager(
                paths_b.clone(),
                sc.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 b");
            let _ = mgr_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r1 b");

            let mgr_r2 = make_manager(
                paths_b.clone(),
                sc.clone(),
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let install_lock = hold_lock(
                paths_b.install_lock_target(),
                LockOptions {
                    timeout: Duration::from_secs(2),
                    ..LockOptions::default()
                },
            )
            .expect("hold install lock b");
            let (_te_snap, te_epoch) = mgr_r2
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r2 admit b");
            let (_hi_snap, hi_epoch) = mgr_r2
                .start_install_with_claim_epoch(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r2 admit b");
            assert!(hi_epoch > te_epoch);
            drop(install_lock);
            mgr_r2.join_background_workers();

            let undone = mgr_r2
                .compensate_uncommitted_install(&hi_demand(), hi_epoch, true)
                .expect("compensate hi b");
            assert!(undone);
            let te_after = mgr_r2.probe(&te_demand(), auto_intent());
            assert_eq!(te_after.state, HostPackReadinessState::Ready);
            assert_eq!(
                te_after
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2.descriptor.descriptor_digest().as_str()),
                "failed Hindi save must preserve Telugu's committed r2 update (E_te < E_hi)"
            );
        }

        // Case C: Suppressed Hindi (`pre_existing_usable = false`) attempts install while Telugu
        // holds active r2; Hindi fails Settings save -> Hindi claim removed, Telugu's r2 untouched!
        {
            let tmp_c = TempDir::new().expect("tempdir c");
            let paths_c =
                SpeechPackPaths::new(tmp_c.path().join("cache"), tmp_c.path().join("state"));
            let mgr_r2 = make_manager(
                paths_c.clone(),
                sc,
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = mgr_r2
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r2 c");
            let (_hi_snap, hi_epoch) = mgr_r2
                .start_install_with_claim_epoch(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi bind r2 c");
            let undone = mgr_r2
                .compensate_uncommitted_install(&hi_demand(), hi_epoch, false)
                .expect("compensate suppressed hi");
            assert!(undone);
            let te_after = mgr_r2.probe(&te_demand(), auto_intent());
            assert_eq!(te_after.state, HostPackReadinessState::Ready);
            assert_eq!(
                te_after
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2.descriptor.descriptor_digest().as_str()),
                "failed suppressed Hindi save must keep Telugu's r2 intact"
            );
            assert!(
                mgr_r2
                    .pending_cold_cancel_receipts()
                    .expect("receipts")
                    .is_empty()
            );
        }

        // Case D: Warm-bound sibling ordering: Telugu installs r1 (published_epoch E1),
        // Hindi warm-binds r1 (claim_epoch E2 > E1), then Telugu fast-publishes pre-sealed r2
        // and fails its Settings save -> MUST revert back to r1 (not mistake Hindi's warm r1
        // bind for an r2 activation).
        {
            let tmp_d = TempDir::new().expect("tempdir d");
            let paths_d =
                SpeechPackPaths::new(tmp_d.path().join("cache"), tmp_d.path().join("state"));
            let sc_d = scope("inst-same-journal-multi-lang", "journal-warm-revert");
            let other_sc = scope("inst-same-journal-multi-lang", "journal-seeder");
            let mgr_r1 = make_manager(
                paths_d.clone(),
                sc_d.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 d");
            let _ = mgr_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi warm r1 d");

            let seeder_r2 = make_manager(
                paths_d.clone(),
                other_sc,
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = seeder_r2
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("seed r2 on disk");

            let mgr_r2 = make_manager(
                paths_d.clone(),
                sc_d,
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let (te_snap, te_epoch) = mgr_r2
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te fast-publish r2 d");
            assert_eq!(
                te_snap
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2.descriptor.descriptor_digest().as_str())
            );

            let undone = mgr_r2
                .compensate_uncommitted_install(&te_demand(), te_epoch, true)
                .expect("compensate te d");
            assert!(undone);
            for demand in [te_demand(), hi_demand()] {
                let snap = mgr_r2.probe(&demand, auto_intent());
                assert_eq!(snap.state, HostPackReadinessState::Ready);
                assert_eq!(
                    snap.usable_generation
                        .as_ref()
                        .map(|g| g.generation_id.as_str()),
                    Some(r1.descriptor.descriptor_digest().as_str()),
                    "warm-bound sibling must not block reverting uncommitted r2 to r1"
                );
            }
            assert!(
                mgr_r2
                    .pending_cold_cancel_receipts()
                    .expect("receipts d")
                    .is_empty()
            );
        }

        // Case E: Dual concurrent Step-4 failure: both Telugu and Hindi admit r2, r2 publishes,
        // and BOTH fail their Settings save sequentially (te first, then hi) -> MUST revert to r1!
        {
            let tmp_e = TempDir::new().expect("tempdir e");
            let paths_e =
                SpeechPackPaths::new(tmp_e.path().join("cache"), tmp_e.path().join("state"));
            let sc_e = scope("inst-same-journal-multi-lang", "journal-dual-rollback");
            let mgr_r1 = make_manager(
                paths_e.clone(),
                sc_e.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 e");
            let _ = mgr_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r1 e");

            let mgr_r2 = make_manager(
                paths_e.clone(),
                sc_e,
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let install_lock = hold_lock(
                paths_e.install_lock_target(),
                LockOptions {
                    timeout: Duration::from_secs(2),
                    ..LockOptions::default()
                },
            )
            .expect("hold install lock e");
            let (_te_snap, te_epoch) = mgr_r2
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r2 e");
            let (_hi_snap, hi_epoch) = mgr_r2
                .start_install_with_claim_epoch(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r2 e");
            drop(install_lock);
            mgr_r2.join_background_workers();

            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&te_demand(), te_epoch, true)
                    .expect("compensate te e")
            );
            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&hi_demand(), hi_epoch, true)
                    .expect("compensate hi e")
            );
            for demand in [te_demand(), hi_demand()] {
                let snap = mgr_r2.probe(&demand, auto_intent());
                assert_eq!(snap.state, HostPackReadinessState::Ready);
                assert_eq!(
                    snap.usable_generation
                        .as_ref()
                        .map(|g| g.generation_id.as_str()),
                    Some(r1.descriptor.descriptor_digest().as_str()),
                    "sequential rollback of both uncommitted upgrades must revert to r1"
                );
            }
            assert!(
                mgr_r2
                    .pending_cold_cancel_receipts()
                    .expect("receipts e")
                    .is_empty()
            );
        }

        // Case F: Suppressed/unclaimed Hindi (`pre_existing_usable = false`) fast-publishes
        // pre-sealed r2 over Telugu's active r1 and fails Step 4 -> drops Hindi claim AND reverts
        // Telugu back to r1!
        {
            let tmp_f = TempDir::new().expect("tempdir f");
            let paths_f =
                SpeechPackPaths::new(tmp_f.path().join("cache"), tmp_f.path().join("state"));
            let sc_f = scope("inst-same-journal-multi-lang", "journal-suppressed-r2");
            let seeder_sc = scope("inst-same-journal-multi-lang", "journal-seeder-f");
            let mgr_r1 = make_manager(
                paths_f.clone(),
                sc_f.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 f");

            let seeder_r2 = make_manager(
                paths_f.clone(),
                seeder_sc,
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = seeder_r2
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("seed r2 f");

            let mgr_r2 = make_manager(
                paths_f.clone(),
                sc_f,
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let (hi_snap, hi_epoch) = mgr_r2
                .start_install_with_claim_epoch(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi fast-publish r2 f");
            assert_eq!(
                hi_snap
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2.descriptor.descriptor_digest().as_str())
            );

            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&hi_demand(), hi_epoch, false)
                    .expect("compensate suppressed hi f")
            );
            let te_after = mgr_r2.probe(&te_demand(), auto_intent());
            assert_eq!(te_after.state, HostPackReadinessState::Ready);
            assert_eq!(
                te_after
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r1.descriptor.descriptor_digest().as_str()),
                "failed suppressed Hindi r2 bind must revert Telugu back to r1"
            );
            let hi_after = mgr_r2.probe(&hi_demand(), auto_intent());
            assert!(hi_after.usable_generation.is_none());
            assert!(
                mgr_r2
                    .pending_cold_cancel_receipts()
                    .expect("receipts f")
                    .is_empty()
            );
        }

        // Case G: Pending Telugu r2 upgrade cancelled before publication, then Hindi locally
        // binds pre-sealed r2 and compensates -> Telugu never activated r2, so Hindi's rollback
        // still reverts fam.active to r1!
        {
            let tmp_g = TempDir::new().expect("tempdir g");
            let paths_g =
                SpeechPackPaths::new(tmp_g.path().join("cache"), tmp_g.path().join("state"));
            let sc_g = scope("inst-same-journal-multi-lang", "journal-cancel-race");
            let seeder_sc = scope("inst-same-journal-multi-lang", "journal-seeder-g");
            let mgr_r1 = make_manager(
                paths_g.clone(),
                sc_g.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 g");
            let _ = mgr_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r1 g");

            let mgr_r2 = make_manager(
                paths_g.clone(),
                sc_g,
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let install_lock = hold_lock(
                paths_g.install_lock_target(),
                LockOptions {
                    timeout: Duration::from_secs(2),
                    ..LockOptions::default()
                },
            )
            .expect("hold install lock g");
            let (te_pending, _te_epoch) = mgr_r2
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te pending r2 g");
            let te_op_id = te_pending.operation_id.expect("te pending op_id");
            let cancel_out = mgr_r2
                .cancel_download_by_operation_id(&te_demand(), &te_op_id, None)
                .expect("cancel te update g");
            assert!(matches!(cancel_out, CancelOutcome::CancelledUpdate(_)));
            drop(install_lock);
            mgr_r2.join_background_workers();

            let seeder_r2 = make_manager(
                paths_g.clone(),
                seeder_sc,
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk,
            );
            let _ = seeder_r2
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("seed r2 g");
            let (_hi_snap, hi_epoch) = mgr_r2
                .start_install_with_claim_epoch(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi fast-publish r2 g");
            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&hi_demand(), hi_epoch, true)
                    .expect("compensate hi g")
            );
            for demand in [te_demand(), hi_demand()] {
                let snap = mgr_r2.probe(&demand, auto_intent());
                assert_eq!(snap.state, HostPackReadinessState::Ready);
                assert_eq!(
                    snap.usable_generation
                        .as_ref()
                        .map(|g| g.generation_id.as_str()),
                    Some(r1.descriptor.descriptor_digest().as_str()),
                    "cancelled Telugu update must not block reverting Hindi's uncommitted r2"
                );
            }
            assert!(
                mgr_r2
                    .pending_cold_cancel_receipts()
                    .expect("receipts g")
                    .is_empty()
            );
        }

        // Case H: Pending r3 save fails BEFORE publication while r2 is committed and r1 is
        // retained -> MUST keep r2 active AND preserve `te`'s activated digest as r2 (never
        // relabel it as r1), AND a subsequent background-published r3 failed save reverts r3 -> r2.
        {
            let tmp_h = TempDir::new().expect("tempdir h");
            let paths_h =
                SpeechPackPaths::new(tmp_h.path().join("cache"), tmp_h.path().join("state"));
            let sc_h = scope("inst-same-journal-multi-lang", "journal-r3-pending");
            let r3 = build_fixture_pack(
                "r3",
                r1.blobs[&r1.weights_key].clone(),
                vec![0x55u8; 8 * 1024],
                vec![0x66u8; 8 * 1024],
                b"tok-r3\n".to_vec(),
            );
            let mut blobs_h = r1.blobs.clone();
            blobs_h.extend(r2.blobs.clone());
            blobs_h.extend(r3.blobs.clone());
            let server_h = LoopbackOriginServer::start(blobs_h);
            let disk_h = Arc::new(FixedDisk {
                available: 50 * 1024 * 1024,
                same_vol: true,
            });
            let r1_digest = r1.descriptor.descriptor_digest();
            let r2_digest = r2.descriptor.descriptor_digest();

            let mgr_r1 = make_manager(
                paths_h.clone(),
                sc_h.clone(),
                r1.descriptor.clone(),
                &server_h.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_h.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 h");
            let _ = mgr_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r1 h");

            let mgr_r2 = make_manager(
                paths_h.clone(),
                sc_h.clone(),
                r2.descriptor.clone(),
                &server_h.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_h.clone(),
            );
            let _ = mgr_r2
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r2 h");

            let mgr_r3 = make_manager(
                paths_h.clone(),
                sc_h.clone(),
                r3.descriptor.clone(),
                &server_h.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_h.clone(),
            );
            // Hold install.lock so r3 stays pending (unpublished) when Settings save fails.
            let install_lock = hold_lock(
                paths_h.install_lock_target(),
                LockOptions {
                    timeout: Duration::from_secs(2),
                    ..LockOptions::default()
                },
            )
            .expect("hold install lock h");
            let (_r3_snap, r3_epoch) = mgr_r3
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te pending r3 h");
            assert!(
                mgr_r3
                    .compensate_uncommitted_install(&te_demand(), r3_epoch, true)
                    .expect("compensate pending r3 h")
            );
            drop(install_lock);
            mgr_r3.join_background_workers();

            let st_after_pending = read_state_read_only(&paths_h).expect("state after pending r3");
            let j_h = st_after_pending.journal(&sc_h).expect("journal h");
            let fam_h = j_h.families.get(INDIC_600M_EXT2_FAMILY_ID).expect("fam h");
            assert_eq!(
                fam_h.active.as_ref().map(|a| a.descriptor_digest.as_str()),
                Some(r2_digest.as_str()),
                "pending r3 failed save before publish must leave r2 active"
            );
            assert_eq!(
                fam_h
                    .predecessor
                    .as_ref()
                    .map(|p| p.descriptor_digest.as_str()),
                Some(r1_digest.as_str()),
                "pending r3 failed save before publish must retain r1 predecessor"
            );
            assert_eq!(
                j_h.claims
                    .get("te")
                    .and_then(|c| c.activated_generation_digest.as_deref()),
                Some(r2_digest.as_str()),
                "pending r3 failed save must preserve te's committed r2 activation (not relabel as r1)"
            );
            assert_eq!(
                j_h.claims
                    .get("te")
                    .and_then(|c| c.pending_rollback_activation.as_ref()),
                None
            );
            assert_eq!(
                j_h.claims
                    .get("hi")
                    .and_then(|c| c.activated_generation_digest.as_deref()),
                Some(r1_digest.as_str())
            );

            // Now let r3 finish publishing in the background and fail Settings save -> MUST revert r3 -> r2!
            let (_r3_pub_snap, r3_pub_epoch) = mgr_r3
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te publish r3 h");
            mgr_r3.join_background_workers();
            assert_eq!(
                mgr_r3
                    .probe(&te_demand(), auto_intent())
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r3.descriptor.descriptor_digest().as_str())
            );
            assert!(
                mgr_r3
                    .compensate_uncommitted_install(&te_demand(), r3_pub_epoch, true)
                    .expect("compensate published r3 h")
            );
            let st_after_pub_rb = read_state_read_only(&paths_h).expect("state after r3 pub rb");
            let j_pub = st_after_pub_rb.journal(&sc_h).expect("journal pub rb");
            assert_eq!(
                j_pub
                    .families
                    .get(INDIC_600M_EXT2_FAMILY_ID)
                    .and_then(|f| f.active.as_ref())
                    .map(|a| a.descriptor_digest.as_str()),
                Some(r2_digest.as_str()),
                "failed save after r3 published must revert back to r2"
            );
            assert_eq!(
                j_pub
                    .claims
                    .get("te")
                    .and_then(|c| c.activated_generation_digest.as_deref()),
                Some(r2_digest.as_str())
            );
        }

        // Case I: Failed same-r2 rebind with r1 retained — both for `te` (already committed r2)
        // and for `hi` (only committed r1): each language restores its exact pre-attempt
        // committed activation, while r2 stays active and r1 stays retained.
        {
            let tmp_i = TempDir::new().expect("tempdir i");
            let paths_i =
                SpeechPackPaths::new(tmp_i.path().join("cache"), tmp_i.path().join("state"));
            let sc_i = scope("inst-same-journal-multi-lang", "journal-same-r2-rebind");
            let disk_i = Arc::new(FixedDisk {
                available: 50 * 1024 * 1024,
                same_vol: true,
            });
            let r1_digest = r1.descriptor.descriptor_digest();
            let r2_digest = r2.descriptor.descriptor_digest();

            let mgr_r1 = make_manager(
                paths_i.clone(),
                sc_i.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_i.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 i");
            let _ = mgr_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r1 i");

            let mgr_r2 = make_manager(
                paths_i.clone(),
                sc_i.clone(),
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_i,
            );
            let _ = mgr_r2
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r2 i");

            // Subcase I1: `te` (already committed r2) performs same-r2 rebind and fails save.
            let (_te_rebind_snap, te_rebind_epoch) = mgr_r2
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te same-r2 rebind");
            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&te_demand(), te_rebind_epoch, true)
                    .expect("compensate te same-r2 rebind")
            );
            let st_i1 = read_state_read_only(&paths_i).expect("state i1");
            let j_i1 = st_i1.journal(&sc_i).expect("journal i1");
            let fam_i1 = j_i1
                .families
                .get(INDIC_600M_EXT2_FAMILY_ID)
                .expect("fam i1");
            assert_eq!(
                fam_i1.active.as_ref().map(|a| a.descriptor_digest.as_str()),
                Some(r2_digest.as_str())
            );
            assert_eq!(
                fam_i1
                    .predecessor
                    .as_ref()
                    .map(|p| p.descriptor_digest.as_str()),
                Some(r1_digest.as_str())
            );
            assert_eq!(
                j_i1.claims
                    .get("te")
                    .and_then(|c| c.activated_generation_digest.as_deref()),
                Some(r2_digest.as_str()),
                "failed same-r2 rebind for te must keep te's r2 activation (not relabel as r1)"
            );

            // Subcase I2: `hi` (only committed r1) performs same-r2 rebind and fails save ->
            // `hi` reverts back to r1 while `te`'s r2 keeps fam.active on r2!
            let (_hi_rebind_snap, hi_rebind_epoch) = mgr_r2
                .start_install_with_claim_epoch(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi same-r2 rebind");
            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&hi_demand(), hi_rebind_epoch, true)
                    .expect("compensate hi same-r2 rebind")
            );
            let st_i2 = read_state_read_only(&paths_i).expect("state i2");
            let j_i2 = st_i2.journal(&sc_i).expect("journal i2");
            let fam_i2 = j_i2
                .families
                .get(INDIC_600M_EXT2_FAMILY_ID)
                .expect("fam i2");
            assert_eq!(
                fam_i2.active.as_ref().map(|a| a.descriptor_digest.as_str()),
                Some(r2_digest.as_str())
            );
            assert_eq!(
                fam_i2
                    .predecessor
                    .as_ref()
                    .map(|p| p.descriptor_digest.as_str()),
                Some(r1_digest.as_str())
            );
            assert_eq!(
                j_i2.claims
                    .get("te")
                    .and_then(|c| c.activated_generation_digest.as_deref()),
                Some(r2_digest.as_str())
            );
            assert_eq!(
                j_i2.claims
                    .get("hi")
                    .and_then(|c| c.activated_generation_digest.as_deref()),
                Some(r1_digest.as_str()),
                "failed same-r2 rebind for r1-only sibling must restore hi's prior r1 activation"
            );
        }

        // Case J: Sequential fast-publish (`te`) + same-r2 rebind (`hi`) where BOTH fail
        // Settings save (`te` first, then `hi`) -> MUST revert fam.active back to r1!
        {
            let tmp_j = TempDir::new().expect("tempdir j");
            let paths_j =
                SpeechPackPaths::new(tmp_j.path().join("cache"), tmp_j.path().join("state"));
            let sc_j = scope("inst-same-journal-multi-lang", "journal-fastpub-rebind");
            let seeder_sc = scope("inst-same-journal-multi-lang", "journal-seeder-j");
            let disk_j = Arc::new(FixedDisk {
                available: 50 * 1024 * 1024,
                same_vol: true,
            });
            let r1_digest = r1.descriptor.descriptor_digest();
            let r2_digest = r2.descriptor.descriptor_digest();

            let mgr_r1 = make_manager(
                paths_j.clone(),
                sc_j.clone(),
                r1.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_j.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 j");
            let _ = mgr_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r1 j");

            let seeder_r2 = make_manager(
                paths_j.clone(),
                seeder_sc,
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_j.clone(),
            );
            let _ = seeder_r2
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("seed r2 j");

            let mgr_r2 = make_manager(
                paths_j.clone(),
                sc_j.clone(),
                r2.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_j,
            );
            let (_te_snap, te_epoch) = mgr_r2
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te fast-publish r2 j");
            let (_hi_snap, hi_epoch) = mgr_r2
                .start_install_with_claim_epoch(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi same-r2 bind j");
            assert!(hi_epoch > te_epoch);

            // `te` fails first -> `hi` still has r2 activation, so fam.active stays r2 for now.
            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&te_demand(), te_epoch, true)
                    .expect("compensate te j")
            );
            assert_eq!(
                mgr_r2
                    .probe(&hi_demand(), auto_intent())
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2_digest.as_str())
            );

            // `hi` fails second -> neither language retains r2 activation, so fam.active reverts to r1!
            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&hi_demand(), hi_epoch, true)
                    .expect("compensate hi j")
            );
            for demand in [te_demand(), hi_demand()] {
                let snap = mgr_r2.probe(&demand, auto_intent());
                assert_eq!(snap.state, HostPackReadinessState::Ready);
                assert_eq!(
                    snap.usable_generation
                        .as_ref()
                        .map(|g| g.generation_id.as_str()),
                    Some(r1_digest.as_str()),
                    "sequential fast-publish + same-r2 rebind failures must revert to r1"
                );
            }
        }

        // Case K: Legacy state.json created BEFORE `activated_generation_digest` and
        // `pending_rollback_activation` existed — exercises pending r3, same-r2 rebind with r1
        // retained (for both committed-r2 and r1-only siblings), and warm-bound r1 sibling during
        // uncommitted r2 rollback.
        {
            let strip_new_fields = |paths: &SpeechPackPaths| {
                let p = paths.state_file();
                let mut raw: serde_json::Value =
                    serde_json::from_str(&fs::read_to_string(&p).expect("read legacy state"))
                        .expect("parse legacy state");
                for inst in raw["installations"]
                    .as_object_mut()
                    .expect("installations")
                    .values_mut()
                {
                    for j in inst["journals"]
                        .as_object_mut()
                        .expect("journals")
                        .values_mut()
                    {
                        for claim in j["claims"].as_object_mut().expect("claims").values_mut() {
                            if let Some(obj) = claim.as_object_mut() {
                                obj.remove("activated_generation_digest");
                                obj.remove("pending_rollback_activation");
                            }
                        }
                        for fam in j["families"]
                            .as_object_mut()
                            .expect("families")
                            .values_mut()
                        {
                            if let Some(obj) = fam.as_object_mut() {
                                obj.remove("deferred_uncommitted_revert_digest");
                            }
                        }
                    }
                }
                fs::write(&p, serde_json::to_string_pretty(&raw).expect("ser"))
                    .expect("write legacy state");
            };

            // Subcase K1: Legacy state with `te` committed r2 (via background download), `hi`
            // only warm-bound r1, r1 retained as predecessor.
            let tmp_k1 = TempDir::new().expect("tempdir k1");
            let paths_k1 =
                SpeechPackPaths::new(tmp_k1.path().join("cache"), tmp_k1.path().join("state"));
            let sc_k1 = scope("inst-same-journal-multi-lang", "journal-legacy-r2-r3");
            let r3 = build_fixture_pack(
                "r3",
                r1.blobs[&r1.weights_key].clone(),
                vec![0x55u8; 8 * 1024],
                vec![0x66u8; 8 * 1024],
                b"tok-r3\n".to_vec(),
            );
            let mut blobs_k = r1.blobs.clone();
            blobs_k.extend(r2.blobs.clone());
            blobs_k.extend(r3.blobs.clone());
            let server_k = LoopbackOriginServer::start(blobs_k);
            let disk_k = Arc::new(FixedDisk {
                available: 50 * 1024 * 1024,
                same_vol: true,
            });
            let r1_digest = r1.descriptor.descriptor_digest();
            let r2_digest = r2.descriptor.descriptor_digest();

            let mgr_r1 = make_manager(
                paths_k1.clone(),
                sc_k1.clone(),
                r1.descriptor.clone(),
                &server_k.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_k.clone(),
            );
            let _ = mgr_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 k1");
            let _ = mgr_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi r1 k1");

            let mgr_r2 = make_manager(
                paths_k1.clone(),
                sc_k1.clone(),
                r2.descriptor.clone(),
                &server_k.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_k.clone(),
            );
            let _ = mgr_r2
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r2 k1");

            // Strip new fields to simulate state.json written before this repair.
            strip_new_fields(&paths_k1);

            // (a) Legacy `te` pending r3 save fails before publish -> keeps r2 active AND records te=r2!
            let mgr_r3 = make_manager(
                paths_k1.clone(),
                sc_k1.clone(),
                r3.descriptor.clone(),
                &server_k.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_k.clone(),
            );
            let install_lock = hold_lock(
                paths_k1.install_lock_target(),
                LockOptions {
                    timeout: Duration::from_secs(2),
                    ..LockOptions::default()
                },
            )
            .expect("hold install lock k1");
            let (_r3_snap, r3_epoch) = mgr_r3
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("legacy te pending r3");
            assert!(
                mgr_r3
                    .compensate_uncommitted_install(&te_demand(), r3_epoch, true)
                    .expect("compensate legacy te pending r3")
            );
            drop(install_lock);
            mgr_r3.join_background_workers();

            let st_k1a = read_state_read_only(&paths_k1).expect("state k1a");
            let j_k1a = st_k1a.journal(&sc_k1).expect("journal k1a");
            assert_eq!(
                j_k1a
                    .families
                    .get(INDIC_600M_EXT2_FAMILY_ID)
                    .and_then(|f| f.active.as_ref())
                    .map(|a| a.descriptor_digest.as_str()),
                Some(r2_digest.as_str())
            );
            assert_eq!(
                j_k1a
                    .claims
                    .get("te")
                    .and_then(|c| c.activated_generation_digest.as_deref()),
                Some(r2_digest.as_str()),
                "legacy te committed r2 must not be relabeled r1 on failed pending r3"
            );

            // (b) Re-strip new fields; legacy `te` same-r2 rebind fails -> keeps te=r2!
            strip_new_fields(&paths_k1);
            let (_te_rb_snap, te_rb_epoch) = mgr_r2
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("legacy te same-r2 rebind");
            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&te_demand(), te_rb_epoch, true)
                    .expect("compensate legacy te same-r2 rebind")
            );
            let st_k1b = read_state_read_only(&paths_k1).expect("state k1b");
            assert_eq!(
                st_k1b
                    .journal(&sc_k1)
                    .and_then(|j| j.claims.get("te"))
                    .and_then(|c| c.activated_generation_digest.as_deref()),
                Some(r2_digest.as_str()),
                "legacy te same-r2 rebind must preserve te=r2"
            );

            // (c) Re-strip new fields; legacy r1-only `hi` same-r2 rebind fails -> reverts hi=r1
            // while legacy `te` (still stripped!) keeps fam.active on r2!
            strip_new_fields(&paths_k1);
            let (_hi_rb_snap, hi_rb_epoch) = mgr_r2
                .start_install_with_claim_epoch(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("legacy hi same-r2 rebind");
            assert!(
                mgr_r2
                    .compensate_uncommitted_install(&hi_demand(), hi_rb_epoch, true)
                    .expect("compensate legacy hi same-r2 rebind")
            );
            let st_k1c = read_state_read_only(&paths_k1).expect("state k1c");
            let j_k1c = st_k1c.journal(&sc_k1).expect("journal k1c");
            assert_eq!(
                j_k1c
                    .families
                    .get(INDIC_600M_EXT2_FAMILY_ID)
                    .and_then(|f| f.active.as_ref())
                    .map(|a| a.descriptor_digest.as_str()),
                Some(r2_digest.as_str())
            );
            assert_eq!(
                j_k1c
                    .claims
                    .get("hi")
                    .and_then(|c| c.activated_generation_digest.as_deref()),
                Some(r1_digest.as_str()),
                "legacy r1-only hi same-r2 rebind must restore hi=r1"
            );

            // Subcase K2: Legacy warm-bound `hi` on r1 (claim_epoch > r1.published_epoch, no new
            // fields) must NOT block reverting `te`'s uncommitted fast-published r2 back to r1!
            let tmp_k2 = TempDir::new().expect("tempdir k2");
            let paths_k2 =
                SpeechPackPaths::new(tmp_k2.path().join("cache"), tmp_k2.path().join("state"));
            let sc_k2 = scope("inst-same-journal-multi-lang", "journal-legacy-warm");
            let seeder_k2 = scope("inst-same-journal-multi-lang", "journal-seeder-k2");
            let mgr_k2_r1 = make_manager(
                paths_k2.clone(),
                sc_k2.clone(),
                r1.descriptor.clone(),
                &server_k.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_k.clone(),
            );
            let _ = mgr_k2_r1
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te r1 k2");
            let _ = mgr_k2_r1
                .install_blocking(&hi_demand(), MeteredOverride::DeferOnMetered)
                .expect("hi warm r1 k2");
            strip_new_fields(&paths_k2);

            let seeder_mgr_k2 = make_manager(
                paths_k2.clone(),
                seeder_k2,
                r2.descriptor.clone(),
                &server_k.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_k.clone(),
            );
            let _ = seeder_mgr_k2
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("seed r2 k2");

            let mgr_k2_r2 = make_manager(
                paths_k2.clone(),
                sc_k2,
                r2.descriptor.clone(),
                &server_k.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk_k,
            );
            let (_te_k2_snap, te_k2_epoch) = mgr_k2_r2
                .start_install_with_claim_epoch(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("te fast-publish r2 k2");
            assert!(
                mgr_k2_r2
                    .compensate_uncommitted_install(&te_demand(), te_k2_epoch, true)
                    .expect("compensate te k2")
            );
            for demand in [te_demand(), hi_demand()] {
                let snap = mgr_k2_r2.probe(&demand, auto_intent());
                assert_eq!(snap.state, HostPackReadinessState::Ready);
                assert_eq!(
                    snap.usable_generation
                        .as_ref()
                        .map(|g| g.generation_id.as_str()),
                    Some(r1_digest.as_str()),
                    "legacy warm-bound hi on r1 must not block reverting uncommitted r2 to r1"
                );
            }
        }
    }

    type RecordedJobWrites = Arc<Mutex<Vec<(String, Option<u64>)>>>;
    type RecordedJobWriteOutcomes = Arc<Mutex<Vec<(String, Option<u64>, bool)>>>;

    struct BarrierReadinessProbe {
        entered: Arc<Barrier>,
        release: Arc<Barrier>,
    }

    impl PackReadinessProbe for BarrierReadinessProbe {
        fn verify_staged(
            &self,
            _descriptor: &FamilyDescriptor,
            _staged_dir: &Path,
        ) -> Result<(), String> {
            self.entered.wait();
            self.release.wait();
            Ok(())
        }
    }

    fn wait_until(timeout: Duration, mut pred: impl FnMut() -> bool) -> bool {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if pred() {
                return true;
            }
            thread::sleep(Duration::from_millis(10));
        }
        pred()
    }

    fn deterministic_bytes(len: usize, seed: u8) -> Vec<u8> {
        (0..len)
            .map(|i| seed.wrapping_add((i % 251) as u8))
            .collect()
    }

    #[test]
    fn multi_chunk_resume_bounds_job_writes_and_keeps_phase_and_cross_process_truth() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let pack = build_fixture_pack(
            "r1",
            deterministic_bytes(2 * 1024 * 1024, 0x31),
            deterministic_bytes(128 * 1024, 0x41),
            deterministic_bytes(128 * 1024, 0x51),
            b"tok0\ntok1\ntok2\n".to_vec(),
        );
        let total_bytes = pack.descriptor.total_member_bytes();
        let member_count = pack.descriptor.members.len();
        let prefix_bytes = 320 * 1024_usize;

        let server = LoopbackOriginServer::start(pack.blobs.clone());
        server.set_fault(
            &pack.weights_key,
            KeyFault::TruncateFirst {
                limit: prefix_bytes,
            },
        );
        let disk = Arc::new(FixedDisk {
            available: 8 * 1024 * 1024 * 1024,
            same_vol: true,
        });
        let sc = scope("inst-progress-resume", "journal-a");

        // Phase 1: interrupt after 320 KiB (5 x 64 KiB chunks).
        let mgr_p1 = make_manager(
            paths.clone(),
            sc.clone(),
            pack.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let p1_writes: RecordedJobWrites = Arc::new(Mutex::new(Vec::new()));
        let p1_writes_obs = Arc::clone(&p1_writes);
        mgr_p1.set_job_write_observer(Some(Arc::new(move |rec| {
            p1_writes_obs
                .lock()
                .expect("p1 writes")
                .push((rec.phase.clone(), rec.bytes_received));
            None
        })));

        let p1_start = Instant::now();
        let p1_err = mgr_p1
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect_err("truncated weights must fail phase 1");
        let p1_elapsed = p1_start.elapsed();
        assert!(matches!(p1_err, SpeechPackError::Download { .. }));
        assert!(!paths.job_file().exists(), "job.json removed on failure");

        let idle_snap = mgr_p1.probe(&te_demand(), auto_intent());
        assert_eq!(idle_snap.state, HostPackReadinessState::OfflineRetrying);
        assert_eq!(idle_snap.transfer.resumable_bytes, prefix_bytes as u64);
        assert_eq!(
            idle_snap.transfer.bytes_received, None,
            "idle OfflineRetrying snapshot must not synthesize active bytes_received"
        );
        let p1_count = p1_writes.lock().expect("p1 writes").len();
        assert!(
            p1_count <= 1 + p1_elapsed.as_secs() as usize,
            "phase 1 job writes should be bounded (got {p1_count} over {p1_elapsed:?})"
        );

        // Phase 2: hold install.lock across start_install to test pre-worker startup accuracy,
        // then resume via HTTP 206, pause inside verify_staged to verify cross-process truth
        // and in-process disk independence, and verify bounded emitter write count.
        server.clear_fault(&pack.weights_key);
        let verify_entered = Arc::new(Barrier::new(2));
        let verify_release = Arc::new(Barrier::new(2));
        let probe = Arc::new(BarrierReadinessProbe {
            entered: Arc::clone(&verify_entered),
            release: Arc::clone(&verify_release),
        });
        let mgr_p2 = make_manager(
            paths.clone(),
            sc.clone(),
            pack.descriptor.clone(),
            &server.base_url,
            probe,
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        mgr_p2.reconcile_startup().unwrap();
        let cross_proc_mgr = make_manager(
            paths.clone(),
            sc,
            pack.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );
        let p2_writes: RecordedJobWrites = Arc::new(Mutex::new(Vec::new()));
        let p2_writes_obs = Arc::clone(&p2_writes);
        mgr_p2.set_job_write_observer(Some(Arc::new(move |rec| {
            p2_writes_obs
                .lock()
                .expect("p2 writes")
                .push((rec.phase.clone(), rec.bytes_received));
            None
        })));

        fs::create_dir_all(&paths.cache_root).expect("create cache root");
        let held_lock = hold_lock(
            paths.install_lock_target(),
            LockOptions {
                timeout: Duration::from_secs(5),
                ..LockOptions::default()
            },
        )
        .expect("hold install.lock");

        let start_snap = mgr_p2
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("start phase 2 install");
        assert_eq!(start_snap.state, HostPackReadinessState::Downloading);
        assert_eq!(
            start_snap.transfer.bytes_received,
            Some(prefix_bytes as u64),
            "pre-worker start_install probe must report resumable_bytes instead of 0"
        );
        let p2_start = Instant::now();
        drop(held_lock);

        verify_entered.wait();
        let p2_transfer_elapsed = p2_start.elapsed();

        let cross_verifying = cross_proc_mgr.probe(&te_demand(), auto_intent());
        assert_eq!(cross_verifying.state, HostPackReadinessState::Verifying);
        assert_eq!(cross_verifying.transfer.bytes_received, Some(total_bytes));

        let in_proc_verifying = mgr_p2.probe(&te_demand(), auto_intent());
        assert_eq!(in_proc_verifying.state, HostPackReadinessState::Verifying);
        assert_eq!(in_proc_verifying.transfer.bytes_received, Some(total_bytes));

        // Delete job.json and then write stale downloading state: in-process probe must not
        // depend on job.json for phase or bytes_received.
        let _ = fs::remove_file(paths.job_file());
        let after_delete = mgr_p2.probe(&te_demand(), auto_intent());
        assert_eq!(after_delete.state, HostPackReadinessState::Verifying);
        assert_eq!(after_delete.transfer.bytes_received, Some(total_bytes));

        write_job(
            &paths,
            &JobRecord {
                family_id: pack.descriptor.family_id.clone(),
                descriptor_digest: pack.descriptor.descriptor_digest(),
                phase: "downloading".to_owned(),
                bytes_received: Some(1234),
                bytes_total: None,
                pid: std::process::id(),
            },
        )
        .expect("write stale job");
        let after_stale = mgr_p2.probe(&te_demand(), auto_intent());
        assert_eq!(after_stale.state, HostPackReadinessState::Verifying);
        assert_eq!(after_stale.transfer.bytes_received, Some(total_bytes));

        verify_release.wait();
        mgr_p2.join_background_workers();

        assert!(!paths.job_file().exists(), "job.json removed on completion");
        for snap in [
            mgr_p2.probe(&te_demand(), auto_intent()),
            cross_proc_mgr.probe(&te_demand(), auto_intent()),
        ] {
            assert_eq!(snap.state, HostPackReadinessState::Ready);
            assert_eq!(snap.disk_used_bytes, total_bytes);
            assert_eq!(snap.transfer.bytes_received, None);
        }
        assert_eq!(
            server.range_headers_for(&pack.weights_key),
            vec![format!("bytes={prefix_bytes}-")]
        );

        let recorded = p2_writes.lock().expect("p2 writes");
        assert_eq!(
            recorded.first(),
            Some(&("downloading".to_owned(), Some(prefix_bytes as u64)))
        );
        assert_eq!(
            recorded.last(),
            Some(&("verifying".to_owned(), Some(total_bytes)))
        );
        let max_expected_writes = 1 + member_count + 1 + p2_transfer_elapsed.as_secs() as usize;
        let resumed_chunks = (2 * 1024 * 1024 - prefix_bytes).div_ceil(64 * 1024);
        assert!(
            recorded.len() <= max_expected_writes && recorded.len() < resumed_chunks / 2,
            "expected bounded job.json writes (<= {max_expected_writes} and < {}), got {} over {:?}: {:?}",
            resumed_chunks / 2,
            recorded.len(),
            p2_transfer_elapsed,
            *recorded
        );
    }

    #[test]
    fn mid_member_periodic_persistence_flushes_after_one_second_for_cross_process_observer() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let weights_len = 512 * 1024_usize;
        let pack = build_fixture_pack(
            "r1",
            deterministic_bytes(weights_len, 0x22),
            vec![0x11; 8 * 1024],
            vec![0x33; 8 * 1024],
            b"tok0\ntok1\n".to_vec(),
        );
        let entered = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));

        let server = LoopbackOriginServer::start(pack.blobs.clone());
        server.set_fault(
            &pack.weights_key,
            KeyFault::PeriodicTickAndPause {
                chunk_before_sleep: 64 * 1024,
                sleep_duration: Duration::from_millis(1150),
                chunk_after_sleep: 64 * 1024,
                entered: Arc::clone(&entered),
                release: Arc::clone(&release),
            },
        );
        let disk = Arc::new(FixedDisk {
            available: 8 * 1024 * 1024 * 1024,
            same_vol: true,
        });
        let sc = scope("inst-periodic-flush", "journal-a");
        let mgr = make_manager(
            paths.clone(),
            sc.clone(),
            pack.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let cross_proc_mgr = make_manager(
            paths.clone(),
            sc,
            pack.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );
        let writes: RecordedJobWrites = Arc::new(Mutex::new(Vec::new()));
        let writes_obs = Arc::clone(&writes);
        mgr.set_job_write_observer(Some(Arc::new(move |rec| {
            writes_obs
                .lock()
                .expect("writes")
                .push((rec.phase.clone(), rec.bytes_received));
            None
        })));

        let _ = mgr
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("start install");
        entered.wait();

        let saw_mid_member_write = wait_until(Duration::from_secs(3), || {
            writes.lock().expect("writes").iter().any(|(phase, bytes)| {
                phase == "downloading"
                    && matches!(*bytes, Some(b) if b > 0 && b < weights_len as u64)
            })
        });
        assert!(
            saw_mid_member_write,
            "expected at least one mid-member periodic job.json write after >= 1 s; saw {:?}",
            *writes.lock().expect("writes")
        );

        let saw_cross_mid = wait_until(Duration::from_secs(3), || {
            let snap = cross_proc_mgr.probe(&te_demand(), auto_intent());
            snap.state == HostPackReadinessState::Downloading
                && matches!(
                    snap.transfer.bytes_received,
                    Some(b) if b > 0 && b < weights_len as u64
                )
        });
        let cross_mid = cross_proc_mgr.probe(&te_demand(), auto_intent());
        assert!(
            saw_cross_mid,
            "cross-process observer must see updated mid-member progress on disk, got state={:?} bytes={:?}",
            cross_mid.state, cross_mid.transfer.bytes_received
        );
        assert_eq!(cross_mid.state, HostPackReadinessState::Downloading);
        let mid_bytes = cross_mid
            .transfer
            .bytes_received
            .expect("cross-process mid-member bytes");
        assert!(
            mid_bytes > 0 && mid_bytes < weights_len as u64,
            "cross-process observer must see updated mid-member progress, got {mid_bytes}"
        );

        release.wait();
        mgr.join_background_workers();

        assert_eq!(
            mgr.probe(&te_demand(), auto_intent()).state,
            HostPackReadinessState::Ready
        );
        assert!(!paths.job_file().exists());
    }

    #[test]
    fn multi_member_upgrade_and_same_size_tampered_repair_advance_monotonically() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let shared_hi = deterministic_bytes(192 * 1024, 0x61);
        let shared_te = deterministic_bytes(192 * 1024, 0x71);
        let shared_tokens = b"tok0\ntok1\ntok2\n".to_vec();

        let r1 = build_fixture_pack(
            "r1",
            deterministic_bytes(256 * 1024, 0x11),
            shared_hi.clone(),
            shared_te.clone(),
            shared_tokens.clone(),
        );
        let r2 = build_fixture_pack(
            "r2",
            deterministic_bytes(256 * 1024, 0x99),
            shared_hi.clone(),
            shared_te.clone(),
            shared_tokens.clone(),
        );
        let r2_reusable_bytes = (shared_hi.len()
            + shared_te.len()
            + shared_tokens.len()
            + INDIC_600M_EXT2_R1_NOTICE_BYTES.len()) as u64;
        let r2_total_bytes = r2.descriptor.total_member_bytes();
        assert!(r2_reusable_bytes > 64 * 1024);

        let mut all_blobs = r1.blobs.clone();
        all_blobs.extend(r2.blobs.clone());
        let server = LoopbackOriginServer::start(all_blobs);
        let disk = Arc::new(FixedDisk {
            available: 8 * 1024 * 1024 * 1024,
            same_vol: true,
        });
        let sc = scope("inst-monotonic-upgrade", "journal-a");

        let mgr_r1 = make_manager(
            paths.clone(),
            sc.clone(),
            r1.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let _ = mgr_r1
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("install r1");

        // Part A: upgrade r1 -> r2 where Member 0 changes and Members 1..4 are reused.
        let entered = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        server.set_fault(
            &r2.weights_key,
            KeyFault::BarrierAfterPrefix {
                prefix_bytes: 64 * 1024,
                entered: Arc::clone(&entered),
                release: Arc::clone(&release),
            },
        );
        let mgr_r2 = make_manager(
            paths.clone(),
            sc,
            r2.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let upgrade_writes: RecordedJobWrites = Arc::new(Mutex::new(Vec::new()));
        let upgrade_obs = Arc::clone(&upgrade_writes);
        mgr_r2.set_job_write_observer(Some(Arc::new(move |rec| {
            upgrade_obs
                .lock()
                .expect("upgrade writes")
                .push((rec.phase.clone(), rec.bytes_received));
            None
        })));

        let _ = mgr_r2
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("start r2 upgrade");
        entered.wait();

        let expected_mid = r2_reusable_bytes + 64 * 1024;
        let saw_monotonic_in_proc = wait_until(Duration::from_secs(3), || {
            mgr_r2
                .probe(&te_demand(), auto_intent())
                .transfer
                .bytes_received
                == Some(expected_mid)
        });
        assert!(
            saw_monotonic_in_proc,
            "in-process probe must credit reused later members during Member 0 download (expected {expected_mid}, saw {:?})",
            mgr_r2
                .probe(&te_demand(), auto_intent())
                .transfer
                .bytes_received
        );

        release.wait();
        mgr_r2.join_background_workers();

        let snap_r2 = mgr_r2.probe(&te_demand(), auto_intent());
        assert_eq!(snap_r2.state, HostPackReadinessState::Ready);
        assert_eq!(
            snap_r2
                .usable_generation
                .as_ref()
                .map(|g| g.generation_id.as_str()),
            Some(r2.descriptor.descriptor_digest().as_str())
        );
        let recorded_upgrade = upgrade_writes.lock().expect("upgrade writes");
        assert_eq!(
            recorded_upgrade.first(),
            Some(&("downloading".to_owned(), Some(r2_reusable_bytes)))
        );
        assert_eq!(
            recorded_upgrade.last(),
            Some(&("verifying".to_owned(), Some(r2_total_bytes)))
        );
        let mut prev = 0_u64;
        for (_, bytes) in recorded_upgrade.iter() {
            let value = bytes.expect("bytes_received present");
            assert!(
                value >= prev,
                "upgrade job.json writes must be monotonically non-decreasing: {:?}",
                *recorded_upgrade
            );
            prev = value;
        }
        drop(recorded_upgrade);

        // Part B: same-size-tampered generation directory (`already_sealed == false`) must
        // bypass `already_sealed_fast` and credit only cryptographically verified members.
        server.clear_fault(&r2.weights_key);
        let r2_gen_dir = r2
            .descriptor
            .to_artifact_generation()
            .expect("r2 generation")
            .directory(&paths.generations_root());
        let tampered_weights = r2_gen_dir.join("indic-conformer-600m.int8.weights");
        let mut tampered = fs::read(&tampered_weights).expect("read r2 weights");
        tampered[0] ^= 0xFF;
        fs::write(&tampered_weights, &tampered).expect("tamper r2 weights same size");
        let _ = fs::remove_dir_all(paths.fetch_root());

        let repair_scope = scope("inst-monotonic-upgrade", "journal-b-repair");
        let mgr_repair = make_manager(
            paths,
            repair_scope,
            r2.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );
        let repair_writes: RecordedJobWrites = Arc::new(Mutex::new(Vec::new()));
        let repair_obs = Arc::clone(&repair_writes);
        mgr_repair.set_job_write_observer(Some(Arc::new(move |rec| {
            repair_obs
                .lock()
                .expect("repair writes")
                .push((rec.phase.clone(), rec.bytes_received));
            None
        })));

        let repair_snap = mgr_repair
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("repair tampered r2");
        assert_eq!(repair_snap.state, HostPackReadinessState::Ready);

        let recorded_repair = repair_writes.lock().expect("repair writes");
        assert_eq!(
            recorded_repair.first(),
            Some(&("downloading".to_owned(), Some(r2_reusable_bytes))),
            "same-size-tampered generation must not credit tampered weights at job start"
        );
        assert_eq!(
            recorded_repair.last(),
            Some(&("verifying".to_owned(), Some(r2_total_bytes)))
        );
        let mut prev = 0_u64;
        for (_, bytes) in recorded_repair.iter() {
            let value = bytes.expect("bytes_received present");
            assert!(
                value >= prev,
                "tampered repair job.json writes must be monotonically non-decreasing: {:?}",
                *recorded_repair
            );
            prev = value;
        }
    }

    #[test]
    fn http_200_fallback_resets_persisted_progress_without_retry_storm() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
        let weights_len = 128 * 1024_usize;
        let hi_len = 512 * 1024_usize;
        let retained_hi_prefix = 256 * 1024_usize;
        let first_chunk = 64 * 1024_usize;
        let pack = build_fixture_pack(
            "r1",
            deterministic_bytes(weights_len, 0x15),
            deterministic_bytes(hi_len, 0x25),
            deterministic_bytes(64 * 1024, 0x35),
            b"tok0\ntok1\n".to_vec(),
        );
        let total_bytes = pack.descriptor.total_member_bytes();
        let initial_resumable = (weights_len + retained_hi_prefix) as u64;

        let server = LoopbackOriginServer::start(pack.blobs.clone());
        server.set_fault(
            &pack.hi_key,
            KeyFault::TruncateFirst {
                limit: retained_hi_prefix,
            },
        );
        let disk = Arc::new(FixedDisk {
            available: 8 * 1024 * 1024 * 1024,
            same_vol: true,
        });
        let sc = scope("inst-200-fallback", "journal-a");

        let mgr_p1 = make_manager(
            paths.clone(),
            sc.clone(),
            pack.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let err = mgr_p1
            .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect_err("truncated hi must fail phase 1");
        assert!(matches!(err, SpeechPackError::Download { .. }));
        assert_eq!(
            mgr_p1
                .probe(&te_demand(), auto_intent())
                .transfer
                .resumable_bytes,
            initial_resumable
        );

        // Phase 2: origin ignores Range, sends 200 OK, pauses after first 64 KiB chunk.
        let entered = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        server.set_fault(
            &pack.hi_key,
            KeyFault::Barrier200IgnoreRange {
                first_chunk,
                entered: Arc::clone(&entered),
                release: Arc::clone(&release),
            },
        );
        let mgr_p2 = make_manager(
            paths.clone(),
            sc.clone(),
            pack.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk.clone(),
        );
        let cross_proc_mgr = make_manager(
            paths.clone(),
            sc,
            pack.descriptor.clone(),
            &server.base_url,
            Arc::new(TrackingProbe::ok()),
            Arc::new(RecordingWakeSink::new()),
            disk,
        );
        let writes: RecordedJobWrites = Arc::new(Mutex::new(Vec::new()));
        let writes_obs = Arc::clone(&writes);
        mgr_p2.set_job_write_observer(Some(Arc::new(move |rec| {
            writes_obs
                .lock()
                .expect("200 writes")
                .push((rec.phase.clone(), rec.bytes_received));
            None
        })));

        let _ = mgr_p2
            .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
            .expect("start phase 2");
        entered.wait();

        let reset_max = (weights_len + first_chunk) as u64;
        let saw_reset = wait_until(Duration::from_secs(3), || {
            writes.lock().expect("200 writes").iter().any(|(phase, bytes)| {
                phase == "downloading"
                    && matches!(*bytes, Some(v) if v > weights_len as u64 && v <= reset_max && v < initial_resumable)
            })
        });
        assert!(
            saw_reset,
            "expected immediate 200 OK drop-back write in ({}..={reset_max}]; saw {:?}",
            weights_len,
            *writes.lock().expect("200 writes")
        );
        let reset_written = writes
            .lock()
            .expect("200 writes")
            .iter()
            .find_map(|(phase, bytes)| {
                (phase == "downloading")
                    .then_some(*bytes)
                    .flatten()
                    .filter(|&v| v > weights_len as u64 && v <= reset_max && v < initial_resumable)
            })
            .expect("persisted reset byte count");

        let saw_in_proc_chunk = wait_until(Duration::from_secs(3), || {
            mgr_p2
                .probe(&te_demand(), auto_intent())
                .transfer
                .bytes_received
                == Some(reset_max)
        });
        assert!(
            saw_in_proc_chunk,
            "expected in-process probe to reach {reset_max} while paused; saw {:?}",
            mgr_p2
                .probe(&te_demand(), auto_intent())
                .transfer
                .bytes_received
        );

        let saw_cross_reset = wait_until(Duration::from_secs(3), || {
            let snap = cross_proc_mgr.probe(&te_demand(), auto_intent());
            snap.state == HostPackReadinessState::Downloading
                && snap.transfer.bytes_received == Some(reset_written)
        });
        let in_proc_mid = mgr_p2.probe(&te_demand(), auto_intent());
        let cross_mid = cross_proc_mgr.probe(&te_demand(), auto_intent());
        assert!(
            saw_cross_reset,
            "expected cross-process probe to observe persisted reset {reset_written} on disk; saw state={:?} bytes={:?}",
            cross_mid.state, cross_mid.transfer.bytes_received
        );
        assert_eq!(in_proc_mid.state, HostPackReadinessState::Downloading);
        assert_eq!(in_proc_mid.transfer.bytes_received, Some(reset_max));
        assert!(in_proc_mid.transfer.bytes_received.unwrap() < initial_resumable);
        assert_eq!(cross_mid.state, HostPackReadinessState::Downloading);
        assert_eq!(cross_mid.transfer.bytes_received, Some(reset_written));
        assert!(
            (weights_len as u64) < reset_written && reset_written < initial_resumable,
            "expected cross-process drop-back strictly between {weights_len} and {initial_resumable}, got {reset_written}"
        );

        let climb_start = Instant::now();
        release.wait();
        mgr_p2.join_background_workers();
        let climb_elapsed = climb_start.elapsed();

        let final_snap = mgr_p2.probe(&te_demand(), auto_intent());
        assert_eq!(final_snap.state, HostPackReadinessState::Ready);
        assert_eq!(final_snap.disk_used_bytes, total_bytes);
        assert!(!paths.job_file().exists());

        // Verify zero reset storm while climbing back past `initial_resumable` over 7 chunks.
        let recorded = writes.lock().expect("200 writes");
        assert_eq!(
            recorded.first(),
            Some(&("downloading".to_owned(), Some(initial_resumable)))
        );
        assert_eq!(
            recorded.last(),
            Some(&("verifying".to_owned(), Some(total_bytes)))
        );
        let reset_idx = recorded
            .iter()
            .position(|(p, b)| p == "downloading" && *b == Some(reset_written))
            .expect("reset write present");
        let post_reset_hi_writes = recorded[reset_idx + 1..]
            .iter()
            .filter(|(p, b)| {
                p == "downloading" && matches!(*b, Some(v) if v < (weights_len + hi_len) as u64)
            })
            .count();
        assert!(
            post_reset_hi_writes <= climb_elapsed.as_secs() as usize,
            "climbing back past original offset must not emit extra reset writes (got {post_reset_hi_writes} over {climb_elapsed:?}): {:?}",
            *recorded
        );
    }

    #[test]
    fn live_job_write_errors_back_off_and_preserve_in_process_verifying() {
        let disk = Arc::new(FixedDisk {
            available: 8 * 1024 * 1024 * 1024,
            same_vol: true,
        });

        // Subcase A: job-start write_job returns io::Error -> no per-chunk retry storm and
        // recovers on member completion.
        {
            let tmp = TempDir::new().expect("tempdir a");
            let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
            let pack = build_fixture_pack(
                "r1",
                deterministic_bytes(1536 * 1024, 0x42),
                vec![0x11; 8 * 1024],
                vec![0x22; 8 * 1024],
                b"tok0\n".to_vec(),
            );
            let server = LoopbackOriginServer::start(pack.blobs.clone());
            let mgr = make_manager(
                paths.clone(),
                scope("inst-write-err", "journal-a"),
                pack.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let calls = Arc::new(AtomicUsize::new(0));
            let log: RecordedJobWriteOutcomes = Arc::new(Mutex::new(Vec::new()));
            let calls_obs = Arc::clone(&calls);
            let log_obs = Arc::clone(&log);
            mgr.set_job_write_observer(Some(Arc::new(move |rec| {
                let n = calls_obs.fetch_add(1, Ordering::AcqRel) + 1;
                let fail = n == 1;
                log_obs
                    .lock()
                    .expect("log a")
                    .push((rec.phase.clone(), rec.bytes_received, !fail));
                fail.then(|| io::Error::new(io::ErrorKind::PermissionDenied, "injected start"))
            })));

            let start = Instant::now();
            let snap = mgr
                .install_blocking(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("subcase a install");
            let elapsed = start.elapsed();
            assert_eq!(snap.state, HostPackReadinessState::Ready);
            assert!(!paths.job_file().exists());
            let entries = log.lock().expect("log a");
            assert_eq!(entries.first().map(|e| e.2), Some(false));
            assert_eq!(
                entries.last(),
                Some(&(
                    "verifying".to_owned(),
                    Some(pack.descriptor.total_member_bytes()),
                    true
                ))
            );
            let max_calls = 1 + pack.descriptor.members.len() + 1 + elapsed.as_secs() as usize;
            assert!(
                entries.len() <= max_calls && entries.len() < 12,
                "job-start write error must not trigger per-chunk retry storm (got {} over {:?}): {:?}",
                entries.len(),
                elapsed,
                *entries
            );
        }

        // Subcase B: mid-member periodic write_job returns io::Error -> prior job.json remains
        // intact on disk, immediate retries are suppressed, and member completion retries cleanly.
        {
            let tmp = TempDir::new().expect("tempdir b");
            let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
            let weights_len = 512 * 1024_usize;
            let pack = build_fixture_pack(
                "r1",
                deterministic_bytes(weights_len, 0x52),
                vec![0x11; 8 * 1024],
                vec![0x22; 8 * 1024],
                b"tok0\n".to_vec(),
            );
            let entered = Arc::new(Barrier::new(2));
            let release = Arc::new(Barrier::new(2));
            let server = LoopbackOriginServer::start(pack.blobs.clone());
            server.set_fault(
                &pack.weights_key,
                KeyFault::PeriodicTickAndPause {
                    chunk_before_sleep: 64 * 1024,
                    sleep_duration: Duration::from_millis(1150),
                    chunk_after_sleep: 64 * 1024,
                    entered: Arc::clone(&entered),
                    release: Arc::clone(&release),
                },
            );
            let mgr = make_manager(
                paths.clone(),
                scope("inst-write-err", "journal-b"),
                pack.descriptor.clone(),
                &server.base_url,
                Arc::new(TrackingProbe::ok()),
                Arc::new(RecordingWakeSink::new()),
                disk.clone(),
            );
            let calls = Arc::new(AtomicUsize::new(0));
            let log: RecordedJobWriteOutcomes = Arc::new(Mutex::new(Vec::new()));
            let calls_obs = Arc::clone(&calls);
            let log_obs = Arc::clone(&log);
            mgr.set_job_write_observer(Some(Arc::new(move |rec| {
                let n = calls_obs.fetch_add(1, Ordering::AcqRel) + 1;
                let fail = n == 2;
                log_obs
                    .lock()
                    .expect("log b")
                    .push((rec.phase.clone(), rec.bytes_received, !fail));
                fail.then(|| io::Error::new(io::ErrorKind::PermissionDenied, "injected tick"))
            })));

            let _ = mgr
                .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("subcase b start");
            entered.wait();

            let saw_failed_tick = wait_until(Duration::from_secs(3), || {
                calls.load(Ordering::Acquire) >= 2
            });
            assert!(
                saw_failed_tick,
                "expected mid-member periodic write attempt"
            );

            // Prior job.json from call #1 must remain intact on disk.
            let on_disk = read_job_read_only(&paths).expect("prior job.json intact");
            assert_eq!(on_disk.phase, "downloading");
            assert_eq!(on_disk.bytes_received, Some(0));

            let post_pause_start = Instant::now();
            release.wait();
            mgr.join_background_workers();
            let post_pause_elapsed = post_pause_start.elapsed();

            assert_eq!(
                mgr.probe(&te_demand(), auto_intent()).state,
                HostPackReadinessState::Ready
            );
            let entries = log.lock().expect("log b");
            assert_eq!(entries.get(1).map(|e| e.2), Some(false));
            assert!(
                entries.iter().skip(2).any(|(p, b, ok)| {
                    p == "downloading" && *b == Some(weights_len as u64) && *ok
                }),
                "member completion must retry and persist weights progress after mid-transfer error: {:?}",
                *entries
            );
            let max_calls =
                1 + 1 + pack.descriptor.members.len() + 1 + post_pause_elapsed.as_secs() as usize;
            assert!(
                entries.len() <= max_calls,
                "mid-transfer write error must back off rather than storm-retrying (got {} > {}): {:?}",
                entries.len(),
                max_calls,
                *entries
            );
        }

        // Subcase C: "verifying" write_job returns io::Error -> in-process probe still reports
        // Verifying with exact total bytes and completes cleanly to Ready.
        {
            let tmp = TempDir::new().expect("tempdir c");
            let paths = SpeechPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
            let pack = standard_r1();
            let total_bytes = pack.descriptor.total_member_bytes();
            let server = LoopbackOriginServer::start(pack.blobs.clone());
            let verify_entered = Arc::new(Barrier::new(2));
            let verify_release = Arc::new(Barrier::new(2));
            let probe = Arc::new(BarrierReadinessProbe {
                entered: Arc::clone(&verify_entered),
                release: Arc::clone(&verify_release),
            });
            let mgr = make_manager(
                paths.clone(),
                scope("inst-write-err", "journal-c"),
                pack.descriptor.clone(),
                &server.base_url,
                probe,
                Arc::new(RecordingWakeSink::new()),
                disk,
            );
            mgr.set_job_write_observer(Some(Arc::new(move |rec| {
                (rec.phase == "verifying").then(|| {
                    io::Error::new(io::ErrorKind::PermissionDenied, "injected verifying err")
                })
            })));

            let _ = mgr
                .start_install(&te_demand(), MeteredOverride::DeferOnMetered)
                .expect("subcase c start");
            verify_entered.wait();

            let in_proc = mgr.probe(&te_demand(), auto_intent());
            assert_eq!(in_proc.state, HostPackReadinessState::Verifying);
            assert_eq!(in_proc.transfer.bytes_received, Some(total_bytes));

            verify_release.wait();
            mgr.join_background_workers();

            assert_eq!(
                mgr.probe(&te_demand(), auto_intent()).state,
                HostPackReadinessState::Ready
            );
            assert!(!paths.job_file().exists());
        }
    }
}
