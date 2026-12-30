// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use serde_json::json;
use sha2::{Digest, Sha256};
use solstone_core_artifact_download::ArchiveError;
use solstone_core_assets::RuntimeFetchHandle;
use solstone_core_journal_config::ocr_packs::JournalOcrPackPolicy;
use tempfile::TempDir;

use crate::catalog::{OcrPackCatalog, OcrPackMember, OcrPackResolution, OcrPackRoutingMode};
use crate::manager::{
    DiskSpaceProvider, FetchAuthority, FetchTransport, HostOcrPackManager, MeteredProvider,
    OcrPackError, StaticMeteredProvider,
};
use crate::paths::OcrPackPaths;
use crate::store::{STATE_SCHEMA_VERSION, StoreError};
use crate::types::{
    CancelPackOutcome, JournalScope, MeteredConnectionState, NoticeSource, OcrPackState,
};

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

#[derive(Clone)]
struct FakeDisk {
    available: Result<u64, &'static str>,
    same_vol: bool,
}

impl DiskSpaceProvider for FakeDisk {
    fn available_bytes(&self, _path: &Path) -> io::Result<u64> {
        self.available.map_err(io::Error::other)
    }

    fn same_volume(&self, _a: &Path, _b: &Path) -> io::Result<bool> {
        Ok(self.same_vol)
    }
}

struct DynamicMetered(std::sync::Mutex<MeteredConnectionState>);

impl DynamicMetered {
    fn new(initial: MeteredConnectionState) -> Self {
        Self(std::sync::Mutex::new(initial))
    }

    fn set(&self, next: MeteredConnectionState) {
        *self.0.lock().unwrap() = next;
    }
}

impl MeteredProvider for DynamicMetered {
    fn state(&self) -> MeteredConnectionState {
        *self.0.lock().unwrap()
    }
}

struct FakeFetchAuthority;

impl FetchAuthority for FakeFetchAuthority {
    fn mint_member(
        &self,
        _unit: &str,
        member: &OcrPackMember,
    ) -> Result<RuntimeFetchHandle, OcrPackError> {
        // Use a real catalog row as a valid RuntimeFetchHandle carrier; FakeTransport
        // looks up bytes by handle.sha256() when `runtime-fetch-test` is disabled.
        let handle =
            solstone_core_assets::mint_runtime_fetch(&solstone_core_assets::RuntimeFetchQuery {
                origin_key: Some(&member.origin_key),
                ..Default::default()
            })
            .map_err(OcrPackError::MintRefused)?;
        Ok(handle)
    }
}

type StrHook = Box<dyn Fn(&str) + Send + Sync>;

struct SyntheticPayloadTransport {
    payloads: BTreeMap<String, Vec<u8>>,
    calls: AtomicUsize,
    fail_with_network: AtomicBool,
    on_call: Option<StrHook>,
}

impl SyntheticPayloadTransport {
    fn from_map(payloads: BTreeMap<String, Vec<u8>>) -> Self {
        Self {
            payloads,
            calls: AtomicUsize::new(0),
            fail_with_network: AtomicBool::new(false),
            on_call: None,
        }
    }
}

impl FetchTransport for SyntheticPayloadTransport {
    fn download_cancellable(
        &self,
        handle: &RuntimeFetchHandle,
        destination: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool, ArchiveError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(hook) = &self.on_call {
            hook(handle.origin_key());
        }
        if cancelled() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled").into());
        }
        if self.fail_with_network.load(Ordering::Acquire) {
            return Err(ArchiveError::Download("offline".into()));
        }
        let bytes = self
            .payloads
            .get(handle.origin_key())
            .ok_or_else(|| ArchiveError::Download(format!("missing {}", handle.origin_key())))?;
        if sha256_hex(bytes) != handle.sha256() {
            return Err(ArchiveError::DigestMismatch {
                expected: handle.sha256().to_owned(),
                actual: sha256_hex(bytes),
            });
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(destination, bytes)?;
        progress(bytes.len() as u64, Some(bytes.len() as u64));
        Ok(true)
    }
}

/// Build a small synthetic catalog matching real `ocr-ppocrv5-te` / `ocr-ppocrv5-devanagari`
/// catalog shape using real `solstone-core-assets` handles OR synthetic handles under
/// `runtime-fetch-test`.
fn synthetic_catalog_and_payloads() -> (OcrPackCatalog, BTreeMap<String, Vec<u8>>) {
    let notice_hi = b"Synthetic Devanagari NOTICE\n".to_vec();
    let notice_te = b"Synthetic Telugu NOTICE\n".to_vec();
    let license = b"Synthetic Apache-2.0 License\n".to_vec();
    let rec_hi = b"synthetic-hi-onnx-payload-bytes".to_vec();
    let dict_hi = "अ\nआ\n".as_bytes().to_vec();
    let rec_te = b"synthetic-te-onnx-payload-bytes".to_vec();
    let dict_te = "అ\nఆ\n".as_bytes().to_vec();

    let toml = format!(
        r#"
schema_version = 1

[[pack]]
pack_id = "devanagari"
unit = "ocr-ppocrv5-devanagari"
revision = "r1"
enabled = true
language_tags = ["hi"]
excluded_language_tags = ["hi-Latn"]
upstream_repo = "PaddlePaddle/devanagari_PP-OCRv5_mobile_rec_onnx"
upstream_revision = "251aec19e36739540d35e2cc943f6aa7503b98e5"

[pack.recognizer]
filename = "recognizer.onnx"
size_bytes = {rec_hi_len}
sha256 = "{rec_hi_sha}"
origin_key = "assets/ocr-ppocrv5-devanagari/r1/recognizer.onnx"

[pack.dictionary]
filename = "dictionary.txt"
source_filename = "inference.yml"
source_sha256 = "{rec_hi_sha}"
size_bytes = {dict_hi_len}
sha256 = "{dict_hi_sha}"
materialized_entries = 2
materialized_final_newline = true
origin_key = "assets/ocr-ppocrv5-devanagari/r1/dictionary.txt"

[pack.notice]
filename = "NOTICE.txt"
size_bytes = {notice_hi_len}
sha256 = "{notice_hi_sha}"
origin_key = "assets/ocr-ppocrv5-devanagari/r1/NOTICE.txt"

[pack.license]
filename = "Apache-2.0.txt"
size_bytes = {lic_len}
sha256 = "{lic_sha}"
origin_key = "assets/ocr-ppocrv5-devanagari/r1/Apache-2.0.txt"

[[pack]]
pack_id = "te"
unit = "ocr-ppocrv5-te"
revision = "r1"
enabled = true
language_tags = ["te"]
excluded_language_tags = ["te-Latn"]
upstream_repo = "PaddlePaddle/te_PP-OCRv5_mobile_rec_onnx"
upstream_revision = "f1197c83430241c58c64b0952b3a80366d04eeba"

[pack.recognizer]
filename = "recognizer.onnx"
size_bytes = {rec_te_len}
sha256 = "{rec_te_sha}"
origin_key = "assets/ocr-ppocrv5-te/r1/recognizer.onnx"

[pack.dictionary]
filename = "dictionary.txt"
source_filename = "inference.yml"
source_sha256 = "{rec_te_sha}"
size_bytes = {dict_te_len}
sha256 = "{dict_te_sha}"
materialized_entries = 2
materialized_final_newline = true
origin_key = "assets/ocr-ppocrv5-te/r1/dictionary.txt"

[pack.notice]
filename = "NOTICE.txt"
size_bytes = {notice_te_len}
sha256 = "{notice_te_sha}"
origin_key = "assets/ocr-ppocrv5-te/r1/NOTICE.txt"

[pack.license]
filename = "Apache-2.0.txt"
size_bytes = {lic_len}
sha256 = "{lic_sha}"
origin_key = "assets/ocr-ppocrv5-te/r1/Apache-2.0.txt"
"#,
        rec_hi_len = rec_hi.len(),
        rec_hi_sha = sha256_hex(&rec_hi),
        dict_hi_len = dict_hi.len(),
        dict_hi_sha = sha256_hex(&dict_hi),
        notice_hi_len = notice_hi.len(),
        notice_hi_sha = sha256_hex(&notice_hi),
        rec_te_len = rec_te.len(),
        rec_te_sha = sha256_hex(&rec_te),
        dict_te_len = dict_te.len(),
        dict_te_sha = sha256_hex(&dict_te),
        notice_te_len = notice_te.len(),
        notice_te_sha = sha256_hex(&notice_te),
        lic_len = license.len(),
        lic_sha = sha256_hex(&license),
    );
    let catalog = OcrPackCatalog::from_toml(&toml).unwrap();
    let mut payloads = BTreeMap::new();
    payloads.insert(
        "assets/ocr-ppocrv5-devanagari/r1/recognizer.onnx".into(),
        rec_hi,
    );
    payloads.insert(
        "assets/ocr-ppocrv5-devanagari/r1/dictionary.txt".into(),
        dict_hi,
    );
    payloads.insert(
        "assets/ocr-ppocrv5-devanagari/r1/NOTICE.txt".into(),
        notice_hi,
    );
    payloads.insert(
        "assets/ocr-ppocrv5-devanagari/r1/Apache-2.0.txt".into(),
        license.clone(),
    );
    payloads.insert("assets/ocr-ppocrv5-te/r1/recognizer.onnx".into(), rec_te);
    payloads.insert("assets/ocr-ppocrv5-te/r1/dictionary.txt".into(), dict_te);
    payloads.insert("assets/ocr-ppocrv5-te/r1/NOTICE.txt".into(), notice_te);
    payloads.insert("assets/ocr-ppocrv5-te/r1/Apache-2.0.txt".into(), license);
    (catalog, payloads)
}

/// Routine-CI fake authority that does not depend on `runtime-fetch-test`: writes
/// payloads directly via a custom `FetchTransport` keyed by member pin metadata.
struct DirectFakeTransport {
    payloads: BTreeMap<String, Vec<u8>>,
    fail_offline: AtomicBool,
    tamper_key: std::sync::Mutex<Option<String>>,
    on_before_write: Option<StrHook>,
}

impl DirectFakeTransport {
    fn new(payloads: BTreeMap<String, Vec<u8>>) -> Self {
        Self {
            payloads,
            fail_offline: AtomicBool::new(false),
            tamper_key: std::sync::Mutex::new(None),
            on_before_write: None,
        }
    }
}

/// Maps any synthetic member onto a real catalog handle's unit/key carrier by
/// matching against real catalog rows only when `runtime-fetch-test` is off.
/// For synthetic small catalogs, we pair `DirectFakeAuthority` (returning a real
/// catalog handle for `NOTICE.txt`) with `DirectFakeTransport` keying off
/// destination path prefix (`<sha256-12>/<filename>`).
struct PathKeyedFakeAuthority;

impl FetchAuthority for PathKeyedFakeAuthority {
    fn mint_member(
        &self,
        _unit: &str,
        _member: &OcrPackMember,
    ) -> Result<RuntimeFetchHandle, OcrPackError> {
        // Any valid catalog handle satisfies the type; `DirectFakeTransport` locates
        // the exact synthetic member by `<sha256-12>/<filename>` destination path.
        let handle =
            solstone_core_assets::mint_runtime_fetch(&solstone_core_assets::RuntimeFetchQuery {
                origin_key: Some("assets/ocr-ppocrv5-te/r1/NOTICE.txt"),
                ..Default::default()
            })
            .map_err(OcrPackError::MintRefused)?;
        Ok(handle)
    }
}

impl FetchTransport for DirectFakeTransport {
    fn download_cancellable(
        &self,
        _handle: &RuntimeFetchHandle,
        destination: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool, ArchiveError> {
        let filename = destination
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let prefix = destination
            .parent()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if let Some(hook) = &self.on_before_write {
            hook(filename);
        }
        if cancelled() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled").into());
        }
        if self.fail_offline.load(Ordering::Acquire) {
            return Err(ArchiveError::Download("offline".into()));
        }
        let found = self.payloads.iter().find(|(origin_key, bytes)| {
            origin_key.ends_with(&format!("/{filename}")) && sha256_hex(bytes).starts_with(prefix)
        });
        let (origin_key, bytes) =
            found.ok_or_else(|| ArchiveError::Download(format!("missing {prefix}/{filename}")))?;
        let mut out = bytes.clone();
        if self.tamper_key.lock().unwrap().as_deref() == Some(origin_key.as_str()) {
            out[0] ^= 0xff;
            return Err(ArchiveError::DigestMismatch {
                expected: sha256_hex(bytes),
                actual: sha256_hex(&out),
            });
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(destination, &out)?;
        progress(out.len() as u64, Some(out.len() as u64));
        Ok(true)
    }
}

fn test_paths(dir: &TempDir) -> OcrPackPaths {
    OcrPackPaths::new(dir.path().join("cache"), dir.path().join("state"))
}

fn scope(id: &str) -> JournalScope {
    JournalScope::new("inst-1", id)
}

#[test]
fn declarative_catalog_routing_covers_packaged_dormant_and_latin_exclusions() {
    let catalog = OcrPackCatalog::load().expect("packs.toml loads");

    // Packaged default locales stay on bundled tiny.
    for default_tag in [
        "en",
        "en-US",
        "de",
        "es-419",
        "fr",
        "it",
        "zh-Hans",
        "my-Latn",
        "my-Latn-MM",
    ] {
        assert_eq!(
            catalog.resolve_language(default_tag),
            OcrPackResolution::BundledDefault,
            "default locale {default_tag} must stay on bundled PP-OCRv6_tiny"
        );
    }

    // Active regional packs.
    for (tag, expected_pack) in [
        ("hi", "devanagari"),
        ("hi-IN", "devanagari"),
        ("HI_in", "devanagari"),
        ("te", "te"),
        ("te-IN", "te"),
        ("th", "th"),
        ("th-TH", "th"),
        ("vi", "vietnamese"),
        ("VI_vn", "vietnamese"),
        ("vi-Latn-VN", "vietnamese"),
        ("my", "burmese"),
        ("MY_mm", "burmese"),
        ("my-Mymr-MM", "burmese"),
        ("ko", "korean"),
        ("ko-KR", "korean"),
        ("KO_kr", "korean"),
        ("ko-Hang-KR", "korean"),
        ("ja", "japanese"),
        ("ja-JP", "japanese"),
        ("JA_jp", "japanese"),
        ("ja-Jpan-JP", "japanese"),
    ] {
        match catalog.resolve_language(tag) {
            OcrPackResolution::ActivePack(pack) => assert_eq!(pack.pack_id, expected_pack, "{tag}"),
            other => panic!("expected ActivePack({expected_pack}) for {tag}, got {other:?}"),
        }
    }

    // Dormant next-wave families.
    for (tag, expected_pack) in [
        ("ar", "arabic"),
        ("fa-IR", "arabic"),
        ("ur", "arabic"),
        ("ru", "eslav"),
        ("uk-UA", "eslav"),
        ("be", "eslav"),
        ("bg", "cyrillic"),
        ("sr", "cyrillic"),
        ("sr-Cyrl", "cyrillic"),
        ("uz-Cyrl", "cyrillic"),
        ("ta", "ta"),
        ("el-GR", "el"),
    ] {
        match catalog.resolve_language(tag) {
            OcrPackResolution::DormantPack(pack) => {
                assert_eq!(pack.pack_id, expected_pack, "{tag}")
            }
            other => panic!("expected DormantPack({expected_pack}) for {tag}, got {other:?}"),
        }
    }

    // Latin-script negative twins stay on bundled default!
    for latin_tag in [
        "sr-Latn",
        "sr-Latn-RS",
        "uz-Latn",
        "uz",
        "hi-Latn",
        "te-Latn",
        "th-Latn",
        "ko-Latn",
        "ko-Latn-KR",
        "ja-Latn",
        "ja-Latn-JP",
    ] {
        assert_eq!(
            catalog.resolve_language(latin_tag),
            OcrPackResolution::BundledDefault,
            "Latin-script tag {latin_tag} must not route to non-Latin pack"
        );
    }

    let hi_cfg = json!({ "identity": { "language": "hi" } });
    let (lang, res) = catalog
        .resolve_configured_journal_language(hi_cfg.as_object().unwrap())
        .expect("hi resolves");
    assert_eq!(lang, "hi");
    assert!(matches!(res, OcrPackResolution::ActivePack(p) if p.pack_id == "devanagari"));

    for tag in ["my", "my-MM", "my-Mymr", "MY-mm", "my-Mymr-MM"] {
        let cfg = json!({ "identity": { "language": tag } });
        let (lang, res) = catalog
            .resolve_configured_journal_language(cfg.as_object().unwrap())
            .unwrap_or_else(|| panic!("unresolved journal language {tag}"));
        assert_eq!(lang, "my");
        assert!(matches!(res, OcrPackResolution::ActivePack(p) if p.pack_id == "burmese"));
    }
    for tag in ["my-Latn", "my-Latn-MM"] {
        let cfg = json!({ "identity": { "language": tag } });
        assert!(
            catalog
                .resolve_configured_journal_language(cfg.as_object().unwrap())
                .is_none(),
            "{tag} must not activate the Burmese recognizer"
        );
    }
    for tag in ["ko", "ko-KR", "KO-kr", "ko-Kore-KR"] {
        let cfg = json!({ "identity": { "language": tag } });
        let (lang, res) = catalog
            .resolve_configured_journal_language(cfg.as_object().unwrap())
            .unwrap_or_else(|| panic!("unresolved journal language {tag}"));
        assert_eq!(lang, "ko");
        assert!(matches!(res, OcrPackResolution::ActivePack(p) if p.pack_id == "korean"));
    }
    for tag in ["ko-Latn", "ko-Latn-KR"] {
        let cfg = json!({ "identity": { "language": tag } });
        assert!(
            catalog
                .resolve_configured_journal_language(cfg.as_object().unwrap())
                .is_none(),
            "{tag} must not activate the Korean recognizer"
        );
    }
    for tag in ["ja", "ja-JP", "JA-jp", "ja-Jpan-JP"] {
        let cfg = json!({ "identity": { "language": tag } });
        let (lang, res) = catalog
            .resolve_configured_journal_language(cfg.as_object().unwrap())
            .unwrap_or_else(|| panic!("unresolved journal language {tag}"));
        assert_eq!(lang, "ja");
        assert!(matches!(res, OcrPackResolution::ActivePack(p) if p.pack_id == "japanese"));
    }
    for tag in ["ja-Latn", "ja-Latn-JP"] {
        let cfg = json!({ "identity": { "language": tag } });
        assert!(
            catalog
                .resolve_configured_journal_language(cfg.as_object().unwrap())
                .is_none(),
            "{tag} must not activate the Japanese recognizer"
        );
    }

    let ar_cfg = json!({ "identity": { "language": "ar" } });
    assert!(
        catalog
            .resolve_configured_journal_language(ar_cfg.as_object().unwrap())
            .is_none(),
        "un-packaged ar is filtered by packaged_locales()"
    );
}

#[test]
fn rejects_cross_family_and_dictionary_substitution() {
    let manifest = crate::catalog::PACKS_TOML;
    for (old, new) in [
        ("ocr-solstone-burmese", "ocr-ppocrv5-burmese"),
        ("ocr-solstone-vietnamese", "ocr-solstone-unused"),
        (
            "solpbc/solstone-ocr-vietnamese",
            "solpbc/solstone-ocr-burmese",
        ),
        ("ocr-ppocrv6-japanese", "ocr-ppocrv5-japanese"),
        ("ocr-ppocrv5-th", "ocr-ppocrv6-th"),
        ("solpbc/solstone-ocr-burmese", "PaddlePaddle/other"),
        (
            "PaddlePaddle/PP-OCRv6_small_rec_onnx",
            "PaddlePaddle/th_PP-OCRv5_mobile_rec_onnx",
        ),
        (
            "PaddlePaddle/th_PP-OCRv5_mobile_rec_onnx",
            "PaddlePaddle/PP-OCRv6_small_rec_onnx",
        ),
        (
            "PaddlePaddle/th_PP-OCRv5_mobile_rec_onnx",
            "solpbc/solstone-ocr-burmese",
        ),
        (
            "source_filename = \"dictionary.txt\"",
            "source_filename = \"inference.yml\"",
        ),
        (
            "source_filename = \"inference.yml\"",
            "source_filename = \"dictionary.txt\"",
        ),
    ] {
        let changed = manifest.replace(old, new);
        assert_ne!(manifest, changed);
        assert!(
            OcrPackCatalog::from_toml(&changed).is_err(),
            "{old} -> {new}"
        );
    }
    let catalog = OcrPackCatalog::load().unwrap();
    let pack = catalog.find_pack("burmese").unwrap();
    let changed = manifest.replace(
        &format!("source_sha256 = \"{}\"", pack.dictionary_source_sha256),
        &format!("source_sha256 = \"{}\"", pack.recognizer.sha256),
    );
    assert_ne!(changed, manifest);
    assert!(OcrPackCatalog::from_toml(&changed).is_err());

    // Isolate dictionary.source_filename mutation on japanese alone so earlier
    // packs do not short-circuit validation before reaching the japanese arm.
    let ja_pack = catalog.find_pack("japanese").expect("japanese declared");
    let ja_dict_orig = format!(
        "source_filename = \"inference.yml\"\nsource_sha256 = \"{}\"",
        ja_pack.dictionary_source_sha256
    );
    let ja_dict_bad = format!(
        "source_filename = \"dictionary.txt\"\nsource_sha256 = \"{}\"",
        ja_pack.dictionary_source_sha256
    );
    let changed_ja = manifest.replace(&ja_dict_orig, &ja_dict_bad);
    assert_ne!(changed_ja, manifest);
    assert!(OcrPackCatalog::from_toml(&changed_ja).is_err());

    // Every declared pack (active and dormant) must have matching embedded NOTICE.txt.
    for p in catalog.packs() {
        let notice_bytes = crate::catalog::embedded_notice_bytes(&p.pack_id, &p.revision)
            .unwrap_or_else(|| panic!("missing embedded notice for {}-{}", p.pack_id, p.revision));
        assert_eq!(
            notice_bytes.len() as u64,
            p.notice.size_bytes,
            "{}",
            p.pack_id
        );
        assert_eq!(sha256_hex(notice_bytes), p.notice.sha256, "{}", p.pack_id);
    }
}

#[test]
fn active_packs_toml_entries_match_solstone_core_assets_catalog_and_fetch_set() {
    let catalog = OcrPackCatalog::load().unwrap();
    let asset_catalog = solstone_core_assets::catalog();

    // Every active pack member in packs.toml MUST agree exactly with solstone-core-assets.
    let active_units: std::collections::BTreeSet<&str> = catalog
        .active_packs()
        .map(|pack| pack.unit.as_str())
        .collect();
    for pack in catalog.active_packs() {
        for member in pack.members() {
            let row = asset_catalog
                .iter()
                .find(|a| a.origin_key == member.origin_key)
                .unwrap_or_else(|| panic!("missing catalog row for {}", member.origin_key));
            assert_eq!(row.unit, pack.unit);
            assert_eq!(row.version, pack.revision);
            assert_eq!(row.filename, member.filename);
            assert_eq!(row.sha256, member.sha256);
            assert_eq!(row.size_bytes, member.size_bytes);
            assert_eq!(
                row.upstream_url,
                format!("https://updates.solstone.app/{}", member.origin_key)
            );
        }
    }

    // Zero dormant packs may appear in solstone-core-assets or desktop runtime_fetch_set.
    for pack in catalog.packs().iter().filter(|p| !p.enabled) {
        assert!(
            !asset_catalog.iter().any(|a| a.unit == pack.unit),
            "dormant pack {} must not be published in solstone-core-assets",
            pack.unit
        );
    }

    // Every optional OCR unit in solstone-core-assets MUST be an enabled pack in packs.toml.
    let catalog_ocr_units: std::collections::BTreeSet<&str> = asset_catalog
        .iter()
        .filter(|a| a.unit.starts_with("ocr-"))
        .map(|a| a.unit)
        .collect();
    assert_eq!(catalog_ocr_units, active_units);

    // Desktop targets admit all active packs; mobile targets admit zero.
    for desktop in [
        "linux-x86_64",
        "linux-aarch64",
        "macos-arm64",
        "windows-x86_64",
        "windows-aarch64",
    ] {
        let fetch_set = solstone_core_assets::fetch_set::runtime_fetch_set(desktop).unwrap();
        for pack in catalog.active_packs() {
            for member in pack.members() {
                assert!(
                    fetch_set
                        .iter()
                        .any(|f| f.origin_key() == member.origin_key),
                    "{desktop} fetch_set missing {}",
                    member.origin_key
                );
            }
        }
    }
    for mobile in ["android-aarch64", "ios-aarch64"] {
        let fetch_set = solstone_core_assets::fetch_set::runtime_fetch_set(mobile).unwrap();
        assert!(
            !fetch_set.iter().any(|f| f.unit().starts_with("ocr-")),
            "{mobile} must not admit desktop OCR packs"
        );
    }
}

#[test]
fn os_account_path_derivation_stays_outside_journal_folders() {
    let linux_default = OcrPackPaths::for_linux_env(Path::new("/home/alice"), None, None);
    assert_eq!(
        linux_default.cache_root,
        PathBuf::from("/home/alice/.cache/solstone-journal/ocr-packs")
    );
    assert_eq!(
        linux_default.state_root,
        PathBuf::from("/home/alice/.local/share/solstone-journal/ocr-packs")
    );

    let linux_xdg = OcrPackPaths::for_linux_env(
        Path::new("/home/alice"),
        Some(Path::new("/var/cache/custom")),
        Some(Path::new("/var/data/custom")),
    );
    assert_eq!(
        linux_xdg.cache_root,
        PathBuf::from("/var/cache/custom/solstone-journal/ocr-packs")
    );
    assert_eq!(
        linux_xdg.state_root,
        PathBuf::from("/var/data/custom/solstone-journal/ocr-packs")
    );

    let mac = OcrPackPaths::for_macos_home(Path::new("/Users/alice"));
    assert_eq!(
        mac.cache_root,
        PathBuf::from("/Users/alice/Library/Caches/solstone-journal/ocr-packs")
    );
    assert_eq!(
        mac.state_root,
        PathBuf::from("/Users/alice/Library/Application Support/solstone-journal/ocr-packs")
    );

    let win = OcrPackPaths::for_windows_journal_root(Path::new(
        r"C:\Users\alice\AppData\Local\solstone-journal",
    ));
    assert_eq!(
        win.cache_root,
        PathBuf::from(r"C:\Users\alice\AppData\Local\solstone-journal")
            .join("cache")
            .join("ocr-packs")
    );
    assert_eq!(
        win.state_root,
        PathBuf::from(r"C:\Users\alice\AppData\Local\solstone-journal").join("ocr-packs")
    );
}

#[test]
fn absent_acquire_and_probe_create_zero_directories_and_corrupt_state_fails_closed() {
    let dir = TempDir::new().unwrap();
    let paths = test_paths(&dir);
    let (catalog, payloads) = synthetic_catalog_and_payloads();
    let manager = HostOcrPackManager::new(
        paths.clone(),
        catalog,
        Arc::new(PathKeyedFakeAuthority),
        Arc::new(DirectFakeTransport::new(payloads)),
        Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
        Arc::new(FakeDisk {
            available: Ok(100 * 1024 * 1024),
            same_vol: true,
        }),
    )
    .with_headroom_bytes(1024);

    assert!(manager.acquire_installed_pack("te").unwrap().is_none());
    let snap = manager
        .probe(&scope("j1"), "te", &JournalOcrPackPolicy::default())
        .unwrap();
    assert_eq!(snap.state, OcrPackState::NotInstalled);
    assert!(!paths.cache_root.exists());
    assert!(!paths.state_root.exists());

    // Corrupt state.json fails closed on acquire, install, and surfaces Unavailable in probe.
    fs::create_dir_all(&paths.state_root).unwrap();
    fs::write(paths.state_file(), b"{not-json").unwrap();
    assert!(matches!(
        manager.acquire_installed_pack("te"),
        Err(OcrPackError::Store(StoreError::CorruptState { .. }))
    ));
    let corrupt_snap = manager
        .probe(&scope("j1"), "te", &JournalOcrPackPolicy::default())
        .unwrap();
    assert_eq!(corrupt_snap.state, OcrPackState::Unavailable);
    assert_eq!(corrupt_snap.reason_code.as_deref(), Some("corrupt_state"));

    // Future schema version > STATE_SCHEMA_VERSION fails closed without modifying state.json.
    let future = format!(
        r#"{{"schema_version":{},"packs":{{}}}}"#,
        STATE_SCHEMA_VERSION + 1
    );
    fs::write(paths.state_file(), &future).unwrap();
    assert!(matches!(
        manager.install_or_resume(&scope("j1"), "te", false),
        Err(OcrPackError::Store(StoreError::UnsupportedFutureSchema(_)))
    ));
    assert_eq!(fs::read_to_string(paths.state_file()).unwrap(), future);
    let future_snap = manager
        .probe(&scope("j1"), "te", &JournalOcrPackPolicy::default())
        .unwrap();
    assert_eq!(future_snap.state, OcrPackState::Unavailable);
    assert_eq!(
        future_snap.reason_code.as_deref(),
        Some("unsupported_schema")
    );
}

#[test]
fn install_lease_tamper_detection_multi_journal_claim_and_deferred_gc() {
    let dir = TempDir::new().unwrap();
    let paths = test_paths(&dir);
    let (catalog, payloads) = synthetic_catalog_and_payloads();
    let metered = Arc::new(DynamicMetered::new(MeteredConnectionState::Metered));
    let manager = HostOcrPackManager::new(
        paths.clone(),
        catalog,
        Arc::new(PathKeyedFakeAuthority),
        Arc::new(DirectFakeTransport::new(payloads)),
        Arc::clone(&metered) as Arc<dyn MeteredProvider>,
        Arc::new(FakeDisk {
            available: Ok(100 * 1024 * 1024),
            same_vol: true,
        }),
    )
    .with_headroom_bytes(1024);

    // 1. Metered blocks automatic install; probe reports WaitingMetered.
    assert!(matches!(
        manager.install_or_resume(&scope("j1"), "te", false),
        Err(OcrPackError::MeteredHold)
    ));
    let metered_snap = manager
        .probe(&scope("j1"), "te", &JournalOcrPackPolicy::default())
        .unwrap();
    assert_eq!(metered_snap.state, OcrPackState::WaitingMetered);

    // 2. One-shot allow_metered succeeds and installs BOTH `te` and `devanagari` cleanly
    //    without filename collision on shared member names (`recognizer.onnx`, `Apache-2.0.txt`).
    let te_ready = manager.install_or_resume(&scope("j1"), "te", true).unwrap();
    assert_eq!(te_ready.state, OcrPackState::Ready);
    let hi_ready = manager
        .install_or_resume(&scope("j1"), "devanagari", true)
        .unwrap();
    assert_eq!(hi_ready.state, OcrPackState::Ready);

    // 3. Second journal claims `te`; removing from j1 frees 0 bytes and keeps shared files.
    let _ = manager
        .install_or_resume(&scope("j2"), "te", false)
        .unwrap();
    let probe_j1 = manager
        .probe(&scope("j1"), "te", &JournalOcrPackPolicy::default())
        .unwrap();
    assert!(probe_j1.shared_with_other_journals);
    assert_eq!(probe_j1.reclaimable_bytes, 0);

    let rem_j1 = manager.remove_pack(&scope("j1"), "te").unwrap();
    assert!(rem_j1.removed_claim);
    assert!(rem_j1.shared_with_other_journals);
    assert_eq!(rem_j1.reclaimed_bytes, 0);
    assert!(!rem_j1.deferred_reclaim);

    // 4. Active hold_use lease defers physical GC when last journal (j2) removes `te`,
    //    then reconcile_startup reclaims after the lease drops!
    let installed = manager
        .acquire_installed_pack("te")
        .unwrap()
        .expect("te sealed");
    assert!(installed.generation_dir.is_dir());

    let rem_j2 = manager.remove_pack(&scope("j2"), "te").unwrap();
    assert!(rem_j2.removed_claim);
    assert!(!rem_j2.shared_with_other_journals);
    assert!(rem_j2.deferred_reclaim);
    assert_eq!(rem_j2.reclaimed_bytes, 0);
    assert!(installed.generation_dir.is_dir());

    drop(installed);
    let reconciled = manager.reconcile_startup().unwrap();
    assert!(reconciled.gc_reclaimed_bytes > 0);
    assert_eq!(reconciled.gc_deferred_packs, 0);
    assert!(manager.acquire_installed_pack("te").unwrap().is_none());

    // 5. Same-size tamper of sealed `recognizer.onnx` on `devanagari` MUST fail closed on
    //    acquire AND surface `Failed` (`hash_mismatch`) in probe — never silent absent!
    let hi_pack = manager
        .acquire_installed_pack("devanagari")
        .unwrap()
        .expect("devanagari sealed");
    let rec_path = hi_pack.generation_dir.join("recognizer.onnx");
    drop(hi_pack);
    let mut rec_bytes = fs::read(&rec_path).unwrap();
    rec_bytes[0] ^= 0xff;
    fs::write(&rec_path, &rec_bytes).unwrap();

    assert!(matches!(
        manager.acquire_installed_pack("devanagari"),
        Err(OcrPackError::CorruptGeneration { .. })
    ));
    let tampered_probe = manager
        .probe(&scope("j1"), "devanagari", &JournalOcrPackPolicy::default())
        .unwrap();
    assert_eq!(tampered_probe.state, OcrPackState::Failed);
    assert_eq!(tampered_probe.reason_code.as_deref(), Some("hash_mismatch"));

    // 6. Retry repairs the tampered generation cleanly.
    metered.set(MeteredConnectionState::Unmetered);
    let repaired = manager
        .install_or_resume(&scope("j1"), "devanagari", false)
        .unwrap();
    assert_eq!(repaired.state, OcrPackState::Ready);
}

#[test]
fn low_disk_and_disk_probe_error_fail_closed_and_surface_low_disk_state() {
    let dir = TempDir::new().unwrap();
    let paths = test_paths(&dir);
    let (catalog, payloads) = synthetic_catalog_and_payloads();

    // Insufficient disk space refuses before downloading.
    let low_mgr = HostOcrPackManager::new(
        paths.clone(),
        catalog.clone(),
        Arc::new(PathKeyedFakeAuthority),
        Arc::new(DirectFakeTransport::new(payloads.clone())),
        Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
        Arc::new(FakeDisk {
            available: Ok(10),
            same_vol: true,
        }),
    )
    .with_headroom_bytes(1024);
    assert!(matches!(
        low_mgr.install_or_resume(&scope("j1"), "te", false),
        Err(OcrPackError::LowDisk { .. })
    ));
    let snap = low_mgr
        .probe(&scope("j1"), "te", &JournalOcrPackPolicy::default())
        .unwrap();
    assert_eq!(snap.state, OcrPackState::LowDisk);
    assert!(snap.required_bytes.is_some());
    assert_eq!(snap.available_bytes, Some(10));

    // DiskSpaceProvider returning Err MUST also fail closed toward LowDisk (never proceed).
    let err_mgr = HostOcrPackManager::new(
        test_paths(&TempDir::new().unwrap()),
        catalog,
        Arc::new(PathKeyedFakeAuthority),
        Arc::new(DirectFakeTransport::new(payloads)),
        Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
        Arc::new(FakeDisk {
            available: Err("statvfs failed"),
            same_vol: true,
        }),
    );
    assert!(matches!(
        err_mgr.install_or_resume(&scope("j1"), "te", false),
        Err(OcrPackError::LowDisk {
            available: None,
            ..
        })
    ));
}

#[test]
fn offline_notices_serve_embedded_pre_install_and_fail_closed_on_tampered_installed_notice() {
    let dir = TempDir::new().unwrap();
    let paths = test_paths(&dir);
    let catalog = OcrPackCatalog::load().unwrap();
    let manager = HostOcrPackManager::new(
        paths.clone(),
        catalog.clone(),
        Arc::new(FakeFetchAuthority),
        Arc::new(SyntheticPayloadTransport::from_map(BTreeMap::new())),
        Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
        Arc::new(FakeDisk {
            available: Ok(100 * 1024 * 1024),
            same_vol: true,
        }),
    );

    // Pre-install: returns verified EmbeddedFallback with zero dir creation.
    let pre = manager.read_pack_notices("te").unwrap();
    assert_eq!(pre.source, NoticeSource::EmbeddedFallback);
    assert!(
        pre.notice_text
            .contains("PaddlePaddle/te_PP-OCRv5_mobile_rec_onnx")
    );
    assert!(pre.license_text.contains("Apache License"));
    assert!(!paths.cache_root.exists());

    // Tampered on-disk NOTICE.txt MUST fail closed rather than silently serving embedded!
    let te = catalog.find_active_pack("te").unwrap();
    let gen_dir = te
        .to_artifact_generation()
        .unwrap()
        .directory(&paths.generations_root());
    fs::create_dir_all(&gen_dir).unwrap();
    fs::write(gen_dir.join("NOTICE.txt"), b"tampered-notice").unwrap();
    fs::write(
        gen_dir.join("Apache-2.0.txt"),
        crate::catalog::embedded_apache_license_bytes(),
    )
    .unwrap();
    assert!(matches!(
        manager.read_pack_notices("te"),
        Err(OcrPackError::Integrity(_))
    ));

    // Exact valid installed NOTICE.txt + Apache-2.0.txt returns InstalledGeneration.
    fs::write(
        gen_dir.join("NOTICE.txt"),
        crate::catalog::embedded_notice_bytes("te", "r1").unwrap(),
    )
    .unwrap();
    let post = manager.read_pack_notices("te").unwrap();
    assert_eq!(post.source, NoticeSource::InstalledGeneration);
}

#[test]
fn cancel_fences_stale_operation_id_and_preserves_multi_journal_shared_transfer() {
    let dir = TempDir::new().unwrap();
    let paths = test_paths(&dir);
    let (catalog, payloads) = synthetic_catalog_and_payloads();
    let manager = HostOcrPackManager::new(
        paths.clone(),
        catalog,
        Arc::new(PathKeyedFakeAuthority),
        Arc::new(DirectFakeTransport::new(payloads)),
        Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
        Arc::new(FakeDisk {
            available: Ok(100 * 1024 * 1024),
            same_vol: true,
        }),
    );

    // Simulate an active shared operation claimed by both j1 and j2.
    crate::store::update_state(&paths, |state| {
        let rec = state.packs.entry("te".into()).or_default();
        rec.operation_epoch = 3;
        rec.active_operation_id = Some("op:3".into());
        rec.claims.insert(scope("j1"));
        rec.claims.insert(scope("j2"));
        Ok(())
    })
    .unwrap();

    // Stale operation_id fails closed without mutating claims.
    assert_eq!(
        manager.cancel(&scope("j1"), "te", "op:2").unwrap(),
        CancelPackOutcome::StaleOperation {
            expected_operation_id: "op:2".into(),
            current_operation_id: Some("op:3".into()),
        }
    );

    // Journal j1 cancelling drops only j1's claim; shared transfer stays alive for j2!
    assert_eq!(
        manager.cancel(&scope("j1"), "te", "op:3").unwrap(),
        CancelPackOutcome::Cancelled {
            cancelled_shared_transfer: false,
            operation_id: "op:3".into(),
        }
    );

    // Journal j2 cancelling leaves zero claims -> signals shared transfer abort!
    assert_eq!(
        manager.cancel(&scope("j2"), "te", "op:3").unwrap(),
        CancelPackOutcome::Cancelled {
            cancelled_shared_transfer: true,
            operation_id: "op:3".into(),
        }
    );

    // Immediate duplicate replay while idle returns DuplicateReceipt.
    assert_eq!(
        manager.cancel(&scope("j2"), "te", "op:3").unwrap(),
        CancelPackOutcome::DuplicateReceipt {
            operation_id: "op:3".into(),
        }
    );

    // After reinstalling & sealing the pack, replaying the old op:3 cancel MUST NOT
    // return DuplicateReceipt (nor disable the freshly installed pack): it returns StaleOperation!
    let installed = manager
        .install_or_resume(&scope("j1"), "te", false)
        .unwrap();
    assert_eq!(installed.state, OcrPackState::Ready);
    assert!(installed.claimed_by_journal);
    assert_eq!(
        manager.cancel(&scope("j2"), "te", "op:3").unwrap(),
        CancelPackOutcome::StaleOperation {
            expected_operation_id: "op:3".into(),
            current_operation_id: None,
        }
    );
}

#[test]
fn ensure_claim_protects_shared_pack_from_remove_and_preflight_catches_low_disk() {
    let dir = TempDir::new().unwrap();
    let paths = test_paths(&dir);
    let (catalog, payloads) = synthetic_catalog_and_payloads();

    // 1. Synchronous preflight check surfaces LowDisk without starting a transfer.
    let low_disk_mgr = HostOcrPackManager::new(
        paths.clone(),
        catalog.clone(),
        Arc::new(PathKeyedFakeAuthority),
        Arc::new(DirectFakeTransport::new(payloads.clone())),
        Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
        Arc::new(FakeDisk {
            available: Ok(16),
            same_vol: true,
        }),
    )
    .with_headroom_bytes(1024);
    assert!(matches!(
        low_disk_mgr.preflight_install_check("te", false),
        Err(OcrPackError::LowDisk { .. })
    ));

    // 2. Journal j1 installs `te`; Journal j2 discovers Ready and registers via ensure_claim.
    let manager = HostOcrPackManager::new(
        paths.clone(),
        catalog,
        Arc::new(PathKeyedFakeAuthority),
        Arc::new(DirectFakeTransport::new(payloads)),
        Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
        Arc::new(FakeDisk {
            available: Ok(100 * 1024 * 1024),
            same_vol: true,
        }),
    )
    .with_headroom_bytes(1024);
    let installed = manager
        .install_or_resume(&scope("j1"), "te", false)
        .unwrap();
    assert_eq!(installed.state, OcrPackState::Ready);

    let j2_before = manager
        .probe(&scope("j2"), "te", &JournalOcrPackPolicy::default())
        .unwrap();
    assert_eq!(j2_before.state, OcrPackState::Ready);
    assert!(!j2_before.claimed_by_journal);

    assert!(manager.ensure_claim(&scope("j2"), "te").unwrap());
    let j2_after = manager
        .probe(&scope("j2"), "te", &JournalOcrPackPolicy::default())
        .unwrap();
    assert!(j2_after.claimed_by_journal);

    // Journal j1 removing the pack preserves the shared generation for j2!
    let rem_j1 = manager.remove_pack(&scope("j1"), "te").unwrap();
    assert!(rem_j1.removed_claim);
    assert!(rem_j1.shared_with_other_journals);
    assert_eq!(rem_j1.reclaimed_bytes, 0);
    assert!(manager.acquire_installed_pack("te").unwrap().is_some());

    // Once j2 also removes its claim, the generation is physically reclaimed.
    let rem_j2 = manager.remove_pack(&scope("j2"), "te").unwrap();
    assert!(rem_j2.removed_claim);
    assert!(!rem_j2.shared_with_other_journals);
    assert!(rem_j2.reclaimed_bytes > 0);
    assert!(manager.acquire_installed_pack("te").unwrap().is_none());
}

#[test]
fn ensure_claim_busy_arm_requires_matching_active_job_and_fails_closed_on_corrupt_state() {
    use crate::store::{JobPhase, JobRecord, remove_job, write_job};
    use solstone_core_journal_io::{LockOptions, hold_lock};

    let dir = TempDir::new().unwrap();
    let paths = test_paths(&dir);
    let (catalog, payloads) = synthetic_catalog_and_payloads();
    let manager = HostOcrPackManager::new(
        paths.clone(),
        catalog,
        Arc::new(PathKeyedFakeAuthority),
        Arc::new(DirectFakeTransport::new(payloads)),
        Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
        Arc::new(FakeDisk {
            available: Ok(100 * 1024 * 1024),
            same_vol: true,
        }),
    );

    // 1. Corrupt state.json fails closed BEFORE creating cache_root / install.lock.
    fs::create_dir_all(&paths.state_root).unwrap();
    fs::write(paths.state_file(), b"{corrupt").unwrap();
    assert!(matches!(
        manager.ensure_claim(&scope("j2"), "te"),
        Err(OcrPackError::Store(StoreError::CorruptState { .. }))
    ));
    assert!(!paths.cache_root.exists());

    // Reset state.json cleanly and hold `install.lock` to exercise the `Busy` arm.
    fs::remove_file(paths.state_file()).unwrap();
    fs::create_dir_all(&paths.cache_root).unwrap();
    let _lock = hold_lock(
        paths.install_lock_target(),
        LockOptions {
            timeout: std::time::Duration::ZERO,
            ..LockOptions::default()
        },
    )
    .unwrap();

    // 2. Without matching job.json + active_operation_id, Busy arm refuses to insert claim.
    assert!(!manager.ensure_claim(&scope("j2"), "te").unwrap());

    // 3. Stale job.json with mismatched active_operation_id also refuses to insert claim.
    write_job(
        &paths,
        &JobRecord {
            pack_id: "te".into(),
            operation_id: "op:7".into(),
            phase: JobPhase::Downloading,
            downloaded_bytes: 10,
            total_bytes: 100,
        },
    )
    .unwrap();
    assert!(!manager.ensure_claim(&scope("j2"), "te").unwrap());

    // 4. Matching active_operation_id + job.json registers j2's shared claim cleanly.
    crate::store::update_state(&paths, |state| {
        let rec = state.packs.entry("te".into()).or_default();
        rec.active_operation_id = Some("op:7".into());
        rec.claims.insert(scope("j1"));
        Ok(())
    })
    .unwrap();
    assert!(manager.ensure_claim(&scope("j2"), "te").unwrap());
    let snap = manager
        .probe(&scope("j2"), "te", &JournalOcrPackPolicy::default())
        .unwrap();
    assert!(snap.claimed_by_journal);
    remove_job(&paths);
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(feature = "runtime-fetch-test")]
mod full_suite {
    use super::*;
    use crate::catalog::OcrPackDescriptor;

    #[test]
    fn loopback_http_200_and_206_resume_install_lease_and_remove() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let (catalog, payloads) = synthetic_catalog_and_payloads();
        let te: OcrPackDescriptor = catalog.find_active_pack("te").unwrap().clone();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let payloads_srv = payloads.clone();
        let range_hits = Arc::new(AtomicUsize::new(0));
        let range_hits_srv = Arc::clone(&range_hits);
        let stop = Arc::new(AtomicBool::new(false));
        let stop_srv = Arc::clone(&stop);

        // Pre-seed a valid half-downloaded `.part` file for `recognizer.onnx` to exercise HTTP 206!
        let dir = TempDir::new().unwrap();
        let paths = test_paths(&dir);
        let rec_key = "assets/ocr-ppocrv5-te/r1/recognizer.onnx";
        let rec_bytes = &payloads[rec_key];
        let rec_dest =
            paths.fetch_member_destination(&te.recognizer.sha256, &te.recognizer.filename);
        fs::create_dir_all(rec_dest.parent().unwrap()).unwrap();
        let partial_path = rec_dest.parent().unwrap().join(format!(
            ".{}.{}.part",
            te.recognizer.filename, te.recognizer.sha256
        ));
        let meta_path = partial_path.with_extension("part.json");
        let prefix_len = rec_bytes.len() / 2;
        fs::write(&partial_path, &rec_bytes[..prefix_len]).unwrap();
        fs::write(
            &meta_path,
            serde_json::to_vec(&json!({
                "sha256": te.recognizer.sha256,
                "size_bytes": te.recognizer.size_bytes,
                "destination_name": te.recognizer.filename,
                "representation": "identity"
            }))
            .unwrap(),
        )
        .unwrap();

        listener.set_nonblocking(true).unwrap();
        let server = thread::spawn(move || {
            while !stop_srv.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        // On Windows an accepted socket inherits the listener's nonblocking mode,
                        // and an early read would answer 404 before the request arrives.
                        stream.set_nonblocking(false).unwrap();
                        let mut buf = [0_u8; 4096];
                        let n = stream.read(&mut buf).unwrap_or(0);
                        let req = String::from_utf8_lossy(&buf[..n]);
                        let path = req
                            .lines()
                            .next()
                            .and_then(|l| l.split_whitespace().nth(1))
                            .unwrap_or("/")
                            .trim_start_matches('/');
                        let range_start = req.lines().find_map(|line| {
                            let lower = line.to_ascii_lowercase();
                            let rest = lower.strip_prefix("range: bytes=")?;
                            rest.split('-').next()?.trim().parse::<usize>().ok()
                        });
                        if let Some(body) = payloads_srv.get(path) {
                            if let Some(start) = range_start {
                                range_hits_srv.fetch_add(1, Ordering::SeqCst);
                                let slice = &body[start..];
                                let end = body.len() - 1;
                                let hdr = format!(
                                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {start}-{end}/{}\r\nConnection: close\r\n\r\n",
                                    slice.len(),
                                    body.len()
                                );
                                let _ = stream.write_all(hdr.as_bytes());
                                let _ = stream.write_all(slice);
                            } else {
                                let hdr = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                    body.len()
                                );
                                let _ = stream.write_all(hdr.as_bytes());
                                let _ = stream.write_all(body);
                            }
                        } else {
                            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                        }
                    }
                    Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });

        let manager = HostOcrPackManager::new(
            paths,
            catalog,
            Arc::new(crate::FixtureFetchAuthority),
            Arc::new(crate::LoopbackFetchTransport::new(format!("http://{addr}"))),
            Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
            Arc::new(FakeDisk {
                available: Ok(100 * 1024 * 1024),
                same_vol: true,
            }),
        )
        .with_headroom_bytes(1024);

        let snap = manager
            .install_or_resume(&scope("j1"), "te", false)
            .unwrap();
        assert_eq!(snap.state, OcrPackState::Ready);
        assert!(
            range_hits.load(Ordering::SeqCst) >= 1,
            "expected HTTP 206 resume for pre-seeded partial recognizer.onnx"
        );

        let leased = manager
            .acquire_installed_pack("te")
            .unwrap()
            .expect("te sealed after loopback install");
        assert_eq!(leased.recognizer_sha256, te.recognizer.sha256);
        drop(leased);

        let removed = manager.remove_pack(&scope("j1"), "te").unwrap();
        assert!(removed.removed_claim);
        assert_eq!(removed.reclaimed_bytes, te.total_bytes());
        assert!(!removed.deferred_reclaim);

        stop.store(true, Ordering::Release);
        let _ = server.join();
    }
}

#[test]
fn line_script_catalog_schema_latin_exclusions_and_cross_crate_vocabulary_parity() {
    let catalog = OcrPackCatalog::load().expect("checked-in packs.toml must parse");
    let ko = catalog.find_pack("korean").expect("korean pack declared");
    assert_eq!(ko.routing_mode, OcrPackRoutingMode::LineScript);
    assert_eq!(ko.route_scripts, vec!["ko_hangul".to_owned()]);
    for whole_id in [
        "devanagari",
        "te",
        "th",
        "burmese",
        "vietnamese",
        "japanese",
    ] {
        let pack = catalog
            .find_pack(whole_id)
            .expect("active whole-screen pack");
        assert_eq!(pack.routing_mode, OcrPackRoutingMode::WholeScreen);
        assert!(pack.route_scripts.is_empty());
    }

    // Latin exclusions and configured language resolution.
    assert_eq!(
        catalog.resolve_language("ko-Latn"),
        OcrPackResolution::BundledDefault
    );
    assert_eq!(
        catalog.resolve_language("ko-Latn-KR"),
        OcrPackResolution::BundledDefault
    );
    assert!(matches!(
        catalog.resolve_language("ko"),
        OcrPackResolution::ActivePack(p) if p.pack_id == "korean"
    ));
    assert!(matches!(
        catalog.resolve_language("ko-KR"),
        OcrPackResolution::ActivePack(p) if p.pack_id == "korean"
    ));

    let ko_cfg: serde_json::Map<String, serde_json::Value> =
        serde_json::from_value(json!({"identity": {"language": "ko"}})).unwrap();
    let (lang, res) = catalog
        .resolve_configured_journal_language(&ko_cfg)
        .expect("ko is a packaged interface language");
    assert_eq!(lang, "ko");
    assert!(matches!(
        res,
        OcrPackResolution::ActivePack(p) if p.pack_id == "korean"
    ));

    let ko_latn_cfg: serde_json::Map<String, serde_json::Value> =
        serde_json::from_value(json!({"identity": {"language": "ko-Latn"}})).unwrap();
    assert!(
        catalog
            .resolve_configured_journal_language(&ko_latn_cfg)
            .is_none(),
        "ko-Latn must not activate the Korean recognizer"
    );

    // Negative controls on routing_mode and route_scripts.
    let base = crate::PACKS_TOML;
    let bad_mode = base.replace("routing_mode = \"line_script\"", "routing_mode = \"line\"");
    assert_ne!(bad_mode, base);
    assert!(OcrPackCatalog::from_toml(&bad_mode).is_err());

    let empty_scripts = base.replace("route_scripts = [\"ko_hangul\"]", "route_scripts = []");
    assert_ne!(empty_scripts, base);
    assert!(OcrPackCatalog::from_toml(&empty_scripts).is_err());

    let dup_scripts = base.replace(
        "route_scripts = [\"ko_hangul\"]",
        "route_scripts = [\"ko_hangul\", \"ko_hangul\"]",
    );
    assert_ne!(dup_scripts, base);
    assert!(OcrPackCatalog::from_toml(&dup_scripts).is_err());

    let unsorted_scripts = base.replace(
        "route_scripts = [\"ko_hangul\"]",
        "route_scripts = [\"ko_hangul\", \"ja_kana\"]",
    );
    assert_ne!(unsorted_scripts, base);
    assert!(OcrPackCatalog::from_toml(&unsorted_scripts).is_err());

    let unknown_scripts = base.replace(
        "route_scripts = [\"ko_hangul\"]",
        "route_scripts = [\"unknown_script\"]",
    );
    assert_ne!(unknown_scripts, base);
    assert!(OcrPackCatalog::from_toml(&unknown_scripts).is_err());

    let whole_with_scripts = base.replace(
        "pack_id = \"te\"\n",
        "pack_id = \"te\"\nroute_scripts = [\"telugu\"]\n",
    );
    assert_ne!(whole_with_scripts, base);
    assert!(OcrPackCatalog::from_toml(&whole_with_scripts).is_err());

    // Cross-crate vocabulary drift check against core/screen-ocr-helper/src/classifier.rs.
    let recipe_classes = crate::known_script_classes().expect("recipe classes");
    let classifier_rs = include_str!("../../../screen-ocr-helper/src/classifier.rs");
    let block_start = classifier_rs
        .find("pub const SCRIPT_CLASSES")
        .expect("SCRIPT_CLASSES const present");
    let after = &classifier_rs[block_start..];
    let assign_start = after.find('=').expect("SCRIPT_CLASSES assignment");
    let after_eq = &after[assign_start..];
    let bracket_start = after_eq.find('[').unwrap() + 1;
    let bracket_end = after_eq[bracket_start..].find(']').unwrap();
    let helper_classes: Vec<String> = after_eq[bracket_start..bracket_start + bracket_end]
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect();
    assert_eq!(
        recipe_classes, helper_classes,
        "recipe.toml [models.script_classifier].classes drifted from helper classifier.rs SCRIPT_CLASSES"
    );
}

#[test]
fn acquire_installed_pack_propagates_line_script_routing_mode_and_scripts() {
    let dir = TempDir::new().unwrap();
    let rec = b"synthetic-ko-rec".to_vec();
    let dict = "한\n글\n".as_bytes().to_vec();
    let notice = b"NOTICE\n".to_vec();
    let license = b"APACHE\n".to_vec();
    let toml = format!(
        r#"
schema_version = 1
[[pack]]
pack_id = "korean"
unit = "ocr-ppocrv5-korean"
revision = "r1"
enabled = true
routing_mode = "line_script"
route_scripts = ["ko_hangul"]
language_tags = ["ko"]
excluded_language_tags = ["ko-Latn"]
upstream_repo = "PaddlePaddle/korean_PP-OCRv5_mobile_rec_onnx"
upstream_revision = "5c6f574b8e2230adf4287b33e736d71b9fabd28e"
[pack.recognizer]
filename = "recognizer.onnx"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-korean/r1/recognizer.onnx"
[pack.dictionary]
filename = "dictionary.txt"
source_filename = "inference.yml"
source_sha256 = "{}"
size_bytes = {}
sha256 = "{}"
materialized_entries = 2
materialized_final_newline = true
origin_key = "assets/ocr-ppocrv5-korean/r1/dictionary.txt"
[pack.notice]
filename = "NOTICE.txt"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-korean/r1/NOTICE.txt"
[pack.license]
filename = "Apache-2.0.txt"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt"
"#,
        rec.len(),
        sha256_hex(&rec),
        sha256_hex(&rec),
        dict.len(),
        sha256_hex(&dict),
        notice.len(),
        sha256_hex(&notice),
        license.len(),
        sha256_hex(&license),
    );
    let catalog = OcrPackCatalog::from_toml(&toml).unwrap();
    let mut payloads = BTreeMap::new();
    payloads.insert("assets/ocr-ppocrv5-korean/r1/recognizer.onnx".into(), rec);
    payloads.insert("assets/ocr-ppocrv5-korean/r1/dictionary.txt".into(), dict);
    payloads.insert("assets/ocr-ppocrv5-korean/r1/NOTICE.txt".into(), notice);
    payloads.insert(
        "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt".into(),
        license,
    );
    let paths = OcrPackPaths::new(dir.path().join("cache"), dir.path().join("state"));
    let manager = HostOcrPackManager::new(
        paths,
        catalog,
        Arc::new(PathKeyedFakeAuthority),
        Arc::new(DirectFakeTransport::new(payloads)),
        Arc::new(StaticMeteredProvider(MeteredConnectionState::Unmetered)),
        Arc::new(FakeDisk {
            available: Ok(100 * 1024 * 1024),
            same_vol: true,
        }),
    )
    .with_headroom_bytes(1024);

    let scope = JournalScope::new("inst-ko", "j-ko");
    manager.install_or_resume(&scope, "korean", false).unwrap();
    let installed = manager
        .acquire_installed_pack("korean")
        .unwrap()
        .expect("korean installed");
    assert_eq!(installed.routing_mode, OcrPackRoutingMode::LineScript);
    assert_eq!(installed.route_scripts, vec!["ko_hangul".to_owned()]);
}
