// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The inventory lists files, not an SBOM. Code compiled into an executable is
//! outside it: FFmpeg, the WebView2 loader, Velopack, the Rust crates, and
//! FluidAudio in `parakeet-helper` and `cohere-coreml-helper`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::inventory::Inventory;

#[derive(Debug)]
pub struct EvidenceError {
    pub message: String,
}

impl EvidenceError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for EvidenceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for EvidenceError {}

pub fn evidence_directory_name(basename: &str) -> String {
    format!("{basename}.component-evidence")
}

pub fn components_file_name(version: &str, target: &str) -> String {
    format!("solstone-journal-{version}-{target}.components.json")
}

pub fn provenance_file_name(version: &str, target: &str) -> String {
    format!("solstone-journal-{version}-{target}.component-provenance.json")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComponentFile {
    pub product: String,
    pub version: String,
    pub target: String,
    pub components: Vec<ComponentRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComponentRow {
    pub id: String,
    pub version: String,
    pub delivery: DeliveryKind,
    pub source: String,
    pub inputs: Vec<InputRef>,
    pub members: Vec<MemberRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeliveryKind {
    Bundled,
    RuntimeDownloaded,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InputRef {
    pub name: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemberRef {
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvenanceFile {
    pub product: String,
    pub version: String,
    pub target: String,
    pub basis: String,
    pub manifests: ProvenanceManifests,
    pub records: Vec<ProvenanceRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ProvenanceManifests {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_payload_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_manifest_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload_manifest_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvenanceRecord {
    pub id: String,
    pub path: String,
    pub input: InputRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inner_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extracted_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_signing_sha256: Option<String>,
    pub final_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NamedInput {
    pub target: String,
    pub id: String,
    pub dest: String,
    pub name: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InjectedFetch {
    pub unit: String,
    pub version: String,
    pub origin_key: String,
    pub sha256: String,
    pub filename: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedEvidence {
    pub components: String,
    pub provenance: String,
}

#[derive(Debug, Clone)]
pub struct PosixEvidenceRequest<'a> {
    pub target: &'a str,
    pub version: &'a str,
    pub basename: &'a str,
    pub inventory: &'a Inventory,
    pub stage: &'a Path,
    pub release_manifest: &'a Path,
    pub pre_signing: BTreeMap<String, String>,
    pub checkout: &'a Path,
    pub injected: Vec<InjectedFetch>,
    pub archives: Vec<(String, Vec<u8>)>,
}

pub fn check_member_path(path: &str) -> Result<(), EvidenceError> {
    if path.contains('\\')
        || path
            .chars()
            .any(|c| (c as u32) < 0x20 || (0x7F..=0x9F).contains(&(c as u32)))
    {
        return Err(EvidenceError::new(format!("bad-member-path: {path}")));
    }
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() < 2 {
        return Err(EvidenceError::new(format!("bad-member-path: {path}")));
    }
    if !matches!(parts[0], "bin" | "lib" | "share") {
        return Err(EvidenceError::new(format!("bad-member-path: {path}")));
    }
    for part in parts {
        if part.is_empty() || part == "." || part == ".." {
            return Err(EvidenceError::new(format!("bad-member-path: {path}")));
        }
    }
    Ok(())
}

fn read_llama_cpp_revision(checkout: &Path, release_tag: &str) -> Result<String, EvidenceError> {
    let pins_path = checkout.join("core/crates/solstone-core-local/src/install/pins.rs");
    let content = std::fs::read_to_string(&pins_path)
        .map_err(|e| EvidenceError::new(format!("failed to read {}: {e}", pins_path.display())))?;
    // Read the bounded release/source table, rather than taking the first
    // architecture's revision when selected runtime releases differ.
    let table = content
        .split_once("pub const CUDA_RELEASE_REVISIONS:")
        .and_then(|(_, rest)| rest.split_once("= &["))
        .and_then(|(_, rest)| rest.split_once("];"))
        .map(|(table, _)| table)
        .ok_or_else(|| EvidenceError::new("missing CUDA release/source table"))?;
    let values: Vec<_> = table.split('"').skip(1).step_by(2).collect();
    if values.len() % 2 != 0 {
        return Err(EvidenceError::new("malformed CUDA release/source table"));
    }
    for pair in values.chunks_exact(2) {
        if pair[0] == release_tag
            && pair[1].len() == 40
            && pair[1].bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Ok(pair[1].to_owned());
        }
    }
    Err(EvidenceError::new(format!(
        "no CUDA source revision for {release_tag} in {}",
        pins_path.display()
    )))
}

/// Test-only replacement identity for a bundled component, keyed by (target, id).
#[cfg(test)]
type BundledIdentityOverride = BTreeMap<(String, String), (String, String, Vec<InputRef>)>;

#[cfg(test)]
thread_local! {
    static RESIDUAL_OVERRIDES: std::cell::RefCell<BTreeMap<(String, String, String), String>> =
        const { std::cell::RefCell::new(BTreeMap::new()) };
    static BUNDLED_IDENTITY_OVERRIDE: std::cell::RefCell<Option<BundledIdentityOverride>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub fn set_residual_override(target: &str, id: &str, fact: &str, value: &str) {
    RESIDUAL_OVERRIDES.with(|cell| {
        cell.borrow_mut().insert(
            (target.to_string(), id.to_string(), fact.to_string()),
            value.to_string(),
        );
    });
}

#[cfg(test)]
pub fn clear_residual_overrides() {
    RESIDUAL_OVERRIDES.with(|cell| {
        cell.borrow_mut().clear();
    });
}

#[cfg(test)]
pub fn set_bundled_identity_override(
    target: &str,
    id: &str,
    version: &str,
    source: &str,
    inputs: Vec<InputRef>,
) {
    BUNDLED_IDENTITY_OVERRIDE.with(|cell| {
        let mut map = cell.borrow_mut();
        let map = map.get_or_insert_with(BTreeMap::new);
        map.insert(
            (target.to_string(), id.to_string()),
            (version.to_string(), source.to_string(), inputs),
        );
    });
}

#[cfg(test)]
pub fn clear_bundled_identity_override() {
    BUNDLED_IDENTITY_OVERRIDE.with(|cell| {
        *cell.borrow_mut() = None;
    });
}

fn residual_override(target: &str, id: &str, fact: &str) -> Option<String> {
    #[cfg(test)]
    {
        RESIDUAL_OVERRIDES.with(|cell| {
            cell.borrow()
                .get(&(target.to_string(), id.to_string(), fact.to_string()))
                .cloned()
        })
    }
    #[cfg(not(test))]
    {
        let _ = (target, id, fact);
        None
    }
}

fn check_residual(target: &str, id: &str, fact: &str, value: &str) -> Result<(), EvidenceError> {
    if let Some(planted) = residual_override(target, id, fact)
        && planted != value
    {
        return Err(EvidenceError::new(format!(
            "residual-disagrees: {target} {id} {fact}"
        )));
    }
    Ok(())
}

/// restic-erase is built from restic's own release tarball and one in-repo
/// patch (`core/distribution/restic-erase/build.py`); the owner origin only
/// hosts the result. Its source is that upstream, read from committed records:
/// the tarball `build.py` pins, which must be the restic release the Windows
/// ARM64 build pins, plus the patch as this checkout carries it.
fn restic_erase_source(checkout: &Path) -> Result<String, EvidenceError> {
    let dir = checkout.join("core/distribution/restic-erase");
    let build_path = dir.join("build.py");
    let build = std::fs::read_to_string(&build_path)
        .map_err(|e| EvidenceError::new(format!("read {}: {e}", build_path.display())))?;
    let pinned = build
        .lines()
        .find_map(|line| {
            line.strip_prefix("SOURCE_SHA256 = \"")
                .and_then(|rest| rest.strip_suffix('"'))
        })
        .ok_or_else(|| {
            EvidenceError::new(format!("no SOURCE_SHA256 in {}", build_path.display()))
        })?;
    if pinned != crate::restic_windows::SOURCE_SHA256 {
        return Err(EvidenceError::new(format!(
            "restic-erase source tarball {pinned} is not the pinned restic release"
        )));
    }
    let patch_path = dir.join("erase-paths.patch");
    let patch = std::fs::read(&patch_path)
        .map_err(|e| EvidenceError::new(format!("read {}: {e}", patch_path.display())))?;
    Ok(format!(
        "{}+core/distribution/restic-erase/erase-paths.patch@sha256:{}",
        crate::restic_windows::SOURCE_URL,
        crate::digest::sha256_hex(&patch)
    ))
}

/// The Linux `libparakeet.so` archives are built by sol pbc from upstream
/// `parakeet.cpp` + `ggml` with the five shared local patches
/// (`core/distribution/parakeet-lib/build.py`); the owner origin only hosts
/// the resulting tarballs.
fn parakeet_lib_source(checkout: &Path) -> Result<String, EvidenceError> {
    let build_path = checkout.join("core/distribution/parakeet-lib/build.py");
    let build = std::fs::read_to_string(&build_path)
        .map_err(|e| EvidenceError::new(format!("read {}: {e}", build_path.display())))?;
    let read_py_str = |key: &str| -> Result<String, EvidenceError> {
        let prefix = format!("{key} = \"");
        build
            .lines()
            .find_map(|line| {
                line.strip_prefix(&prefix)
                    .and_then(|rest| rest.strip_suffix('"'))
                    .map(str::to_owned)
            })
            .ok_or_else(|| EvidenceError::new(format!("no {key} in {}", build_path.display())))
    };
    let parakeet_commit = read_py_str("PARAKEET_COMMIT")?;
    let ggml_commit = read_py_str("GGML_COMMIT")?;
    if parakeet_commit != crate::parakeet_windows::PARAKEET_CPP_COMMIT {
        return Err(EvidenceError::new(format!(
            "parakeet-lib build.py PARAKEET_COMMIT {parakeet_commit} disagrees with {}",
            crate::parakeet_windows::PARAKEET_CPP_COMMIT
        )));
    }
    if ggml_commit != crate::parakeet_windows::GGML_COMMIT {
        return Err(EvidenceError::new(format!(
            "parakeet-lib build.py GGML_COMMIT {ggml_commit} disagrees with {}",
            crate::parakeet_windows::GGML_COMMIT
        )));
    }
    let mut parts = vec![
        format!("https://github.com/mudler/parakeet.cpp@{parakeet_commit}"),
        format!("https://github.com/ggml-org/ggml@{ggml_commit}"),
    ];
    for rel in [
        "core/distribution/mobile/parakeet-thread-budget.patch",
        "core/distribution/mobile/parakeet-graph-failure.patch",
        "core/distribution/mobile/parakeet-weight-failure.patch",
        "core/distribution/parakeet-patches/parakeet-lifecycle-capi.patch",
        "core/distribution/parakeet-patches/parakeet-mel-window-uaf.patch",
    ] {
        let bytes = std::fs::read(checkout.join(rel))
            .map_err(|e| EvidenceError::new(format!("read {rel}: {e}")))?;
        parts.push(format!(
            "{rel}@sha256:{}",
            crate::digest::sha256_hex(&bytes)
        ));
    }
    Ok(parts.join("+"))
}

const SPEECH_PACKS_DIR: &str = "core/distribution/speech-packs";

fn recipe_str<'a>(
    recipe: &'a toml_edit::DocumentMut,
    recipe_rel: &str,
    key: &str,
) -> Result<&'a str, EvidenceError> {
    recipe
        .get(key)
        .and_then(toml_edit::Item::as_str)
        .ok_or_else(|| EvidenceError::new(format!("missing {key} in {recipe_rel}")))
}

/// Directory, bytes and content of the recipe that names `unit`. Each revision has
/// a recipe of its own, so the one at `revision` comes first and any other is
/// returned only for its disagreement to be reported.
fn speech_pack_recipe(
    checkout: &Path,
    unit: &str,
    revision: &str,
) -> Result<(String, Vec<u8>, toml_edit::DocumentMut), EvidenceError> {
    let entries = std::fs::read_dir(checkout.join(SPEECH_PACKS_DIR))
        .and_then(|entries| entries.collect::<std::io::Result<Vec<_>>>())
        .map_err(|e| EvidenceError::new(format!("read {SPEECH_PACKS_DIR}: {e}")))?;
    let mut found = None;
    for entry in entries {
        let dir_rel = format!("{SPEECH_PACKS_DIR}/{}", entry.file_name().to_string_lossy());
        let recipe_rel = format!("{dir_rel}/recipe.toml");
        let bytes = std::fs::read(checkout.join(&recipe_rel))
            .map_err(|e| EvidenceError::new(format!("read {recipe_rel}: {e}")))?;
        let recipe = std::str::from_utf8(&bytes)
            .map_err(|e| EvidenceError::new(format!("utf-8 {recipe_rel}: {e}")))?
            .parse::<toml_edit::DocumentMut>()
            .map_err(|e| EvidenceError::new(format!("parse {recipe_rel}: {e}")))?;
        if recipe_str(&recipe, &recipe_rel, "unit")? != unit {
            continue;
        }
        let matches = recipe_str(&recipe, &recipe_rel, "revision")? == revision;
        if matches || found.is_none() {
            found = Some((dir_rel, bytes, recipe));
        }
        if matches {
            break;
        }
    }
    found.ok_or_else(|| EvidenceError::new(format!("unknown speech pack unit: {unit}")))
}

fn is_valid_lowercase_hex_revision(rev: &str) -> bool {
    (8..=40).contains(&rev.len()) && rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Controlled local speech packs are split from a pinned upstream Hugging Face
/// export with an in-repo recipe and notice file; the owner origin only serves
/// the resulting flat generation members.
fn speech_pack_source(
    checkout: &Path,
    unit: &str,
    expected_revision: &str,
) -> Result<String, EvidenceError> {
    let (dir_rel, recipe_bytes, doc) = speech_pack_recipe(checkout, unit, expected_revision)?;
    let recipe_rel = format!("{dir_rel}/recipe.toml");
    let notice_rel = format!("{dir_rel}/NOTICE.txt");
    let read_str = |key: &str| recipe_str(&doc, &recipe_rel, key);
    let recipe_revision = read_str("revision")?;
    if recipe_revision != expected_revision {
        return Err(EvidenceError::new(format!(
            "{recipe_rel} revision {recipe_revision} disagrees with {expected_revision}"
        )));
    }
    let upstream_repo = read_str("upstream_repo")?;
    let upstream_revision = read_str("upstream_revision")?;
    if !upstream_repo.starts_with("https://huggingface.co/")
        || !is_valid_lowercase_hex_revision(upstream_revision)
    {
        return Err(EvidenceError::new(format!(
            "invalid upstream pin in {recipe_rel}"
        )));
    }

    let notice_bytes = std::fs::read(checkout.join(&notice_rel))
        .map_err(|e| EvidenceError::new(format!("read {notice_rel}: {e}")))?;
    let notice_sha = crate::digest::sha256_hex(&notice_bytes);
    let members = doc
        .get("members")
        .and_then(toml_edit::Item::as_array_of_tables)
        .ok_or_else(|| EvidenceError::new(format!("missing members in {recipe_rel}")))?;
    let pinned_notice_sha = members
        .iter()
        .find(|m| m.get("filename").and_then(toml_edit::Item::as_str) == Some("NOTICE.txt"))
        .and_then(|m| m.get("sha256").and_then(toml_edit::Item::as_str))
        .ok_or_else(|| EvidenceError::new(format!("missing NOTICE.txt pin in {recipe_rel}")))?;
    if pinned_notice_sha != notice_sha {
        return Err(EvidenceError::new(format!(
            "{notice_rel} sha256 {notice_sha} disagrees with {recipe_rel} pin {pinned_notice_sha}"
        )));
    }

    let recipe_sha = crate::digest::sha256_hex(&recipe_bytes);
    Ok(format!(
        "{upstream_repo}@{upstream_revision}+{recipe_rel}@sha256:{recipe_sha}+{notice_rel}@sha256:{notice_sha}"
    ))
}

/// Every desktop target runs `speech-worker`.
const SPEECH_WORKER_TARGETS: &[&str] = &[
    "linux-x86_64",
    "linux-aarch64",
    "macos-arm64",
    "windows-x86_64",
    "windows-aarch64",
];

/// Apple silicon runs Korean and Vietnamese in the bundled Core ML helper instead.
const SPEECH_WORKER_KO_TARGETS: &[&str] = &[
    "linux-x86_64",
    "linux-aarch64",
    "windows-x86_64",
    "windows-aarch64",
];

/// Optional native `solstone-speech-worker` helper archives (`speech-worker-v2`
/// and `speech-worker-v4`) are built by sol pbc from `core/speech-worker-helper/`
/// with pinned upstream ONNX Runtime and sherpa-onnx inputs recorded in
/// `core/speech-worker-helper/recipe-v2.toml` and `recipe-v4.toml`, bound to the
/// committed component manifest of every target that downloads them and each
/// sealed binary's pinned helper lockfile digest.
fn speech_worker_source(checkout: &Path, id: &str) -> Result<String, EvidenceError> {
    // Bind the standalone helper's lockfile to the source of the sealed binary.
    // The journal workspace lock changes independently on each release.
    let (version, recipe_rel, commit, lock_sha, prefix, targets) = match id {
        "speech-worker" => (
            "v2",
            "core/speech-worker-helper/recipe-v2.toml",
            "f6cf2012abf992b2835d6529afe7d19d7e71cbe9",
            "c4007b9d53b53fdfdf055fc25f8ab25c9d97f9a5ee7ac54a78a9636c3a2b1b76",
            "v",
            SPEECH_WORKER_TARGETS,
        ),
        "speech-worker-ko" => (
            "v4",
            "core/speech-worker-helper/recipe-v4.toml",
            "714a7631611ae3f3dc33277001747c467dfe3506",
            "e366bf9998316a88da12c86208fd62b2c359d34bd8e29c8b98832f7a48b1eeb0",
            "",
            SPEECH_WORKER_KO_TARGETS,
        ),
        _ => return Err(EvidenceError::new(format!("unknown worker {id}"))),
    };
    let mut notice_sha = None;
    let lock_rel = "core/speech-worker-helper/Cargo.lock";
    let recipe_bytes = std::fs::read(checkout.join(recipe_rel))
        .map_err(|e| EvidenceError::new(format!("read {recipe_rel}: {e}")))?;
    let recipe_text = std::str::from_utf8(&recipe_bytes)
        .map_err(|e| EvidenceError::new(format!("utf-8 {recipe_rel}: {e}")))?;
    let doc = recipe_text
        .parse::<toml_edit::DocumentMut>()
        .map_err(|e| EvidenceError::new(format!("parse {recipe_rel}: {e}")))?;
    let sherpa_ver = doc
        .get("source")
        .and_then(|s| s.get("sherpa_onnx"))
        .and_then(|s| s.get("version"))
        .and_then(toml_edit::Item::as_str)
        .ok_or_else(|| {
            EvidenceError::new(format!(
                "missing source.sherpa_onnx.version in {recipe_rel}"
            ))
        })?;
    let recipe_sha = crate::digest::sha256_hex(&recipe_bytes);
    for target in targets {
        let manifest_rel =
            format!("core/distribution/speech-worker/{version}/{target}/component-manifest.json");
        let manifest_bytes = std::fs::read(checkout.join(&manifest_rel))
            .map_err(|e| EvidenceError::new(format!("read {manifest_rel}: {e}")))?;
        let manifest_json: serde_json::Value = serde_json::from_slice(&manifest_bytes)
            .map_err(|e| EvidenceError::new(format!("parse {manifest_rel}: {e}")))?;
        let member_sha = |name: &str| {
            manifest_json["files"]
                .as_array()?
                .iter()
                .find(|entry| entry["path"] == name)?["sha256"]
                .as_str()
        };
        let notice = member_sha("THIRD_PARTY_NOTICES.txt")
            .ok_or_else(|| EvidenceError::new(format!("missing notices in {manifest_rel}")))?;
        if notice_sha.get_or_insert_with(|| notice.to_owned()) != notice {
            return Err(EvidenceError::new(format!(
                "inconsistent notices in {manifest_rel}"
            )));
        }
        let pinned_recipe_sha = member_sha("recipe.toml").ok_or_else(|| {
            EvidenceError::new(format!("missing recipe.toml pin in {manifest_rel}"))
        })?;
        if pinned_recipe_sha != recipe_sha {
            return Err(EvidenceError::new(format!(
                "{recipe_rel} sha256 {recipe_sha} disagrees with {manifest_rel} recipe.toml pin {pinned_recipe_sha}"
            )));
        }
    }
    let notice_sha = notice_sha.ok_or_else(|| EvidenceError::new("missing worker notices"))?;
    Ok(format!(
        "https://github.com/k2-fsa/sherpa-onnx@{prefix}{sherpa_ver}+{recipe_rel}@sha256:{recipe_sha}+https://github.com/solpbc/solstone-journal@{commit}+{lock_rel}@sha256:{lock_sha}+THIRD_PARTY_NOTICES.txt@sha256:{notice_sha}",
    ))
}

fn upsert_bundled_row(
    bundled_rows: &mut BTreeMap<String, ComponentRow>,
    id: &str,
    row_version: String,
    row_source: String,
    row_inputs: Vec<InputRef>,
    member: MemberRef,
) {
    let row = bundled_rows
        .entry(id.to_string())
        .or_insert_with(|| ComponentRow {
            id: id.to_string(),
            version: row_version,
            delivery: DeliveryKind::Bundled,
            source: row_source,
            inputs: Vec::new(),
            members: Vec::new(),
        });
    for input in row_inputs {
        if !row.inputs.contains(&input) {
            row.inputs.push(input);
        }
    }
    row.members.push(member);
}

/// Optional on-demand regional OCR packs are built from pinned
/// Apache-2.0 model repositories recorded in `core/screen-ocr-helper/packs.toml`,
/// paired with per-pack `NOTICE.txt` and canonical `Apache-2.0.txt` under
/// `core/distribution/ocr-packs/`.
fn ocr_pack_source(
    checkout: &Path,
    unit: &str,
    expected_revision: &str,
) -> Result<String, EvidenceError> {
    let manifest_rel = crate::screen_ocr::PACKS_MANIFEST;
    let manifest_bytes = std::fs::read(checkout.join(manifest_rel))
        .map_err(|e| EvidenceError::new(format!("read {manifest_rel}: {e}")))?;
    let manifest =
        crate::screen_ocr::PacksManifest::load(&manifest_bytes).map_err(EvidenceError::new)?;
    let pack = manifest
        .packs
        .iter()
        .find(|p| p.unit == unit)
        .ok_or_else(|| EvidenceError::new(format!("unknown OCR pack unit: {unit}")))?;
    if !pack.enabled {
        return Err(EvidenceError::new(format!(
            "OCR pack unit {unit} is dormant in {manifest_rel}"
        )));
    }
    if pack.revision != expected_revision {
        return Err(EvidenceError::new(format!(
            "{manifest_rel} revision {} disagrees with {expected_revision}",
            pack.revision
        )));
    }
    if pack.upstream_repo.contains("://")
        || !pack.upstream_repo.contains('/')
        || !is_valid_lowercase_hex_revision(&pack.upstream_revision)
    {
        return Err(EvidenceError::new(format!(
            "invalid upstream pin for {unit} in {manifest_rel}"
        )));
    }

    let notice_rel = format!(
        "{}/{}-{}/NOTICE.txt",
        crate::screen_ocr::OCR_PACKS_NOTICE_DIR,
        pack.pack_id,
        pack.revision
    );
    let notice_bytes = std::fs::read(checkout.join(&notice_rel))
        .map_err(|e| EvidenceError::new(format!("read {notice_rel}: {e}")))?;
    let notice_sha = crate::digest::sha256_hex(&notice_bytes);
    if notice_sha != pack.notice.sha256 || notice_bytes.len() as u64 != pack.notice.size_bytes {
        return Err(EvidenceError::new(format!(
            "{notice_rel} sha256 {notice_sha} disagrees with {manifest_rel} pin {}",
            pack.notice.sha256
        )));
    }

    let license_rel = format!("{}/Apache-2.0.txt", crate::screen_ocr::OCR_PACKS_NOTICE_DIR);
    let license_bytes = std::fs::read(checkout.join(&license_rel))
        .map_err(|e| EvidenceError::new(format!("read {license_rel}: {e}")))?;
    let license_sha = crate::digest::sha256_hex(&license_bytes);
    if license_sha != pack.license.sha256 || license_bytes.len() as u64 != pack.license.size_bytes {
        return Err(EvidenceError::new(format!(
            "{license_rel} sha256 {license_sha} disagrees with {manifest_rel} pin {}",
            pack.license.sha256
        )));
    }

    let manifest_sha = crate::digest::sha256_hex(&manifest_bytes);
    Ok(format!(
        "https://huggingface.co/{}@{} +{manifest_rel}@sha256:{manifest_sha}+{notice_rel}@sha256:{notice_sha}+{license_rel}@sha256:{license_sha}",
        pack.upstream_repo, pack.upstream_revision
    ).replace(" +", "+"))
}

fn catalog_source(
    artifact: &solstone_core_assets::Artifact,
    id: &str,
    checkout: &Path,
) -> Result<String, EvidenceError> {
    if artifact.upstream_url.contains("updates.solstone.app") {
        if id == "llama-server-cuda" {
            let rev = read_llama_cpp_revision(checkout, artifact.version)?;
            return Ok(rev);
        }
        if id == "restic-erase" {
            return restic_erase_source(checkout);
        }
        if id == "parakeet-lib" {
            return parakeet_lib_source(checkout);
        }
        if matches!(id, "speech-worker" | "speech-worker-ko") {
            return speech_worker_source(checkout, id);
        }
        // Every other unit of these names is a pack, and has to be in its manifest.
        if id.starts_with("speech-") {
            return speech_pack_source(checkout, id, artifact.version);
        }
        if id.starts_with("ocr-") {
            return ocr_pack_source(checkout, id, artifact.version);
        }
        return Err(EvidenceError::new(format!("owner-origin-source: {id}")));
    }
    let url = artifact.upstream_url;
    if let Some(after_github) = url.strip_prefix("https://github.com/")
        && let Some(pos) = after_github.find("/releases/download/")
    {
        let prefix = &after_github[..pos];
        let after_download = &after_github[pos + "/releases/download/".len()..];
        if let Some(tag_end) = after_download.find('/') {
            let tag = &after_download[..tag_end];
            return Ok(format!(
                "https://github.com/{prefix}/releases/download/{tag}"
            ));
        }
    }
    if let Some(after_hf) = url.strip_prefix("https://huggingface.co/")
        && let Some(pos) = after_hf.find("/resolve/")
    {
        let repo = &after_hf[..pos];
        let after_resolve = &after_hf[pos + "/resolve/".len()..];
        if let Some(rev_end) = after_resolve.find('/') {
            let rev = &after_resolve[..rev_end];
            return Ok(format!("{repo}@{rev}"));
        }
    }
    Ok(url.to_string())
}

fn read_digest_const(path: &Path, const_name: &str) -> Result<String, EvidenceError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| EvidenceError::new(format!("read {}: {e}", path.display())))?;
    crate::inventory::digest_const_hex(&text, const_name).ok_or_else(|| {
        EvidenceError::new(format!(
            "const {const_name} not found in {}",
            path.display()
        ))
    })
}

/// The screen OCR bundle's identity on every target: its recipe pins the
/// models, the dictionary source and the per-target runtime archive, so the
/// recipe digest names the bundle and the five pinned inputs are its inputs.
fn screen_ocr_identity(target: &str) -> Result<(String, String, Vec<InputRef>), EvidenceError> {
    let recipe_bytes: &[u8] = include_bytes!("../../../screen-ocr-helper/recipe.toml");
    let recipe = crate::screen_ocr::Recipe::load(recipe_bytes).map_err(EvidenceError::new)?;
    let runtime = recipe
        .runtime_archive(target)
        .ok_or_else(|| EvidenceError::new(format!("unnamed-input: {target} screen-ocr")))?;
    let ver = format!(
        "onnxruntime-{}-recipe-{}",
        recipe.runtime.version,
        &crate::digest::sha256_hex(recipe_bytes)[..12]
    );
    let src = crate::screen_ocr::RECIPE.to_string();
    // The runtime archive comes first: `screen_ocr_member_input` names it for
    // every member under `runtime/`.
    let inputs = vec![
        InputRef {
            name: runtime.filename.clone(),
            sha256: runtime.sha256.clone(),
        },
        InputRef {
            name: recipe.models.detector.filename.clone(),
            sha256: recipe.models.detector.sha256.clone(),
        },
        InputRef {
            name: recipe.models.recognizer.filename.clone(),
            sha256: recipe.models.recognizer.sha256.clone(),
        },
        InputRef {
            name: "inference.yml".into(),
            sha256: recipe.models.dictionary.source_sha256.clone(),
        },
        InputRef {
            name: recipe.models.script_classifier.filename.clone(),
            sha256: recipe.models.script_classifier.sha256.clone(),
        },
    ];
    Ok((ver, src, inputs))
}

/// Names the input one screen OCR bundle member came from: the runtime archive
/// for everything under `runtime/`, each model by its file name, the
/// materialized dictionary from its YAML source, and the repo-derived recipe,
/// licences and provenance as themselves, never as another member's input.
fn screen_ocr_member_input(path: &str, final_sha256: &str, inputs: &[InputRef]) -> InputRef {
    let path = path.replace('\\', "/");
    let is_windows_ocr_runtime = solstone_core_installed_payload::screen_ocr_layout(
        solstone_core_installed_payload::TARGET_WINDOWS_X86_64,
    )
    .map(|layout| {
        path == layout.runtime_library || layout.runtime_dependency.is_some_and(|dep| path == dep)
    })
    .unwrap_or(false);
    let rel = path
        .split_once(&format!("{}/", crate::screen_ocr::BUNDLE_DEST))
        .map(|(_, rel)| rel)
        .unwrap_or(path.as_str());
    let named = |name: &str| inputs.iter().find(|input| input.name == name).cloned();
    let found = if rel.starts_with("runtime/") || is_windows_ocr_runtime {
        inputs.first().cloned()
    } else if rel == "models/dictionary.txt" {
        named("inference.yml")
    } else if let Some(model) = rel.strip_prefix("models/") {
        named(model)
    } else {
        None
    };
    found.unwrap_or_else(|| InputRef {
        name: Path::new(rel)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(rel)
            .to_string(),
        sha256: final_sha256.to_string(),
    })
}

type Identity = (String, String, Vec<InputRef>);

/// Windows ARM rows whose identity differs from the Intel package: archives
/// pinned per architecture, the ARM NVIDIA attestation SDK revision, and the
/// components ARM builds from source. Every other Windows row shares the
/// Intel identity table, keyed by target where the pin is per target.
fn windows_aarch64_identity(id: &str) -> Option<Result<Identity, EvidenceError>> {
    fn archive(pin: &crate::produce::windows_archives::ArchivePin) -> (String, Vec<InputRef>) {
        let (base, name) = pin.url.rsplit_once('/').unwrap_or((pin.url, pin.url));
        (
            base.to_string(),
            vec![InputRef {
                name: name.to_string(),
                sha256: pin.sha256.to_string(),
            }],
        )
    }
    match id {
        "rclone" => {
            let pin = &crate::produce::windows_archives::RCLONE_ARM64;
            let (src, inputs) = archive(pin);
            Some(Ok((pin.version.to_string(), src, inputs)))
        }
        "msvc-runtime" => {
            let pin = &crate::produce::windows_archives::MSVC_ARM64;
            let (src, inputs) = archive(pin);
            Some(Ok((pin.version.to_string(), src, inputs)))
        }
        "nvattest" => {
            let revision = crate::nvattest_windows_arm64::SDK_REVISION.to_string();
            Some(Ok((revision.clone(), revision, Vec::new())))
        }
        // Built from the upstream release tarball: the row names the release
        // and that tarball; the receipt binds the revision and the build.
        "restic" => Some(Ok((
            crate::restic_windows::VERSION.to_string(),
            crate::restic_windows::SOURCE_URL.to_string(),
            Vec::new(),
        ))),
        "openmp" => Some(Ok((
            crate::openmp_windows::VERSION.to_string(),
            crate::openmp_windows::SOURCE_URL.to_string(),
            Vec::new(),
        ))),
        _ => None,
    }
}

/// Bundled component identities shared by Windows and POSIX targets.
/// Target-specific components and overrides stay in `bundled_identity` and
/// `windows_aarch64_identity`.
fn shared_bundled_identity(
    checkout: &Path,
    target: &str,
    id: &str,
) -> Result<Option<Identity>, EvidenceError> {
    match id {
        "pdfium" => {
            let ver = crate::pdfium::RELEASE_TAG.to_string();
            let src = crate::pdfium::RELEASE_URL.to_string();
            let spec = crate::pdfium::TARGETS
                .iter()
                .find(|s| s.key == target)
                .ok_or_else(|| EvidenceError::new(format!("missing pdfium spec for {target}")))?;
            Ok(Some((
                ver,
                src,
                vec![InputRef {
                    name: spec.archive_name.to_string(),
                    sha256: spec.archive_sha256.to_string(),
                }],
            )))
        }
        "yunet-model" | "sface-model" => {
            let (version, filename, digest) = if id == "yunet-model" {
                (
                    "2023mar",
                    "face_detection_yunet_2023mar.onnx",
                    "YUNET_SHA256",
                )
            } else {
                (
                    "2021dec",
                    "face_recognition_sface_2021dec.onnx",
                    "SFACE_SHA256",
                )
            };
            let sha256 = read_digest_const(
                &checkout.join("core/crates/solstone-core-transcribe/src/model_assets.rs"),
                digest,
            )?;
            Ok(Some((
                version.to_owned(),
                format!("core/models/assets/{filename}"),
                vec![InputRef {
                    name: filename.to_owned(),
                    sha256,
                }],
            )))
        }
        "wespeaker-model" => {
            let ver = "resnet34-256".to_string();
            let src = "core/models/assets/wespeaker-resnet34-256.onnx".to_string();
            let sha = read_digest_const(
                &checkout.join("core/crates/solstone-core-transcribe/src/model_assets.rs"),
                "WESPEAKER_RESNET34_SHA256",
            )?;
            Ok(Some((
                ver,
                src,
                vec![InputRef {
                    name: "wespeaker-resnet34-256.onnx".to_string(),
                    sha256: sha,
                }],
            )))
        }
        "pyannote-model" => {
            let ver = "3.0".to_string();
            let src = "core/models/assets/pyannote-segmentation-3.0.onnx".to_string();
            let sha = read_digest_const(
                &checkout.join("core/crates/solstone-core-transcribe/src/model_assets.rs"),
                "PYANNOTE_SEGMENTATION_SHA256",
            )?;
            Ok(Some((
                ver,
                src,
                vec![InputRef {
                    name: "pyannote-segmentation-3.0.onnx".to_string(),
                    sha256: sha,
                }],
            )))
        }
        "area-tier" => {
            // The bundled place names: GeoNames cities500 and Natural Earth at
            // commit ca96624; see core/models/assets/geo/README.md.
            let ver = "geonames-20261217-0e138162b089-natural-earth-ca96624".to_string();
            let src = "core/models/assets/geo/area-tier.bin".to_string();
            let sha = read_digest_const(
                &checkout.join("core/crates/solstone-core-location/src/asset.rs"),
                "AREA_TIER_SHA256",
            )?;
            Ok(Some((
                ver,
                src,
                vec![InputRef {
                    name: "area-tier.bin".to_string(),
                    sha256: sha,
                }],
            )))
        }
        "firered-vad-model" => {
            let ver = "c30ec49e8cc69642b0ee65362eba11b9d11c6e54".to_string();
            let src = "core/models/assets/firered_vad.onnx".to_string();
            let sha = read_digest_const(
                &checkout.join("core/crates/solstone-core-transcribe/src/model_assets.rs"),
                "FIRERED_VAD_SHA256",
            )?;
            Ok(Some((
                ver,
                src,
                vec![
                    InputRef {
                        name: "firered_vad.onnx".to_string(),
                        sha256: sha,
                    },
                    InputRef {
                        name: "firered_vad_cmvn.ark".to_string(),
                        sha256: read_digest_const(
                            &checkout.join("core/crates/solstone-core-vad-analyze/src/lib.rs"),
                            "FIRERED_VAD_CMVN_SHA256",
                        )?,
                    },
                ],
            )))
        }
        "rfdetr-model" => {
            let ver = "nano-f16".to_string();
            let src = "core/models/assets/rfdetr/rfdetr-nano-f16.gguf".to_string();
            let sha = read_digest_const(
                &checkout.join("core/crates/solstone-core-local/src/install/rfdetr_install.rs"),
                "RFDETR_MODEL_SHA256",
            )?;
            Ok(Some((
                ver,
                src,
                vec![InputRef {
                    name: "rfdetr-nano-f16.gguf".to_string(),
                    sha256: sha,
                }],
            )))
        }
        _ => Ok(None),
    }
}

fn bundled_identity(
    checkout: &Path,
    target: &str,
    id: &str,
) -> Result<(String, String, Vec<InputRef>), EvidenceError> {
    #[cfg(test)]
    {
        if let Some(res) = BUNDLED_IDENTITY_OVERRIDE.with(|cell| {
            cell.borrow()
                .as_ref()
                .and_then(|m| m.get(&(target.to_string(), id.to_string())).cloned())
        }) {
            return Ok(res);
        }
    }
    if id == "screen-ocr" {
        return screen_ocr_identity(target);
    }
    if id == "mlx-helper" {
        let lock = std::fs::read(
            checkout.join("core/crates/solstone-core-local/mlx-helper/Package.resolved"),
        )
        .map_err(|e| EvidenceError::new(e.to_string()))?;
        let digest = crate::digest::sha256_hex(&lock);
        return Ok((
            digest.clone(),
            "https://github.com/solpbc/solstone-journal".into(),
            vec![InputRef {
                name: "mlx-helper/Package.resolved".into(),
                sha256: digest,
            }],
        ));
    }
    if target == "windows-aarch64"
        && let Some(identity) = windows_aarch64_identity(id)
    {
        return identity;
    }
    if target == "windows-x86_64" || target == "windows-aarch64" {
        match id {
            "ced-engine" => {
                let ver = crate::ced_windows::CED_CPP_COMMIT.to_string();
                let src = crate::ced_windows::CED_CPP_COMMIT.to_string();
                Ok((ver, src, Vec::new()))
            }
            "llama-server" => {
                let ver = crate::llama_windows_source::LLAMA_COMMIT.to_string();
                let src = crate::llama_windows_source::LLAMA_COMMIT.to_string();
                Ok((ver, src, Vec::new()))
            }
            "vulkan-loader" => {
                let ver = crate::llama_windows_source::LOADER_COMMIT.to_string();
                let src = crate::llama_windows_source::LOADER_COMMIT.to_string();
                Ok((ver, src, Vec::new()))
            }
            "parakeet-server" => {
                let ver = crate::parakeet_windows::PARAKEET_CPP_COMMIT.to_string();
                let src = crate::parakeet_windows::PARAKEET_CPP_COMMIT.to_string();
                Ok((ver, src, Vec::new()))
            }
            "parakeet-model" => {
                let ver = crate::parakeet_windows::PARAKEET_MODEL_REVISION.to_string();
                let src = format!(
                    "mudler/parakeet-cpp-gguf@{}",
                    crate::parakeet_windows::PARAKEET_MODEL_REVISION
                );
                Ok((
                    ver,
                    src,
                    vec![InputRef {
                        name: crate::parakeet_windows::PARAKEET_MODEL_FILENAME.to_string(),
                        sha256: crate::parakeet_windows::PARAKEET_MODEL_SHA256.to_string(),
                    }],
                ))
            }
            "rfdetr-engine" => {
                let ver = crate::rfdetr_windows::RF_DETR_COMMIT.to_string();
                let src = crate::rfdetr_windows::RF_DETR_COMMIT.to_string();
                Ok((ver, src, Vec::new()))
            }
            "onnxruntime" => {
                let ver = crate::onnx_windows::ONNX_RUNTIME_COMMIT.to_string();
                let src = crate::onnx_windows::ONNX_RUNTIME_COMMIT.to_string();
                Ok((ver, src, Vec::new()))
            }
            "nvattest" => {
                let ver = crate::nvattest_windows::NVATTEST_SDK_REVISION.to_string();
                let src = crate::nvattest_windows::NVATTEST_SDK_REVISION.to_string();
                Ok((ver, src, Vec::new()))
            }
            "restic" => {
                let ver = crate::produce::windows_archives::RESTIC.version.to_string();
                let src = "https://github.com/restic/restic/releases/download/v0.19.0".to_string();
                Ok((
                    ver,
                    src,
                    vec![InputRef {
                        name: "restic_0.19.0_windows_amd64.zip".to_string(),
                        sha256: crate::produce::windows_archives::RESTIC.sha256.to_string(),
                    }],
                ))
            }
            "rclone" => {
                let ver = crate::produce::windows_archives::RCLONE.version.to_string();
                let src = "https://downloads.rclone.org/v1.74.4".to_string();
                Ok((
                    ver,
                    src,
                    vec![InputRef {
                        name: "rclone-v1.74.4-windows-amd64.zip".to_string(),
                        sha256: crate::produce::windows_archives::RCLONE.sha256.to_string(),
                    }],
                ))
            }
            "msvc-runtime" => {
                let ver = crate::produce::windows_archives::MSVC.version.to_string();
                let src = crate::produce::windows_archives::MSVC
                    .url
                    .rsplit_once('/')
                    .map(|(base, _)| base)
                    .unwrap_or(crate::produce::windows_archives::MSVC.url)
                    .to_string();
                Ok((
                    ver,
                    src,
                    vec![InputRef {
                        name: "Microsoft.VC.14.44.17.14.CRT.Redist.X64.base.vsix".to_string(),
                        sha256: crate::produce::windows_archives::MSVC.sha256.to_string(),
                    }],
                ))
            }
            other => shared_bundled_identity(checkout, target, other)?
                .ok_or_else(|| EvidenceError::new(format!("unnamed-input: {target} {other}"))),
        }
    } else {
        // POSIX bundled
        match id {
            "onnxruntime" => {
                let spec = crate::onnx_runtime::TARGETS
                    .iter()
                    .find(|s| s.key == target)
                    .ok_or_else(|| {
                        EvidenceError::new(format!("missing onnxruntime spec for {target}"))
                    })?;
                let ver = "1.25.0".to_string();
                let wheel_filename = spec.wheel_url.rsplit('/').next().unwrap_or_default();
                let src = spec
                    .wheel_url
                    .strip_suffix(&format!("/{wheel_filename}"))
                    .unwrap_or(spec.wheel_url)
                    .to_string();
                Ok((
                    ver,
                    src,
                    vec![InputRef {
                        name: wheel_filename.to_string(),
                        sha256: spec.wheel_sha256.to_string(),
                    }],
                ))
            }
            "rfdetr-engine" => {
                let ver = "v0.1.0-solpbc.5".to_string();
                let src = crate::rfdetr_windows::RF_DETR_REPOSITORY
                    .trim_end_matches(".git")
                    .to_string();
                let (const_name, filename) = match target {
                    "linux-x86_64" => (
                        "RFDETR_ENGINE_LINUX_CPU_X64_TARBALL_SHA256",
                        "rfdetr-v0.1.0-solpbc.5-bin-linux-cpu-x64.tar.gz",
                    ),
                    "linux-aarch64" => (
                        "RFDETR_ENGINE_LINUX_CPU_ARM64_TARBALL_SHA256",
                        "rfdetr-v0.1.0-solpbc.5-bin-linux-cpu-arm64.tar.gz",
                    ),
                    "macos-arm64" => (
                        "RFDETR_ENGINE_MACOS_METAL_ARM64_TARBALL_SHA256",
                        "rfdetr-v0.1.0-solpbc.5-bin-macos-metal-arm64.tar.gz",
                    ),
                    _ => {
                        return Err(EvidenceError::new(format!("unknown target {target}")));
                    }
                };
                let sha = read_digest_const(
                    &checkout.join("core/crates/solstone-core-local/src/install/rfdetr_install.rs"),
                    const_name,
                )?;
                Ok((
                    ver,
                    src,
                    vec![InputRef {
                        name: filename.to_string(),
                        sha256: sha,
                    }],
                ))
            }
            other => shared_bundled_identity(checkout, target, other)?
                .ok_or_else(|| EvidenceError::new(format!("unnamed-input: {target} {other}"))),
        }
    }
}

/// A pinned entry names its own identity: the catalog row its input pins, or,
/// for the nvattest verifier, the authority's source for that platform. The
/// version and source come from those committed records, never from the bytes.
fn pinned_identity(
    input: &crate::inventory::PinnedInput,
    id: &str,
    checkout: &Path,
) -> Result<(String, String, Vec<InputRef>), EvidenceError> {
    match input {
        crate::inventory::PinnedInput::CatalogCommitted { unit, filename, .. }
        | crate::inventory::PinnedInput::CatalogAcquired { unit, filename } => {
            let artifact = solstone_core_assets::catalog()
                .iter()
                .find(|a| a.unit == unit && a.filename == filename)
                .ok_or_else(|| EvidenceError::new(format!("unnamed-input: {id} {filename}")))?;
            Ok((
                artifact.version.to_string(),
                catalog_source(artifact, id, checkout)?,
                vec![InputRef {
                    name: filename.clone(),
                    sha256: artifact.sha256.to_string(),
                }],
            ))
        }
        crate::inventory::PinnedInput::AuthorityCommitted { platform, .. } => {
            let authority = solstone_core_nvattest_authority::parse(
                solstone_core_nvattest_authority::AUTHORITY_JSON,
            )
            .map_err(|e| EvidenceError::new(e.to_string()))?;
            let target = authority
                .targets
                .get(platform)
                .ok_or_else(|| EvidenceError::new(format!("unnamed-input: {id} {platform}")))?;
            Ok((
                target.source.version.clone(),
                target.source.fork_commit.clone(),
                vec![InputRef {
                    name: target.artifact.name.clone(),
                    sha256: target.artifact.sha256.clone(),
                }],
            ))
        }
        crate::inventory::PinnedInput::Inline { .. } => Err(EvidenceError::new(format!(
            "unnamed-input: {id} inline pin"
        ))),
    }
}

fn entry_targets(entry: &crate::inventory::Entry) -> &[String] {
    match entry {
        crate::inventory::Entry::WindowsBuildEvidence { targets, .. }
        | crate::inventory::Entry::WindowsNative { targets, .. }
        | crate::inventory::Entry::Bin { targets, .. }
        | crate::inventory::Entry::Launcher { targets, .. }
        | crate::inventory::Entry::ModelAsset { targets, .. }
        | crate::inventory::Entry::OnnxRuntime { targets, .. }
        | crate::inventory::Entry::ScreenOcr { targets, .. }
        | crate::inventory::Entry::Pdfium { targets, .. }
        | crate::inventory::Entry::Copy { targets, .. }
        | crate::inventory::Entry::PinnedNative { targets, .. }
        | crate::inventory::Entry::PinnedMembers { targets, .. }
        | crate::inventory::Entry::LicenceTree { targets, .. } => targets,
    }
}

/// Names a pinned-members entry's input by its pin alone: the catalog row, the
/// nvattest authority, or the inline digest. It never reads the input bytes.
fn pinned_input_ref(input: &crate::inventory::PinnedInput) -> Option<InputRef> {
    match input {
        crate::inventory::PinnedInput::Inline { source, digest } => Some(InputRef {
            name: Path::new(source)
                .file_name()?
                .to_string_lossy()
                .into_owned(),
            sha256: digest.clone(),
        }),
        crate::inventory::PinnedInput::CatalogCommitted { unit, filename, .. }
        | crate::inventory::PinnedInput::CatalogAcquired { unit, filename } => {
            let artifact = solstone_core_assets::catalog()
                .iter()
                .find(|a| a.unit == unit && a.filename == filename)?;
            Some(InputRef {
                name: filename.clone(),
                sha256: artifact.sha256.to_string(),
            })
        }
        crate::inventory::PinnedInput::AuthorityCommitted { platform, .. } => {
            let authority = solstone_core_nvattest_authority::parse(
                solstone_core_nvattest_authority::AUTHORITY_JSON,
            )
            .ok()?;
            let spec =
                solstone_core_nvattest_authority::artifact_spec(&authority, platform).ok()?;
            Some(InputRef {
                name: spec.name,
                sha256: spec.sha256,
            })
        }
    }
}

pub fn name_receipt_inputs(
    inventory: &Inventory,
    target: &str,
) -> Result<Vec<NamedInput>, EvidenceError> {
    let mut result = Vec::new();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    for entry in &inventory.entry {
        if !entry_targets(entry).iter().any(|t| t == target) {
            continue;
        }
        if entry.class() != Some(crate::inventory::DeliveryClass::Component) {
            continue;
        }
        let Some(id) = crate::inventory::entry_component_id(entry) else {
            continue;
        };
        let dest = entry_dest_str(entry);
        let inputs = match entry {
            crate::inventory::Entry::Copy { .. } if id == "mlx-helper" => {
                bundled_identity(&repo_root, target, id)?.2
            }
            crate::inventory::Entry::ModelAsset {
                source,
                digest_source,
                digest_const,
                ..
            } => {
                let name = Path::new(source)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let sha256 = read_digest_const(&repo_root.join(digest_source), digest_const)?;
                vec![InputRef { name, sha256 }]
            }
            crate::inventory::Entry::OnnxRuntime { .. } => {
                let spec = crate::onnx_runtime::TARGETS
                    .iter()
                    .find(|s| s.key == target)
                    .ok_or_else(|| {
                        EvidenceError::new(format!("unnamed-input: {target} {id} {dest}"))
                    })?;
                let name = spec
                    .wheel_url
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .to_string();
                vec![InputRef {
                    name,
                    sha256: spec.wheel_sha256.to_string(),
                }]
            }
            crate::inventory::Entry::Pdfium { .. } => {
                let spec = crate::pdfium::TARGETS
                    .iter()
                    .find(|s| s.key == target)
                    .ok_or_else(|| {
                        EvidenceError::new(format!("unnamed-input: {target} {id} {dest}"))
                    })?;
                vec![InputRef {
                    name: spec.archive_name.to_string(),
                    sha256: spec.archive_sha256.to_string(),
                }]
            }
            crate::inventory::Entry::ScreenOcr { .. } => {
                screen_ocr_identity(target)
                    .map_err(|_| {
                        EvidenceError::new(format!("unnamed-input: {target} {id} {dest}"))
                    })?
                    .2
            }
            crate::inventory::Entry::PinnedMembers { input, .. } => {
                vec![pinned_input_ref(input).ok_or_else(|| {
                    EvidenceError::new(format!("unnamed-input: {target} {id} {dest}"))
                })?]
            }
            crate::inventory::Entry::WindowsNative { component, .. } => match *component {
                crate::inventory::WindowsNativeComponent::Ced
                | crate::inventory::WindowsNativeComponent::Rfdetr
                | crate::inventory::WindowsNativeComponent::Onnx => {
                    return Err(EvidenceError::new(format!(
                        "unnamed-input: {target} {id} {dest}"
                    )));
                }
                crate::inventory::WindowsNativeComponent::Llama => {
                    if id == "llama-server" {
                        vec![InputRef {
                            name: "sources/llama-windows.tar.gz".to_string(),
                            sha256: crate::llama_windows_source::SOURCE_SHA256.to_string(),
                        }]
                    } else if id == "vulkan-loader" {
                        vec![InputRef {
                            name: "tools/vulkan-sdk-windows-x64.exe".to_string(),
                            sha256: crate::llama_windows_source::SDK_SHA256.to_string(),
                        }]
                    } else {
                        return Err(EvidenceError::new(format!(
                            "unnamed-input: {target} {id} {dest}"
                        )));
                    }
                }
                crate::inventory::WindowsNativeComponent::Parakeet => {
                    if dest.ends_with(".gguf") {
                        vec![InputRef {
                            name: crate::parakeet_windows::PARAKEET_MODEL_FILENAME.to_string(),
                            sha256: crate::parakeet_windows::PARAKEET_MODEL_SHA256.to_string(),
                        }]
                    } else {
                        return Err(EvidenceError::new(format!(
                            "unnamed-input: {target} {id} {dest}"
                        )));
                    }
                }
                crate::inventory::WindowsNativeComponent::Nvattest => {
                    if dest.ends_with(".pem") {
                        let pins = crate::nvattest_windows::production_pins();
                        vec![InputRef {
                            name: "ca-bundle.pem".to_string(),
                            sha256: pins.ca_bundle.sha256.to_string(),
                        }]
                    } else if id == "nvattest" {
                        let pins = crate::nvattest_windows::production_pins();
                        vec![InputRef {
                            name: crate::nvattest_windows::NVATTEST_SOURCE_INPUT_LABEL.to_string(),
                            sha256: pins.source_archive.sha256.to_string(),
                        }]
                    } else {
                        return Err(EvidenceError::new(format!(
                            "unnamed-input: {target} {id} {dest}"
                        )));
                    }
                }
                crate::inventory::WindowsNativeComponent::Pdfium => {
                    let spec = crate::pdfium::TARGETS
                        .iter()
                        .find(|s| s.key == "windows-x86_64")
                        .ok_or_else(|| {
                            EvidenceError::new(format!("unnamed-input: {target} {id} {dest}"))
                        })?;
                    vec![InputRef {
                        name: spec.archive_name.to_string(),
                        sha256: spec.archive_sha256.to_string(),
                    }]
                }
                crate::inventory::WindowsNativeComponent::Restic => {
                    vec![InputRef {
                        name: "restic_0.19.0_windows_amd64.zip".to_string(),
                        sha256: crate::produce::windows_archives::RESTIC.sha256.to_string(),
                    }]
                }
                crate::inventory::WindowsNativeComponent::Rclone => {
                    vec![InputRef {
                        name: "rclone-v1.74.4-windows-amd64.zip".to_string(),
                        sha256: crate::produce::windows_archives::RCLONE.sha256.to_string(),
                    }]
                }
                crate::inventory::WindowsNativeComponent::Msvc => {
                    vec![InputRef {
                        name: "Microsoft.VC.14.44.17.14.CRT.Redist.X64.base.vsix".to_string(),
                        sha256: crate::produce::windows_archives::MSVC.sha256.to_string(),
                    }]
                }
                _ => {
                    return Err(EvidenceError::new(format!(
                        "unnamed-input: {target} {id} {dest}"
                    )));
                }
            },
            _ => {
                return Err(EvidenceError::new(format!(
                    "unnamed-input: {target} {id} {dest}"
                )));
            }
        };
        for input in inputs {
            result.push(NamedInput {
                target: target.to_string(),
                id: id.to_string(),
                dest: dest.clone(),
                name: input.name,
                sha256: input.sha256,
            });
        }
    }
    Ok(result)
}

pub fn render_runtime_rows(
    target: &str,
    extra: &[InjectedFetch],
) -> Result<Vec<ComponentRow>, EvidenceError> {
    let fetches = solstone_core_assets::runtime_fetch_set(target)
        .map_err(|e| EvidenceError::new(e.to_string()))?;

    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");

    let mut by_unit: BTreeMap<String, Vec<solstone_core_assets::RuntimeFetch>> = BTreeMap::new();
    for f in fetches {
        let u_id = solstone_core_assets::unit_id(f.unit()).expect("fetch unit has an id");
        by_unit.entry(u_id.to_string()).or_default().push(f);
    }

    let mut rows = Vec::new();
    for (id, group) in by_unit {
        let first = &group[0];
        let (version, source, mut inputs) = if id == "nvattest" {
            let authority = solstone_core_nvattest_authority::parse(
                solstone_core_nvattest_authority::AUTHORITY_JSON,
            )
            .map_err(|e| EvidenceError::new(e.to_string()))?;
            let spec_platform = target;
            let tgt = authority
                .targets
                .get(spec_platform)
                .ok_or_else(|| EvidenceError::new(format!("unknown-target: {target}")))?;
            let spec = solstone_core_nvattest_authority::artifact_spec(&authority, spec_platform)
                .map_err(|e| EvidenceError::new(e.to_string()))?;
            let version = tgt.source.version.clone();
            let source = tgt.source.fork_commit.clone();
            let inputs = vec![InputRef {
                name: spec.name,
                sha256: spec.sha256,
            }];
            (version, source, inputs)
        } else {
            let cat = solstone_core_assets::catalog();
            let mut ver = String::new();
            let mut inputs = Vec::new();
            for item in &group {
                let cat_artifact = cat
                    .iter()
                    .find(|a| a.origin_key == item.origin_key())
                    .ok_or_else(|| {
                        EvidenceError::new(format!(
                            "catalog row not found for origin key {}",
                            item.origin_key()
                        ))
                    })?;
                if ver.is_empty() {
                    ver = cat_artifact.version.to_string();
                } else if ver != cat_artifact.version {
                    return Err(EvidenceError::new(format!("unit-version-mismatch: {id}")));
                }
                inputs.push(InputRef {
                    name: cat_artifact.filename.to_string(),
                    sha256: item.sha256().to_string(),
                });
            }
            let first_artifact = cat
                .iter()
                .find(|a| a.origin_key == first.origin_key())
                .expect("first artifact in catalog");
            let source_artifact = if id == "local-model-mlx" {
                cat.iter()
                    .find(|a| a.unit == "local-model-mlx" && a.filename == "model.safetensors")
                    .ok_or_else(|| EvidenceError::new("MLX weights missing from catalog"))?
            } else {
                first_artifact
            };
            let source = catalog_source(source_artifact, &id, &repo_root)?;
            (ver, source, inputs)
        };

        if source.contains("updates.solstone.app") {
            return Err(EvidenceError::new(format!("owner-origin-source: {id}")));
        }

        check_residual(target, &id, "source", &source)?;

        inputs.sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.name, &b.name));
        inputs.dedup_by(|a, b| a.name == b.name);

        rows.push(ComponentRow {
            id,
            version,
            delivery: DeliveryKind::RuntimeDownloaded,
            source,
            inputs,
            members: Vec::new(),
        });
    }

    let mut by_injected: BTreeMap<String, Vec<&InjectedFetch>> = BTreeMap::new();
    for f in extra {
        let u_id = solstone_core_assets::unit_id(&f.unit).expect("fetch unit has an id");
        by_injected.entry(u_id.to_string()).or_default().push(f);
    }
    for (id, group) in by_injected {
        let version = group[0].version.clone();
        for item in &group {
            if item.version != version {
                return Err(EvidenceError::new(format!("unit-version-mismatch: {id}")));
            }
        }
        let source = group[0].source.clone();
        for item in &group {
            if item.source != source {
                return Err(EvidenceError::new(format!("unit-source-mismatch: {id}")));
            }
        }
        let mut inputs: Vec<InputRef> = group
            .iter()
            .map(|f| InputRef {
                name: f.filename.clone(),
                sha256: f.sha256.clone(),
            })
            .collect();
        inputs.sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.name, &b.name));
        inputs.dedup_by(|a, b| a.name == b.name);
        rows.push(ComponentRow {
            id: id.clone(),
            version,
            delivery: DeliveryKind::RuntimeDownloaded,
            source,
            inputs,
            members: Vec::new(),
        });
    }

    rows.sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.id, &b.id));
    Ok(rows)
}

/// Signing rewrites a Mach-O member and leaves every other file (a model, a CA
/// bundle) byte-identical. So a Mach-O member whose digest did not change was
/// not signed, and any other member whose digest changed was rewritten after
/// staging. Either one disagrees with its pre-signing digest.
fn signing_digest_disagrees(pre_signing: &str, final_sha256: &str, staged: &[u8]) -> bool {
    if crate::macho::looks_like_macho(staged) {
        pre_signing == final_sha256
    } else {
        pre_signing != final_sha256
    }
}

pub fn render_posix_evidence(
    request: &PosixEvidenceRequest<'_>,
) -> Result<RenderedEvidence, EvidenceError> {
    solstone_core_installed_payload::verify_installed_package(
        request.stage,
        request.version,
        request.target,
    )
    .map_err(|e| EvidenceError::new(format!("verification-failed: {e}")))?;

    let manifest_path = request
        .stage
        .join(solstone_core_installed_payload::INSTALLED_PAYLOAD_MANIFEST);
    let manifest_text = std::fs::read_to_string(&manifest_path)
        .map_err(|e| EvidenceError::new(format!("read manifest: {e}")))?;
    let parsed: serde_json::Value = serde_json::from_str(&manifest_text)
        .map_err(|e| EvidenceError::new(format!("parse manifest: {e}")))?;

    let manifest_version = parsed["version"].as_str().unwrap_or_default();
    if manifest_version != request.version {
        return Err(EvidenceError::new(format!(
            "version-mismatch: requested {} != manifest {}",
            request.version, manifest_version
        )));
    }
    let manifest_target = parsed["target"].as_str().unwrap_or_default();
    if manifest_target != request.target {
        return Err(EvidenceError::new(format!(
            "target-mismatch: requested {} != manifest {}",
            request.target, manifest_target
        )));
    }

    let installed_payload_sha256 = crate::digest::sha256_hex(manifest_text.as_bytes());
    let release_manifest_bytes = std::fs::read(request.release_manifest)
        .map_err(|e| EvidenceError::new(format!("read release manifest: {e}")))?;
    let release_manifest_sha256 = crate::digest::sha256_hex(&release_manifest_bytes);

    let runtime_rows = render_runtime_rows(request.target, &request.injected)?;

    let mut bundled_rows: BTreeMap<String, ComponentRow> = BTreeMap::new();
    let mut records: Vec<ProvenanceRecord> = Vec::new();

    let files_arr = parsed["files"]
        .as_array()
        .ok_or_else(|| EvidenceError::new("manifest missing files array"))?;

    for file_val in files_arr {
        let path = file_val["path"].as_str().unwrap_or_default();
        let final_sha256 = file_val["sha256"].as_str().unwrap_or_default();

        let entry_opt = request.inventory.entry.iter().find(|e| {
            entry_targets(e).iter().any(|t| t == request.target) && entry_dest_matches(e, path)
        });

        let Some(entry) = entry_opt else {
            continue;
        };

        if entry.class() != Some(crate::inventory::DeliveryClass::Component) {
            continue;
        }

        let Some(id) = crate::inventory::entry_component_id(entry) else {
            continue;
        };

        check_member_path(path)?;

        let staged_file = request.stage.join(path);
        let actual_bytes = std::fs::read(&staged_file)
            .map_err(|e| EvidenceError::new(format!("read staged file {path}: {e}")))?;
        let actual_sha = crate::digest::sha256_hex(&actual_bytes);
        if actual_sha != final_sha256 {
            return Err(EvidenceError::new(format!("digest-disagreement: {path}")));
        }

        let (mut row_version, mut row_source, row_inputs) = match entry {
            crate::inventory::Entry::PinnedMembers { input, .. }
            | crate::inventory::Entry::PinnedNative { input, .. } => {
                pinned_identity(input, id, request.checkout)?
            }
            _ => bundled_identity(request.checkout, request.target, id)?,
        };

        if id == "mlx-helper" {
            let build_path = request.stage.join("share/provenance/mlx-helper/build.json");
            let build: serde_json::Value = serde_json::from_slice(
                &std::fs::read(&build_path)
                    .map_err(|e| EvidenceError::new(format!("MLX build provenance: {e}")))?,
            )
            .map_err(|e| EvidenceError::new(e.to_string()))?;
            if build["source_commit"] != parsed["source_commit"]
                || build["swift_package_resolved_sha256"] != row_inputs[0].sha256
            {
                return Err(EvidenceError::new(
                    "MLX build source or dependency identity disagrees with release",
                ));
            }
            row_version = build["source_commit"]
                .as_str()
                .ok_or_else(|| EvidenceError::new("MLX source commit missing"))?
                .into();
            row_source = format!("https://github.com/solpbc/solstone-journal/tree/{row_version}");
            if path == "lib/libswiftCompatibilitySpan.dylib" {
                let runtime = build["swift_runtime"].as_array().and_then(|rows| {
                    rows.iter()
                        .find(|row| row["filename"] == "libswiftCompatibilitySpan.dylib")
                });
                let expected = runtime
                    .and_then(|row| row["sha256"].as_str())
                    .ok_or_else(|| {
                        EvidenceError::new("Swift compatibility library build receipt missing")
                    })?;
                if request.pre_signing.get(path).map(String::as_str) != Some(expected) {
                    return Err(EvidenceError::new(
                        "Swift compatibility library differs from the build toolchain receipt",
                    ));
                }
            }
        }

        let pre_signing = request.pre_signing.get(path).cloned();

        let is_reseal = match entry {
            crate::inventory::Entry::ModelAsset {
                archive_slot: Some(slot),
                source,
                ..
            } if slot.id == "rfdetr-macos-metal-arm64" => Some((slot, source)),
            _ => None,
        };

        if let Some((slot, source)) = is_reseal {
            let input_tar = request
                .archives
                .iter()
                .find(|(name, _)| {
                    name == source
                        || Path::new(source)
                            .file_name()
                            .map(|f| f == name.as_str())
                            .unwrap_or(false)
                })
                .ok_or_else(|| {
                    EvidenceError::new(format!("missing input archive for reseal slot {}", slot.id))
                })?;

            let (input_name, input_bytes) = input_tar;
            let input_members =
                crate::pinned_stage::collect_archive_members(input_name, input_bytes, input_name)
                    .map_err(|e| EvidenceError::new(e.to_string()))?;

            let sealed_members =
                crate::pinned_stage::collect_archive_members(path, &actual_bytes, path)
                    .map_err(|e| EvidenceError::new(e.to_string()))?;

            let mut needed_input = std::collections::BTreeSet::new();
            for (m_path, kind) in &input_members {
                if matches!(kind, crate::pinned_stage::ArchiveEntryKind::Regular) {
                    needed_input.insert(m_path.as_str());
                }
            }
            let mut needed_sealed = std::collections::BTreeSet::new();
            for (m_path, kind) in &sealed_members {
                if matches!(kind, crate::pinned_stage::ArchiveEntryKind::Regular) {
                    needed_sealed.insert(m_path.as_str());
                }
            }

            let extracted_input = crate::pinned_stage::extract_needed_members(
                input_name,
                input_bytes,
                input_name,
                &needed_input,
            )
            .map_err(|e| EvidenceError::new(e.to_string()))?;

            let extracted_sealed = crate::pinned_stage::extract_needed_members(
                path,
                &actual_bytes,
                path,
                &needed_sealed,
            )
            .map_err(|e| EvidenceError::new(e.to_string()))?;

            let exec_paths: std::collections::BTreeSet<&str> =
                slot.executables.iter().map(|e| e.path.as_str()).collect();

            // Check non-executables for byte equality
            for (inner, in_kind) in &input_members {
                let Some(seal_kind) = sealed_members.get(inner) else {
                    return Err(EvidenceError::new(format!("reseal-mismatch: {inner}")));
                };
                if !exec_paths.contains(inner.as_str()) {
                    match (in_kind, seal_kind) {
                        (
                            crate::pinned_stage::ArchiveEntryKind::Regular,
                            crate::pinned_stage::ArchiveEntryKind::Regular,
                        ) => {
                            let inp_b = extracted_input.get(inner);
                            let seal_b = extracted_sealed.get(inner);
                            if inp_b != seal_b {
                                return Err(EvidenceError::new(format!(
                                    "reseal-mismatch: {inner}"
                                )));
                            }
                        }
                        (
                            crate::pinned_stage::ArchiveEntryKind::Symlink(t1),
                            crate::pinned_stage::ArchiveEntryKind::Symlink(t2),
                        ) => {
                            if t1 != t2 {
                                return Err(EvidenceError::new(format!(
                                    "reseal-mismatch: {inner}"
                                )));
                            }
                        }
                        // A directory entry in both archives: no bytes to compare.
                        // Any other non-regular entry still refuses below.
                        (
                            crate::pinned_stage::ArchiveEntryKind::Directory,
                            crate::pinned_stage::ArchiveEntryKind::Directory,
                        ) => {}
                        _ => {
                            return Err(EvidenceError::new(format!("reseal-mismatch: {inner}")));
                        }
                    }
                }
            }
            for inner in sealed_members.keys() {
                if !input_members.contains_key(inner) {
                    return Err(EvidenceError::new(format!("reseal-mismatch: {inner}")));
                }
            }

            let input = row_inputs.first().cloned().unwrap_or_else(|| InputRef {
                name: Path::new(source)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                sha256: crate::digest::sha256_hex(input_bytes),
            });

            for exe in &slot.executables {
                let inp_b = extracted_input
                    .get(&exe.path)
                    .ok_or_else(|| EvidenceError::new(format!("reseal-mismatch: {}", exe.path)))?;
                let seal_b = extracted_sealed
                    .get(&exe.path)
                    .ok_or_else(|| EvidenceError::new(format!("reseal-mismatch: {}", exe.path)))?;
                let inp_sha = crate::digest::sha256_hex(inp_b);
                let seal_sha = crate::digest::sha256_hex(seal_b);
                records.push(ProvenanceRecord {
                    id: id.to_string(),
                    path: path.to_string(),
                    input: input.clone(),
                    inner_path: Some(exe.path.clone()),
                    alias: None,
                    extracted_sha256: Some(inp_sha.clone()),
                    pre_signing_sha256: Some(inp_sha),
                    final_sha256: seal_sha,
                });
            }

            upsert_bundled_row(
                &mut bundled_rows,
                id,
                row_version,
                row_source,
                row_inputs,
                MemberRef {
                    path: path.to_string(),
                    sha256: final_sha256.to_string(),
                },
            );

            continue;
        }

        // Case 2: Archive member extraction. A pinned entry reads only its own
        // input: a single-file input (a bz2 or a model) answers to the empty
        // member name, so any other archive would also match it. The screen
        // OCR bundle also reads only its own inputs: its `runtime/LICENSE`,
        // `licenses/NOTICE` and the like share a file name with top-level
        // members of unrelated archives.
        let own_input_only = matches!(
            entry,
            crate::inventory::Entry::PinnedMembers { .. }
                | crate::inventory::Entry::PinnedNative { .. }
                | crate::inventory::Entry::ScreenOcr { .. }
        );
        let mut extracted_info = None;
        for (archive_name, archive_bytes) in request
            .archives
            .iter()
            .filter(|(name, _)| !own_input_only || row_inputs.iter().any(|i| i.name == *name))
        {
            if let Ok(members) = crate::pinned_stage::collect_archive_members(
                archive_name,
                archive_bytes,
                archive_name,
            ) {
                let key_opt = if members.contains_key(path) {
                    Some(path.to_string())
                } else if let crate::inventory::Entry::PinnedMembers { staged, .. } = entry {
                    staged
                        .iter()
                        .find(|m| m.dest == path && members.contains_key(&m.relpath))
                        .map(|m| m.relpath.clone())
                } else if let Some(fname) = Path::new(path).file_name().and_then(|f| f.to_str()) {
                    if members.contains_key(fname) {
                        Some(fname.to_string())
                    } else {
                        None
                    }
                } else {
                    None
                };

                if let Some(key) = key_opt {
                    let kind = &members[&key];
                    match kind {
                        crate::pinned_stage::ArchiveEntryKind::Symlink(target) => {
                            let resolved = crate::pinned_stage::resolve_symlink(
                                archive_name,
                                &key,
                                target,
                                &members,
                            )
                            .map_err(|e| EvidenceError::new(e.to_string()))?;

                            let mut needed = std::collections::BTreeSet::new();
                            needed.insert(resolved.as_str());
                            let extracted = crate::pinned_stage::extract_needed_members(
                                archive_name,
                                archive_bytes,
                                archive_name,
                                &needed,
                            )
                            .map_err(|e| EvidenceError::new(e.to_string()))?;
                            let reg_b = extracted.get(&resolved).ok_or_else(|| {
                                EvidenceError::new(format!(
                                    "missing extracted member {resolved} in {archive_name}"
                                ))
                            })?;
                            let reg_sha = crate::digest::sha256_hex(reg_b);
                            extracted_info =
                                Some((archive_name.as_str(), Some(key), Some(resolved), reg_sha));
                            break;
                        }
                        crate::pinned_stage::ArchiveEntryKind::Regular => {
                            let mut needed = std::collections::BTreeSet::new();
                            needed.insert(key.as_str());
                            let extracted = crate::pinned_stage::extract_needed_members(
                                archive_name,
                                archive_bytes,
                                archive_name,
                                &needed,
                            )
                            .map_err(|e| EvidenceError::new(e.to_string()))?;
                            let reg_b = extracted.get(&key).ok_or_else(|| {
                                EvidenceError::new(format!(
                                    "missing extracted member {key} in {archive_name}"
                                ))
                            })?;
                            let reg_sha = crate::digest::sha256_hex(reg_b);
                            extracted_info = Some((archive_name.as_str(), None, None, reg_sha));
                            break;
                        }
                        crate::pinned_stage::ArchiveEntryKind::Directory
                        | crate::pinned_stage::ArchiveEntryKind::NonRegular => {}
                    }
                }
            }
        }

        let mut extracted_sha256 = None;
        let mut inner_path = None;
        let mut alias = None;

        if let Some((_archive_name, symlink_alias, symlink_inner, reg_sha)) = &extracted_info {
            extracted_sha256 = Some(reg_sha.clone());
            alias = symlink_alias.clone();
            inner_path = symlink_inner.clone();

            if let Some(ref pre) = pre_signing {
                if pre != reg_sha {
                    return Err(EvidenceError::new(format!("digest-disagreement: {path}")));
                }
                if signing_digest_disagrees(pre, final_sha256, &actual_bytes) {
                    return Err(EvidenceError::new(format!("digest-disagreement: {path}")));
                }
            } else {
                if reg_sha != final_sha256 {
                    return Err(EvidenceError::new(format!("digest-disagreement: {path}")));
                }
            }
        } else {
            // Case 3: Otherwise the member is verbatim.
            let file_name = Path::new(path)
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or(path);

            let is_extracted_lib =
                path.contains(".so") || path.contains(".dylib") || path.contains(".dll");

            for inp in &row_inputs {
                let is_archive_or_wheel = inp.name.ends_with(".tar.gz")
                    || inp.name.ends_with(".tar.xz")
                    || inp.name.ends_with(".zip")
                    || inp.name.ends_with(".whl");

                if !(is_archive_or_wheel && is_extracted_lib) && inp.name == file_name {
                    let check_sha = pre_signing.as_deref().unwrap_or(final_sha256);
                    if check_sha != inp.sha256 {
                        return Err(EvidenceError::new(format!("digest-disagreement: {path}")));
                    }
                    if let Some(ref pre) = pre_signing
                        && signing_digest_disagrees(pre, final_sha256, &actual_bytes)
                    {
                        return Err(EvidenceError::new(format!("digest-disagreement: {path}")));
                    }
                }
            }
        }

        let file_name = Path::new(path)
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or(path);
        let input = if id == "screen-ocr" {
            screen_ocr_member_input(path, final_sha256, &row_inputs)
        } else {
            row_inputs
                .iter()
                .find(|inp| {
                    inp.name == file_name
                        || extracted_info
                            .as_ref()
                            .map(|(arch_name, _, _, _)| inp.name == *arch_name)
                            .unwrap_or(false)
                })
                .cloned()
                .or_else(|| row_inputs.first().cloned())
                .unwrap_or(InputRef {
                    name: file_name.to_string(),
                    sha256: final_sha256.to_string(),
                })
        };

        records.push(ProvenanceRecord {
            id: id.to_string(),
            path: path.to_string(),
            input,
            inner_path,
            alias,
            extracted_sha256,
            pre_signing_sha256: pre_signing,
            final_sha256: final_sha256.to_string(),
        });

        upsert_bundled_row(
            &mut bundled_rows,
            id,
            row_version,
            row_source,
            row_inputs,
            MemberRef {
                path: path.to_string(),
                sha256: final_sha256.to_string(),
            },
        );
    }

    for rt in &runtime_rows {
        if bundled_rows.contains_key(&rt.id) {
            return Err(EvidenceError::new(format!("mixed-delivery: {}", rt.id)));
        }
    }

    let mut all_components: Vec<ComponentRow> = bundled_rows.into_values().collect();
    for row in &mut all_components {
        row.members
            .sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.path, &b.path));
        row.inputs
            .sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.name, &b.name));
    }
    all_components.extend(runtime_rows);
    all_components.sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.id, &b.id));

    records.sort_by(|a, b| {
        let id_cmp = solstone_core_assets::cmp_utf16_code_units(&a.id, &b.id);
        if id_cmp.is_eq() {
            solstone_core_assets::cmp_utf16_code_units(&a.path, &b.path)
        } else {
            id_cmp
        }
    });

    let comp_file = ComponentFile {
        product: solstone_core_installed_payload::PRODUCT.to_string(),
        version: request.version.to_string(),
        target: request.target.to_string(),
        components: all_components,
    };
    let prov_file = ProvenanceFile {
        product: solstone_core_installed_payload::PRODUCT.to_string(),
        version: request.version.to_string(),
        target: request.target.to_string(),
        basis: "measured".to_string(),
        manifests: ProvenanceManifests {
            installed_payload_sha256: Some(installed_payload_sha256),
            release_manifest_sha256: Some(release_manifest_sha256),
            payload_manifest_sha256: None,
        },
        records,
    };

    let comp_json = serde_json::to_string_pretty(&comp_file)
        .map_err(|e| EvidenceError::new(e.to_string()))?
        + "\n";
    if comp_json.len() >= 1_048_576 {
        return Err(EvidenceError::new(format!(
            "components-too-large: {}",
            comp_json.len()
        )));
    }
    let prov_json = serde_json::to_string_pretty(&prov_file)
        .map_err(|e| EvidenceError::new(e.to_string()))?
        + "\n";

    Ok(RenderedEvidence {
        components: comp_json,
        provenance: prov_json,
    })
}

pub fn render_windows_component_evidence(
    payload_root: &Path,
    observed_head: &str,
    observed_dirty: bool,
    requested_version: Option<&str>,
    out_dir: &Path,
) -> Result<(), EvidenceError> {
    render_windows_component_evidence_for_target(
        payload_root,
        observed_head,
        observed_dirty,
        requested_version,
        out_dir,
        solstone_core_installed_payload::WindowsArchitecture::X86_64,
    )
}

/// Renders the evidence for one Windows target. The architecture is the
/// caller's trusted choice: a signed manifest never selects the architecture
/// it is verified against.
pub fn render_windows_component_evidence_for_target(
    payload_root: &Path,
    observed_head: &str,
    observed_dirty: bool,
    requested_version: Option<&str>,
    out_dir: &Path,
    architecture: solstone_core_installed_payload::WindowsArchitecture,
) -> Result<(), EvidenceError> {
    if observed_dirty {
        return Err(EvidenceError::new("windows-evidence-dirty-tree"));
    }
    let verified =
        solstone_core_installed_payload::windows_payload::verify_windows_payload_for_architecture(
            payload_root,
            architecture,
        )
        .map_err(|e| EvidenceError::new(format!("verification-failed: {e}")))?;
    let target = architecture.target_id();

    if verified.manifest().source_commit != observed_head {
        return Err(EvidenceError::new(format!(
            "windows-evidence-commit-mismatch: payload {} != observed {}",
            verified.manifest().source_commit,
            observed_head
        )));
    }

    crate::produce::require_same_source_commit(
        env!("SOLSTONE_DISTRIBUTION_SOURCE_COMMIT"),
        &verified.manifest().source_commit,
    )
    .map_err(|e| EvidenceError::new(e.to_string()))?;

    if verified.manifest().target != target {
        return Err(EvidenceError::new(format!(
            "target-mismatch: manifest {}",
            verified.manifest().target
        )));
    }

    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let workspace_ver = crate::produce::workspace_version(&repo_root.join("core/Cargo.toml"))
        .map_err(|e| EvidenceError::new(e.to_string()))?;

    if let Some(req) = requested_version
        && req != workspace_ver
    {
        return Err(EvidenceError::new(format!(
            "windows-evidence-version-mismatch: workspace {workspace_ver} != payload {req}"
        )));
    }

    let version = workspace_ver;

    let inv_path = repo_root.join("core/distribution/inventory.toml");
    let inventory = crate::inventory::load_inventory(&inv_path)
        .map_err(|e| EvidenceError::new(e.to_string()))?;

    let manifest_path = payload_root
        .join(solstone_core_installed_payload::windows_payload::WINDOWS_PAYLOAD_MANIFEST);
    let manifest_bytes = std::fs::read(&manifest_path)
        .map_err(|e| EvidenceError::new(format!("read manifest: {e}")))?;
    let payload_manifest_sha256 = crate::digest::sha256_hex(&manifest_bytes);

    let mut bundled_rows: BTreeMap<String, ComponentRow> = BTreeMap::new();
    let mut records: Vec<ProvenanceRecord> = Vec::new();

    for file in &verified.manifest().files {
        let dest = &file.path;

        let matched = inventory.entry.iter().find_map(|e| {
            if entry_targets(e).iter().any(|t| t == target)
                && entry_dest_matches(e, dest)
                && e.class() == Some(crate::inventory::DeliveryClass::Component)
            {
                crate::inventory::entry_component_id(e).map(|id| (id, e))
            } else {
                None
            }
        });

        let Some((id, entry)) = matched else {
            continue;
        };

        check_member_path(dest)?;

        // A pinned entry (the CED model) names its identity from its own pin,
        // as on POSIX; the Windows-built components keep their source tables.
        let (row_version, row_source, mut row_inputs) = match entry {
            crate::inventory::Entry::PinnedMembers { input, .. }
            | crate::inventory::Entry::PinnedNative { input, .. } => {
                pinned_identity(input, id, &repo_root)?
            }
            _ => bundled_identity(&repo_root, target, id)?,
        };
        // The verifier's CA bundle carries no receipt of its own; it is named
        // from its production pin, as `name_receipt_inputs` names it.
        if id == "nvattest" && dest.ends_with(".pem") {
            let pins = if target == "windows-aarch64" {
                crate::nvattest_windows_arm64::pins()
            } else {
                crate::nvattest_windows::production_pins()
            };
            row_inputs = vec![InputRef {
                name: "ca-bundle.pem".to_string(),
                sha256: pins.ca_bundle.sha256.to_string(),
            }];
        }

        let mut pre_signing_sha256 = None;
        let mut inner_path = None;
        let mut extracted_sha256 = None;
        let receipt_rel = match id {
            "ced-engine" => Some("share/provenance/ced/receipt.json"),
            "llama-server" | "vulkan-loader" => Some("share/provenance/llama/receipt.json"),
            "parakeet-server" => Some("share/provenance/parakeet/receipt.json"),
            "rfdetr-engine" => Some("share/provenance/rfdetr/receipt.json"),
            "onnxruntime" => Some("share/provenance/onnx/receipt.json"),
            // Windows ARM builds these from source under a controlled build;
            // the Intel package admits restic as a release archive instead.
            "openmp" if target == "windows-aarch64" => Some("share/provenance/openmp/receipt.json"),
            "restic" if target == "windows-aarch64" => Some("share/provenance/restic/receipt.json"),
            "nvattest" => {
                if dest.ends_with(".pem") {
                    None
                } else {
                    Some("share/provenance/nvattest/receipt.json")
                }
            }
            _ => None,
        };
        if let Some(rpath) = receipt_rel {
            let full_receipt = payload_root.join(rpath);
            if !full_receipt.exists() {
                return Err(EvidenceError::new(format!(
                    "unjoined-controlled-output: {id} {dest}"
                )));
            }
            let bytes = std::fs::read(&full_receipt)
                .map_err(|e| EvidenceError::new(format!("read {rpath}: {e}")))?;
            let receipt_sha = crate::digest::sha256_hex(&bytes);
            if row_inputs.is_empty() {
                row_inputs = vec![InputRef {
                    name: "receipt.json".to_string(),
                    sha256: receipt_sha,
                }];
            }
            let receipt = crate::controlled_build::decode_controlled_build_receipt(&bytes)
                .map_err(|e| EvidenceError::new(format!("decode {rpath}: {e}")))?;
            let member_str = match entry {
                crate::inventory::Entry::WindowsNative { member, .. } => member.as_str(),
                _ => {
                    return Err(EvidenceError::new(format!(
                        "unjoined-controlled-output: {id} {dest}"
                    )));
                }
            };
            let matches: Vec<_> = receipt
                .outputs
                .iter()
                .filter(|o| o.label == member_str)
                .collect();
            match matches.len() {
                0 => {
                    return Err(EvidenceError::new(format!(
                        "unjoined-controlled-output: {id} {dest}"
                    )));
                }
                1 => {
                    let out = matches[0];
                    if out.pre_signing_sha256.is_empty() {
                        return Err(EvidenceError::new(format!("absent-pre-sign: {id} {dest}")));
                    }
                    pre_signing_sha256 = Some(out.pre_signing_sha256.clone());
                }
                _ => {
                    return Err(EvidenceError::new(format!(
                        "ambiguous-controlled-output: {id} {dest}"
                    )));
                }
            }
        } else if id == "msvc-runtime" {
            let (pin_path, pin_sha256) = match_msvc_pin(entry, dest, target)?;
            inner_path = Some(pin_path.to_string());
            extracted_sha256 = Some(pin_sha256.to_string());
        }

        let input = if id == "screen-ocr" {
            screen_ocr_member_input(dest, &file.sha256, &row_inputs)
        } else {
            row_inputs
                .first()
                .cloned()
                .ok_or_else(|| EvidenceError::new(format!("unnamed-input: {target} {id} {dest}")))?
        };

        records.push(ProvenanceRecord {
            id: id.to_string(),
            path: dest.clone(),
            input,
            inner_path,
            alias: None,
            extracted_sha256,
            pre_signing_sha256,
            final_sha256: file.sha256.clone(),
        });

        upsert_bundled_row(
            &mut bundled_rows,
            id,
            row_version,
            row_source,
            row_inputs,
            MemberRef {
                path: dest.clone(),
                sha256: file.sha256.clone(),
            },
        );
    }

    let runtime_rows = render_runtime_rows(target, &[])?;
    for rt in &runtime_rows {
        if bundled_rows.contains_key(&rt.id) {
            return Err(EvidenceError::new(format!("mixed-delivery: {}", rt.id)));
        }
    }

    let mut all_components: Vec<ComponentRow> = bundled_rows.into_values().collect();
    for row in &mut all_components {
        row.members
            .sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.path, &b.path));
        row.inputs
            .sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.name, &b.name));
    }
    all_components.extend(runtime_rows);
    all_components.sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.id, &b.id));

    records.sort_by(|a, b| {
        let id_cmp = solstone_core_assets::cmp_utf16_code_units(&a.id, &b.id);
        if id_cmp.is_eq() {
            solstone_core_assets::cmp_utf16_code_units(&a.path, &b.path)
        } else {
            id_cmp
        }
    });

    let comp_file = ComponentFile {
        product: solstone_core_installed_payload::PRODUCT.to_string(),
        version: version.clone(),
        target: target.to_string(),
        components: all_components,
    };
    let prov_file = ProvenanceFile {
        product: solstone_core_installed_payload::PRODUCT.to_string(),
        version: version.clone(),
        target: target.to_string(),
        basis: "producer-attested".to_string(),
        manifests: ProvenanceManifests {
            installed_payload_sha256: None,
            release_manifest_sha256: None,
            payload_manifest_sha256: Some(payload_manifest_sha256),
        },
        records,
    };

    let comp_json = serde_json::to_string_pretty(&comp_file)
        .map_err(|e| EvidenceError::new(e.to_string()))?
        + "\n";
    if comp_json.len() >= 1_048_576 {
        return Err(EvidenceError::new(format!(
            "components-too-large: {}",
            comp_json.len()
        )));
    }
    let prov_json = serde_json::to_string_pretty(&prov_file)
        .map_err(|e| EvidenceError::new(e.to_string()))?
        + "\n";

    // Use the product build's signed receipt even when rendering evidence on another host.
    #[derive(Deserialize)]
    struct CargoInputs {
        source: crate::provenance::Provenance,
        target: String,
        build_inputs: Vec<crate::produce::build_inputs::PublicInput>,
    }
    let dest = inventory
        .entry
        .iter()
        .find_map(|entry| match entry {
            crate::inventory::Entry::WindowsBuildEvidence { targets, dest, .. }
                if targets.iter().any(|id| id == target) =>
            {
                Some(dest)
            }
            _ => None,
        })
        .ok_or_else(|| EvidenceError::new("missing Windows Cargo evidence entry"))?;
    let read_member = |member: &str, limit| -> Result<Vec<u8>, EvidenceError> {
        // The manifest uses '/'. Rebuild with native separators for JournalRoot.
        let path: std::path::PathBuf = verified
            .declared_path(member)
            .map_err(|e| EvidenceError::new(e.to_string()))?
            .components()
            .collect();
        let bytes = crate::produce::windows_build::read_bounded(&path, limit)
            .map_err(EvidenceError::new)?;
        if !verified
            .manifest()
            .files
            .iter()
            .any(|file| file.path == member && file.sha256 == crate::digest::sha256_hex(&bytes))
        {
            return Err(EvidenceError::new(
                "Windows payload evidence digest mismatch",
            ));
        }
        Ok(bytes)
    };
    let bytes = read_member(dest, 1024 * 1024)?;
    // Serde also accepts positional structs. Require named fields, then parse
    // the original bytes so duplicate fields still fail.
    let shape: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|_| EvidenceError::new("invalid Windows Cargo evidence"))?;
    if !shape["source"].is_object()
        || !shape["build_inputs"]
            .as_array()
            .is_some_and(|rows| rows.iter().all(|row| row["name"].is_string()))
    {
        return Err(EvidenceError::new(
            "invalid Windows Cargo build input objects",
        ));
    }
    let receipt: CargoInputs = serde_json::from_slice(&bytes)
        .map_err(|_| EvidenceError::new("invalid Windows Cargo build inputs"))?;
    if receipt.target != architecture.rust_triple()
        || receipt.source.commit != observed_head
        || receipt.source.lock_sha256 != verified.manifest().cargo_lock_sha256
    {
        return Err(EvidenceError::new(
            "Windows Cargo evidence does not match payload",
        ));
    }

    if !receipt.build_inputs.is_empty() {
        let exe = read_member(
            "bin/solstone-core.exe",
            crate::produce::windows_build::PE_LIMIT,
        )?;
        crate::produce::build_inputs::verify_executable(&receipt.build_inputs, Some(&exe))
            .map_err(EvidenceError::new)?;
    }

    let parent = out_dir.parent().unwrap_or(Path::new("."));
    let partial = parent.join(format!(
        "{}.partial",
        out_dir.file_name().unwrap_or_default().to_string_lossy()
    ));
    if partial.exists() {
        let _ = std::fs::remove_dir_all(&partial);
    }
    std::fs::create_dir_all(&partial).map_err(|e| EvidenceError::new(e.to_string()))?;
    crate::produce::build_inputs::write_evidence(&partial, &version, target, &receipt.build_inputs)
        .map_err(EvidenceError::new)?;
    std::fs::write(
        partial.join(components_file_name(&version, target)),
        &comp_json,
    )
    .map_err(|e| EvidenceError::new(e.to_string()))?;
    std::fs::write(
        partial.join(provenance_file_name(&version, target)),
        &prov_json,
    )
    .map_err(|e| EvidenceError::new(e.to_string()))?;

    if out_dir.exists() {
        let _ = std::fs::remove_dir_all(out_dir);
    }
    std::fs::rename(&partial, out_dir).map_err(|e| {
        let _ = std::fs::remove_dir_all(&partial);
        EvidenceError::new(format!(
            "evidence-install-failed: {}: {e}",
            out_dir.display()
        ))
    })?;

    Ok(())
}

fn match_msvc_pin(
    entry: &crate::inventory::Entry,
    dest: &str,
    target: &str,
) -> Result<(&'static str, &'static str), EvidenceError> {
    let member_str = match entry {
        crate::inventory::Entry::WindowsNative { member, .. } => member.as_str(),
        _ => {
            return Err(EvidenceError::new(format!("undeclared msvc copy: {dest}")));
        }
    };
    match_msvc_member_pin(member_str, dest, target)
}

fn msvc_archive_pin(target: &str) -> &'static crate::produce::windows_archives::ArchivePin {
    if target == "windows-aarch64" {
        &crate::produce::windows_archives::MSVC_ARM64
    } else {
        &crate::produce::windows_archives::MSVC
    }
}

fn match_msvc_member_pin(
    member_str: &str,
    dest: &str,
    target: &str,
) -> Result<(&'static str, &'static str), EvidenceError> {
    let matched_pin = msvc_archive_pin(target)
        .members
        .iter()
        .find(|m| m.label == member_str);
    let Some(pin) = matched_pin else {
        return Err(EvidenceError::new(format!("undeclared msvc copy: {dest}")));
    };
    Ok((pin.path, pin.sha256))
}

pub fn install_evidence_directory(
    work: &Path,
    dest: &Path,
    basename: &str,
    fail_install: bool,
) -> Result<PathBuf, EvidenceError> {
    let partial = work.join("component-evidence.partial");
    let dir_name = evidence_directory_name(basename);
    let sibling = dest.parent().unwrap_or(Path::new(".")).join(&dir_name);

    if fail_install {
        if partial.exists() {
            let _ = std::fs::remove_dir_all(&partial);
        }
        if sibling.exists() {
            let _ = std::fs::remove_dir_all(&sibling);
        }
        return Err(EvidenceError::new(format!(
            "evidence-install-failed: {}: injected",
            sibling.display()
        )));
    }

    if sibling.exists() {
        let displaced = work.join("evidence.displaced");
        if displaced.exists() {
            let _ = std::fs::remove_dir_all(&displaced);
        }
        std::fs::rename(&sibling, &displaced).map_err(|e| {
            EvidenceError::new(format!(
                "evidence-install-failed: {}: {e}",
                sibling.display()
            ))
        })?;
    }

    if let Err(e) = std::fs::rename(&partial, &sibling) {
        if partial.exists() {
            let _ = std::fs::remove_dir_all(&partial);
        }
        return Err(EvidenceError::new(format!(
            "evidence-install-failed: {}: {e}",
            sibling.display()
        )));
    }

    Ok(sibling)
}

fn entry_dest_str(entry: &crate::inventory::Entry) -> String {
    match entry {
        crate::inventory::Entry::ModelAsset { dest, .. } => dest.clone(),
        crate::inventory::Entry::OnnxRuntime { dest_dir, .. } => dest_dir.clone(),
        crate::inventory::Entry::ScreenOcr { dest_dir, .. } => dest_dir.clone(),
        crate::inventory::Entry::Pdfium { dest_dir, .. } => dest_dir.clone(),
        crate::inventory::Entry::WindowsNative { dest, .. } => dest.clone(),
        crate::inventory::Entry::Bin { dest, .. } => dest.clone(),
        crate::inventory::Entry::Launcher { dest, .. } => dest.clone(),
        crate::inventory::Entry::Copy { dest, .. } => dest.clone(),
        crate::inventory::Entry::PinnedNative { dest, .. } => dest.clone(),
        crate::inventory::Entry::PinnedMembers { staged, .. } => {
            staged.first().map(|s| s.dest.clone()).unwrap_or_default()
        }
        crate::inventory::Entry::LicenceTree { source, .. } => source.clone(),
        crate::inventory::Entry::WindowsBuildEvidence { dest, .. } => dest.clone(),
    }
}

fn entry_dest_matches(entry: &crate::inventory::Entry, path: &str) -> bool {
    match entry {
        crate::inventory::Entry::ModelAsset { dest, .. } => dest == path,
        crate::inventory::Entry::OnnxRuntime {
            dest_dir,
            identities,
            ..
        } => identities.iter().any(|id| {
            id.name
                .as_ref()
                .is_some_and(|name| format!("{dest_dir}/{name}") == path)
                || id.aliases.iter().any(|a| format!("{dest_dir}/{a}") == path)
        }),
        crate::inventory::Entry::Pdfium { dest_dir, .. } => path.starts_with(dest_dir),
        crate::inventory::Entry::ScreenOcr { dest_dir, .. } => {
            path.starts_with(dest_dir)
                || solstone_core_installed_payload::screen_ocr_layout(
                    solstone_core_installed_payload::TARGET_WINDOWS_X86_64,
                )
                .map(|layout| {
                    path == layout.runtime_library
                        || layout.runtime_dependency.is_some_and(|dep| path == dep)
                })
                .unwrap_or(false)
        }
        crate::inventory::Entry::WindowsNative { dest, .. } => dest == path,
        crate::inventory::Entry::Bin { dest, .. } => dest == path,
        crate::inventory::Entry::Launcher { dest, .. } => dest == path,
        crate::inventory::Entry::Copy { dest, .. } => {
            dest == path
                || (dest == "bin/mlx-helper"
                    && path == "bin/mlx-swift_Cmlx.bundle/Contents/_CodeSignature/CodeResources")
        }
        crate::inventory::Entry::PinnedNative { dest, .. } => dest == path,
        crate::inventory::Entry::PinnedMembers { staged, .. } => {
            staged.iter().any(|s| s.dest == path)
        }
        crate::inventory::Entry::LicenceTree { .. } => false,
        crate::inventory::Entry::WindowsBuildEvidence { dest, .. } => dest == path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_inventory() -> crate::inventory::Inventory {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let inv_path = repo_root.join("core/distribution/inventory.toml");
        let mut inv = crate::inventory::load_inventory(&inv_path).expect("load test inventory");
        inv.entry
            .retain(|e| e.class() != Some(crate::inventory::DeliveryClass::Component));
        inv
    }

    #[test]
    fn cuda_source_revision_follows_the_requested_release() {
        let root = tempfile::tempdir().unwrap();
        let pins = root
            .path()
            .join("core/crates/solstone-core-local/src/install/pins.rs");
        std::fs::create_dir_all(pins.parent().unwrap()).unwrap();
        std::fs::write(
            &pins,
            r#"pub const CUDA_RELEASE_REVISIONS: &[(&str, &str)] = &[
            ("b11669", "620d2225cc436ab0b001e3200e590e3b286ef9ab"),
            ("b11429", "d81235049384534c167caea52b85a694f6103d14"),
        ];"#,
        )
        .unwrap();
        assert_eq!(
            read_llama_cpp_revision(root.path(), "b11429").unwrap(),
            "d81235049384534c167caea52b85a694f6103d14"
        );
        assert_eq!(
            read_llama_cpp_revision(root.path(), "b11669").unwrap(),
            "620d2225cc436ab0b001e3200e590e3b286ef9ab"
        );
        assert!(read_llama_cpp_revision(root.path(), "unknown").is_err());
    }

    #[test]
    fn render_runtime_rows_posix_properties() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");

        for target in ["linux-x86_64", "linux-aarch64", "macos-arm64"] {
            let rows1 = render_runtime_rows(target, &[]).unwrap();
            let rows2 = render_runtime_rows(target, &[]).unwrap();

            // Byte-identical serialized ComponentFile
            let comp_file1 = ComponentFile {
                product: solstone_core_installed_payload::PRODUCT.to_string(),
                version: "2.0.37".to_string(),
                target: target.to_string(),
                components: rows1.clone(),
            };
            let json1 = serde_json::to_string_pretty(&comp_file1).unwrap() + "\n";
            let comp_file2 = ComponentFile {
                product: solstone_core_installed_payload::PRODUCT.to_string(),
                version: "2.0.37".to_string(),
                target: target.to_string(),
                components: rows2.clone(),
            };
            let json2 = serde_json::to_string_pretty(&comp_file2).unwrap() + "\n";
            assert_eq!(json1, json2, "mismatch for {target}");
            assert!(json1.len() < 1_048_576, "exceeds 1 MiB for {target}");

            // Properties
            assert!(!rows1.iter().any(|r| r.id == "llama-server-vulkan"));
            let cat = solstone_core_assets::catalog();
            for r in &rows1 {
                if r.id == "llama-server-cuda" {
                    assert_eq!(
                        r.source,
                        read_llama_cpp_revision(&repo_root, &r.version).unwrap()
                    );
                    assert!(!r.source.contains("updates.solstone.app"));
                }
                if r.id != "nvattest" {
                    for inp in &r.inputs {
                        if let Some(art) = cat.iter().find(|a| {
                            a.filename == inp.name
                                && solstone_core_assets::unit_id(a.unit) == Some(r.id.as_str())
                        }) {
                            assert_eq!(
                                r.version, art.version,
                                "version check for {} in {target}",
                                r.id
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn residual_override_rejection() {
        set_residual_override(
            "linux-x86_64",
            "llama-server-cuda",
            "source",
            "https://updates.solstone.app/nope",
        );
        let res = render_runtime_rows("linux-x86_64", &[]);
        clear_residual_overrides();
        let err = res.unwrap_err();
        assert!(err.message.starts_with("residual-disagrees:"));
    }

    #[test]
    fn injected_fetch_unit_version_mismatch() {
        let extra = vec![
            InjectedFetch {
                unit: "ced-model".to_string(),
                version: "v1.0".to_string(),
                origin_key: "k1".to_string(),
                sha256: "0".repeat(64),
                filename: "f1".to_string(),
                source: "s1".to_string(),
            },
            InjectedFetch {
                unit: "ced-model".to_string(),
                version: "v2.0".to_string(),
                origin_key: "k2".to_string(),
                sha256: "0".repeat(64),
                filename: "f2".to_string(),
                source: "s1".to_string(),
            },
        ];
        let res = render_runtime_rows("linux-x86_64", &extra);
        let err = res.unwrap_err();
        assert_eq!(err.message, "unit-version-mismatch: ced-model");
    }

    #[test]
    fn name_receipt_inputs_posix_and_windows() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let inv_path = repo_root.join("core/distribution/inventory.toml");
        let inv = crate::inventory::load_inventory(&inv_path).unwrap();

        for target in ["linux-x86_64", "linux-aarch64", "macos-arm64"] {
            let inputs = name_receipt_inputs(&inv, target).unwrap();
            assert!(!inputs.is_empty());
            for inp in &inputs {
                assert_eq!(inp.sha256.len(), 64);
                assert!(inp.sha256.chars().all(|c| c.is_ascii_hexdigit()));
            }
            for entry in &inv.entry {
                if entry_targets(entry).iter().any(|t| t == target)
                    && entry.class() == Some(crate::inventory::DeliveryClass::Component)
                    && let Some(id) = crate::inventory::entry_component_id(entry)
                {
                    assert!(
                        inputs.iter().any(|i| i.id == id),
                        "missing component {id} for target {target}"
                    );
                }
            }
        }

        let win_res = name_receipt_inputs(&inv, "windows-x86_64");
        let err = win_res.unwrap_err();
        assert!(err.message.starts_with("unnamed-input: windows-x86_64"));
    }

    #[test]
    fn every_posix_bundled_component_has_an_identity() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let inv =
            crate::inventory::load_inventory(&repo_root.join("core/distribution/inventory.toml"))
                .unwrap();
        for target in ["linux-x86_64", "linux-aarch64", "macos-arm64"] {
            for entry in &inv.entry {
                if !entry_targets(entry).iter().any(|t| t == target)
                    || entry.class() != Some(crate::inventory::DeliveryClass::Component)
                    || matches!(
                        entry,
                        crate::inventory::Entry::PinnedMembers { .. }
                            | crate::inventory::Entry::PinnedNative { .. }
                    )
                {
                    continue;
                }
                let Some(id) = crate::inventory::entry_component_id(entry) else {
                    continue;
                };
                if let Err(err) = bundled_identity(&repo_root, target, id) {
                    panic!("no identity for {id} on {target}: {}", err.message);
                }
            }
        }
    }

    #[test]
    fn every_posix_pinned_component_has_an_identity_off_the_owner_origin() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let inv =
            crate::inventory::load_inventory(&repo_root.join("core/distribution/inventory.toml"))
                .unwrap();
        let mut named = 0;
        for target in ["linux-x86_64", "linux-aarch64", "macos-arm64"] {
            for entry in &inv.entry {
                let input = match entry {
                    crate::inventory::Entry::PinnedMembers { input, .. }
                    | crate::inventory::Entry::PinnedNative { input, .. } => input,
                    _ => continue,
                };
                if !entry_targets(entry).iter().any(|t| t == target)
                    || entry.class() != Some(crate::inventory::DeliveryClass::Component)
                {
                    continue;
                }
                let Some(id) = crate::inventory::entry_component_id(entry) else {
                    continue;
                };
                match pinned_identity(input, id, &repo_root) {
                    Ok((_, source, _)) => assert!(
                        !source.contains("updates.solstone.app"),
                        "{id} on {target} names the owner origin: {source}"
                    ),
                    Err(err) => panic!("no identity for {id} on {target}: {}", err.message),
                }
                named += 1;
            }
        }
        assert!(named > 0);
    }

    #[test]
    fn restic_erase_names_the_restic_release_and_its_patch() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let patch =
            std::fs::read(repo_root.join("core/distribution/restic-erase/erase-paths.patch"))
                .unwrap();
        let want = format!(
            "https://github.com/restic/restic/releases/download/v0.19.0/restic-0.19.0.tar.gz\
             +core/distribution/restic-erase/erase-paths.patch@sha256:{}",
            crate::digest::sha256_hex(&patch)
        );
        let rows: Vec<_> = solstone_core_assets::catalog()
            .iter()
            .filter(|a| a.unit == "restic-erase")
            .collect();
        assert_eq!(rows.len(), 3);
        for artifact in rows {
            assert!(artifact.upstream_url.contains("updates.solstone.app"));
            assert_eq!(
                catalog_source(artifact, "restic-erase", &repo_root).unwrap(),
                want
            );
            // Any other id on the owner origin is still refused.
            let err = catalog_source(artifact, "restic", &repo_root).unwrap_err();
            assert_eq!(err.message, "owner-origin-source: restic");
        }
    }

    #[test]
    fn restic_erase_refuses_a_source_tarball_other_than_the_pinned_release() {
        let scratch = tempfile::tempdir().unwrap();
        let dir = scratch.path().join("core/distribution/restic-erase");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("erase-paths.patch"), b"patch").unwrap();
        std::fs::write(
            dir.join("build.py"),
            format!("SOURCE_SHA256 = \"{}\"\n", "0".repeat(64)),
        )
        .unwrap();
        let err = restic_erase_source(scratch.path()).unwrap_err();
        assert_eq!(
            err.message,
            format!(
                "restic-erase source tarball {} is not the pinned restic release",
                "0".repeat(64)
            )
        );
        std::fs::write(dir.join("build.py"), b"VERSION = \"0.19.0-sol3\"\n").unwrap();
        assert!(
            restic_erase_source(scratch.path())
                .unwrap_err()
                .message
                .starts_with("no SOURCE_SHA256")
        );
    }

    #[test]
    fn screen_ocr_identity_names_the_recipe_and_its_pinned_inputs() {
        let recipe_bytes: &[u8] = include_bytes!("../../../screen-ocr-helper/recipe.toml");
        let recipe = crate::screen_ocr::Recipe::load(recipe_bytes).unwrap();
        for target in [
            "linux-x86_64",
            "linux-aarch64",
            "macos-arm64",
            "windows-x86_64",
            "windows-aarch64",
        ] {
            let (ver, src, inputs) =
                bundled_identity(Path::new("."), target, "screen-ocr").unwrap();
            assert_eq!(src, crate::screen_ocr::RECIPE);
            assert_eq!(
                ver,
                format!(
                    "onnxruntime-{}-recipe-{}",
                    recipe.runtime.version,
                    &crate::digest::sha256_hex(recipe_bytes)[..12]
                )
            );
            let runtime = recipe.runtime_archive(target).unwrap();
            let names: Vec<_> = inputs
                .iter()
                .map(|i| (i.name.as_str(), i.sha256.as_str()))
                .collect();
            assert_eq!(
                names,
                vec![
                    (runtime.filename.as_str(), runtime.sha256.as_str()),
                    ("detector.onnx", recipe.models.detector.sha256.as_str()),
                    ("recognizer.onnx", recipe.models.recognizer.sha256.as_str()),
                    (
                        "inference.yml",
                        recipe.models.dictionary.source_sha256.as_str()
                    ),
                    (
                        "script_classifier.onnx",
                        recipe.models.script_classifier.sha256.as_str()
                    ),
                ]
            );
            for (member, expected) in [
                (
                    "runtime/libonnxruntime.1.31.0.dylib",
                    runtime.filename.as_str(),
                ),
                ("runtime\\onnxruntime.dll", runtime.filename.as_str()),
                ("runtime/LICENSE", runtime.filename.as_str()),
                ("runtime/ThirdPartyNotices.txt", runtime.filename.as_str()),
                ("models/detector.onnx", "detector.onnx"),
                ("models/recognizer.onnx", "recognizer.onnx"),
                ("models/dictionary.txt", "inference.yml"),
                ("models/script_classifier.onnx", "script_classifier.onnx"),
            ] {
                let path = format!("{}/{member}", crate::screen_ocr::BUNDLE_DEST);
                let input = screen_ocr_member_input(&path, &"0".repeat(64), &inputs);
                assert_eq!(input.name, expected, "{target} {member}");
                assert_ne!(input.sha256, "0".repeat(64), "{target} {member}");
            }
            for member in ["recipe.toml", "licenses/NOTICE", "provenance/bundle.json"] {
                let path = format!("{}/{member}", crate::screen_ocr::BUNDLE_DEST);
                let input = screen_ocr_member_input(&path, &"a".repeat(64), &inputs);
                assert_eq!(input.sha256, "a".repeat(64), "{target} {member}");
                assert_eq!(
                    input.name,
                    Path::new(member).file_name().unwrap().to_str().unwrap()
                );
            }
            for dest in [
                "lib/solstone-native/solstone-screen-ocr-onnxruntime.dll",
                "lib/solstone-native/onnxruntime_providers_shared.dll",
            ] {
                let input = screen_ocr_member_input(dest, &"0".repeat(64), &inputs);
                assert_eq!(input.name, runtime.filename.as_str(), "{target} {dest}");
                assert_ne!(input.sha256, "0".repeat(64), "{target} {dest}");
            }
        }
        let err = bundled_identity(Path::new("."), "plan9-mips", "screen-ocr").unwrap_err();
        assert!(
            err.message
                .starts_with("unnamed-input: plan9-mips screen-ocr")
        );
    }

    #[test]
    fn utf16_sorting_order() {
        let row1 = ComponentRow {
            id: "\u{10000}".to_string(),
            version: "1.0".to_string(),
            delivery: DeliveryKind::Bundled,
            source: "src1".to_string(),
            inputs: Vec::new(),
            members: Vec::new(),
        };
        let row2 = ComponentRow {
            id: "\u{E000}".to_string(),
            version: "1.0".to_string(),
            delivery: DeliveryKind::Bundled,
            source: "src2".to_string(),
            inputs: Vec::new(),
            members: Vec::new(),
        };
        let mut rows = vec![row2, row1];
        rows.sort_by(|a, b| solstone_core_assets::cmp_utf16_code_units(&a.id, &b.id));
        assert_eq!(rows[0].id, "\u{10000}");
        assert_eq!(rows[1].id, "\u{E000}");

        let file = ComponentFile {
            product: "solstone-journal".to_string(),
            version: "1.0".to_string(),
            target: "test".to_string(),
            components: rows,
        };
        let json = serde_json::to_string(&file).unwrap();
        let idx1 = json.find("\u{10000}").unwrap();
        let idx2 = json.find("\u{E000}").unwrap();
        assert!(idx1 < idx2);
    }

    #[test]
    fn promote_linux_aarch64_evidence_lifecycle() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let version = env!("CARGO_PKG_VERSION");
        let basename = format!("solstone-journal-{version}-linux-aarch64");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-distribution-evidence-root-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![("bin/solstone-core".into(), b"core".to_vec(), 0o755)],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: "linux-aarch64".into(),
            deb_arch: "arm64".into(),
            rpm_arch: "aarch64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: test_inventory(),
            archives: Vec::new(),
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };
        promote(&req).expect("promote linux-aarch64");

        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        assert!(evidence_dir.exists(), "evidence directory exists");
        assert!(
            !dest.join(evidence_directory_name(&basename)).exists(),
            "evidence directory is not inside dest"
        );

        let name = format!("solstone-journal-{version}-linux-aarch64.build-inputs.json");
        assert!(!dest.join(&name).exists());
        let sidecar: serde_json::Value =
            serde_json::from_slice(&std::fs::read(evidence_dir.join(name)).unwrap()).unwrap();
        assert_eq!(
            sidecar,
            serde_json::json!({"product":"solstone-journal","version":version,"target":"linux-aarch64","build_inputs":[]})
        );
        let comp_name = components_file_name(version, "linux-aarch64");
        let comp_content =
            fs::read_to_string(evidence_dir.join(comp_name)).expect("read components");
        let comp_file: ComponentFile =
            serde_json::from_str(&comp_content).expect("parse components");

        let mut downloaded_input_names: BTreeSet<String> = BTreeSet::new();
        for comp in &comp_file.components {
            if comp.delivery == DeliveryKind::RuntimeDownloaded {
                for inp in &comp.inputs {
                    downloaded_input_names.insert(inp.name.clone());
                    assert!(
                        !inp.name.contains("x64") && !inp.name.contains("amd64"),
                        "input {} contains x64 or amd64",
                        inp.name
                    );
                }
            }
        }

        let fetch_set = solstone_core_assets::runtime_fetch_set("linux-aarch64").unwrap();
        let mut expected_filenames = BTreeSet::new();
        for f in &fetch_set {
            let cat = solstone_core_assets::catalog();
            if let Some(a) = cat.iter().find(|a| a.origin_key == f.origin_key()) {
                expected_filenames.insert(a.filename.to_string());
            } else if f.unit() == "nvattest" {
                let fname = f.origin_key().rsplit('/').next().unwrap().to_string();
                expected_filenames.insert(fname);
            }
        }
        assert_eq!(downloaded_input_names, expected_filenames);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn promote_fail_after_checkpoints_leave_dest_marker_without_evidence() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let version = env!("CARGO_PKG_VERSION");
        let basename = format!("solstone-journal-{version}-linux-aarch64");

        for stage in ["checksums", "manifest", "revalidate", "rename"] {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos();
            let root = PathBuf::from(format!(
                "/var/tmp/solstone-distribution-fail-after-root-{}-{nanos}",
                std::process::id()
            ));
            let dest = root.join("dest");
            let work = root.join("work");
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&dest).unwrap();
            let marker = dest.join("marker");
            fs::write(&marker, b"marker").unwrap();

            let req = PromoteRequest {
                dest: dest.clone(),
                work: work.clone(),
                tree: vec![("bin/solstone-core".into(), b"core".to_vec(), 0o755)],
                version: version.to_owned(),
                basename: basename.clone(),
                os: "linux".into(),
                arch: "linux-aarch64".into(),
                deb_arch: "arm64".into(),
                rpm_arch: "aarch64".into(),
                dirty: false,
                observed: Provenance {
                    commit: "aaa".into(),
                    lock_sha256: "bbb".into(),
                },
                expected: Provenance {
                    commit: "aaa".into(),
                    lock_sha256: "bbb".into(),
                },
                fail_after: Some(stage.to_string()),
                apple: None,
                inventory: test_inventory(),
                archives: Vec::new(),
                build_inputs: Vec::new(),
                fail_evidence_install: false,
                stage_mutator: None,
            };
            assert!(
                promote(&req).is_err(),
                "expected error for fail_after {stage}"
            );
            assert!(
                marker.exists(),
                "marker still exists in dest for stage {stage}"
            );
            let evidence_dir = dest
                .parent()
                .unwrap()
                .join(evidence_directory_name(&basename));
            assert!(
                !evidence_dir.exists(),
                "evidence directory does not exist for stage {stage}"
            );

            let _ = fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn promote_fail_evidence_install_retains_dest_release_set_without_evidence() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let version = env!("CARGO_PKG_VERSION");
        let basename = format!("solstone-journal-{version}-linux-aarch64");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-distribution-fail-ev-root-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![("bin/solstone-core".into(), b"core".to_vec(), 0o755)],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: "linux-aarch64".into(),
            deb_arch: "arm64".into(),
            rpm_arch: "aarch64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: test_inventory(),
            archives: Vec::new(),
            build_inputs: Vec::new(),
            fail_evidence_install: true,
            stage_mutator: None,
        };
        let err = promote(&req).unwrap_err();
        assert!(err.message.contains("evidence-install-failed:"));
        assert!(dest.join(format!("{basename}.tar.gz")).exists());
        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        assert!(!evidence_dir.exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mixed_delivery_refuses_when_bundled_and_runtime_collide() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let version = env!("CARGO_PKG_VERSION");
        let basename = format!("solstone-journal-{version}-linux-x86_64");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-distribution-mixed-root-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        // restic and rclone ship in the package, so they are not in the runtime
        // fetch set. parakeet-model still is, and a bundled copy of it collides.
        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::WindowsNative {
            class: Some(crate::inventory::DeliveryClass::Component),
            component: crate::inventory::WindowsNativeComponent::Parakeet,
            member: "models/tdt-0.6b-v3-q8_0.gguf".to_string(),
            dest: "lib/solstone_journal_models/assets/parakeet/tdt-0.6b-v3-q8_0.gguf".to_string(),
            mode: 0o644,
            targets: vec!["linux-x86_64".to_string()],
        });

        set_bundled_identity_override(
            "linux-x86_64",
            "parakeet-model",
            "bf0af9f425fa01809cadec671b3cb672709d13e9",
            "https://huggingface.co/mudler/parakeet-cpp-gguf",
            vec![InputRef {
                name: "tdt-0.6b-v3-q8_0.gguf".to_string(),
                sha256: crate::digest::sha256_hex(b"parakeet-model"),
            }],
        );

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (
                    "lib/solstone_journal_models/assets/parakeet/tdt-0.6b-v3-q8_0.gguf".into(),
                    b"parakeet-model".to_vec(),
                    0o644,
                ),
            ],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: "linux-x86_64".into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: Vec::new(),
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        let err = res.unwrap_err();
        assert!(
            err.message.contains("mixed-delivery: parakeet-model"),
            "expected mixed-delivery: parakeet-model, got {}",
            err.message
        );

        let _ = fs::remove_dir_all(&root);
    }

    fn make_tar_gz(entries: &[(&str, &[u8], tar::EntryType, Option<&str>)]) -> Vec<u8> {
        use std::io::Write;
        let mut builder = tar::Builder::new(Vec::new());
        for (path, data, entry_type, link_target) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(*entry_type);
            header.set_mode(0o644);
            if let Some(target) = link_target {
                header.set_size(0);
                header.set_link_name(target).unwrap();
            } else {
                header.set_size(data.len() as u64);
            }
            header.set_cksum();
            builder.append_data(&mut header, *path, *data).unwrap();
        }
        let tar_bytes = builder.into_inner().unwrap();
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&tar_bytes).unwrap();
        encoder.finish().unwrap()
    }

    fn mutate_macos_macho(stage: &Path) {
        let p = stage.join("lib/solstone_journal_models/libfixture_model.dylib");
        let diff_macho = crate::macho::fixture(&crate::macho::FixtureSpec {
            filetype: crate::macho::MH_DYLIB,
            install_name: Some("@rpath/libmutated.dylib"),
            ..crate::macho::FixtureSpec::default()
        });
        fs::write(&p, diff_macho).unwrap();
    }

    fn mutate_linux_payload(stage: &Path) {
        let p = stage.join("lib/solstone_journal_models/assets/payload.bin");
        let mut b = fs::read(&p).unwrap();
        b[0] ^= 0xff;
        fs::write(&p, b).unwrap();
    }

    #[test]
    fn unsigned_linux_extract_reextracts_member_digest() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let payload_bytes = b"sample unsigned payload binary content";
        let payload_sha = crate::digest::sha256_hex(payload_bytes);
        let archive_name = "firered_vad_member.tar.gz";
        let archive_bytes =
            make_tar_gz(&[("payload.bin", payload_bytes, tar::EntryType::Regular, None)]);

        let version = env!("CARGO_PKG_VERSION");
        let target = "linux-x86_64";
        let basename = format!("solstone-journal-{version}-{target}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-unsigned-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        let member_dest = "lib/solstone_journal_models/assets/payload.bin";

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::ModelAsset {
            class: Some(crate::inventory::DeliveryClass::Component),
            source: format!("assets/{archive_name}"),
            dest: member_dest.to_string(),
            mode: 0o644,
            digest_const: "UNUSED".to_string(),
            digest_source: "unused".to_string(),
            targets: vec![target.to_string()],
            archive_slot: None,
        });

        set_bundled_identity_override(
            target,
            "firered-vad-model",
            "1.0.0",
            "https://example.com/model",
            vec![InputRef {
                name: archive_name.to_string(),
                sha256: crate::digest::sha256_hex(&archive_bytes),
            }],
        );

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (member_dest.into(), payload_bytes.to_vec(), 0o644),
            ],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: target.into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![(archive_name.to_string(), archive_bytes)],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        res.expect("promote unsigned extract");

        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        let prov_file: ProvenanceFile = serde_json::from_str(
            &fs::read_to_string(evidence_dir.join(provenance_file_name(version, target))).unwrap(),
        )
        .unwrap();

        let rec = prov_file
            .records
            .iter()
            .find(|r| r.path == member_dest)
            .expect("record");
        assert_eq!(rec.final_sha256, payload_sha);
        assert_eq!(rec.extracted_sha256, Some(payload_sha));
        assert!(rec.inner_path.is_none());
        assert!(rec.alias.is_none());

        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
        let _ = fs::remove_dir_all(&evidence_dir);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn verbatim_linux_file_has_no_extracted_digest() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let vad_bytes = b"vad-bytes";
        let vad_sha = crate::digest::sha256_hex(vad_bytes);
        let file_name = "firered_vad.onnx";
        let member_dest = format!("lib/solstone_journal_models/assets/{file_name}");

        let version = env!("CARGO_PKG_VERSION");
        let target = "linux-x86_64";
        let basename = format!("solstone-journal-{version}-{target}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-verbatim-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::ModelAsset {
            class: Some(crate::inventory::DeliveryClass::Component),
            source: format!("assets/{file_name}"),
            dest: member_dest.clone(),
            mode: 0o644,
            digest_const: "UNUSED".to_string(),
            digest_source: "unused".to_string(),
            targets: vec![target.to_string()],
            archive_slot: None,
        });

        set_bundled_identity_override(
            target,
            "firered-vad-model",
            "1.0.0",
            "https://example.com/model",
            vec![InputRef {
                name: file_name.to_string(),
                sha256: vad_sha.clone(),
            }],
        );

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (member_dest.clone(), vad_bytes.to_vec(), 0o644),
            ],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: target.into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: Vec::new(),
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        res.expect("promote verbatim");

        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        let prov_file: ProvenanceFile = serde_json::from_str(
            &fs::read_to_string(evidence_dir.join(provenance_file_name(version, target))).unwrap(),
        )
        .unwrap();

        let rec = prov_file
            .records
            .iter()
            .find(|r| r.path == member_dest)
            .expect("record");
        assert_eq!(rec.final_sha256, vad_sha);
        assert!(rec.extracted_sha256.is_none());

        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
        let _ = fs::remove_dir_all(&evidence_dir);
        let _ = fs::remove_dir_all(&root);
    }

    /// A pinned single-file input (a model, a bz2) answers to the empty member
    /// name, as does every other single-file input in the release. Its row is
    /// named from its own catalog pin and its member is read from its own input
    /// only, never from the first single-file input that happens to match.
    #[test]
    fn pinned_single_file_member_reads_its_own_input_and_names_its_catalog_pin() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let model = fs::read(repo.join("core/models/assets/ced/ced-tiny-q8_0.gguf")).unwrap();
        let model_sha = crate::digest::sha256_hex(&model);
        let row = solstone_core_assets::catalog()
            .iter()
            .find(|a| a.unit == "ced-model" && a.filename == "ced-tiny-q8_0.gguf")
            .expect("catalog row");
        assert_eq!(row.sha256, model_sha);
        let member_dest = "lib/solstone-ced/ced-tiny-q8_0.gguf".to_string();
        let version = env!("CARGO_PKG_VERSION");
        let target = "linux-x86_64";
        let basename = format!("solstone-journal-{version}-{target}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-pinned-single-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::PinnedMembers {
            class: Some(crate::inventory::DeliveryClass::Component),
            component: Some("ced-model".to_string()),
            input: crate::inventory::PinnedInput::CatalogCommitted {
                unit: "ced-model".into(),
                filename: "ced-tiny-q8_0.gguf".into(),
                path: "core/models/assets/ced/ced-tiny-q8_0.gguf".into(),
            },
            staged: vec![crate::inventory::StagedMember {
                relpath: String::new(),
                dest: member_dest.clone(),
                mode: 0o644,
                extracted_sha256: model_sha.clone(),
                identity: None,
            }],
            ignored: Vec::new(),
            targets: vec![target.to_string()],
        });

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (member_dest.clone(), model.clone(), 0o644),
            ],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: target.into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![
                ("decoy-model.gguf".to_string(), b"not this input".to_vec()),
                ("ced-tiny-q8_0.gguf".to_string(), model.clone()),
            ],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        let read = |name: String| fs::read_to_string(evidence_dir.join(name));
        let outcome = res.map(|_| {
            (
                read(components_file_name(version, target)).unwrap(),
                read(provenance_file_name(version, target)).unwrap(),
            )
        });
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&evidence_dir);
        let (components, provenance) = outcome.expect("promote pinned single-file member");

        let components: serde_json::Value = serde_json::from_str(&components).unwrap();
        let ced = components["components"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == "ced-model")
            .expect("ced-model row");
        assert_eq!(ced["version"], row.version);
        assert_eq!(ced["inputs"][0]["name"], "ced-tiny-q8_0.gguf");
        assert_eq!(ced["inputs"][0]["sha256"], model_sha.as_str());
        let provenance: ProvenanceFile = serde_json::from_str(&provenance).unwrap();
        let rec = provenance
            .records
            .iter()
            .find(|r| r.path == member_dest)
            .expect("record");
        assert_eq!(rec.input.name, "ced-tiny-q8_0.gguf");
        assert_eq!(rec.final_sha256, model_sha);
    }

    #[test]
    fn archive_symlink_records_alias_and_inner_path() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let nvat_bytes = b"libnvat.so regular binary bytes";
        let nvat_sha = crate::digest::sha256_hex(nvat_bytes);
        let archive_name = "firered_vad_alias.tar.gz";
        let archive_bytes = make_tar_gz(&[
            (
                "lib/libnvat.so.1.2.2",
                nvat_bytes,
                tar::EntryType::Regular,
                None,
            ),
            (
                "lib/libnvat.so.1",
                &[],
                tar::EntryType::Symlink,
                Some("libnvat.so.1.2.2"),
            ),
        ]);

        let version = env!("CARGO_PKG_VERSION");
        let target = "linux-x86_64";
        let basename = format!("solstone-journal-{version}-{target}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-alias-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        let member_dest = "lib/libnvat.so.1";

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::ModelAsset {
            class: Some(crate::inventory::DeliveryClass::Component),
            source: format!("assets/{archive_name}"),
            dest: member_dest.to_string(),
            mode: 0o755,
            digest_const: "UNUSED".to_string(),
            digest_source: "unused".to_string(),
            targets: vec![target.to_string()],
            archive_slot: None,
        });

        set_bundled_identity_override(
            target,
            "firered-vad-model",
            "1.0.0",
            "https://example.com/model",
            vec![InputRef {
                name: archive_name.to_string(),
                sha256: crate::digest::sha256_hex(&archive_bytes),
            }],
        );

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (member_dest.into(), nvat_bytes.to_vec(), 0o755),
            ],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: target.into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![(archive_name.to_string(), archive_bytes)],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        res.expect("promote alias");

        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        let prov_file: ProvenanceFile = serde_json::from_str(
            &fs::read_to_string(evidence_dir.join(provenance_file_name(version, target))).unwrap(),
        )
        .unwrap();

        let rec = prov_file
            .records
            .iter()
            .find(|r| r.path == member_dest)
            .expect("record");
        assert_eq!(rec.alias, Some("lib/libnvat.so.1".to_string()));
        assert_eq!(rec.inner_path, Some("lib/libnvat.so.1.2.2".to_string()));
        assert_eq!(rec.extracted_sha256, Some(nvat_sha.clone()));
        assert_eq!(rec.final_sha256, nvat_sha);

        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
        let _ = fs::remove_dir_all(&evidence_dir);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn macos_macho_extracted_records_presigning_and_differing_final() {
        use crate::archive_contract::{DeliveryContract, PrebuildInputIdentity};
        use crate::macho::{FixtureSpec, MH_DYLIB, fixture};
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let version = env!("CARGO_PKG_VERSION");
        let target = "macos-arm64";
        let basename = format!("solstone-journal-{version}-{target}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-macos-macho-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let stage = root.join("chain-stage");
        let _ = fs::remove_dir_all(&root);

        let executable = fixture(&FixtureSpec::default());
        let dylib = fixture(&FixtureSpec {
            filetype: MH_DYLIB,
            install_name: Some("@rpath/libdemo.dylib"),
            ..FixtureSpec::default()
        });
        crate::stage::write_staged_file_mode(&stage, "bin/solstone", &executable, 0o755).unwrap();
        crate::stage::write_staged_file_mode(
            &stage,
            "lib/solstone-runtime/libdemo.dylib",
            &dylib,
            0o644,
        )
        .unwrap();

        let component_macho = fixture(&FixtureSpec {
            filetype: MH_DYLIB,
            install_name: Some("@rpath/libfixture_model.dylib"),
            ..FixtureSpec::default()
        });
        let component_macho_sha = crate::digest::sha256_hex(&component_macho);
        let component_dest = "lib/solstone_journal_models/libfixture_model.dylib";
        let archive_name = "firered_vad_macho.tar.gz";
        let archive_bytes = make_tar_gz(&[(
            component_dest,
            &component_macho,
            tar::EntryType::Regular,
            None,
        )]);

        crate::stage::write_staged_file_mode(&stage, component_dest, &component_macho, 0o644)
            .unwrap();

        let prebuild = PrebuildInputIdentity {
            target_id: target.into(),
            commit: "aaa".into(),
            lock_sha256: "bbb".into(),
            inventory_sha256: "ab".repeat(32),
            slots: Vec::new(),
        };
        let delivery = DeliveryContract {
            target_id: prebuild.target_id.clone(),
            prebuild_input_sha256: prebuild.digest(),
            slots: Vec::new(),
        };
        crate::archive_contract::stage_chain(&stage, &prebuild, &delivery, "aaa", "bbb").unwrap();

        let mut tree = Vec::new();
        for record in crate::stage::staged_records(&stage).unwrap() {
            let bytes = fs::read(stage.join(&record.dest)).unwrap();
            tree.push((record.dest, bytes, record.mode));
        }

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::ModelAsset {
            class: Some(crate::inventory::DeliveryClass::Component),
            source: format!("assets/{archive_name}"),
            dest: component_dest.to_string(),
            mode: 0o644,
            digest_const: "UNUSED".to_string(),
            digest_source: "unused".to_string(),
            targets: vec![target.to_string()],
            archive_slot: None,
        });

        set_bundled_identity_override(
            target,
            "firered-vad-model",
            "1.0.0",
            "https://example.com/model",
            vec![InputRef {
                name: archive_name.to_string(),
                sha256: crate::digest::sha256_hex(&archive_bytes),
            }],
        );

        let _signer_guard = crate::promote::install_fake_macos_sign();

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree,
            version: version.to_owned(),
            basename: basename.clone(),
            os: "macos".into(),
            arch: target.into(),
            deb_arch: String::new(),
            rpm_arch: String::new(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![(archive_name.to_string(), archive_bytes)],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        res.expect("promote macos macho");

        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        let prov_file: ProvenanceFile = serde_json::from_str(
            &fs::read_to_string(evidence_dir.join(provenance_file_name(version, target))).unwrap(),
        )
        .unwrap();

        let rec = prov_file
            .records
            .iter()
            .find(|r| r.path == component_dest)
            .expect("record");
        assert_eq!(rec.pre_signing_sha256, Some(component_macho_sha));
        assert_ne!(rec.final_sha256, rec.pre_signing_sha256.clone().unwrap());

        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
        let _ = fs::remove_dir_all(&evidence_dir);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn macos_stage_mutator_triggers_digest_disagreement() {
        use crate::archive_contract::{DeliveryContract, PrebuildInputIdentity};
        use crate::macho::{FixtureSpec, MH_DYLIB, fixture};
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let version = env!("CARGO_PKG_VERSION");
        let target = "macos-arm64";
        let basename = format!("solstone-journal-{version}-{target}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-macos-mutator-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let stage = root.join("chain-stage");
        let _ = fs::remove_dir_all(&root);

        let executable = fixture(&FixtureSpec::default());
        let dylib = fixture(&FixtureSpec {
            filetype: MH_DYLIB,
            install_name: Some("@rpath/libdemo.dylib"),
            ..FixtureSpec::default()
        });
        crate::stage::write_staged_file_mode(&stage, "bin/solstone", &executable, 0o755).unwrap();
        crate::stage::write_staged_file_mode(
            &stage,
            "lib/solstone-runtime/libdemo.dylib",
            &dylib,
            0o644,
        )
        .unwrap();

        let component_macho = fixture(&FixtureSpec {
            filetype: MH_DYLIB,
            install_name: Some("@rpath/libfixture_model.dylib"),
            ..FixtureSpec::default()
        });
        let component_dest = "lib/solstone_journal_models/libfixture_model.dylib";
        let archive_name = "firered_vad_macho.tar.gz";
        let archive_bytes = make_tar_gz(&[(
            component_dest,
            &component_macho,
            tar::EntryType::Regular,
            None,
        )]);

        crate::stage::write_staged_file_mode(&stage, component_dest, &component_macho, 0o644)
            .unwrap();

        let prebuild = PrebuildInputIdentity {
            target_id: target.into(),
            commit: "aaa".into(),
            lock_sha256: "bbb".into(),
            inventory_sha256: "ab".repeat(32),
            slots: Vec::new(),
        };
        let delivery = DeliveryContract {
            target_id: prebuild.target_id.clone(),
            prebuild_input_sha256: prebuild.digest(),
            slots: Vec::new(),
        };
        crate::archive_contract::stage_chain(&stage, &prebuild, &delivery, "aaa", "bbb").unwrap();

        let mut tree = Vec::new();
        for record in crate::stage::staged_records(&stage).unwrap() {
            let bytes = fs::read(stage.join(&record.dest)).unwrap();
            tree.push((record.dest, bytes, record.mode));
        }

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::ModelAsset {
            class: Some(crate::inventory::DeliveryClass::Component),
            source: format!("assets/{archive_name}"),
            dest: component_dest.to_string(),
            mode: 0o644,
            digest_const: "UNUSED".to_string(),
            digest_source: "unused".to_string(),
            targets: vec![target.to_string()],
            archive_slot: None,
        });

        set_bundled_identity_override(
            target,
            "firered-vad-model",
            "1.0.0",
            "https://example.com/model",
            vec![InputRef {
                name: archive_name.to_string(),
                sha256: crate::digest::sha256_hex(&archive_bytes),
            }],
        );

        let _signer_guard = crate::promote::install_fake_macos_sign();

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree,
            version: version.to_owned(),
            basename: basename.clone(),
            os: "macos".into(),
            arch: target.into(),
            deb_arch: String::new(),
            rpm_arch: String::new(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![(archive_name.to_string(), archive_bytes)],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: Some(mutate_macos_macho),
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        let err = res.unwrap_err();
        assert!(
            err.message
                .contains(&format!("digest-disagreement: {component_dest}")),
            "expected digest-disagreement for {component_dest}, got: {}",
            err.message
        );

        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn signing_must_change_a_mach_o_member_and_no_other() {
        let macho = crate::macho::fixture(&crate::macho::FixtureSpec::default());
        let model = b"GGUF model bytes signing never touches".to_vec();
        let same = "ab".repeat(32);
        let other = "cd".repeat(32);
        // A Mach-O member whose final digest equals its pre-signing digest was
        // not signed: refused. One that changed was signed: accepted.
        assert!(signing_digest_disagrees(&same, &same, &macho));
        assert!(!signing_digest_disagrees(&same, &other, &macho));
        // Signing leaves any other member byte-identical: accepted. One whose
        // bytes changed was rewritten after staging: refused.
        assert!(!signing_digest_disagrees(&same, &same, &model));
        assert!(signing_digest_disagrees(&same, &other, &model));
    }

    /// A macOS promote of a stage carrying the bundled CED model, a component
    /// member signing leaves byte-identical. `signer_rewrite`, when set, runs
    /// inside the fake signer, after the pre-signing digests are taken.
    fn macos_promote_with_model(
        signer_rewrite: Option<fn(&Path)>,
    ) -> (Result<String, String>, String, String) {
        use crate::archive_contract::{DeliveryContract, PrebuildInputIdentity};
        use crate::macho::{FixtureSpec, MH_DYLIB, fixture};
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let model = fs::read(repo.join("core/models/assets/ced/ced-tiny-q8_0.gguf")).unwrap();
        let model_sha = crate::digest::sha256_hex(&model);
        let member_dest = "lib/solstone-ced/ced-tiny-q8_0.gguf".to_string();
        let version = env!("CARGO_PKG_VERSION");
        let target = "macos-arm64";
        let basename = format!("solstone-journal-{version}-{target}");
        let root = tempfile::Builder::new()
            .prefix("solstone-dist-test-macos-model-")
            .tempdir()
            .unwrap();
        let dest = root.path().join("dest");
        let work = root.path().join("work");
        let stage = root.path().join("chain-stage");

        let executable = fixture(&FixtureSpec::default());
        let dylib = fixture(&FixtureSpec {
            filetype: MH_DYLIB,
            install_name: Some("@rpath/libdemo.dylib"),
            ..FixtureSpec::default()
        });
        crate::stage::write_staged_file_mode(&stage, "bin/solstone", &executable, 0o755).unwrap();
        crate::stage::write_staged_file_mode(
            &stage,
            "lib/solstone-runtime/libdemo.dylib",
            &dylib,
            0o644,
        )
        .unwrap();
        crate::stage::write_staged_file_mode(&stage, &member_dest, &model, 0o644).unwrap();

        let prebuild = PrebuildInputIdentity {
            target_id: target.into(),
            commit: "aaa".into(),
            lock_sha256: "bbb".into(),
            inventory_sha256: "ab".repeat(32),
            slots: Vec::new(),
        };
        let delivery = DeliveryContract {
            target_id: prebuild.target_id.clone(),
            prebuild_input_sha256: prebuild.digest(),
            slots: Vec::new(),
        };
        crate::archive_contract::stage_chain(&stage, &prebuild, &delivery, "aaa", "bbb").unwrap();

        let mut tree = Vec::new();
        for record in crate::stage::staged_records(&stage).unwrap() {
            let bytes = fs::read(stage.join(&record.dest)).unwrap();
            tree.push((record.dest, bytes, record.mode));
        }

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::PinnedMembers {
            class: Some(crate::inventory::DeliveryClass::Component),
            component: Some("ced-model".to_string()),
            input: crate::inventory::PinnedInput::CatalogCommitted {
                unit: "ced-model".into(),
                filename: "ced-tiny-q8_0.gguf".into(),
                path: "core/models/assets/ced/ced-tiny-q8_0.gguf".into(),
            },
            staged: vec![crate::inventory::StagedMember {
                relpath: String::new(),
                dest: member_dest.clone(),
                mode: 0o644,
                extracted_sha256: model_sha.clone(),
                identity: None,
            }],
            ignored: Vec::new(),
            targets: vec![target.to_string()],
        });

        let _signer_guard = crate::promote::install_fake_macos_sign();
        let _rewrite_guard = signer_rewrite.map(crate::promote::install_fake_sign_rewrite);

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree,
            version: version.to_owned(),
            basename: basename.clone(),
            os: "macos".into(),
            arch: target.into(),
            deb_arch: String::new(),
            rpm_arch: String::new(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![("ced-tiny-q8_0.gguf".to_string(), model.clone())],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        let provenance = res
            .map(|_| {
                fs::read_to_string(evidence_dir.join(provenance_file_name(version, target)))
                    .unwrap()
            })
            .map_err(|error| error.to_string());
        (provenance, member_dest, model_sha)
    }

    /// Signing leaves the model byte-identical, and the promote accepts it.
    #[test]
    fn macos_promote_accepts_a_non_mach_o_component_member() {
        let (provenance, member_dest, model_sha) = macos_promote_with_model(None);
        let provenance: ProvenanceFile =
            serde_json::from_str(&provenance.expect("macOS promote with a model member")).unwrap();
        let rec = provenance
            .records
            .iter()
            .find(|r| r.path == member_dest)
            .expect("record");
        assert_eq!(rec.final_sha256, model_sha);
    }

    /// A model rewritten during signing, after its pre-signing digest is taken,
    /// still matches its extracted pin before signing but not after. Signing
    /// never changes a non-Mach-O member, so the promote refuses.
    #[test]
    fn macos_promote_refuses_a_non_mach_o_member_changed_during_signing() {
        fn rewrite_model(stage: &Path) {
            let path = stage.join("lib/solstone-ced/ced-tiny-q8_0.gguf");
            let mut bytes = fs::read(&path).unwrap();
            bytes.push(0);
            fs::write(&path, bytes).unwrap();
        }
        let (provenance, member_dest, _) = macos_promote_with_model(Some(rewrite_model));
        let error = provenance.expect_err("a rewritten model must refuse");
        assert!(
            error.contains("digest-disagreement") && error.contains(&member_dest),
            "{error}"
        );
    }

    #[test]
    fn linux_stage_mutator_triggers_digest_disagreement() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let payload_bytes = b"sample linux payload binary content";
        let archive_name = "firered_vad_member.tar.gz";
        let archive_bytes =
            make_tar_gz(&[("payload.bin", payload_bytes, tar::EntryType::Regular, None)]);

        let version = env!("CARGO_PKG_VERSION");
        let target = "linux-x86_64";
        let basename = format!("solstone-journal-{version}-{target}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-linux-mutator-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        let member_dest = "lib/solstone_journal_models/assets/payload.bin";

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::ModelAsset {
            class: Some(crate::inventory::DeliveryClass::Component),
            source: format!("assets/{archive_name}"),
            dest: member_dest.to_string(),
            mode: 0o644,
            digest_const: "UNUSED".to_string(),
            digest_source: "unused".to_string(),
            targets: vec![target.to_string()],
            archive_slot: None,
        });

        set_bundled_identity_override(
            target,
            "firered-vad-model",
            "1.0.0",
            "https://example.com/model",
            vec![InputRef {
                name: archive_name.to_string(),
                sha256: crate::digest::sha256_hex(&archive_bytes),
            }],
        );

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (member_dest.into(), payload_bytes.to_vec(), 0o644),
            ],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: target.into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![(archive_name.to_string(), archive_bytes)],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: Some(mutate_linux_payload),
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        let err = res.unwrap_err();
        assert!(
            err.message
                .contains(&format!("digest-disagreement: {member_dest}")),
            "expected digest-disagreement for {member_dest}, got: {}",
            err.message
        );
        assert!(
            solstone_core_installed_payload::verify_installed_package(
                &work.join("stage"),
                version,
                target
            )
            .is_ok(),
            "verify_installed_package on stage succeeded"
        );

        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn screen_ocr_member_ignores_a_same_named_member_of_another_archive() {
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let other_name = "unrelated-tool.tar.gz";
        let other_bytes = make_tar_gz(&[(
            "LICENSE",
            b"another project's licence",
            tar::EntryType::Regular,
            None,
        )]);
        let version = env!("CARGO_PKG_VERSION");
        let target = "linux-x86_64";
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-screen-ocr-licence-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let member_dest = "lib/solstone-screen-ocr/runtime/LICENSE";

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::ScreenOcr {
            class: Some(crate::inventory::DeliveryClass::Component),
            dest_dir: "lib/solstone-screen-ocr".to_string(),
            targets: vec![target.to_string()],
        });
        set_bundled_identity_override(
            target,
            "screen-ocr",
            "1.31.0",
            crate::screen_ocr::RECIPE,
            vec![InputRef {
                name: "onnxruntime.whl".to_string(),
                sha256: "0".repeat(64),
            }],
        );

        let req = PromoteRequest {
            dest: root.join("dest"),
            work: root.join("work"),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (member_dest.into(), b"onnx runtime licence".to_vec(), 0o644),
            ],
            version: version.to_owned(),
            basename: format!("solstone-journal-{version}-{target}"),
            os: "linux".into(),
            arch: target.into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![(other_name.to_string(), other_bytes)],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        let _ = fs::remove_dir_all(&root);
        res.unwrap_or_else(|error| panic!("{}", error.message));
    }

    /// The published macOS rfdetr archive carries a top-level directory entry,
    /// and so does its resealed copy. Matching directory entries are not a
    /// mismatch.
    #[test]
    fn reseal_slot_accepts_matching_directory_entries() {
        use crate::apple::ArchiveMemberSigner;
        use crate::inventory::{ArchiveExecutable, ArchiveSlot};
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let version = env!("CARGO_PKG_VERSION");
        let target = "linux-x86_64";
        let basename = format!("solstone-journal-{version}-{target}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-reseal-dir-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        let temp_dir = tempfile::tempdir().unwrap();
        let cli_file = temp_dir.path().join("rfdetr-cli");
        let cli_bytes = b"original rfdetr-cli binary content";
        fs::write(&cli_file, cli_bytes).unwrap();
        let signer = crate::apple::FakeArchiveMemberSigner::new("promote");
        signer.sign_executable(&cli_file, "pkg/rfdetr-cli").unwrap();
        let signed_cli_bytes = fs::read(&cli_file).unwrap();

        let notes_bytes = b"notes.txt content";
        let input_tar_bytes = make_tar_gz(&[
            ("pkg/", b"", tar::EntryType::Directory, None),
            ("pkg/notes.txt", notes_bytes, tar::EntryType::Regular, None),
            ("pkg/rfdetr-cli", cli_bytes, tar::EntryType::Regular, None),
        ]);
        let sealed_tar_bytes = make_tar_gz(&[
            ("pkg", b"", tar::EntryType::Directory, None),
            ("pkg/notes.txt", notes_bytes, tar::EntryType::Regular, None),
            (
                "pkg/rfdetr-cli",
                &signed_cli_bytes,
                tar::EntryType::Regular,
                None,
            ),
        ]);

        let source_file_name = "rfdetr-fixture.tar.gz";
        let member_dest = "lib/solstone_journal_models/assets/rfdetr/rfdetr-fixture.tar.gz";
        let slot = ArchiveSlot {
            id: "rfdetr-macos-metal-arm64".into(),
            target: "macos-arm64".into(),
            container: crate::archive_taxonomy::ContainerKind::GzipTar,
            inspect_only: false,
            executables: vec![ArchiveExecutable {
                path: "pkg/rfdetr-cli".into(),
                digest_const: "UNUSED".into(),
                digest_source: "unused".into(),
            }],
        };

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::ModelAsset {
            class: Some(crate::inventory::DeliveryClass::Component),
            source: format!("assets/{source_file_name}"),
            dest: member_dest.to_string(),
            mode: 0o644,
            digest_const: "UNUSED".to_string(),
            digest_source: "unused".to_string(),
            targets: vec![target.to_string()],
            archive_slot: Some(slot),
        });

        set_bundled_identity_override(
            target,
            "rfdetr-engine",
            "1.0.0",
            "https://example.com/rfdetr",
            vec![InputRef {
                name: source_file_name.to_string(),
                sha256: crate::digest::sha256_hex(&input_tar_bytes),
            }],
        );

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (member_dest.into(), sealed_tar_bytes, 0o644),
            ],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: target.into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![(source_file_name.to_string(), input_tar_bytes)],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&evidence_dir);
        res.expect("promote reseal slot with directory entries");
    }

    /// Only a directory pair is admitted without a byte comparison. A FIFO or
    /// device entry, even present in both archives, still refuses.
    #[test]
    fn reseal_slot_refuses_a_matching_fifo_or_device_pair() {
        use crate::inventory::{ArchiveExecutable, ArchiveSlot};
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        for kind in [
            tar::EntryType::Fifo,
            tar::EntryType::Char,
            tar::EntryType::Block,
        ] {
            let version = env!("CARGO_PKG_VERSION");
            let target = "linux-x86_64";
            let basename = format!("solstone-journal-{version}-{target}");
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos();
            let root = PathBuf::from(format!(
                "/var/tmp/solstone-dist-test-reseal-special-{}-{nanos}",
                std::process::id()
            ));
            let dest = root.join("dest");
            let work = root.join("work");
            let _ = fs::remove_dir_all(&root);

            let cli_bytes = b"rfdetr-cli binary content";
            let archive = make_tar_gz(&[
                ("pkg/", b"", tar::EntryType::Directory, None),
                ("pkg/special", b"", kind, None),
                ("pkg/rfdetr-cli", cli_bytes, tar::EntryType::Regular, None),
            ]);
            let source_file_name = "rfdetr-fixture.tar.gz";
            let member_dest = "lib/solstone_journal_models/assets/rfdetr/rfdetr-fixture.tar.gz";
            let slot = ArchiveSlot {
                id: "rfdetr-macos-metal-arm64".into(),
                target: "macos-arm64".into(),
                container: crate::archive_taxonomy::ContainerKind::GzipTar,
                inspect_only: false,
                executables: vec![ArchiveExecutable {
                    path: "pkg/rfdetr-cli".into(),
                    digest_const: "UNUSED".into(),
                    digest_source: "unused".into(),
                }],
            };
            let mut inv = test_inventory();
            inv.entry.push(crate::inventory::Entry::ModelAsset {
                class: Some(crate::inventory::DeliveryClass::Component),
                source: format!("assets/{source_file_name}"),
                dest: member_dest.to_string(),
                mode: 0o644,
                digest_const: "UNUSED".to_string(),
                digest_source: "unused".to_string(),
                targets: vec![target.to_string()],
                archive_slot: Some(slot),
            });
            set_bundled_identity_override(
                target,
                "rfdetr-engine",
                "1.0.0",
                "https://example.com/rfdetr",
                vec![InputRef {
                    name: source_file_name.to_string(),
                    sha256: crate::digest::sha256_hex(&archive),
                }],
            );
            let req = PromoteRequest {
                dest: dest.clone(),
                work: work.clone(),
                tree: vec![
                    ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                    (member_dest.into(), archive.clone(), 0o644),
                ],
                version: version.to_owned(),
                basename: basename.clone(),
                os: "linux".into(),
                arch: target.into(),
                deb_arch: "amd64".into(),
                rpm_arch: "x86_64".into(),
                dirty: false,
                observed: Provenance {
                    commit: "aaa".into(),
                    lock_sha256: "bbb".into(),
                },
                expected: Provenance {
                    commit: "aaa".into(),
                    lock_sha256: "bbb".into(),
                },
                fail_after: None,
                apple: None,
                inventory: inv,
                archives: vec![(source_file_name.to_string(), archive)],
                build_inputs: Vec::new(),
                fail_evidence_install: false,
                stage_mutator: None,
            };
            let res = promote(&req);
            clear_bundled_identity_override();
            let evidence_dir = dest
                .parent()
                .unwrap()
                .join(evidence_directory_name(&basename));
            let _ = fs::remove_dir_all(&root);
            let _ = fs::remove_dir_all(&evidence_dir);
            let err = res.expect_err("a special-file pair must refuse");
            assert!(
                err.message
                    .contains("unsupported tar entry type for pkg/special")
                    || err.message.contains("reseal-mismatch: pkg/special"),
                "{kind:?}: {}",
                err.message
            );
        }
    }

    #[test]
    fn reseal_slot_detects_signed_inner_and_rejects_differing_non_executable() {
        use crate::apple::ArchiveMemberSigner;
        use crate::inventory::{ArchiveExecutable, ArchiveSlot};
        use crate::promote::{PromoteRequest, promote};
        use crate::provenance::Provenance;

        let version = env!("CARGO_PKG_VERSION");
        let target = "linux-x86_64";
        let basename = format!("solstone-journal-{version}-{target}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = PathBuf::from(format!(
            "/var/tmp/solstone-dist-test-reseal-{}-{nanos}",
            std::process::id()
        ));
        let dest = root.join("dest");
        let work = root.join("work");
        let _ = fs::remove_dir_all(&root);

        let temp_dir = tempfile::tempdir().unwrap();
        let cli_file = temp_dir.path().join("rfdetr-cli");
        let cli_bytes = b"original rfdetr-cli binary content";
        fs::write(&cli_file, cli_bytes).unwrap();
        let signer = crate::apple::FakeArchiveMemberSigner::new("promote");
        signer.sign_executable(&cli_file, "rfdetr-cli").unwrap();
        let signed_cli_bytes = fs::read(&cli_file).unwrap();

        let notes_bytes = b"notes.txt content";
        let input_tar_bytes = make_tar_gz(&[
            ("notes.txt", notes_bytes, tar::EntryType::Regular, None),
            ("rfdetr-cli", cli_bytes, tar::EntryType::Regular, None),
        ]);
        let sealed_tar_bytes = make_tar_gz(&[
            ("notes.txt", notes_bytes, tar::EntryType::Regular, None),
            (
                "rfdetr-cli",
                &signed_cli_bytes,
                tar::EntryType::Regular,
                None,
            ),
        ]);

        let source_file_name = "rfdetr-fixture.tar.gz";
        let member_dest = "lib/solstone_journal_models/assets/rfdetr/rfdetr-fixture.tar.gz";

        let slot = ArchiveSlot {
            id: "rfdetr-macos-metal-arm64".into(),
            target: "macos-arm64".into(),
            container: crate::archive_taxonomy::ContainerKind::GzipTar,
            inspect_only: false,
            executables: vec![ArchiveExecutable {
                path: "rfdetr-cli".into(),
                digest_const: "UNUSED".into(),
                digest_source: "unused".into(),
            }],
        };

        let mut inv = test_inventory();
        inv.entry.push(crate::inventory::Entry::ModelAsset {
            class: Some(crate::inventory::DeliveryClass::Component),
            source: format!("assets/{source_file_name}"),
            dest: member_dest.to_string(),
            mode: 0o644,
            digest_const: "UNUSED".to_string(),
            digest_source: "unused".to_string(),
            targets: vec![target.to_string()],
            archive_slot: Some(slot),
        });

        set_bundled_identity_override(
            target,
            "rfdetr-engine",
            "1.0.0",
            "https://example.com/rfdetr",
            vec![InputRef {
                name: source_file_name.to_string(),
                sha256: crate::digest::sha256_hex(&input_tar_bytes),
            }],
        );

        let req = PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (member_dest.into(), sealed_tar_bytes, 0o644),
            ],
            version: version.to_owned(),
            basename: basename.clone(),
            os: "linux".into(),
            arch: target.into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv.clone(),
            archives: vec![(source_file_name.to_string(), input_tar_bytes.clone())],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let res = promote(&req);
        clear_bundled_identity_override();
        res.expect("promote reseal slot");

        let evidence_dir = dest
            .parent()
            .unwrap()
            .join(evidence_directory_name(&basename));
        let prov_file: ProvenanceFile = serde_json::from_str(
            &fs::read_to_string(evidence_dir.join(provenance_file_name(version, target))).unwrap(),
        )
        .unwrap();

        let rec = prov_file
            .records
            .iter()
            .find(|r| r.inner_path.as_deref() == Some("rfdetr-cli"))
            .expect("rfdetr-cli record");
        assert_eq!(rec.inner_path, Some("rfdetr-cli".to_string()));
        assert_ne!(rec.pre_signing_sha256, Some(rec.final_sha256.clone()));
        assert_eq!(rec.extracted_sha256, rec.pre_signing_sha256);

        // Case 2: Differing non-executable returns reseal-mismatch: notes.txt
        let bad_sealed_tar_bytes = make_tar_gz(&[
            (
                "notes.txt",
                b"differing notes content",
                tar::EntryType::Regular,
                None,
            ),
            (
                "rfdetr-cli",
                &signed_cli_bytes,
                tar::EntryType::Regular,
                None,
            ),
        ]);

        let bad_dest = root.join("bad_dest");
        let bad_work = root.join("bad_work");

        set_bundled_identity_override(
            target,
            "rfdetr-engine",
            "1.0.0",
            "https://example.com/rfdetr",
            vec![InputRef {
                name: source_file_name.to_string(),
                sha256: crate::digest::sha256_hex(&input_tar_bytes),
            }],
        );

        let bad_req = PromoteRequest {
            dest: bad_dest.clone(),
            work: bad_work.clone(),
            tree: vec![
                ("bin/solstone-core".into(), b"core".to_vec(), 0o755),
                (member_dest.into(), bad_sealed_tar_bytes, 0o644),
            ],
            version: version.to_owned(),
            basename: format!("{basename}-bad"),
            os: "linux".into(),
            arch: target.into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inv,
            archives: vec![(source_file_name.to_string(), input_tar_bytes)],
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            stage_mutator: None,
        };

        let bad_res = promote(&bad_req);
        clear_bundled_identity_override();
        let err = bad_res.unwrap_err();
        assert!(
            err.message.contains("reseal-mismatch: notes.txt"),
            "expected reseal-mismatch: notes.txt, got: {}",
            err.message
        );

        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
        let _ = fs::remove_dir_all(&bad_dest);
        let _ = fs::remove_dir_all(&bad_work);
        let _ = fs::remove_dir_all(&evidence_dir);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn match_msvc_member_pin_unknown_label_refuses() {
        let err = match_msvc_member_pin(
            "unknown_msvc.dll",
            "lib/solstone-native/unknown_msvc.dll",
            "windows-x86_64",
        )
        .unwrap_err();
        assert_eq!(
            err.message,
            "undeclared msvc copy: lib/solstone-native/unknown_msvc.dll"
        );
    }

    #[test]
    fn match_msvc_member_pin_valid_label_resolves() {
        let (path, sha256) = match_msvc_member_pin(
            "msvcp140.dll",
            "lib/solstone-native/msvcp140.dll",
            "windows-x86_64",
        )
        .unwrap();
        assert_eq!(
            path,
            "Contents/VC/Redist/MSVC/14.44.35112/x64/Microsoft.VC143.CRT/msvcp140.dll"
        );
        assert_eq!(
            sha256,
            "0f885b509a685d2bbfa652fed26b5fb31d88fbdab0a978c641d1c7b8aa460aa9"
        );
    }

    #[test]
    fn match_msvc_member_pin_resolves_the_arm64_redistributable() {
        let (path, sha256) = match_msvc_member_pin(
            "msvcp140.dll",
            "lib/solstone-native/msvcp140.dll",
            "windows-aarch64",
        )
        .unwrap();
        assert_eq!(
            path,
            "Contents/VC/Redist/MSVC/14.44.35112/arm64/Microsoft.VC143.CRT/msvcp140.dll"
        );
        assert_eq!(
            sha256,
            "045faeab0b5710816ae160ea20dae8495ffc11bb51feca15d22aaf7ff3752cb3"
        );
        // The Intel-only CRT companion has no ARM pin.
        assert!(
            match_msvc_member_pin(
                "vcruntime140_1.dll",
                "lib/solstone-native/vcruntime140_1.dll",
                "windows-aarch64",
            )
            .is_err()
        );
    }

    #[test]
    fn every_windows_bundled_component_has_an_identity() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let inv =
            crate::inventory::load_inventory(&repo_root.join("core/distribution/inventory.toml"))
                .unwrap();
        for target in ["windows-x86_64", "windows-aarch64"] {
            let mut ids = std::collections::BTreeSet::new();
            for entry in &inv.entry {
                if !entry_targets(entry).iter().any(|t| t == target)
                    || entry.class() != Some(crate::inventory::DeliveryClass::Component)
                    || matches!(
                        entry,
                        crate::inventory::Entry::PinnedMembers { .. }
                            | crate::inventory::Entry::PinnedNative { .. }
                    )
                {
                    continue;
                }
                let Some(id) = crate::inventory::entry_component_id(entry) else {
                    continue;
                };
                if let Err(err) = bundled_identity(&repo_root, target, id) {
                    panic!("no identity for {id} on {target}: {}", err.message);
                }
                ids.insert(id);
            }
            assert_eq!(ids.contains("openmp"), target == "windows-aarch64");
        }
    }

    #[test]
    fn windows_arm_identity_names_arm_pins_and_shares_the_rest() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let arm = |id| bundled_identity(&repo_root, "windows-aarch64", id).unwrap();
        let intel = |id| bundled_identity(&repo_root, "windows-x86_64", id).unwrap();

        let (version, source, inputs) = arm("rclone");
        assert_eq!(
            (version.as_str(), source.as_str()),
            ("1.74.4", "https://downloads.rclone.org/v1.74.4")
        );
        assert_eq!(inputs[0].name, "rclone-v1.74.4-windows-arm64.zip");
        assert_eq!(
            inputs[0].sha256,
            crate::produce::windows_archives::RCLONE_ARM64.sha256
        );

        let (version, _, inputs) = arm("msvc-runtime");
        assert_eq!(
            version,
            crate::produce::windows_archives::MSVC_ARM64.version
        );
        assert_eq!(
            inputs[0].name,
            "Microsoft.VC.14.44.17.14.CRT.Redist.ARM64.base.vsix"
        );
        assert_eq!(
            inputs[0].sha256,
            crate::produce::windows_archives::MSVC_ARM64.sha256
        );

        let (version, source, inputs) = arm("nvattest");
        assert_eq!(version, crate::nvattest_windows_arm64::SDK_REVISION);
        assert_eq!(source, crate::nvattest_windows_arm64::SDK_REVISION);
        assert_eq!(version, intel("nvattest").0, "one SDK revision builds both");
        assert!(inputs.is_empty(), "joined to the controlled build receipt");

        // ARM builds restic and OpenMP from source under a controlled build.
        assert_eq!(
            arm("restic"),
            (
                crate::restic_windows::VERSION.to_string(),
                crate::restic_windows::SOURCE_URL.to_string(),
                Vec::new()
            )
        );
        assert_eq!(
            arm("openmp"),
            (
                crate::openmp_windows::VERSION.to_string(),
                crate::openmp_windows::SOURCE_URL.to_string(),
                Vec::new()
            )
        );

        // Same upstream source on both architectures.
        for id in [
            "ced-engine",
            "llama-server",
            "vulkan-loader",
            "parakeet-server",
            "parakeet-model",
            "rfdetr-engine",
            "onnxruntime",
            "wespeaker-model",
            "yunet-model",
            "sface-model",
            "pyannote-model",
            "area-tier",
            "firered-vad-model",
            "rfdetr-model",
        ] {
            assert_eq!(arm(id), intel(id), "{id}");
        }
        // Pinned per target.
        let (_, _, arm_pdfium) = arm("pdfium");
        let (_, _, intel_pdfium) = intel("pdfium");
        assert_ne!(arm_pdfium, intel_pdfium);
        assert!(arm_pdfium[0].name.contains("arm64"));
    }

    #[test]
    fn shared_bundled_identities_match_across_desktop_targets_and_keep_target_boundaries() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let desktop_targets = [
            "linux-x86_64",
            "linux-aarch64",
            "macos-arm64",
            "windows-x86_64",
            "windows-aarch64",
        ];

        // Shared model/data entries resolve identically on every desktop target.
        for id in [
            "yunet-model",
            "sface-model",
            "wespeaker-model",
            "pyannote-model",
            "area-tier",
            "firered-vad-model",
            "rfdetr-model",
        ] {
            let expected = bundled_identity(&repo_root, desktop_targets[0], id).unwrap();
            for target in &desktop_targets[1..] {
                assert_eq!(
                    bundled_identity(&repo_root, target, id).unwrap(),
                    expected,
                    "{id} differed on {target}"
                );
            }
            if id == "firered-vad-model" {
                let names: Vec<_> = expected.2.iter().map(|i| i.name.as_str()).collect();
                assert_eq!(names, vec!["firered_vad.onnx", "firered_vad_cmvn.ark"]);
            }
        }

        // PDFium resolves each desktop target's own archive pin from crate::pdfium::TARGETS.
        for target in desktop_targets {
            let spec = crate::pdfium::TARGETS
                .iter()
                .find(|s| s.key == target)
                .unwrap_or_else(|| panic!("missing pdfium pin for {target}"));
            let (ver, src, inputs) = bundled_identity(&repo_root, target, "pdfium").unwrap();
            assert_eq!(ver, crate::pdfium::RELEASE_TAG, "{target}");
            assert_eq!(src, crate::pdfium::RELEASE_URL, "{target}");
            assert_eq!(
                inputs,
                vec![InputRef {
                    name: spec.archive_name.to_string(),
                    sha256: spec.archive_sha256.to_string(),
                }],
                "{target}"
            );
        }

        // Target-specific ONNX Runtime and RF-DETR engine remain distinct between Windows and POSIX.
        for target in ["windows-x86_64", "windows-aarch64"] {
            let (ver, src, inputs) = bundled_identity(&repo_root, target, "onnxruntime").unwrap();
            assert_eq!(ver, crate::onnx_windows::ONNX_RUNTIME_COMMIT, "{target}");
            assert_eq!(src, crate::onnx_windows::ONNX_RUNTIME_COMMIT, "{target}");
            assert!(inputs.is_empty(), "{target}");

            let (ver, src, inputs) = bundled_identity(&repo_root, target, "rfdetr-engine").unwrap();
            assert_eq!(ver, crate::rfdetr_windows::RF_DETR_COMMIT, "{target}");
            assert_eq!(src, crate::rfdetr_windows::RF_DETR_COMMIT, "{target}");
            assert!(inputs.is_empty(), "{target}");
        }
        for target in ["linux-x86_64", "linux-aarch64", "macos-arm64"] {
            let spec = crate::onnx_runtime::TARGETS
                .iter()
                .find(|s| s.key == target)
                .unwrap();
            let (_, _, inputs) = bundled_identity(&repo_root, target, "onnxruntime").unwrap();
            assert_eq!(inputs.len(), 1, "{target}");
            assert_eq!(inputs[0].sha256, spec.wheel_sha256, "{target}");

            let (_, src, inputs) = bundled_identity(&repo_root, target, "rfdetr-engine").unwrap();
            assert_eq!(
                src,
                crate::rfdetr_windows::RF_DETR_REPOSITORY.trim_end_matches(".git"),
                "{target}"
            );
            assert_eq!(inputs.len(), 1, "{target}");
        }

        // Windows-only components never leak into POSIX targets.
        for target in ["linux-x86_64", "linux-aarch64", "macos-arm64"] {
            for id in [
                "ced-engine",
                "llama-server",
                "vulkan-loader",
                "parakeet-server",
                "parakeet-model",
                "nvattest",
                "restic",
                "rclone",
                "msvc-runtime",
                "openmp",
            ] {
                let err = bundled_identity(&repo_root, target, id).unwrap_err();
                assert_eq!(err.message, format!("unnamed-input: {target} {id}"));
            }
        }

        // ARM64-only override stays absent on Intel Windows.
        let err = bundled_identity(&repo_root, "windows-x86_64", "openmp").unwrap_err();
        assert_eq!(err.message, "unnamed-input: windows-x86_64 openmp");

        // Unknown IDs and unknown targets preserve exact error contracts.
        for target in desktop_targets {
            let err = bundled_identity(&repo_root, target, "unknown-component").unwrap_err();
            assert_eq!(
                err.message,
                format!("unnamed-input: {target} unknown-component")
            );
        }
        assert_eq!(
            bundled_identity(&repo_root, "plan9-mips", "pdfium")
                .unwrap_err()
                .message,
            "missing pdfium spec for plan9-mips"
        );
        assert_eq!(
            bundled_identity(&repo_root, "plan9-mips", "onnxruntime")
                .unwrap_err()
                .message,
            "missing onnxruntime spec for plan9-mips"
        );
        assert_eq!(
            bundled_identity(&repo_root, "plan9-mips", "rfdetr-engine")
                .unwrap_err()
                .message,
            "unknown target plan9-mips"
        );
        assert_eq!(
            bundled_identity(&repo_root, "plan9-mips", "unknown-component")
                .unwrap_err()
                .message,
            "unnamed-input: plan9-mips unknown-component"
        );
    }

    #[test]
    fn parakeet_lib_source_uses_upstream_and_merges_cpu_and_vulkan_inputs() {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("repo root");
        let source = parakeet_lib_source(checkout).expect("parakeet_lib_source");
        assert!(
            !source.contains("updates.solstone.app"),
            "owner origin host must not appear in component source: {source}"
        );
        assert!(source.contains(crate::parakeet_windows::PARAKEET_CPP_COMMIT));
        assert!(source.contains(crate::parakeet_windows::GGML_COMMIT));
        for patch in [
            "parakeet-thread-budget.patch",
            "parakeet-graph-failure.patch",
            "parakeet-weight-failure.patch",
            "parakeet-lifecycle-capi.patch",
            "parakeet-mel-window-uaf.patch",
        ] {
            assert!(source.contains(patch), "missing patch {patch} in {source}");
        }

        let mut rows = BTreeMap::new();
        for (target, cpu_file, vk_file) in [
            (
                "linux-x86_64",
                "parakeet-v0.6.1-sol1-lib-linux-cpu-x64.tar.gz",
                "parakeet-v0.6.1-sol1-lib-linux-vulkan-x64.tar.gz",
            ),
            (
                "linux-aarch64",
                "parakeet-v0.6.1-sol1-lib-linux-cpu-arm64.tar.gz",
                "parakeet-v0.6.1-sol1-lib-linux-vulkan-arm64.tar.gz",
            ),
        ] {
            rows.clear();
            let cpu_art = solstone_core_assets::catalog()
                .iter()
                .find(|a| a.unit == "parakeet-lib" && a.filename == cpu_file)
                .unwrap();
            let vk_art = solstone_core_assets::catalog()
                .iter()
                .find(|a| a.unit == "parakeet-lib" && a.filename == vk_file)
                .unwrap();
            let cpu_src = catalog_source(cpu_art, "parakeet-lib", checkout).unwrap();
            let vk_src = catalog_source(vk_art, "parakeet-lib", checkout).unwrap();
            assert_eq!(cpu_src, vk_src, "{target}");
            assert!(!cpu_src.contains("updates.solstone.app"), "{target}");
            upsert_bundled_row(
                &mut rows,
                "parakeet-lib",
                cpu_art.version.to_owned(),
                cpu_src,
                vec![InputRef {
                    name: cpu_art.filename.to_owned(),
                    sha256: cpu_art.sha256.to_owned(),
                }],
                MemberRef {
                    path: "lib/solstone-parakeet/cpu/libparakeet.so".into(),
                    sha256: "1".repeat(64),
                },
            );
            upsert_bundled_row(
                &mut rows,
                "parakeet-lib",
                vk_art.version.to_owned(),
                vk_src,
                vec![InputRef {
                    name: vk_art.filename.to_owned(),
                    sha256: vk_art.sha256.to_owned(),
                }],
                MemberRef {
                    path: "lib/solstone-parakeet/vulkan/libparakeet.so".into(),
                    sha256: "2".repeat(64),
                },
            );
            let row = rows.get("parakeet-lib").expect("parakeet-lib row");
            assert_eq!(
                row.inputs.len(),
                2,
                "{target} must retain both cpu and vulkan inputs"
            );
            assert!(
                row.inputs
                    .iter()
                    .any(|i| i.name == cpu_file && i.sha256 == cpu_art.sha256)
            );
            assert!(
                row.inputs
                    .iter()
                    .any(|i| i.name == vk_file && i.sha256 == vk_art.sha256)
            );
            assert_eq!(row.members.len(), 2, "{target}");
        }
    }

    #[test]
    fn speech_pack_source_binds_recipe_and_notice_and_refuses_tampering_or_wrong_revision() {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("repo root");

        // All admitted speech pack units resolve clean upstream + recipe + notice provenance.
        for (unit, dir_rel, expected_rev) in [
            (
                "speech-indic-600m-ext2",
                "core/distribution/speech-packs/indic-600m-ext2-r1",
                "9fa6d9a76a863c4449935086f56155d3bc3994c1",
            ),
            (
                "speech-x-asr-zh-en-ext2",
                "core/distribution/speech-packs/x-asr-zh-en-ext2-r1",
                "689ff18c",
            ),
            (
                "speech-pathumma-0.6b-ext2",
                "core/distribution/speech-packs/pathumma-0.6b-ext2-r1",
                "09950c860c624fbc4a8a94ac7675a85e4c0b4818",
            ),
            (
                "speech-nara-sar-ext2",
                "core/distribution/speech-packs/nara-sar-ext2-r1",
                "d3c838894d9be4f4e8195a7abccaf00ebeb407ef",
            ),
            (
                "speech-perkutut-0.6b-ext2",
                "core/distribution/speech-packs/perkutut-0.6b-ext2-r1",
                "3aafd941d516258d2246228a6f5889415598b6f1",
            ),
            (
                "speech-cohere-nano-ext",
                "core/distribution/speech-packs/cohere-nano-ext-r1",
                "d99838e261282b5198596c33d7a106ca66230ff0",
            ),
            (
                "speech-ko-nano-ext",
                "core/distribution/speech-packs/ko-nano-ext-r1",
                "d99838e261282b5198596c33d7a106ca66230ff0",
            ),
            (
                "speech-vi-nano-ext",
                "core/distribution/speech-packs/vi-nano-ext-r1",
                "d99838e261282b5198596c33d7a106ca66230ff0",
            ),
            (
                "speech-ja-haas",
                "core/distribution/speech-packs/ja-haas-r1",
                "47249ad0723ee1c8863f5c992325f7e83c69c6d0",
            ),
        ] {
            let art = solstone_core_assets::catalog()
                .iter()
                .find(|a| a.unit == unit)
                .unwrap_or_else(|| panic!("missing catalog row for {unit}"));
            let source = catalog_source(art, unit, checkout).expect("speech pack source");
            assert!(
                !source.contains("updates.solstone.app"),
                "owner origin host must not appear in component source for {unit}: {source}"
            );
            assert!(source.contains(expected_rev), "{unit}: {source}");
            assert!(
                source.contains(&format!("{dir_rel}/recipe.toml@sha256:")),
                "{unit}: {source}"
            );
            assert!(
                source.contains(&format!("{dir_rel}/NOTICE.txt@sha256:")),
                "{unit}: {source}"
            );
        }

        // speech-worker resolves against recipe-v2.toml bound to all 5 v2 manifests.
        let worker_art = solstone_core_assets::catalog()
            .iter()
            .find(|a| a.unit == "speech-worker")
            .expect("speech-worker row");
        let worker_source =
            catalog_source(worker_art, "speech-worker", checkout).expect("speech-worker source");
        assert!(!worker_source.contains("updates.solstone.app"));
        assert!(worker_source.contains("https://github.com/k2-fsa/sherpa-onnx@v2.0.3+"));
        assert!(worker_source.contains("core/speech-worker-helper/recipe-v2.toml@sha256:"));

        let synthetic = solstone_core_assets::Artifact {
            unit: "speech-indic-600m-ext2",
            version: "r1",
            filename: "indic-conformer-600m.int8.weights",
            sha256: "27dfadda9f0c738eae113128054a8be5f278786f34544ef6be1c2b731a567a52",
            size_bytes: 656_665_408,
            upstream_url: "https://updates.solstone.app/assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights",
            origin_key: "assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights",
            artifact_key: None,
            platform: None,
            backend: None,
            extracted_binary_sha256: None,
        };

        // Revision mismatch (r2 against committed r1 recipe) must fail closed.
        let wrong_rev = solstone_core_assets::Artifact {
            version: "r2",
            ..synthetic
        };
        let err = catalog_source(&wrong_rev, "speech-indic-600m-ext2", checkout)
            .expect_err("revision mismatch must fail");
        assert!(err.to_string().contains("disagrees with r2"), "{err}");

        // Unknown owner-origin unit IDs must continue failing closed.
        let unknown_err = catalog_source(&synthetic, "unknown-speech-pack", checkout)
            .expect_err("unknown owner-origin unit must fail");
        assert!(
            unknown_err.to_string().contains("owner-origin-source"),
            "{unknown_err}"
        );

        // Tampered NOTICE.txt in a scratch checkout must fail closed.
        let scratch = tempfile::tempdir().expect("tempdir");
        let pack_dir = scratch
            .path()
            .join("core/distribution/speech-packs/indic-600m-ext2-r1");
        std::fs::create_dir_all(&pack_dir).expect("mkdir");
        std::fs::copy(
            checkout.join("core/distribution/speech-packs/indic-600m-ext2-r1/recipe.toml"),
            pack_dir.join("recipe.toml"),
        )
        .expect("copy recipe");
        std::fs::write(pack_dir.join("NOTICE.txt"), b"tampered notice").expect("tamper notice");
        let tamper_err = catalog_source(&synthetic, "speech-indic-600m-ext2", scratch.path())
            .expect_err("tampered NOTICE.txt must fail");
        assert!(tamper_err.to_string().contains("disagrees"), "{tamper_err}");

        // Invalid upstream_revision forms (7-char, 41-char, non-hex, uppercase hex) fail closed.
        let x_asr_art = solstone_core_assets::catalog()
            .iter()
            .find(|a| a.unit == "speech-x-asr-zh-en-ext2")
            .expect("x-asr row");
        let x_asr_dir = scratch
            .path()
            .join("core/distribution/speech-packs/x-asr-zh-en-ext2-r1");
        std::fs::create_dir_all(&x_asr_dir).expect("mkdir x-asr");
        std::fs::copy(
            checkout.join("core/distribution/speech-packs/x-asr-zh-en-ext2-r1/NOTICE.txt"),
            x_asr_dir.join("NOTICE.txt"),
        )
        .expect("copy notice");
        let orig_x_asr_recipe = std::fs::read_to_string(
            checkout.join("core/distribution/speech-packs/x-asr-zh-en-ext2-r1/recipe.toml"),
        )
        .expect("read x-asr recipe");
        for bad_rev in [
            "689ff18",
            "0123456789abcdef0123456789abcdef012345678",
            "689ff18z",
            "689FF18C",
        ] {
            let bad_recipe = orig_x_asr_recipe.replace(
                "upstream_revision = \"689ff18c\"",
                &format!("upstream_revision = \"{bad_rev}\""),
            );
            std::fs::write(x_asr_dir.join("recipe.toml"), bad_recipe).expect("write bad recipe");
            let rev_err = catalog_source(x_asr_art, "speech-x-asr-zh-en-ext2", scratch.path())
                .expect_err("invalid upstream_revision must fail closed");
            assert!(
                rev_err.to_string().contains("invalid upstream pin"),
                "bad_rev={bad_rev}: {rev_err}"
            );
        }

        // Tampered recipe-v2.toml diverging from committed v2 manifests must fail closed.
        let helper_dir = scratch.path().join("core/speech-worker-helper");
        std::fs::create_dir_all(&helper_dir).expect("mkdir helper");
        for name in ["recipe-v2.toml", "NOTICE", "Cargo.lock"] {
            std::fs::copy(
                checkout.join("core/speech-worker-helper").join(name),
                helper_dir.join(name),
            )
            .expect("copy helper file");
        }
        for target in [
            "linux-x86_64",
            "linux-aarch64",
            "macos-arm64",
            "windows-x86_64",
            "windows-aarch64",
        ] {
            let mdir = scratch
                .path()
                .join(format!("core/distribution/speech-worker/v2/{target}"));
            std::fs::create_dir_all(&mdir).expect("mkdir manifest");
            std::fs::copy(
                checkout.join(format!(
                    "core/distribution/speech-worker/v2/{target}/component-manifest.json"
                )),
                mdir.join("component-manifest.json"),
            )
            .expect("copy manifest");
        }
        let mut drifted =
            std::fs::read_to_string(helper_dir.join("recipe-v2.toml")).expect("read recipe-v2");
        drifted.push_str("\n# drifted comment\n");
        std::fs::write(helper_dir.join("recipe-v2.toml"), drifted).expect("write drifted");
        let drift_err = catalog_source(worker_art, "speech-worker", scratch.path())
            .expect_err("drifted recipe-v2.toml must fail closed against v2 manifests");
        assert!(drift_err.to_string().contains("disagrees"), "{drift_err}");
    }

    #[test]
    fn speech_worker_source_ignores_live_helper_cargo_lock_for_v2_and_v4() {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("repo root");
        for (id, version, recipe_name, targets) in [
            (
                "speech-worker",
                "v2",
                "recipe-v2.toml",
                SPEECH_WORKER_TARGETS,
            ),
            (
                "speech-worker-ko",
                "v4",
                "recipe-v4.toml",
                SPEECH_WORKER_KO_TARGETS,
            ),
        ] {
            let expected = speech_worker_source(checkout, id)
                .unwrap_or_else(|e| panic!("speech_worker_source({id}) failed: {e}"));
            let scratch = tempfile::tempdir().expect("tempdir");
            let helper_dir = scratch.path().join("core/speech-worker-helper");
            std::fs::create_dir_all(&helper_dir).expect("mkdir helper");
            std::fs::copy(
                checkout.join("core/speech-worker-helper").join(recipe_name),
                helper_dir.join(recipe_name),
            )
            .expect("copy recipe");
            for target in targets {
                let mdir = scratch.path().join(format!(
                    "core/distribution/speech-worker/{version}/{target}"
                ));
                std::fs::create_dir_all(&mdir).expect("mkdir manifest");
                std::fs::copy(
                    checkout.join(format!(
                        "core/distribution/speech-worker/{version}/{target}/component-manifest.json"
                    )),
                    mdir.join("component-manifest.json"),
                )
                .expect("copy manifest");
            }

            // Absent Cargo.lock must resolve identically to the committed checkout.
            assert_eq!(
                speech_worker_source(scratch.path(), id).expect("absent Cargo.lock"),
                expected,
                "{id} changed when Cargo.lock was absent"
            );

            // Mutated Cargo.lock must also resolve identically.
            std::fs::write(
                helper_dir.join("Cargo.lock"),
                "# mutated helper Cargo.lock\nversion = 4\n",
            )
            .expect("write mutated Cargo.lock");
            assert_eq!(
                speech_worker_source(scratch.path(), id).expect("mutated Cargo.lock"),
                expected,
                "{id} changed when Cargo.lock was mutated"
            );

            // Negative twin: mutating the recipe still fails closed against manifests.
            let mut drifted =
                std::fs::read_to_string(helper_dir.join(recipe_name)).expect("read recipe");
            drifted.push_str("\n# drifted comment\n");
            std::fs::write(helper_dir.join(recipe_name), drifted).expect("write drifted");
            let drift_err = speech_worker_source(scratch.path(), id)
                .expect_err("drifted recipe must fail closed against component manifests");
            assert!(
                drift_err.to_string().contains("disagrees"),
                "{id}: {drift_err}"
            );
        }
    }

    #[test]
    fn the_catalog_offers_the_packs_the_manifests_do() {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("repo root");
        let offered = |is_pack: fn(&str) -> bool| -> BTreeSet<String> {
            solstone_core_assets::catalog()
                .iter()
                .filter(|row| is_pack(row.unit))
                .map(|row| row.unit.to_owned())
                .collect()
        };

        let mut speech = BTreeSet::new();
        for entry in std::fs::read_dir(checkout.join(SPEECH_PACKS_DIR)).unwrap() {
            let recipe = std::fs::read_to_string(entry.unwrap().path().join("recipe.toml"))
                .unwrap()
                .parse::<toml_edit::DocumentMut>()
                .unwrap();
            speech.insert(recipe["unit"].as_str().unwrap().to_owned());
        }
        // This one is downloaded from its upstream, not the owner origin.
        assert!(speech.remove("cohere-nano-coreml"));
        assert_eq!(speech, offered(solstone_core_assets::is_speech_pack_unit));

        let manifest = std::fs::read(checkout.join(crate::screen_ocr::PACKS_MANIFEST)).unwrap();
        let ocr: BTreeSet<String> = crate::screen_ocr::PacksManifest::load(&manifest)
            .unwrap()
            .packs
            .into_iter()
            .filter(|pack| pack.enabled)
            .map(|pack| pack.unit)
            .collect();
        assert_eq!(ocr, offered(solstone_core_assets::is_ocr_pack_unit));
    }

    #[test]
    fn a_speech_pack_with_two_revisions_is_read_from_its_own() {
        let scratch = tempfile::tempdir().unwrap();
        for revision in ["r1", "r2", "r3"] {
            let dir = scratch.path().join(SPEECH_PACKS_DIR).join(revision);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("recipe.toml"),
                format!("unit = \"speech-new\"\nrevision = \"{revision}\"\n"),
            )
            .unwrap();
        }
        for revision in ["r1", "r2", "r3"] {
            let (dir, ..) = speech_pack_recipe(scratch.path(), "speech-new", revision).unwrap();
            assert_eq!(dir, format!("{SPEECH_PACKS_DIR}/{revision}"));
        }
        let missing = speech_pack_source(scratch.path(), "speech-new", "r4").unwrap_err();
        assert!(
            missing.to_string().contains("disagrees with r4"),
            "{missing}"
        );
        let unknown = speech_pack_source(scratch.path(), "speech-other", "r1").unwrap_err();
        assert!(
            unknown.to_string().contains("unknown speech pack"),
            "{unknown}"
        );
    }

    #[test]
    fn render_runtime_rows_resolves_all_speech_units_across_all_five_desktop_targets() {
        let expected_speech_ids = [
            "speech-indic-600m-ext2",
            "speech-x-asr-zh-en-ext2",
            "speech-pathumma-0.6b-ext2",
            "speech-nara-sar-ext2",
            "speech-perkutut-0.6b-ext2",
            "speech-cohere-nano-ext",
            "speech-ja-haas",
            "speech-worker",
            "speech-worker-ko",
        ];
        for target in [
            "linux-x86_64",
            "linux-aarch64",
            "macos-arm64",
            "windows-x86_64",
            "windows-aarch64",
        ] {
            let rows = render_runtime_rows(target, &[]).expect("render_runtime_rows");
            let coreml = rows.iter().find(|r| r.id == "cohere-nano-coreml");
            assert_eq!(coreml.is_some(), target == "macos-arm64", "{target}");
            if let Some(row) = coreml {
                assert!(
                    row.source
                        .starts_with("FluidInference/cohere-transcribe-2.0-nano-coreml@"),
                    "{}",
                    row.source
                );
                assert_eq!(row.inputs.len(), 22);
            }
            for id in expected_speech_ids {
                // A Mac runs Korean and Vietnamese on Core ML instead.
                if target == "macos-arm64"
                    && matches!(id, "speech-cohere-nano-ext" | "speech-worker-ko")
                {
                    assert!(!rows.iter().any(|r| r.id == id), "{target}/{id}");
                    continue;
                }
                let row = rows
                    .iter()
                    .find(|r| r.id == id)
                    .unwrap_or_else(|| panic!("{target} missing component row {id}"));
                assert!(
                    !row.source.contains("updates.solstone.app"),
                    "{target}/{id} leaked owner origin host: {}",
                    row.source
                );
                if matches!(id, "speech-worker" | "speech-worker-ko") {
                    let version = if id == "speech-worker" { "v2" } else { "v4" };
                    assert!(
                        row.source.contains(&format!(
                            "core/speech-worker-helper/recipe-{version}.toml@sha256:"
                        )),
                        "{target}/speech-worker source missing recipe-{version}.toml: {}",
                        row.source
                    );
                    assert_eq!(row.inputs.len(), 1, "{target}/speech-worker inputs");
                    assert!(
                        row.inputs[0]
                            .name
                            .starts_with(&format!("speech-worker-{version}-{target}")),
                        "{target}/speech-worker wrong archive: {}",
                        row.inputs[0].name
                    );
                }
            }
        }
    }

    #[test]
    fn render_runtime_rows_resolves_all_ocr_pack_units_across_all_five_desktop_targets() {
        let expected_ocr_ids = [
            "ocr-ppocrv5-devanagari",
            "ocr-ppocrv5-korean",
            "ocr-ppocrv5-te",
            "ocr-ppocrv5-th",
            "ocr-ppocrv6-japanese",
            "ocr-solstone-burmese",
            "ocr-solstone-vietnamese",
        ];
        for target in [
            "linux-x86_64",
            "linux-aarch64",
            "macos-arm64",
            "windows-x86_64",
            "windows-aarch64",
        ] {
            let rows = render_runtime_rows(target, &[]).expect("render_runtime_rows");
            for id in expected_ocr_ids {
                let row = rows
                    .iter()
                    .find(|r| r.id == id)
                    .unwrap_or_else(|| panic!("{target} missing OCR pack component row {id}"));
                assert!(
                    !row.source.contains("updates.solstone.app"),
                    "{target}/{id} leaked owner origin host: {}",
                    row.source
                );
                let expected_prefix = match id {
                    "ocr-solstone-burmese" => "https://huggingface.co/solpbc/solstone-ocr-burmese@",
                    "ocr-solstone-vietnamese" => {
                        "https://huggingface.co/solpbc/solstone-ocr-vietnamese@"
                    }
                    "ocr-ppocrv6-japanese" => {
                        "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx@"
                    }
                    _ => "https://huggingface.co/PaddlePaddle/",
                };
                assert!(
                    row.source.starts_with(expected_prefix),
                    "{target}/{id} missing upstream model provenance: {}",
                    row.source
                );
                assert!(
                    row.source
                        .contains("core/screen-ocr-helper/packs.toml@sha256:")
                        && row.source.contains("NOTICE.txt@sha256:")
                        && row.source.contains("Apache-2.0.txt@sha256:"),
                    "{target}/{id} missing manifest/notice/license hashes: {}",
                    row.source
                );
                assert_eq!(row.inputs.len(), 4, "{target}/{id} expected 4 flat members");
            }
        }

        // Negative tamper control: a 1-byte mutation to NOTICE.txt must fail closed.
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("repo root");
        let scratch = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(scratch.path().join("core/screen-ocr-helper")).unwrap();
        std::fs::create_dir_all(scratch.path().join("core/distribution/ocr-packs/te-r1")).unwrap();
        std::fs::copy(
            checkout.join("core/screen-ocr-helper/packs.toml"),
            scratch.path().join("core/screen-ocr-helper/packs.toml"),
        )
        .unwrap();
        std::fs::copy(
            checkout.join("core/distribution/ocr-packs/Apache-2.0.txt"),
            scratch
                .path()
                .join("core/distribution/ocr-packs/Apache-2.0.txt"),
        )
        .unwrap();
        let mut tampered_notice =
            std::fs::read(checkout.join("core/distribution/ocr-packs/te-r1/NOTICE.txt")).unwrap();
        tampered_notice[0] ^= 0x01;
        std::fs::write(
            scratch
                .path()
                .join("core/distribution/ocr-packs/te-r1/NOTICE.txt"),
            tampered_notice,
        )
        .unwrap();
        let te_art = solstone_core_assets::catalog()
            .iter()
            .find(|a| a.unit == "ocr-ppocrv5-te")
            .expect("ocr-ppocrv5-te row");
        let err = catalog_source(te_art, "ocr-ppocrv5-te", scratch.path())
            .expect_err("tampered NOTICE.txt must fail closed");
        assert!(err.to_string().contains("disagrees"), "{err}");

        // The Arabic pack is in the manifest but not offered, so it is refused as
        // dormant rather than as an unknown unit.
        let ar_art = solstone_core_assets::Artifact {
            unit: "ocr-ppocrv5-arabic",
            version: "r1",
            filename: "recognizer.onnx",
            sha256: "0000000000000000000000000000000000000000000000000000000000000000",
            size_bytes: 1,
            upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-arabic/r1/recognizer.onnx",
            origin_key: "assets/ocr-ppocrv5-arabic/r1/recognizer.onnx",
            artifact_key: None,
            platform: None,
            backend: None,
            extracted_binary_sha256: None,
        };
        let ar_err = catalog_source(&ar_art, "ocr-ppocrv5-arabic", checkout)
            .expect_err("dormant ocr-ppocrv5-arabic must fail closed");
        assert!(ar_err.to_string().contains("is dormant"), "{ar_err}");
    }
}
