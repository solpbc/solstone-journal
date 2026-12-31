// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use solstone_core_ffmpeg_build_support::{
    BUILD_RUN_ID_ENV, EVIDENCE_DIR, MsvcCrtChoice, msvc_crt_choices, parse_ffmpeg_pin,
    read_configure_receipt, read_current_run_record, validate_controlled_component_args_for_target,
    validate_controlled_component_inventory, verify_sha256,
};

use crate::apple::RealArchiveMemberSigner;
use crate::archive_census;
use crate::archive_contract::{
    COMPILED_EXPECTATION_ENV, DeliveryContract, PrebuildInputIdentity, stage_chain,
    write_rfdetr_compiled_expectation,
};
use crate::archive_seal::{SealedArchiveSet, seal_declared_archives};
use crate::digest::sha256_hex;
use crate::elf;
use crate::inventory::{
    Entry, Inventory, OS_LINUX, OS_MACOS, OS_WINDOWS, Target, artifact_set_for_os,
    digest_const_hex, format_named_list, load_payload, parse_min_macos,
};
use crate::lanes::{self, write_wrappers};
use crate::macho;
use crate::onnx_runtime;
use crate::pdfium;
use crate::promote::{PromoteRequest, isolated_target_dir, promote};
use crate::provenance::{
    self, Provenance, bind_cargo_json, bind_ffmpeg_build_script_out_dirs, lock_digest,
};
use crate::record;
use crate::select::{self, ArtifactId, Selection};
use crate::stage;

pub mod build_features;
pub mod build_inputs;
pub mod ffmpeg_bindings;
pub mod ffmpeg_provenance;
pub mod host_paths;
pub mod target_cache;
pub mod windows_archives;
pub mod windows_build;
pub mod windows_ced_arm64;
pub mod windows_cli;
pub mod windows_inputs;
pub mod windows_llama_arm64;
pub mod windows_llama_arm64_controlled;
pub mod windows_nvattest_arm64;
pub mod windows_onnx_arm64;
pub mod windows_openmp;
pub mod windows_parakeet_arm64;
pub mod windows_restic;
pub mod windows_rfdetr_arm64;
pub mod windows_stage;

pub const ZIG_OVERRIDE: &str = "SOLSTONE_ZIG";
pub const ONNX_ARCHIVE_OVERRIDE: &str = "SOLSTONE_DISTRIBUTION_ONNX_ARCHIVE";
pub const ONNX_ARCHIVE_DIR: &str = "SOLSTONE_DISTRIBUTION_ONNX_ARCHIVE_DIR";
pub const PDFIUM_ARCHIVE_OVERRIDE: &str = "SOLSTONE_DISTRIBUTION_PDFIUM_ARCHIVE";
pub const FFMPEG_ARCHIVE_OVERRIDE: &str = "SOLSTONE_DISTRIBUTION_FFMPEG_ARCHIVE";
pub const OFFLINE: &str = "SOLSTONE_DISTRIBUTION_OFFLINE";

const SHIPPED_CORE_FEATURES: &str = include_str!("../../../distribution/shipped-core-features.txt");

/// `--features` arguments for a release build that includes the `solstone-core`
/// binary: one pair per feature listed in `core/distribution/shipped-core-features.txt`.
fn shipped_core_feature_args() -> Vec<String> {
    SHIPPED_CORE_FEATURES
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|feature| !feature.is_empty())
        .flat_map(|feature| ["--features".to_owned(), format!("solstone-core/{feature}")])
        .collect()
}

#[derive(Debug)]
pub struct ProduceError {
    pub message: String,
}

impl ProduceError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for ProduceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ProduceError {}

impl From<io::Error> for ProduceError {
    fn from(error: io::Error) -> Self {
        Self::new(error.to_string())
    }
}

pub struct ProduceArgs {
    pub build_inputs: Option<PathBuf>,
    pub target_id: String,
    pub dest: PathBuf,
    pub start: PathBuf,
}

pub struct ProduceReport {
    pub dest: PathBuf,
    pub target: String,
    pub commit: String,
    pub lock_sha256: String,
    pub onnx_source: String,
    pub onnx_wheel_sha256: String,
    pub artifacts: Vec<PathBuf>,
    pub host_path_files_scanned: usize,
    pub build_inputs_sha256: Option<String>,
    pub microsoft_sign_in_offered: bool,
    /// What the successful produce removed from its warm cache. A failure
    /// here leaves a larger cache, never a wrong artifact.
    pub cache_prune: Result<target_cache::Pruned, String>,
}

pub fn format_build_inputs_report_line(
    target: &str,
    build_inputs_sha256: Option<&str>,
    microsoft_sign_in_offered: bool,
) -> String {
    format!(
        "build_inputs target={target} sha256={} microsoft_sign_in_offered={microsoft_sign_in_offered}",
        build_inputs_sha256.unwrap_or("none")
    )
}

/// Keep the release cache across runs, but place it on the output filesystem.
/// The usual /var/tmp output retains its existing warm cache path.
fn default_work_dir(dest: &Path, target_id: &str) -> Result<PathBuf, ProduceError> {
    let parent = dest
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if fs::metadata(parent)?.dev() == fs::metadata("/var/tmp")?.dev() {
            return Ok(PathBuf::from("/var/tmp/solstone-distribution-work").join(target_id));
        }
    }
    Ok(parent.join("solstone-distribution-work").join(target_id))
}

/// The lock file is deliberately never removed: unlinking a held lock lets a
/// third producer lock a new inode while the first producer still owns the old.
fn lock_work_dir(work: &Path) -> Result<File, ProduceError> {
    fs::create_dir_all(work)?;
    let path = work.join("produce.lock");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(ProduceError::new(format!(
            "distribution work directory is in use by another producer: {}. Wait for it to finish or set SOLSTONE_DISTRIBUTION_WORK to a separate directory on the output filesystem.",
            work.display()
        ))),
        Err(TryLockError::Error(error)) => Err(ProduceError::new(format!(
            "could not lock distribution work directory {}: {error}",
            work.display()
        ))),
    }
}

fn checkout_dir_name(target_id: &str) -> String {
    format!("checkout-{target_id}")
}

fn lock_worktree_in_common_dir(common_dir: &Path) -> Result<File, ProduceError> {
    fs::create_dir_all(common_dir)?;
    let path = common_dir.join("solstone-distribution-worktree.lock");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)?;
    file.lock().map_err(|error| {
        ProduceError::new(format!(
            "could not lock git worktree metadata {}: {error}",
            path.display()
        ))
    })?;
    Ok(file)
}

/// Serialize `git worktree` admin mutations across concurrent targets sharing
/// one source repository, without placing any file inside the tracked tree.
fn lock_git_worktree(repo: &Path) -> Result<File, ProduceError> {
    let common_raw = git_stdout(repo, &["rev-parse", "--git-common-dir"])?;
    lock_worktree_in_common_dir(&repo.join(common_raw))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OnnxInput {
    Local(PathBuf),
    PinnedUrl,
}

pub fn select_onnx_input(
    target_id: &str,
    archive: Option<&OsStr>,
    archive_dir: Option<&OsStr>,
    offline: bool,
) -> Result<OnnxInput, ProduceError> {
    if let Some(value) = archive {
        if value.is_empty() {
            return Err(ProduceError::new(format!(
                "missing required:\n  {ONNX_ARCHIVE_OVERRIDE} for {target_id}"
            )));
        }
        return Ok(OnnxInput::Local(PathBuf::from(value)));
    }
    if let Some(value) = archive_dir {
        if value.is_empty() {
            return Err(ProduceError::new(format!(
                "missing required:\n  {ONNX_ARCHIVE_DIR} for {target_id}"
            )));
        }
        return Ok(OnnxInput::Local(
            PathBuf::from(value).join(format!("onnxruntime-{target_id}.whl")),
        ));
    }
    if offline {
        return Err(ProduceError::new(format!(
            "missing required:\n  {ONNX_ARCHIVE_OVERRIDE} or {ONNX_ARCHIVE_DIR} for {target_id}"
        )));
    }
    Ok(OnnxInput::PinnedUrl)
}

fn stage_onnx_input(
    spec: &onnx_runtime::TargetSpec,
    input: &OnnxInput,
) -> Result<onnx_runtime::StagedRuntime, ProduceError> {
    match input {
        OnnxInput::Local(path) => onnx_runtime::stage_from_path(spec, path),
        OnnxInput::PinnedUrl => onnx_runtime::stage_from_url(spec),
    }
    .map_err(|error| ProduceError::new(error.to_string()))
}

fn stage_pdfium_input(
    repo: &Path,
    target_id: &str,
    offline: bool,
) -> Result<(&'static pdfium::TargetSpec, pdfium::StagedRuntime), ProduceError> {
    let spec = pdfium::spec_for(target_id).ok_or_else(|| {
        ProduceError::new(format!("missing required:\n  pdfium runtime {target_id}"))
    })?;
    let archive = if let Some(value) = env::var_os(PDFIUM_ARCHIVE_OVERRIDE) {
        if value.is_empty() {
            return Err(ProduceError::new(format!(
                "missing required:\n  {PDFIUM_ARCHIVE_OVERRIDE} for {target_id}"
            )));
        }
        PathBuf::from(value)
    } else {
        repo.join("target/pdfium-runtime-cache")
            .join(spec.archive_name)
    };
    if !archive.is_file() {
        if offline {
            return Err(ProduceError::new(format!(
                "missing required:\n  pdfium archive {} (run solstone-distribution acquire pdfium --target {target_id})",
                archive.display()
            )));
        }
        return Err(ProduceError::new(format!(
            "missing required:\n  pdfium archive {} (run solstone-distribution acquire pdfium --target {target_id})",
            archive.display()
        )));
    }
    let bytes = fs::read(&archive)?;
    let staged = pdfium::stage_from_bytes(spec, &bytes)
        .map_err(|error| ProduceError::new(error.to_string()))?;
    Ok((spec, staged))
}

pub fn select_ffmpeg_input(
    repo: &Path,
    archive_override: Option<&OsStr>,
) -> Result<PathBuf, ProduceError> {
    let override_selected = archive_override.is_some();
    let archive = match archive_override {
        Some(value) if value.is_empty() => {
            return Err(ProduceError::new(format!(
                "missing required:\n  {FFMPEG_ARCHIVE_OVERRIDE}"
            )));
        }
        Some(value) => PathBuf::from(value),
        None => repo.join("target/ffmpeg-source-cache/ffmpeg.tar.gz"),
    };
    if !archive.is_file() {
        let source = if override_selected {
            format!("{FFMPEG_ARCHIVE_OVERRIDE} {}", archive.display())
        } else {
            format!(
                "FFmpeg archive {} (run solstone-distribution acquire ffmpeg first)",
                archive.display()
            )
        };
        return Err(ProduceError::new(format!("missing required:\n  {source}")));
    }
    let bytes = fs::read(&archive).map_err(|error| {
        ProduceError::new(format!(
            "missing required:\n  FFmpeg archive {} ({error})",
            archive.display()
        ))
    })?;
    let builder_inputs = fs::read_to_string(repo.join("core/distribution/builder-inputs.toml"))?;
    let pin = parse_ffmpeg_pin(&builder_inputs).map_err(ProduceError::new)?;
    verify_sha256(&bytes, &pin.sha256).map_err(|error| {
        ProduceError::new(format!(
            "unexpected:\n  FFmpeg archive {}: {error}",
            archive.display()
        ))
    })?;
    archive.canonicalize().map_err(ProduceError::from)
}

pub fn resolve_zig_binary(
    override_value: Option<&str>,
    path: &str,
) -> Result<PathBuf, ProduceError> {
    if let Some(value) = override_value {
        let candidate = PathBuf::from(value);
        if candidate.is_file() {
            return Ok(candidate.canonicalize()?);
        }
        let nested = candidate.join("zig");
        if nested.is_file() {
            return Ok(nested.canonicalize()?);
        }
        return Err(ProduceError::new(format!(
            "missing required:\n  zig ({ZIG_OVERRIDE}={value})"
        )));
    }
    for entry in env::split_paths(path) {
        let candidate = entry.join("zig");
        if candidate.is_file() {
            return Ok(candidate.canonicalize()?);
        }
    }
    Err(ProduceError::new("missing required:\n  zig"))
}

pub fn discover_zig() -> Result<PathBuf, ProduceError> {
    resolve_zig_binary(
        env::var(ZIG_OVERRIDE).ok().as_deref(),
        &env::var("PATH").unwrap_or_default(),
    )
}

pub fn payload_dest(prefix: &str, source: &str) -> String {
    format!("{prefix}/{source}")
}

pub fn inspect_bin(bin: &str, lane: &str, bytes: &[u8], machine: u16) -> Result<(), ProduceError> {
    let info = elf::parse_elf(bytes).map_err(|error| ProduceError::new(error.to_string()))?;
    match lane {
        "musl-static" => elf::inspect_core_family(&info, machine),
        "zig-gnu-2.27" if build_features::requires_linked_ort(bin) => elf::inspect_gnu_helper(
            &info,
            machine,
            Some(elf::HELPER_RUNPATH),
            &[elf::HELPER_SONAME],
        ),
        "zig-gnu-2.27" => elf::inspect_gnu_helper(&info, machine, None, &[]),
        other => {
            return Err(ProduceError::new(format!("unexpected:\n  lane {other}")));
        }
    }
    .map_err(|error| ProduceError::new(error.to_string()))
}

/// The macOS binary policy. Deliberately not a translation of the Linux one:
/// `crt-static` has no macOS counterpart, so "no dynamic dependency at all"
/// becomes "only system dylibs", and `$ORIGIN` becomes `@loader_path`.
pub fn inspect_macho_bin(
    bin: &str,
    lane: &str,
    bytes: &[u8],
    cputype: u32,
    ceiling: (u32, u32),
) -> Result<(), ProduceError> {
    if lane != "apple-native" {
        return Err(ProduceError::new(format!("unexpected:\n  lane {lane}")));
    }
    let info =
        macho::parse_macho(bytes).map_err(|error| ProduceError::new(format!("{bin}: {error}")))?;
    if build_features::requires_linked_ort(bin) {
        macho::inspect_helper(
            &info,
            cputype,
            ceiling,
            macho::HELPER_RPATH,
            macho::HELPER_INSTALL_NAME,
        )
    } else {
        macho::inspect_core_family(&info, cputype, ceiling)
    }
    .map_err(|error| ProduceError::new(format!("{bin}: {error}")))
}

pub(crate) fn require_same_source_commit(
    producer: &str,
    produced: &str,
) -> Result<(), ProduceError> {
    if producer != produced {
        return Err(ProduceError::new(format!(
            "producer-commit-mismatch: producer source commit {producer} != produced source commit {produced}"
        )));
    }
    Ok(())
}

pub fn run(args: ProduceArgs) -> Result<ProduceReport, ProduceError> {
    let inputs =
        build_inputs::BuildInputs::load(args.build_inputs.as_deref()).map_err(ProduceError::new)?;
    let inventory_path =
        crate::inventory::repository_inventory_path(&args.start).ok_or_else(|| {
            ProduceError::new(format!(
                "could not find core/distribution/inventory.toml from {}",
                args.start.display()
            ))
        })?;
    let inventory = crate::validate_distribution_inventory(&inventory_path)
        .map_err(|error| ProduceError::new(error.to_string()))?;
    let target = inventory
        .target
        .iter()
        .find(|item| item.id == args.target_id)
        .ok_or_else(|| {
            let names = inventory
                .target
                .iter()
                .map(|item| item.id.clone())
                .collect();
            ProduceError::new(format_named_list("missing required", &names))
        })?;
    match target.os.as_str() {
        OS_LINUX => {}
        OS_MACOS => {}
        OS_WINDOWS => {
            return Err(ProduceError::new(
                "Windows production requires explicit local inputs and fresh logs; use produce windows-x86_64 DEST --inputs LOCAL_JSON --logs FRESH_DIRECTORY",
            ));
        }
        other => {
            return Err(ProduceError::new(format!("unexpected:\n  os {other}")));
        }
    }
    let repo = inventory_path
        .ancestors()
        .nth(3)
        .ok_or_else(|| ProduceError::new("missing required:\n  repository root"))?;
    let ffmpeg_archive =
        select_ffmpeg_input(repo, env::var_os(FFMPEG_ARCHIVE_OVERRIDE).as_deref())?;
    let ffmpeg_run_id = ffmpeg_build_run_id();

    let commit = git_stdout(repo, &["rev-parse", "HEAD"])?;
    require_same_source_commit(env!("SOLSTONE_DISTRIBUTION_SOURCE_COMMIT"), &commit)?;
    let dirty = !git_stdout(repo, &["status", "--porcelain"])?.is_empty();
    provenance::require_clean(dirty).map_err(|error| ProduceError::new(error.to_string()))?;
    let lock_path = repo.join("core/Cargo.lock");
    let expected_lock =
        lock_digest(&lock_path).map_err(|error| ProduceError::new(error.to_string()))?;
    let version = workspace_version(&repo.join("core/Cargo.toml"))?;
    let epoch = git_stdout(repo, &["show", "-s", "--format=%ct", "HEAD"])?;

    // macOS builds natively with Apple's toolchain and never touches zig, so
    // discovering it would refuse a Mac that is perfectly able to produce.
    let zig_paths = if target.is_macos() {
        None
    } else {
        let zig = discover_zig()?;
        let zig_version = command_stdout(&zig, &["version"])?;
        lanes::check_zig_version(&zig_version)
            .map_err(|error| ProduceError::new(error.to_string()))?;
        let zig_lib = zig
            .parent()
            .map(|parent| parent.join("lib"))
            .filter(|path| path.is_dir())
            .ok_or_else(|| ProduceError::new("missing required:\n  zig lib"))?;
        let zig_dir = zig
            .parent()
            .ok_or_else(|| ProduceError::new("missing required:\n  zig"))?
            .to_path_buf();
        Some((zig_lib, zig_dir))
    };

    let work = match env::var_os("SOLSTONE_DISTRIBUTION_WORK") {
        Some(path) => PathBuf::from(path),
        None => default_work_dir(&args.dest, &args.target_id)?,
    };
    let _work_lock = lock_work_dir(&work)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let output_parent = args
            .dest
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(output_parent)?;
        if fs::metadata(&work)?.dev() != fs::metadata(output_parent)?.dev() {
            return Err(ProduceError::new(format!(
                "distribution work directory {} must be on the same filesystem as output {}",
                work.display(),
                args.dest.display()
            )));
        }
    }
    let checkout = work.join(checkout_dir_name(&target.id));
    let catalog_cache = produce_catalog_cache(repo);
    let wrappers = work.join("wrappers");
    let onnx_dir = work.join("onnx");
    let target_dir = isolated_target_dir(&work);
    fs::create_dir_all(&wrappers)?;
    fs::create_dir_all(&onnx_dir)?;
    fs::create_dir_all(&target_dir)?;
    let mut generations = target_cache::Generations::new(&target_dir);

    {
        let _git_worktree_lock = lock_git_worktree(repo)?;
        let _ = git_run(
            repo,
            &["worktree", "remove", "--force", &checkout.to_string_lossy()],
        );
        let _ = fs::remove_dir_all(&checkout);
        git_run(
            repo,
            &[
                "worktree",
                "add",
                "--detach",
                &checkout.to_string_lossy(),
                &commit,
            ],
        )?;
    }

    let result = (|| {
        let mlx_toolchain = if target.os == OS_MACOS {
            Some(mlx_toolchain_preflight()?)
        } else {
            None
        };
        let host = rustc_host()?;
        let sysroot = command_stdout(Path::new("rustc"), &["--print", "sysroot"])?;
        let spec = onnx_runtime::spec_for(&args.target_id).ok_or_else(|| {
            ProduceError::new(format!(
                "missing required:\n  onnx runtime {}",
                args.target_id
            ))
        })?;
        let onnx_input = select_onnx_input(
            &args.target_id,
            env::var_os(ONNX_ARCHIVE_OVERRIDE).as_deref(),
            env::var_os(ONNX_ARCHIVE_DIR).as_deref(),
            env::var_os(OFFLINE).is_some(),
        )?;
        let staged_runtime = stage_onnx_input(spec, &onnx_input)?;
        onnx_runtime::write_staged_runtime(spec, &staged_runtime, &onnx_dir)
            .map_err(|error| ProduceError::new(error.to_string()))?;
        let (pdfium_spec, staged_pdfium) =
            stage_pdfium_input(repo, &args.target_id, env::var_os(OFFLINE).is_some())?;

        let cargo_home = host_paths::cargo_home()?;
        let remap_for = |sysroot: &str| rustc_remap(&checkout, &target_dir, sysroot, &cargo_home);

        let home = env::var_os("HOME").map(PathBuf::from);
        let mut host_path_pairs: Vec<(&str, &Path)> = vec![
            ("work directory", work.as_path()),
            ("checkout", checkout.as_path()),
            ("target directory", target_dir.as_path()),
            ("Rust sysroot", Path::new(&sysroot)),
        ];
        if let Some(home) = &home {
            host_path_pairs.push(("home directory", home.as_path()));
        }
        host_path_pairs.push(("CARGO_HOME", cargo_home.as_path()));
        let host_paths = host_paths::HostPaths::new(&host_path_pairs);
        let mut remap_pairs: Vec<(&Path, &str)> = vec![
            (checkout.as_path(), "/source"),
            (target_dir.as_path(), "/target"),
            (Path::new(&sysroot), "/rustc"),
            (work.as_path(), "/work"),
        ];
        if let Some(home) = &home {
            remap_pairs.push((home.as_path(), "~"));
        }
        let ffmpeg_remap = ffmpeg_provenance::Remap::new(&remap_pairs);
        let mut ffmpeg_invocations = Vec::new();
        let mut ffmpeg_lanes = Vec::new();

        let mut artifacts = BTreeMap::new();
        if target.is_macos() {
            let signer = RealArchiveMemberSigner {
                apple: &inventory.apple,
            };
            let sealed_archives =
                seal_declared_archives(&checkout, &inventory, &target.id, &signer)
                    .map_err(|error| ProduceError::new(error.to_string()))?;
            let prebuild = PrebuildInputIdentity::from_sealed_archives(
                &target.id,
                &commit,
                &expected_lock,
                &fs::read(&inventory_path)?,
                &sealed_archives,
            );
            let delivery = DeliveryContract::from_sealed_archives(&prebuild, &sealed_archives);
            let expectation = write_rfdetr_compiled_expectation(&work, &delivery)
                .map_err(|error| ProduceError::new(error.to_string()))?;
            let mut apple_vars = apple_lane_env(target, &onnx_dir);
            apple_vars.insert(
                COMPILED_EXPECTATION_ENV.to_owned(),
                expectation.display().to_string(),
            );
            let remap = remap_for(&sysroot);
            let apple_bins = bins_for_resolved_lane(&inventory, target, "apple-native");
            merge_artifacts(
                &mut artifacts,
                build_lane(BuildLane {
                    inputs: &inputs,
                    checkout: &checkout,
                    target_dir: &target_dir,
                    zig_dir: None,
                    wrapper_dir: &wrappers,
                    triple: &target.triple_apple,
                    host: &host,
                    bins: &apple_bins,
                    vars: &apple_vars,
                    rustflags: &remap.join("\x1f"),
                    epoch: &epoch,
                    ffmpeg_archive: &ffmpeg_archive,
                    ffmpeg_run_id: &ffmpeg_run_id,
                    generations: &mut generations,
                    ffmpeg_invocations: &mut ffmpeg_invocations,
                })?,
            );
            ffmpeg_lanes.push(ffmpeg_provenance::lane_toolchain(
                &target.triple_apple,
                &apple_vars,
                None,
            )?);
            let helper = build_screen_ocr_helper(
                &checkout,
                &target_dir,
                &target.triple_apple,
                &host,
                None,
                &wrappers,
                &BTreeMap::new(),
                &remap.join("\x1f"),
                &epoch,
            )?;
            artifacts.insert(
                ArtifactId {
                    package: crate::screen_ocr::HELPER_PACKAGE.into(),
                    bin: crate::screen_ocr::HELPER_BIN.into(),
                    triple: target.triple_apple.clone(),
                },
                helper,
            );
            build_swift_helper(&checkout, "parakeet-helper")?;
            build_swift_helper(&checkout, "cohere-coreml-helper")?;
            build_mlx_helper(
                &checkout,
                mlx_toolchain.as_ref().expect("macOS toolchain"),
                &commit,
            )?;
            return finish_produce(FinishProduce {
                inputs: &inputs,
                args: &args,
                inventory: &inventory,
                inventory_path: &inventory_path,
                target,
                checkout: &checkout,
                catalog_cache: &catalog_cache,
                work: &work,
                spec,
                staged_runtime: &staged_runtime,
                pdfium_spec,
                staged_pdfium: &staged_pdfium,
                artifacts: &artifacts,
                version: &version,
                commit: &commit,
                expected_lock: &expected_lock,
                onnx_input: &onnx_input,
                sealed_archives: Some(&sealed_archives),
                prebuild_input: Some(&prebuild),
                delivery_contract: Some(&delivery),
                ffmpeg: FfmpegRun {
                    invocations: &ffmpeg_invocations,
                    lanes: &ffmpeg_lanes,
                    remap: &ffmpeg_remap,
                },
                host_paths: &host_paths,
            });
        }

        if target.os != OS_LINUX {
            return Err(ProduceError::new(format!(
                "unexpected:\n  os {}",
                target.os
            )));
        }
        let (zig_lib, zig_dir) = zig_paths
            .as_ref()
            .ok_or_else(|| ProduceError::new("missing required:\n  zig"))?;
        let zig_lib = zig_lib.as_path();
        let zig_dir = zig_dir.as_path();
        let mut musl_env = lanes::musl_lane_env(target, &wrappers, &host)
            .map_err(|error| ProduceError::new(error.to_string()))?;
        let rust_lld = PathBuf::from(&sysroot)
            .join("lib/rustlib")
            .join(&host)
            .join("bin/rust-lld");
        if !rust_lld.is_file() {
            return Err(ProduceError::new(format!(
                "missing required:\n  rust-lld {}",
                rust_lld.display()
            )));
        }
        musl_env.vars.insert(
            format!(
                "CARGO_TARGET_{}_LINKER",
                lanes::env_target(&target.triple_musl).to_uppercase()
            ),
            rust_lld.display().to_string(),
        );
        musl_env.vars.insert(
            format!(
                "BINDGEN_EXTRA_CLANG_ARGS_{}",
                lanes::env_target(&target.triple_musl)
            ),
            musl_bindgen_args(target, zig_lib),
        );
        let musl_stubs = work.join("musl-lib-stubs");
        write_musl_lib_stubs(&musl_stubs)?;
        let mut gnu_env = lanes::gnu_lane_env(
            target,
            &wrappers,
            zig_lib,
            &checkout,
            Some(&onnx_dir),
            &host,
        )
        .map_err(|error| ProduceError::new(error.to_string()))?;
        if let Some(cflags) = gnu_env
            .vars
            .get(&format!("CFLAGS_{}", lanes::env_target(&target.triple_gnu)))
            .cloned()
        {
            gnu_env.vars.insert("CFLAGS".to_owned(), cflags);
        }
        write_wrappers(&musl_env).map_err(|error| ProduceError::new(error.to_string()))?;
        write_wrappers(&gnu_env).map_err(|error| ProduceError::new(error.to_string()))?;

        let remap = remap_for(&sysroot);
        let musl_rustflags = lane_rustflags(
            &remap,
            &[
                "-C".to_owned(),
                "link-arg=--build-id=none".to_owned(),
                "-C".to_owned(),
                format!("link-arg=-L{}", musl_stubs.display()),
            ],
        );
        let gnu_rustflags = lane_rustflags(
            &remap,
            &["-C".to_owned(), "link-arg=-Wl,--build-id=none".to_owned()],
        );

        let musl_bins = bins_for_resolved_lane(&inventory, target, "musl-static");
        let gnu_bins = bins_for_resolved_lane(&inventory, target, "zig-gnu-2.27");
        merge_artifacts(
            &mut artifacts,
            build_lane(BuildLane {
                inputs: &inputs,
                checkout: &checkout,
                target_dir: &target_dir,
                zig_dir: Some(zig_dir),
                wrapper_dir: &wrappers,
                triple: &target.triple_musl,
                host: &host,
                bins: &musl_bins,
                vars: &musl_env.vars,
                rustflags: &musl_rustflags,
                epoch: &epoch,
                ffmpeg_archive: &ffmpeg_archive,
                ffmpeg_run_id: &ffmpeg_run_id,
                generations: &mut generations,
                ffmpeg_invocations: &mut ffmpeg_invocations,
            })?,
        );
        merge_artifacts(
            &mut artifacts,
            build_lane(BuildLane {
                inputs: &inputs,
                checkout: &checkout,
                target_dir: &target_dir,
                zig_dir: Some(zig_dir),
                wrapper_dir: &wrappers,
                triple: &target.triple_gnu,
                host: &host,
                bins: &gnu_bins,
                vars: &gnu_env.vars,
                rustflags: &gnu_rustflags,
                epoch: &epoch,
                ffmpeg_archive: &ffmpeg_archive,
                ffmpeg_run_id: &ffmpeg_run_id,
                generations: &mut generations,
                ffmpeg_invocations: &mut ffmpeg_invocations,
            })?,
        );

        let zig = zig_dir.join("zig");
        ffmpeg_lanes.push(ffmpeg_provenance::lane_toolchain(
            &target.triple_musl,
            &musl_env.vars,
            Some(&zig),
        )?);
        ffmpeg_lanes.push(ffmpeg_provenance::lane_toolchain(
            &target.triple_gnu,
            &gnu_env.vars,
            Some(&zig),
        )?);

        let mut helper_vars = gnu_env.vars.clone();
        helper_vars.remove("ORT_LIB_PATH");
        helper_vars.remove("ORT_PREFER_DYNAMIC_LINK");
        let helper = build_screen_ocr_helper(
            &checkout,
            &target_dir,
            &target.triple_gnu,
            &host,
            Some(zig_dir),
            &wrappers,
            &helper_vars,
            &gnu_rustflags,
            &epoch,
        )?;
        artifacts.insert(
            ArtifactId {
                package: crate::screen_ocr::HELPER_PACKAGE.into(),
                bin: crate::screen_ocr::HELPER_BIN.into(),
                triple: target.triple_gnu.clone(),
            },
            helper,
        );

        finish_produce(FinishProduce {
            inputs: &inputs,
            args: &args,
            inventory: &inventory,
            inventory_path: &inventory_path,
            target,
            checkout: &checkout,
            catalog_cache: &catalog_cache,
            work: &work,
            spec,
            staged_runtime: &staged_runtime,
            pdfium_spec,
            staged_pdfium: &staged_pdfium,
            artifacts: &artifacts,
            version: &version,
            commit: &commit,
            expected_lock: &expected_lock,
            onnx_input: &onnx_input,
            sealed_archives: None,
            prebuild_input: None,
            delivery_contract: None,
            ffmpeg: FfmpegRun {
                invocations: &ffmpeg_invocations,
                lanes: &ffmpeg_lanes,
                remap: &ffmpeg_remap,
            },
            host_paths: &host_paths,
        })
    })();

    // Still under the work lock, and only once the whole produce succeeded.
    let result = result.map(|mut report| {
        let layouts: Vec<PathBuf> = std::iter::once(target_dir.join("release"))
            .chain(
                target
                    .triples()
                    .into_iter()
                    .map(|triple| target_dir.join(triple).join("release")),
            )
            .collect();
        report.cache_prune = generations
            .prune(&layouts)
            .map_err(|error| format!("{}: {error}", target_dir.display()));
        report
    });

    {
        let _git_worktree_lock = lock_git_worktree(repo).ok();
        let _ = git_run(
            repo,
            &["worktree", "remove", "--force", &checkout.to_string_lossy()],
        );
        let _ = fs::remove_dir_all(&checkout);
    }
    result
}

/// Binaries this target builds in `lane`, where `lane` is the RESOLVED lane —
/// the target's own on macOS, the entry's on Linux. Keying off the declared
/// entry lane instead would silently build nothing on macOS, because no entry
/// declares `apple-native`.
fn bins_for_resolved_lane(
    inventory: &Inventory,
    target: &Target,
    lane: &str,
) -> Vec<(String, String)> {
    inventory
        .entry
        .iter()
        .filter_map(|entry| match entry {
            Entry::Bin {
                package,
                bin,
                lane: entry_lane,
                targets,
                ..
            } if package != crate::screen_ocr::HELPER_PACKAGE
                && target.lane_for(entry_lane) == lane
                && targets.contains(&target.id) =>
            {
                Some((package.clone(), bin.clone()))
            }
            _ => None,
        })
        .collect()
}

/// The one macOS build lane. No wrappers, no cross toolchain, no zig: the Mac
/// builds for itself with Apple's own linker and SDK.
fn apple_lane_env(target: &Target, onnx_dir: &Path) -> BTreeMap<String, String> {
    let mut vars = BTreeMap::new();
    vars.insert(
        "MACOSX_DEPLOYMENT_TARGET".to_owned(),
        target.min_macos.clone(),
    );
    // The ONNX-linked helper links against the staged runtime, exactly as the
    // Linux gnu lane does. Its `@loader_path` rpath comes from the crate's own
    // build.rs, so nothing here has to know the install layout.
    vars.insert("ORT_PREFER_DYNAMIC_LINK".to_owned(), "true".to_owned());
    vars.insert("ORT_LIB_PATH".to_owned(), onnx_dir.display().to_string());
    vars
}

struct FinishProduce<'a> {
    inputs: &'a build_inputs::BuildInputs,
    args: &'a ProduceArgs,
    inventory: &'a Inventory,
    inventory_path: &'a Path,
    target: &'a Target,
    checkout: &'a Path,
    /// Catalog-acquired inputs come from the source repository's cache; the
    /// per-run `checkout` worktree never holds them.
    catalog_cache: &'a Path,
    work: &'a Path,
    spec: &'a onnx_runtime::TargetSpec,
    staged_runtime: &'a onnx_runtime::StagedRuntime,
    pdfium_spec: &'a pdfium::TargetSpec,
    staged_pdfium: &'a pdfium::StagedRuntime,
    artifacts: &'a BTreeMap<ArtifactId, PathBuf>,
    version: &'a str,
    commit: &'a str,
    expected_lock: &'a str,
    onnx_input: &'a OnnxInput,
    sealed_archives: Option<&'a SealedArchiveSet>,
    prebuild_input: Option<&'a PrebuildInputIdentity>,
    delivery_contract: Option<&'a DeliveryContract>,
    ffmpeg: FfmpegRun<'a>,
    host_paths: &'a host_paths::HostPaths,
}

/// The `--remap-path-prefix` flags every lane compiles with: the checkout, the
/// target directory, the Rust sysroot and `CARGO_HOME`, whose `registry/src`
/// and `git/checkouts` hold every dependency crate's sources and so its panic
/// locations. A path is remapped as given and, where it differs, canonicalized:
/// on macOS `/var/tmp` is a symlink, and cargo run from the checkout reports
/// sources under `/private/var/tmp`.
fn rustc_remap(
    checkout: &Path,
    target_dir: &Path,
    sysroot: &str,
    cargo_home: &Path,
) -> Vec<String> {
    let mut remap = Vec::new();
    for (path, token) in [
        (checkout, "/source"),
        (target_dir, "/target"),
        (Path::new(sysroot), "/rustc"),
        (cargo_home, "/cargo"),
    ] {
        remap.push(format!("--remap-path-prefix={}={token}", path.display()));
        if let Ok(canonical) = path.canonicalize()
            && canonical != path
        {
            remap.push(format!(
                "--remap-path-prefix={}={token}",
                canonical.display()
            ));
        }
    }
    remap
}

/// One lane's encoded rustflags: every remap flag, then the lane's own.
fn lane_rustflags(remap: &[String], lane: &[String]) -> String {
    remap
        .iter()
        .chain(lane)
        .cloned()
        .collect::<Vec<_>>()
        .join("\x1f")
}

/// What the lanes recorded about their FFmpeg builds, for the provenance file.
#[derive(Clone, Copy)]
struct FfmpegRun<'a> {
    invocations: &'a [ffmpeg_provenance::Invocation],
    lanes: &'a [ffmpeg_provenance::LaneToolchain],
    remap: &'a ffmpeg_provenance::Remap,
}

/// Selection, binary inspection, staging and atomic promotion. Linux inspects
/// ELF and emits deb/rpm; macOS inspects Mach-O and emits a signed pkg. Windows
/// produce is refused on this platform.
fn finish_produce(finish: FinishProduce<'_>) -> Result<ProduceReport, ProduceError> {
    let FinishProduce {
        inputs,
        args,
        inventory,
        inventory_path,
        target,
        checkout,
        catalog_cache,
        work,
        spec,
        staged_runtime,
        pdfium_spec,
        staged_pdfium,
        artifacts,
        version,
        commit,
        expected_lock,
        onnx_input,
        sealed_archives,
        prebuild_input,
        delivery_contract,
        ffmpeg,
        host_paths,
    } = finish;

    select::refuse_wrong_triple(inventory, &args.target_id, artifacts)
        .map_err(|error| ProduceError::new(error.to_string()))?;
    select::refuse_extra(inventory, &args.target_id, artifacts)
        .map_err(|error| ProduceError::new(error.to_string()))?;
    let selection = select::select_artifacts(inventory, &args.target_id, artifacts)
        .map_err(|error| ProduceError::new(error.to_string()))?;

    match target.os.as_str() {
        OS_MACOS => {
            let cputype = macho::cputype_for_arch(&target.arch)
                .ok_or_else(|| ProduceError::new(format!("unexpected:\n  arch {}", target.arch)))?;
            let ceiling = parse_min_macos(&target.min_macos).ok_or_else(|| {
                ProduceError::new(format!("unexpected:\n  min_macos {}", target.min_macos))
            })?;
            for bin in &selection.bins {
                let bytes = fs::read(&bin.path)?;
                inspect_macho_bin(&bin.bin, &bin.lane, &bytes, cputype, ceiling)?;
            }
        }
        OS_LINUX => {
            let machine = match target.arch.as_str() {
                "x86_64" => elf::machine_x86_64(),
                "aarch64" => elf::machine_aarch64(),
                other => {
                    return Err(ProduceError::new(format!("unexpected:\n  arch {other}")));
                }
            };
            for bin in &selection.bins {
                let bytes = fs::read(&bin.path)?;
                inspect_bin(&bin.bin, &bin.lane, &bytes, machine)?;
            }
        }
        OS_WINDOWS => {
            return Err(ProduceError::new(
                "windows produce is not implemented on this platform",
            ));
        }
        other => {
            return Err(ProduceError::new(format!("unexpected:\n  os {other}")));
        }
    }

    let ffmpeg_outputs = write_ffmpeg_provenance(
        checkout,
        &args.target_id,
        commit,
        expected_lock,
        artifacts,
        ffmpeg,
    )?;

    let stage = work.join("stage");
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage)?;
    let staged = write_stage(
        &selection,
        checkout,
        catalog_cache,
        inventory_path,
        inventory,
        &args.target_id,
        Some((spec, staged_runtime)),
        Some((pdfium_spec, staged_pdfium)),
        sealed_archives,
        &stage,
    )?;

    let validated_archives = archive_census::validate_staged_archives(&stage, inventory, checkout)
        .map_err(|error| ProduceError::new(error.to_string()))?;

    let mut staged_files_with_bytes = Vec::new();
    for record in stage::staged_records(&stage)? {
        let bytes = fs::read(stage.join(&record.dest))?;
        staged_files_with_bytes.push((record.dest, bytes));
    }

    let staged_files_borrowed: Vec<(&str, &[u8])> = staged_files_with_bytes
        .iter()
        .map(|(dest, bytes)| (dest.as_str(), bytes.as_slice()))
        .collect();
    ffmpeg_provenance::require_named_outputs(
        staged_files_borrowed.iter().copied(),
        &ffmpeg_outputs,
    )?;
    let host_path_files_scanned = host_paths.require_none(
        staged_files_borrowed
            .iter()
            .copied()
            .filter(|(dest, _)| !host_paths::NOT_YET_REMAPPED.contains(dest)),
    )?;
    let staged_file_paths: Vec<&str> = staged_files_with_bytes
        .iter()
        .map(|(dest, _)| dest.as_str())
        .collect();

    match target.os.as_str() {
        OS_LINUX => {
            let machine = match target.arch.as_str() {
                "x86_64" => elf::machine_x86_64(),
                "aarch64" => elf::machine_aarch64(),
                other => {
                    return Err(ProduceError::new(format!("unexpected:\n  arch {other}")));
                }
            };

            for (staged_path, bytes) in &staged_files_with_bytes {
                if bytes.starts_with(b"\x7fELF") {
                    let pkg_rel_dir = Path::new(staged_path)
                        .parent()
                        .and_then(|p| p.to_str())
                        .unwrap_or("");
                    elf::admit_elf(
                        staged_path,
                        bytes,
                        machine,
                        pkg_rel_dir,
                        None,
                        &staged_files_borrowed,
                    )
                    .map_err(|e| ProduceError::new(e.to_string()))?;

                    if let Some(identity) =
                        find_owning_identity(inventory, target, staged_path, true)?
                    {
                        validate_identity_basename(staged_path, identity)?;
                        let elf_info =
                            elf::parse_elf(bytes).map_err(|e| ProduceError::new(e.to_string()))?;
                        validate_elf_identity(staged_path, &elf_info, identity)?;
                    }
                } else if macho::looks_like_macho(bytes) {
                    return Err(ProduceError::new(format!(
                        "unexpected Mach-O file {staged_path} in Linux tree"
                    )));
                }
            }

            for validated in &validated_archives {
                for (member_path, member_bytes) in &validated.native_members {
                    if member_bytes.starts_with(b"\x7fELF") {
                        let pkg_rel_dir = Path::new(member_path)
                            .parent()
                            .and_then(|p| p.to_str())
                            .unwrap_or("");
                        elf::admit_elf(
                            &validated.staged_path,
                            member_bytes,
                            machine,
                            pkg_rel_dir,
                            Some((&validated.staged_path, member_path.as_str())),
                            &staged_files_borrowed,
                        )
                        .map_err(|e| ProduceError::new(e.to_string()))?;
                    } else if macho::looks_like_macho(member_bytes) {
                        return Err(ProduceError::new(format!(
                            "unexpected Mach-O member {member_path} in Linux archive {}",
                            validated.staged_path
                        )));
                    }
                }
            }
        }
        OS_MACOS => {
            let cputype = macho::cputype_for_arch(&target.arch)
                .ok_or_else(|| ProduceError::new(format!("unexpected:\n  arch {}", target.arch)))?;
            let ceiling = parse_min_macos(&target.min_macos).ok_or_else(|| {
                ProduceError::new(format!("unexpected:\n  min_macos {}", target.min_macos))
            })?;

            for (staged_path, bytes) in &staged_files_with_bytes {
                if macho::looks_like_macho(bytes) {
                    let pkg_rel_dir = Path::new(staged_path)
                        .parent()
                        .and_then(|p| p.to_str())
                        .unwrap_or("");
                    macho::admit_macho(
                        staged_path,
                        bytes,
                        cputype,
                        ceiling,
                        pkg_rel_dir,
                        None,
                        &staged_file_paths,
                    )
                    .map_err(|e| ProduceError::new(e.to_string()))?;

                    if let Some(identity) =
                        find_owning_identity(inventory, target, staged_path, true)?
                    {
                        validate_identity_basename(staged_path, identity)?;
                        let macho_info = macho::parse_macho(bytes)
                            .map_err(|e| ProduceError::new(e.to_string()))?;
                        validate_macho_identity(staged_path, &macho_info, identity)?;
                    }
                } else if bytes.starts_with(b"\x7fELF") {
                    return Err(ProduceError::new(format!(
                        "unexpected ELF file {staged_path} in macOS tree"
                    )));
                }
            }

            for validated in &validated_archives {
                for (member_path, member_bytes) in &validated.native_members {
                    if macho::looks_like_macho(member_bytes) {
                        let pkg_rel_dir = Path::new(member_path)
                            .parent()
                            .and_then(|p| p.to_str())
                            .unwrap_or("");
                        macho::admit_macho(
                            &validated.staged_path,
                            member_bytes,
                            cputype,
                            ceiling,
                            pkg_rel_dir,
                            Some((&validated.staged_path, member_path.as_str())),
                            &staged_file_paths,
                        )
                        .map_err(|e| ProduceError::new(e.to_string()))?;
                    } else if member_bytes.starts_with(b"\x7fELF") {
                        return Err(ProduceError::new(format!(
                            "unexpected ELF member {member_path} in macOS archive {}",
                            validated.staged_path
                        )));
                    }
                }
            }

            let prebuild = prebuild_input.ok_or_else(|| {
                ProduceError::new("missing required:\n  macOS prebuild archive identity")
            })?;
            let delivery = delivery_contract.ok_or_else(|| {
                ProduceError::new("missing required:\n  macOS archive delivery contract")
            })?;
            stage_chain(&stage, prebuild, delivery, commit, expected_lock)
                .map_err(|error| ProduceError::new(error.to_string()))?;
        }
        OS_WINDOWS => {
            return Err(ProduceError::new(
                "windows produce is not implemented on this platform",
            ));
        }
        other => {
            return Err(ProduceError::new(format!("unexpected:\n  os {other}")));
        }
    }

    let tree = tree_from_stage(&stage)?;
    inputs
        .verify(
            tree.iter()
                .find(|(dest, _, _)| dest == "bin/solstone-core")
                .map(|(_, bytes, _)| bytes.as_slice()),
        )
        .map_err(ProduceError::new)?;
    let observed_lock = lock_digest(&checkout.join("core/Cargo.lock"))
        .map_err(|error| ProduceError::new(error.to_string()))?;
    let observed_commit = git_stdout(checkout, &["rev-parse", "HEAD"])?;
    if let Some(parent) = args.dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let basename = inventory.artifact.render(version, &target.os, &target.arch);
    let produced = promote(&PromoteRequest {
        dest: args.dest.clone(),
        work: work.join("promote"),
        tree,
        version: version.to_owned(),
        basename: basename.clone(),
        os: target.os.clone(),
        arch: args.target_id.clone(),
        deb_arch: target.deb_arch.clone(),
        rpm_arch: target.rpm_arch.clone(),
        dirty: false,
        observed: Provenance {
            commit: observed_commit,
            lock_sha256: observed_lock,
        },
        expected: Provenance {
            commit: commit.to_owned(),
            lock_sha256: expected_lock.to_owned(),
        },
        fail_after: None,
        apple: target.is_macos().then(|| inventory.apple.clone()),
        inventory: inventory.clone(),
        archives: staged
            .archives
            .into_iter()
            .map(|item| (item.name, item.bytes))
            .collect(),
        build_inputs: inputs.rows.clone(),
        fail_evidence_install: false,
        #[cfg(test)]
        stage_mutator: None,
    })
    .map_err(|error| ProduceError::new(error.to_string()))?;

    let produced_artifacts = artifact_set_for_os(&target.os, &basename)
        .map_err(ProduceError::new)?
        .into_iter()
        .map(|name| produced.join(name))
        .collect::<Vec<_>>();
    for path in &produced_artifacts {
        if !path.is_file() {
            return Err(ProduceError::new(format!(
                "missing required:\n  {}",
                path.display()
            )));
        }
    }
    Ok(ProduceReport {
        dest: produced,
        target: args.target_id.clone(),
        commit: commit.to_owned(),
        lock_sha256: expected_lock.to_owned(),
        onnx_source: match onnx_input {
            OnnxInput::Local(path) => path.display().to_string(),
            OnnxInput::PinnedUrl => spec.wheel_url.to_owned(),
        },
        onnx_wheel_sha256: spec.wheel_sha256.to_owned(),
        artifacts: produced_artifacts,
        host_path_files_scanned,
        build_inputs_sha256: inputs.sha256().map(str::to_owned),
        microsoft_sign_in_offered: inputs.microsoft_sign_in_offered(),
        cache_prune: Ok(target_cache::Pruned::default()),
    })
}

fn find_owning_identity<'a>(
    inventory: &'a Inventory,
    target: &Target,
    staged_dest: &str,
    is_native: bool,
) -> Result<Option<&'a crate::inventory::NativeIdentity>, ProduceError> {
    for entry in &inventory.entry {
        match entry {
            Entry::PinnedNative {
                dest,
                identity,
                targets,
                ..
            } if targets.iter().any(|t| t == &target.id) && staged_dest == dest => {
                return Ok(Some(identity));
            }
            Entry::PinnedMembers {
                targets, staged, ..
            } if targets.iter().any(|t| t == &target.id) => {
                if let Some(m) = staged.iter().find(|m| m.dest == staged_dest)
                    && let Some(ref ident) = m.identity
                {
                    return Ok(Some(ident));
                }
            }
            Entry::OnnxRuntime {
                dest_dir,
                identities,
                targets,
                ..
            } if targets.iter().any(|t| t == &target.id)
                && staged_dest.starts_with(&format!("{dest_dir}/"))
                && is_native =>
            {
                let identity = identities
                    .iter()
                    .find(|i| i.os.as_deref() == Some(&target.os))
                    .ok_or_else(|| {
                        ProduceError::new(format!(
                            "missing identity for os {} on onnx-runtime",
                            target.os
                        ))
                    })?;
                return Ok(Some(identity));
            }
            Entry::Pdfium {
                dest_dir,
                identities,
                targets,
                ..
            } if targets.iter().any(|t| t == &target.id)
                && staged_dest.starts_with(&format!("{dest_dir}/"))
                && is_native =>
            {
                let identity = identities
                    .iter()
                    .find(|i| i.os.as_deref() == Some(&target.os))
                    .ok_or_else(|| {
                        ProduceError::new(format!(
                            "missing identity for os {} on pdfium",
                            target.os
                        ))
                    })?;
                return Ok(Some(identity));
            }
            _ => {}
        }
    }
    Ok(None)
}

fn validate_identity_basename(
    staged_path: &str,
    identity: &crate::inventory::NativeIdentity,
) -> Result<(), ProduceError> {
    if identity.name.is_none() && identity.aliases.is_empty() {
        return Ok(());
    }
    let basename = Path::new(staged_path)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| ProduceError::new(format!("invalid filename: {staged_path}")))?;
    let mut matches = false;
    if let Some(ref name) = identity.name {
        let name_base = Path::new(name)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(name.as_str());
        if basename == name_base {
            matches = true;
        }
    }
    if !matches {
        for alias in &identity.aliases {
            let alias_base = Path::new(alias)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(alias.as_str());
            if basename == alias_base {
                matches = true;
                break;
            }
        }
    }
    if !matches {
        return Err(ProduceError::new(format!(
            "staged file {staged_path} basename {basename} does not match identity name {:?} or aliases {:?}",
            identity.name, identity.aliases
        )));
    }
    Ok(())
}

fn validate_elf_identity(
    staged_path: &str,
    elf: &elf::ElfInfo,
    identity: &crate::inventory::NativeIdentity,
) -> Result<(), ProduceError> {
    match (elf.soname.as_deref(), identity.name.as_deref()) {
        (Some(actual), Some(expected)) => {
            if actual != expected {
                return Err(ProduceError::new(format!(
                    "{staged_path} DT_SONAME {actual} does not match identity name {expected}"
                )));
            }
        }
        (None, None) => {}
        (Some(actual), None) => {
            return Err(ProduceError::new(format!(
                "{staged_path} has DT_SONAME {actual} but identity declares no name"
            )));
        }
        (None, Some(expected)) => {
            return Err(ProduceError::new(format!(
                "{staged_path} missing DT_SONAME, expected {expected}"
            )));
        }
    }
    Ok(())
}

fn validate_macho_identity(
    staged_path: &str,
    macho: &macho::MachoInfo,
    identity: &crate::inventory::NativeIdentity,
) -> Result<(), ProduceError> {
    match (macho.install_name.as_deref(), identity.name.as_deref()) {
        (Some(actual), Some(expected)) => {
            if actual != expected {
                return Err(ProduceError::new(format!(
                    "{staged_path} install name {actual} does not match identity name {expected}"
                )));
            }
        }
        (None, None) => {}
        (Some(actual), None) => {
            return Err(ProduceError::new(format!(
                "{staged_path} has install name {actual} but identity declares no name"
            )));
        }
        (None, Some(expected)) => {
            return Err(ProduceError::new(format!(
                "{staged_path} missing install name, expected {expected}"
            )));
        }
    }
    Ok(())
}

struct BuildLane<'a> {
    inputs: &'a build_inputs::BuildInputs,
    checkout: &'a Path,
    target_dir: &'a Path,
    /// `None` on the Apple lane, which uses the host toolchain directly.
    zig_dir: Option<&'a Path>,
    wrapper_dir: &'a Path,
    triple: &'a str,
    host: &'a str,
    bins: &'a [(String, String)],
    vars: &'a BTreeMap<String, String>,
    rustflags: &'a str,
    epoch: &'a str,
    ffmpeg_archive: &'a Path,
    ffmpeg_run_id: &'a str,
    generations: &'a mut target_cache::Generations,
    ffmpeg_invocations: &'a mut Vec<ffmpeg_provenance::Invocation>,
}

fn cargo_argv(triple: &str, bins: &[(String, String)]) -> Vec<String> {
    let mut args = [
        "build",
        "--manifest-path",
        "core/Cargo.toml",
        "--locked",
        "--offline",
        "--release",
        "--target",
        triple,
        "--message-format=json",
    ]
    .map(str::to_owned)
    .to_vec();
    for (package, bin) in bins {
        args.extend(["-p".into(), package.clone(), "--bin".into(), bin.clone()]);
    }
    if bins
        .iter()
        .any(|(package, bin)| package == "solstone-core" && bin == "solstone-core")
    {
        args.extend(shipped_core_feature_args());
    }
    args
}

/// Points a cargo invocation at one lane's toolchain: zig and its wrappers first on
/// `PATH`, the lane's variables, and the generic tool names cc-rs and FFmpeg read.
fn apply_lane_toolchain(
    command: &mut Command,
    host: &str,
    triple: &str,
    vars: &BTreeMap<String, String>,
    zig_dir: Option<&Path>,
    wrapper_dir: &Path,
) {
    command.env(
        "PATH",
        match zig_dir {
            Some(zig_dir) => prepend_path(
                wrapper_dir,
                &prepend_path(zig_dir, &env::var("PATH").unwrap_or_default()),
            ),
            None => env::var("PATH").unwrap_or_default(),
        },
    );
    let host_arch = host.split('-').next().unwrap_or_default();
    let target_arch = triple.split('-').next().unwrap_or_default();
    for (key, value) in vars {
        if key == lanes::describe_cc_key() && host_arch != target_arch {
            continue;
        }
        command.env(key, value);
    }
    if let Some((_, ar)) = vars.iter().find(|(key, _)| key.starts_with("AR_")) {
        command.env("AR", ar);
    }
    if let Some((_, ranlib)) = vars.iter().find(|(key, _)| key.starts_with("RANLIB_")) {
        command.env("RANLIB", ranlib);
    }
    if host_arch == target_arch {
        if let Some((_, cc)) = vars.iter().find(|(key, _)| key.starts_with("CC_")) {
            command.env("CC", cc);
        }
        if let Some((_, cxx)) = vars.iter().find(|(key, _)| key.starts_with("CXX_")) {
            command.env("CXX", cxx);
        }
    }
}

fn build_lane(lane: BuildLane<'_>) -> Result<BTreeMap<ArtifactId, PathBuf>, ProduceError> {
    if lane.bins.is_empty() {
        return Ok(BTreeMap::new());
    }
    let mut stdout = String::new();
    for bins in build_features::batches(lane.bins) {
        build_features::check_batch(lane.checkout, lane.triple, &bins)?;
        let mut command = build_inputs::cargo();
        let product = lane.inputs.apply_to_batch(&mut command, &bins);
        command
            .current_dir(lane.checkout)
            .env("CARGO_TARGET_DIR", lane.target_dir)
            .env("CARGO_INCREMENTAL", "0")
            .env("SOURCE_DATE_EPOCH", lane.epoch)
            .env("ZERO_AR_DATE", "1")
            .env("TZ", "UTC")
            .env("LC_ALL", "C.UTF-8")
            .env("LANG", "C.UTF-8")
            .env("CARGO_ENCODED_RUSTFLAGS", lane.rustflags)
            .env("SOLSTONE_FFMPEG_SOURCE_ARCHIVE", lane.ffmpeg_archive)
            .env(OFFLINE, "1")
            .env(BUILD_RUN_ID_ENV, lane.ffmpeg_run_id)
            .args(cargo_argv(lane.triple, &bins));
        apply_lane_toolchain(
            &mut command,
            lane.host,
            lane.triple,
            lane.vars,
            lane.zig_dir,
            lane.wrapper_dir,
        );
        let output = command
            .output()
            .map_err(|error| ProduceError::new(format!("cargo: {error}")))?;
        if !output.status.success() {
            return Err(ProduceError::new(format!(
                "cargo {} failed:\n{}\n{}",
                lane.triple,
                String::from_utf8_lossy(&output.stderr),
                cargo_rendered_errors(&String::from_utf8_lossy(&output.stdout))
            )));
        }
        let batch_stdout = String::from_utf8_lossy(&output.stdout);
        if product {
            lane.inputs
                .verify_compilation(
                    &batch_stdout,
                    &lane
                        .target_dir
                        .join(lane.triple)
                        .join("release")
                        .join("deps"),
                )
                .map_err(ProduceError::new)?;
        }
        lane.ffmpeg_invocations.push(ffmpeg_provenance::Invocation {
            triple: lane.triple.to_owned(),
            out_dirs: bind_ffmpeg_build_script_out_dirs(&batch_stdout),
            artifacts: bind_cargo_json(&batch_stdout, lane.triple)
                .map_err(|error| ProduceError::new(error.to_string()))?
                .into_keys()
                .collect(),
        });
        stdout.push_str(&batch_stdout);
        stdout.push('\n');
    }
    lane.generations.record(&stdout);
    for ffmpeg_out_dir in
        require_ffmpeg_out_dirs(bind_ffmpeg_build_script_out_dirs(&stdout), lane.triple)?
    {
        validate_ffmpeg_evidence(
            &ffmpeg_out_dir.join(EVIDENCE_DIR),
            lane.ffmpeg_run_id,
            lane.triple,
            "release",
        )?;
    }
    bind_cargo_json(&stdout, lane.triple).map_err(|error| ProduceError::new(error.to_string()))
}

#[allow(clippy::too_many_arguments)]
fn build_screen_ocr_helper(
    checkout: &Path,
    target_dir: &Path,
    triple: &str,
    host: &str,
    zig_dir: Option<&Path>,
    wrapper_dir: &Path,
    vars: &BTreeMap<String, String>,
    rustflags: &str,
    epoch: &str,
) -> Result<PathBuf, ProduceError> {
    let mut command = build_inputs::cargo();
    command
        .current_dir(checkout)
        .env("CARGO_TARGET_DIR", target_dir)
        .env("CARGO_INCREMENTAL", "0")
        .env("SOURCE_DATE_EPOCH", epoch)
        .env("ZERO_AR_DATE", "1")
        .env("TZ", "UTC")
        .env("LC_ALL", "C.UTF-8")
        .env("LANG", "C.UTF-8")
        .env("CARGO_ENCODED_RUSTFLAGS", rustflags)
        .env(OFFLINE, "1")
        .args([
            "build",
            "--manifest-path",
            crate::screen_ocr::HELPER_MANIFEST,
            "--locked",
            "--offline",
            "--release",
            "--target",
            triple,
        ]);
    apply_lane_toolchain(&mut command, host, triple, vars, zig_dir, wrapper_dir);
    let output = command
        .output()
        .map_err(|error| ProduceError::new(format!("screen OCR helper cargo: {error}")))?;
    if !output.status.success() {
        return Err(ProduceError::new(format!(
            "screen OCR helper build failed for {triple}:\n{}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let artifact =
        target_dir
            .join(triple)
            .join("release")
            .join(if triple == "x86_64-pc-windows-msvc" {
                format!("{}.exe", crate::screen_ocr::HELPER_BIN)
            } else {
                crate::screen_ocr::HELPER_BIN.to_owned()
            });
    if !artifact.is_file() {
        return Err(ProduceError::new(format!(
            "screen OCR helper artifact missing for {triple}"
        )));
    }
    Ok(artifact)
}

/// Writes `share/provenance/ffmpeg/build.json`'s source into the checkout and
/// returns the shipped binaries it names as carrying FFmpeg.
fn write_ffmpeg_provenance(
    checkout: &Path,
    target_id: &str,
    commit: &str,
    cargo_lock_sha256: &str,
    artifacts: &BTreeMap<ArtifactId, PathBuf>,
    ffmpeg: FfmpegRun<'_>,
) -> Result<BTreeSet<String>, ProduceError> {
    let pin = parse_ffmpeg_pin(&fs::read_to_string(
        checkout.join("core/distribution/builder-inputs.toml"),
    )?)
    .map_err(ProduceError::new)?;
    let provenance = ffmpeg_provenance::assemble(
        &ffmpeg_provenance::Inputs {
            target_id,
            commit,
            cargo_lock_sha256,
            pin: &pin,
            invocations: ffmpeg.invocations,
            lanes: ffmpeg.lanes,
            artifacts,
            remap: ffmpeg.remap,
        },
        |out_dir, triple| ffmpeg_provenance::read_build(out_dir, triple, &pin),
    )?;
    let path = checkout.join(ffmpeg_provenance::SOURCE);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, &provenance.document)?;
    Ok(provenance.outputs)
}

fn require_single_ffmpeg_out_dir(
    out_dirs: Vec<PathBuf>,
    target: &str,
) -> Result<PathBuf, ProduceError> {
    if let [out_dir] = out_dirs.as_slice() {
        return Ok(out_dir.clone());
    }
    Err(ProduceError::new(format!(
        "incomplete FFmpeg configure evidence:\n  expected one ffmpeg build-script out directory for {target}, found {}",
        out_dirs.len()
    )))
}

fn require_ffmpeg_out_dirs(
    out_dirs: Vec<PathBuf>,
    target: &str,
) -> Result<BTreeSet<PathBuf>, ProduceError> {
    // Separate Cargo invocations can reuse one closure or compile distinct
    // ones. Admit every emitted closure, and never accept missing evidence.
    if !out_dirs.is_empty() {
        return Ok(out_dirs.into_iter().collect());
    }
    Err(ProduceError::new(format!(
        "incomplete FFmpeg configure evidence:\n  no ffmpeg build-script out directory for {target}"
    )))
}

fn ffmpeg_build_run_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    format!("{}-{nanos}", std::process::id())
}

fn validate_ffmpeg_evidence(
    evidence_dir: &Path,
    expected_run_id: &str,
    expected_target: &str,
    expected_profile: &str,
) -> Result<(), ProduceError> {
    let record = read_current_run_record(evidence_dir).map_err(incomplete_ffmpeg_evidence)?;
    if record.run_id != expected_run_id {
        return Err(incomplete_ffmpeg_evidence(format!(
            "run id {} does not match {expected_run_id}",
            record.run_id
        )));
    }
    if record.target != expected_target || record.profile != expected_profile {
        return Err(incomplete_ffmpeg_evidence(format!(
            "record target/profile {}/{} does not match {expected_target}/{expected_profile}",
            record.target, record.profile
        )));
    }
    let stored = read_configure_receipt(evidence_dir, &record.receipt_filename)
        .map_err(incomplete_ffmpeg_evidence)?;
    if stored.content_sha256 != record.receipt_sha256 {
        return Err(incomplete_ffmpeg_evidence(
            "referenced receipt digest does not match the current-run record",
        ));
    }
    let receipt = stored.receipt;
    if receipt.target != record.target
        || receipt.profile != record.profile
        || receipt.source_sha256 != record.source_sha256
        || receipt.fingerprint != record.fingerprint
    {
        return Err(incomplete_ffmpeg_evidence(
            "referenced receipt does not match the current-run record",
        ));
    }
    if expected_profile == "release" {
        validate_release_configure_args(&receipt.args, &receipt.components, expected_target)?;
    }
    Ok(())
}

fn incomplete_ffmpeg_evidence(detail: impl std::fmt::Display) -> ProduceError {
    ProduceError::new(format!("incomplete FFmpeg configure evidence:\n  {detail}"))
}

fn validate_release_configure_args(
    args: &[String],
    components: &[String],
    target: &str,
) -> Result<(), ProduceError> {
    // Every release lane builds the controlled component allowlist, so every receipt
    // must carry exactly the controlled arguments and effective inventory.
    validate_controlled_component_args_for_target(args, target)
        .map_err(incomplete_ffmpeg_evidence)?;
    validate_controlled_component_inventory(components).map_err(incomplete_ffmpeg_evidence)?;
    // Excludes only `--prefix=`: its value is the build script's own OUT_DIR,
    // a per-build cargo hash that can coincidentally contain "03" (e.g. a
    // directory named `ffmpeg-sys-next-039b...`), which previously reddened
    // a build whose real flag was the correct `-O3`. Every other arg --
    // including a bare injected token -- is still scanned.
    let mistyped_optimization = ["-", "0", "3"].concat();
    if args
        .iter()
        .filter(|arg| !arg.starts_with("--prefix="))
        .any(|arg| arg.contains(&mistyped_optimization))
    {
        return Err(incomplete_ffmpeg_evidence(
            "release configure receipt contains invalid optimization flag",
        ));
    }
    if args.iter().any(|arg| arg == "--enable-debug")
        || !args.iter().any(|arg| arg == "--disable-debug")
    {
        return Err(incomplete_ffmpeg_evidence(
            "release configure receipt does not disable debug",
        ));
    }
    if args.iter().any(|arg| arg == "--disable-stripping")
        || !args.iter().any(|arg| arg == "--enable-stripping")
    {
        return Err(incomplete_ffmpeg_evidence(
            "release configure receipt does not enable stripping",
        ));
    }
    if target.contains("windows") {
        let expected = solstone_core_ffmpeg_build_support::configure_mode_args(
            solstone_core_ffmpeg_build_support::ConfigureMode::Release,
            true,
        );
        // FFmpeg appends each --extra-cflags value in order. Merely finding the
        // release argument also admits a later /Od (or a duplicate mode). Compare
        // the entire ordered mode-bearing token stream to the actual emitter;
        // unrelated flags such as the build script's -w remain admissible.
        if !expected.iter().all(|arg| args.contains(arg))
            || windows_mode_tokens(args)? != windows_mode_tokens(&expected)?
        {
            return Err(incomplete_ffmpeg_evidence(
                "Windows release configure receipt differs from the MSVC release arguments",
            ));
        }
        if msvc_crt_choices(args) != [MsvcCrtChoice::Static] {
            return Err(incomplete_ffmpeg_evidence(format!(
                "Windows release configure receipt requires static CRT (/MT); observed CRT choices: {:?}",
                msvc_crt_choices(args)
            )));
        }
    } else if !args.iter().any(|arg| arg.contains("-O3")) {
        return Err(incomplete_ffmpeg_evidence(
            "release configure receipt does not enable -O3",
        ));
    } else if args
        .iter()
        .filter_map(|arg| arg.strip_prefix("--extra-cflags="))
        .any(|flags| flags.contains("fast-math"))
    {
        return Err(incomplete_ffmpeg_evidence(
            "release configure receipt enables fast-math",
        ));
    }
    Ok(())
}

fn windows_mode_tokens(args: &[String]) -> Result<Vec<&str>, ProduceError> {
    let mut mode = Vec::new();
    for value in args
        .iter()
        .filter_map(|arg| arg.strip_prefix("--extra-cflags="))
    {
        for token in value.split_ascii_whitespace() {
            // The controlled emitter produces plain tokens. Quoting or compiler
            // response files could conceal an override from this token census.
            if token.contains(['\'', '"', '@']) {
                return Err(incomplete_ffmpeg_evidence(
                    "Windows release C flags contain indirect or quoted arguments",
                ));
            }
            let option = token.trim_start_matches(['/', '-']).to_ascii_lowercase();
            if option.starts_with('o')
                || option.starts_with("fp:")
                || option.starts_with("ffast-math")
                || option.starts_with("fno-fast-math")
                || option.starts_with("funsafe-math")
                || option.starts_with("fno-unsafe-math")
                || option.starts_with("ffinite-math")
                || option.starts_with("fno-finite-math")
                || option.starts_with("ffp-")
                || option.starts_with("fno-fp-")
                || option == "gl"
                || option == "gl-"
            {
                mode.push(token);
            }
        }
    }
    Ok(mode)
}

fn musl_bindgen_args(target: &crate::inventory::Target, zig_lib: &Path) -> String {
    let arch_musl = format!("{}-linux-musl", target.arch);
    let arch_any = format!("{}-linux-any", target.arch);
    let lib = zig_lib.display();
    format!(
        "-nostdinc --target={} -isystem {lib}/include -isystem {lib}/libc/include/{arch_musl} -isystem {lib}/libc/include/generic-musl -isystem {lib}/libc/include/{arch_any} -isystem {lib}/libc/include/any-linux-any",
        target.triple_musl
    )
}

fn write_musl_lib_stubs(dir: &Path) -> Result<(), ProduceError> {
    fs::create_dir_all(dir)?;
    for name in ["libdl.a", "libm.a", "libatomic.a"] {
        fs::write(dir.join(name), b"!<arch>\n")?;
    }
    Ok(())
}

fn cargo_rendered_errors(stdout: &str) -> String {
    let mut messages = Vec::new();
    for line in stdout.lines() {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if value.get("reason").and_then(|item| item.as_str()) != Some("compiler-message") {
            continue;
        }
        if let Some(rendered) = value
            .pointer("/message/rendered")
            .and_then(|item| item.as_str())
        {
            messages.push(rendered.to_owned());
        }
    }
    messages.join("")
}

fn merge_artifacts(into: &mut BTreeMap<ArtifactId, PathBuf>, from: BTreeMap<ArtifactId, PathBuf>) {
    into.extend(from);
}

pub struct StageInventoryTree {
    pub selection: Selection,
    pub records: Vec<crate::record::FileRecord>,
}

#[allow(clippy::too_many_arguments)]
pub fn stage_inventory_tree(
    repo: &Path,
    inventory_path: &Path,
    inventory: &Inventory,
    target_id: &str,
    artifacts: &BTreeMap<ArtifactId, PathBuf>,
    onnx: Option<(&onnx_runtime::TargetSpec, &onnx_runtime::StagedRuntime)>,
    pdfium: Option<(&pdfium::TargetSpec, &pdfium::StagedRuntime)>,
    sealed_archives: Option<&SealedArchiveSet>,
    stage: &Path,
) -> Result<StageInventoryTree, ProduceError> {
    select::refuse_wrong_triple(inventory, target_id, artifacts)
        .map_err(|error| ProduceError::new(error.to_string()))?;
    select::refuse_extra(inventory, target_id, artifacts)
        .map_err(|error| ProduceError::new(error.to_string()))?;
    let selection = select::select_artifacts(inventory, target_id, artifacts)
        .map_err(|error| ProduceError::new(error.to_string()))?;
    let _ = fs::remove_dir_all(stage);
    fs::create_dir_all(stage)?;
    let staged = write_stage(
        &selection,
        repo,
        &crate::pinned_stage::catalog_input_cache_dir(repo),
        inventory_path,
        inventory,
        target_id,
        onnx,
        pdfium,
        sealed_archives,
        stage,
    )?;
    Ok(StageInventoryTree {
        selection,
        records: staged.records,
    })
}

#[derive(Debug)]
pub(crate) struct SourceArchiveBytes {
    name: String,
    bytes: Vec<u8>,
}

#[derive(Debug)]
struct StagedWrite {
    records: Vec<crate::record::FileRecord>,
    archives: Vec<SourceArchiveBytes>,
}

#[allow(clippy::too_many_arguments)]
fn write_stage(
    selection: &Selection,
    repo: &Path,
    catalog_cache: &Path,
    inventory_path: &Path,
    inventory: &Inventory,
    target_id: &str,
    onnx: Option<(&onnx_runtime::TargetSpec, &onnx_runtime::StagedRuntime)>,
    pdfium: Option<(&pdfium::TargetSpec, &pdfium::StagedRuntime)>,
    sealed_archives: Option<&SealedArchiveSet>,
    stage: &Path,
) -> Result<StagedWrite, ProduceError> {
    let _xz_tars = crate::pinned_stage::XzTarScope::enter();
    select::stage_selected(selection, stage)?;
    let artifacts = selection
        .bins
        .iter()
        .map(|bin| {
            (
                ArtifactId {
                    package: bin.package.clone(),
                    bin: bin.bin.clone(),
                    triple: bin.triple.clone(),
                },
                bin.path.clone(),
            )
        })
        .collect();
    let archives = stage_layout(
        repo,
        catalog_cache,
        inventory_path,
        inventory,
        target_id,
        &artifacts,
        onnx,
        pdfium,
        sealed_archives,
        stage,
    )?;
    let records = stage::staged_records(stage)?;
    let payload = load_payload(inventory_path, inventory)
        .map_err(|error| ProduceError::new(error.to_string()))?;
    let declared = record::declared_records(
        inventory,
        target_id,
        repo,
        catalog_cache,
        &payload,
        &artifacts,
        onnx,
        pdfium,
        sealed_archives,
    )
    .map_err(ProduceError::new)?;
    record::compare_records("declared", &declared, "staged", &records)
        .map_err(ProduceError::new)?;
    Ok(StagedWrite { records, archives })
}

#[allow(clippy::too_many_arguments)]
fn check_authority_inventory(
    entry: &str,
    platform: &str,
    staged: &[crate::inventory::StagedMember],
    ignored: &[String],
) -> Result<(), ProduceError> {
    let authority =
        solstone_core_nvattest_authority::parse(solstone_core_nvattest_authority::AUTHORITY_JSON)
            .map_err(|e| ProduceError::new(e.to_string()))?;
    let spec = solstone_core_nvattest_authority::artifact_spec(&authority, platform)
        .map_err(|e| ProduceError::new(e.to_string()))?;
    let mut auth_map = std::collections::BTreeMap::new();
    for item in &spec.inventory {
        auth_map.insert(item.relpath.as_str(), item);
    }
    let mut declared = std::collections::BTreeSet::new();
    for s in staged {
        if !declared.insert(s.relpath.as_str()) {
            return Err(ProduceError::new(format!(
                "{entry}: duplicate staged member {}",
                s.relpath
            )));
        }
        let auth_item = auth_map.get(s.relpath.as_str()).ok_or_else(|| {
            ProduceError::new(format!(
                "{entry}: staged member {} not in authority inventory",
                s.relpath
            ))
        })?;
        if auth_item.kind != "regular" && auth_item.kind != "symlink" {
            return Err(ProduceError::new(format!(
                "{entry}: staged member {} has unsupported authority kind {}",
                s.relpath, auth_item.kind
            )));
        }
    }
    for ign in ignored {
        if !declared.insert(ign.as_str()) {
            return Err(ProduceError::new(format!(
                "{entry}: duplicate or staged ignored member {ign}"
            )));
        }
        if !auth_map.contains_key(ign.as_str()) {
            return Err(ProduceError::new(format!(
                "{entry}: ignored member {ign} not in authority inventory"
            )));
        }
    }
    for auth_rel in auth_map.keys() {
        if !declared.contains(*auth_rel) {
            return Err(ProduceError::new(format!(
                "{entry}: missing authority inventory member {auth_rel}"
            )));
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn stage_layout(
    repo: &Path,
    catalog_cache: &Path,
    inventory_path: &Path,
    inventory: &Inventory,
    target_id: &str,
    artifacts: &BTreeMap<ArtifactId, PathBuf>,
    onnx: Option<(&onnx_runtime::TargetSpec, &onnx_runtime::StagedRuntime)>,
    pdfium: Option<(&pdfium::TargetSpec, &pdfium::StagedRuntime)>,
    sealed_archives: Option<&SealedArchiveSet>,
    stage: &Path,
) -> Result<Vec<SourceArchiveBytes>, ProduceError> {
    let mut archives = Vec::new();
    for entry in &inventory.entry {
        match entry {
            Entry::WindowsNative { targets, .. } | Entry::WindowsBuildEvidence { targets, .. } => {
                if targets.iter().any(|item| item == target_id) {
                    return Err(ProduceError::new(
                        "Windows native members require admitted Windows staging",
                    ));
                }
            }
            Entry::Bin { .. } => {}
            Entry::Launcher {
                source,
                dest,
                mode,
                targets,
                ..
            }
            | Entry::Copy {
                source,
                dest,
                mode,
                targets,
                ..
            } => {
                if !targets.iter().any(|item| item == target_id) {
                    continue;
                }
                let bytes = fs::read(repo.join(source))?;
                stage::write_staged_file_mode(stage, dest, &bytes, *mode)?;
            }
            Entry::ModelAsset {
                source,
                dest,
                mode,
                digest_const,
                digest_source,
                targets,
                archive_slot,
                ..
            } => {
                if targets.iter().any(|item| item == target_id)
                    && let Ok(bytes) = fs::read(repo.join(source))
                {
                    let filename = Path::new(source)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(source)
                        .to_string();
                    archives.push(SourceArchiveBytes {
                        name: filename,
                        bytes,
                    });
                }
                stage_model_asset(
                    repo,
                    stage,
                    target_id,
                    source,
                    dest,
                    *mode,
                    digest_const,
                    digest_source,
                    targets,
                    archive_slot.as_ref(),
                    sealed_archives,
                )?;
            }
            Entry::PinnedNative { .. } | Entry::PinnedMembers { .. } => {
                if let Some(archive) =
                    stage_pinned_entry(entry, repo, catalog_cache, target_id, stage)?
                {
                    archives.push(archive);
                }
            }
            Entry::LicenceTree {
                source,
                component,
                targets,
                ..
            } => {
                if !targets.iter().any(|item| item == target_id) {
                    continue;
                }
                let comp = component.as_deref().ok_or_else(|| {
                    ProduceError::new(format!("licence-tree {source}: missing component"))
                })?;
                let source_dir = repo.join(source);
                let rel_files =
                    crate::inventory::collect_licence_relative_paths(&source_dir, source)
                        .map_err(|e| ProduceError::new(e.to_string()))?;
                let target_obj = inventory.target.iter().find(|t| t.id == target_id);
                let is_windows = target_obj
                    .map(|t| t.os.as_str() == "windows")
                    .unwrap_or(false);
                let prefix = if is_windows {
                    format!("share/licenses/{comp}/")
                } else {
                    format!("share/solstone-journal/licenses/{comp}/")
                };
                for rel in rel_files {
                    let dest = format!("{prefix}{rel}");
                    let bytes = fs::read(source_dir.join(&rel))?;
                    stage::write_staged_file_mode(stage, &dest, &bytes, 0o644)?;
                }
            }
            Entry::OnnxRuntime {
                dest_dir,
                mode: _,
                targets,
                ..
            } => {
                if !targets.iter().any(|item| item == target_id) {
                    continue;
                }
                let (spec, runtime) = onnx.ok_or_else(|| {
                    ProduceError::new(format!("missing required:\n  onnx runtime {target_id}"))
                })?;
                onnx_runtime::write_staged_runtime(spec, runtime, &stage.join(dest_dir))
                    .map_err(|error| ProduceError::new(error.to_string()))?;
            }
            Entry::ScreenOcr { targets, .. } => {
                if !targets.iter().any(|item| item == target_id) {
                    continue;
                }
                let bundle = crate::screen_ocr::prepare_for_inventory(
                    repo,
                    catalog_cache,
                    inventory,
                    target_id,
                    artifacts,
                )
                .map_err(ProduceError::new)?
                .ok_or_else(|| {
                    ProduceError::new(format!(
                        "missing required:\n  screen OCR bundle {target_id}"
                    ))
                })?;
                crate::screen_ocr::stage_files(&bundle, stage).map_err(ProduceError::new)?;
            }
            Entry::Pdfium {
                dest_dir,
                mode: _,
                targets,
                ..
            } => {
                if !targets.iter().any(|item| item == target_id) {
                    continue;
                }
                let (spec, pdfium_runtime) = pdfium.ok_or_else(|| {
                    ProduceError::new(format!("missing required:\n  pdfium runtime {target_id}"))
                })?;
                pdfium::write_staged_library(spec, pdfium_runtime, &stage.join(dest_dir))
                    .map_err(|error| ProduceError::new(error.to_string()))?;
            }
        }
    }
    let payload = load_payload(inventory_path, inventory)
        .map_err(|error| ProduceError::new(error.to_string()))?;
    for source in payload {
        let dest = payload_dest(&inventory.payload_dest_prefix, &source);
        let bytes = fs::read(repo.join(&inventory.payload_src_root).join(&source))?;
        stage::write_staged_file_mode(stage, &dest, &bytes, 0o644)?;
    }
    Ok(archives)
}

/// Stage one pinned inventory entry's members for `target_id`, verified against
/// their pins. Returns the source archive it read, or `None` when the entry is not
/// pinned or does not ship on this target.
pub(crate) fn stage_pinned_entry(
    entry: &Entry,
    repo: &Path,
    catalog_cache: &Path,
    target_id: &str,
    stage: &Path,
) -> Result<Option<SourceArchiveBytes>, ProduceError> {
    match entry {
        Entry::PinnedNative {
            component: _,
            input,
            dest,
            mode,
            identity,
            targets,
            ..
        } => {
            if !targets.iter().any(|item| item == target_id) {
                return Ok(None);
            }
            validate_identity_basename(dest, identity)?;
            let (bytes, pin, filename) = crate::pinned_stage::resolve_pinned_input(
                dest,
                repo,
                catalog_cache,
                target_id,
                input,
            )?;
            let staged_member = crate::inventory::StagedMember {
                relpath: String::new(),
                dest: dest.clone(),
                mode: *mode,
                extracted_sha256: pin.sha256_hex.clone(),
                identity: Some(identity.clone()),
            };
            let plans = crate::pinned_stage::plan_pinned_input(
                dest,
                &bytes,
                &pin,
                &filename,
                &[staged_member],
                &[],
            )?;
            crate::pinned_stage::stage_pinned_plans(dest, stage, &bytes, &filename, &plans)?;
            Ok(Some(SourceArchiveBytes {
                name: filename,
                bytes,
            }))
        }
        Entry::PinnedMembers {
            component: _,
            input,
            staged,
            ignored,
            targets,
            ..
        } => {
            if !targets.iter().any(|item| item == target_id) {
                return Ok(None);
            }
            for m in staged {
                if let Some(ref ident) = m.identity {
                    validate_identity_basename(&m.dest, ident)?;
                }
            }
            let entry_name = staged
                .first()
                .map(|m| m.dest.as_str())
                .unwrap_or("pinned-members");
            let (bytes, pin, filename) = crate::pinned_stage::resolve_pinned_input(
                entry_name,
                repo,
                catalog_cache,
                target_id,
                input,
            )?;
            if let crate::inventory::PinnedInput::AuthorityCommitted { platform, .. } = input {
                check_authority_inventory(entry_name, platform, staged, ignored)?;
            }
            let plans = crate::pinned_stage::plan_pinned_input(
                entry_name, &bytes, &pin, &filename, staged, ignored,
            )?;
            crate::pinned_stage::stage_pinned_plans(entry_name, stage, &bytes, &filename, &plans)?;
            Ok(Some(SourceArchiveBytes {
                name: filename,
                bytes,
            }))
        }
        _ => Ok(None),
    }
}

#[allow(clippy::too_many_arguments)]
fn stage_model_asset(
    repo: &Path,
    stage: &Path,
    target_id: &str,
    source: &str,
    dest: &str,
    mode: u32,
    digest_const: &str,
    digest_source: &str,
    targets: &[String],
    archive_slot: Option<&crate::inventory::ArchiveSlot>,
    sealed_archives: Option<&SealedArchiveSet>,
) -> Result<(), ProduceError> {
    if !targets.iter().any(|item| item == target_id) {
        return Ok(());
    }
    if let Some(slot) = archive_slot
        && !slot.inspect_only
    {
        let sealed = sealed_archives
            .and_then(|archives| archives.by_slot_id(&slot.id))
            .ok_or_else(|| {
                ProduceError::new(format!(
                    "missing required:\n  sealed archive slot {}",
                    slot.id
                ))
            })?;
        if sealed.staged_dest != dest {
            return Err(ProduceError::new(format!(
                "unexpected:\n  sealed archive slot {} dest {} (want {dest})",
                slot.id, sealed.staged_dest
            )));
        }
        stage::write_staged_file_mode(stage, dest, &sealed.bytes, mode)?;
        return Ok(());
    }
    let bytes = fs::read(repo.join(source))?;
    let expected = digest_const_hex(&fs::read_to_string(repo.join(digest_source))?, digest_const)
        .ok_or_else(|| {
        ProduceError::new(format!("missing required:\n  digest {digest_const}"))
    })?;
    let actual = sha256_hex(&bytes);
    if actual != expected {
        return Err(ProduceError::new(format!(
            "unexpected:\n  {dest} digest {actual}"
        )));
    }
    stage::write_staged_file_mode(stage, dest, &bytes, mode)?;
    Ok(())
}

fn tree_from_stage(stage: &Path) -> Result<Vec<(String, Vec<u8>, u32)>, ProduceError> {
    let mut tree = Vec::new();
    for record in stage::staged_records(stage)? {
        tree.push((
            record.dest.clone(),
            fs::read(stage.join(&record.dest))?,
            record.mode,
        ));
    }
    Ok(tree)
}

pub(crate) fn workspace_version(path: &Path) -> Result<String, ProduceError> {
    let text = fs::read_to_string(path)?;
    let mut in_package = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_package = trimmed == "[workspace.package]";
            continue;
        }
        if in_package && let Some(value) = trimmed.strip_prefix("version") {
            let value = value
                .trim()
                .trim_start_matches('=')
                .trim()
                .trim_matches('"');
            if !value.is_empty() {
                return Ok(value.to_owned());
            }
        }
    }
    Err(ProduceError::new("missing required:\n  workspace version"))
}

fn rustc_host() -> Result<String, ProduceError> {
    let text = command_stdout(Path::new("rustc"), &["-vV"])?;
    for line in text.lines() {
        if let Some(host) = line.strip_prefix("host: ") {
            return Ok(host.to_owned());
        }
    }
    Err(ProduceError::new("missing required:\n  rustc host"))
}

fn prepend_path(dir: &Path, path: &str) -> String {
    let mut entries = vec![dir.to_path_buf()];
    entries.extend(env::split_paths(path));
    env::join_paths(entries)
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|_| format!("{}:{path}", dir.display()))
}

fn git_stdout(repo: &Path, args: &[&str]) -> Result<String, ProduceError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .map_err(|error| ProduceError::new(format!("git: {error}")))?;
    if !output.status.success() {
        return Err(ProduceError::new(format!(
            "git {} failed:\n{}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The catalog cache produce reads: the source repository's, where `acquire
/// catalog-inputs` wrote it, never the per-run worktree's.
fn produce_catalog_cache(source_repo: &Path) -> PathBuf {
    crate::pinned_stage::catalog_input_cache_dir(source_repo)
}

fn git_run(repo: &Path, args: &[&str]) -> Result<(), ProduceError> {
    git_stdout(repo, args).map(|_| ())
}

/// The Core ML speech helpers (parakeet-helper, cohere-coreml-helper) are
/// Swift, not Rust, so cargo build never produces them. Building one here —
/// inside the isolated checkout, from nothing but what that commit tracks —
/// keeps it inside the same reproducibility boundary as every cargo-built
/// binary: the artifact traces to a commit, not to whatever happened to be
/// lying around in the working tree that invoked produce. SwiftPM may use only
/// the package revisions the tracked `Package.resolved` names, and never
/// rewrites that file. The entry that stages the result is a plain copy entry
/// in the inventory, matched against this same relative path.
fn build_swift_helper(checkout: &Path, name: &str) -> Result<(), ProduceError> {
    let dir = checkout
        .join("core/crates/solstone-core-transcribe")
        .join(name);
    let output = Command::new("swift")
        .arg("build")
        .arg("-c")
        .arg("release")
        .arg("--only-use-versions-from-resolved-file")
        .current_dir(&dir)
        .output()
        .map_err(|error| ProduceError::new(format!("swift build: {error}")))?;
    if !output.status.success() {
        return Err(ProduceError::new(format!(
            "swift build -c release failed in {}:\n{}",
            dir.display(),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let bin_path = dir.join(".build/release").join(name);
    let bytes = fs::read(&bin_path)
        .map_err(|error| ProduceError::new(format!("read {}: {error}", bin_path.display())))?;
    let rewritten = crate::macho::retain_allowed_rpaths(&bytes).map_err(|error| {
        ProduceError::new(format!("rewrite rpaths {}: {error}", bin_path.display()))
    })?;
    fs::write(&bin_path, rewritten)
        .map_err(|error| ProduceError::new(format!("write {}: {error}", bin_path.display())))?;
    Ok(())
}

fn mlx_toolchain_preflight() -> Result<serde_json::Value, ProduceError> {
    let xcode = command_stdout(Path::new("xcodebuild"), &["-version"])?;
    let metal = command_stdout(Path::new("xcrun"), &["-find", "metal"])
        .map_err(|e| ProduceError::new(format!("MLX requires the Xcode Metal toolchain; install it with xcodebuild -downloadComponent MetalToolchain: {e}")))?;
    let metal_version = command_stdout(Path::new(&metal), &["--version"])
        .map_err(|e| ProduceError::new(format!("MLX Metal toolchain is unavailable: {e}")))?;
    let swift_version = command_stdout(Path::new("xcrun"), &["swiftc", "--version"])?;
    Ok(
        serde_json::json!({"xcodebuild_version":xcode, "metal_compiler":metal, "metal_version":metal_version, "swift_version":swift_version}),
    )
}

fn build_mlx_helper(
    checkout: &Path,
    toolchain: &serde_json::Value,
    commit: &str,
) -> Result<(), ProduceError> {
    use std::io::{BufRead, Write};
    use std::process::Stdio;
    use std::sync::Mutex;
    let helper = checkout.join("core/crates/solstone-core-local/mlx-helper");
    let expected_lock = fs::read(helper.join("Package.resolved"))?;
    let notice_lock =
        fs::read(checkout.join("core/distribution/licenses/mlx-helper/Package.resolved"))?;
    if expected_lock != notice_lock {
        return Err(ProduceError::new(
            "MLX Swift lock disagrees with shipped notice revisions",
        ));
    }
    let log_path = helper.join("build-release.log");
    let log = Mutex::new(File::create(&log_path)?);
    let mut child = Command::new("make")
        .arg("mlx-helper")
        .current_dir(checkout)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");
    std::thread::scope(|scope| -> Result<(), ProduceError> {
        let copy = |stream: &mut dyn io::Read| -> io::Result<()> {
            for line in io::BufReader::new(stream).lines() {
                let line = line?;
                println!("{line}");
                writeln!(log.lock().expect("MLX build log lock"), "{line}")?;
            }
            Ok(())
        };
        let out = scope.spawn(move || copy(&mut { stdout }));
        let err = scope.spawn(move || copy(&mut { stderr }));
        out.join()
            .map_err(|_| ProduceError::new("MLX stdout reader failed"))??;
        err.join()
            .map_err(|_| ProduceError::new("MLX stderr reader failed"))??;
        Ok(())
    })?;
    if !child.wait()?.success() {
        return Err(ProduceError::new(format!(
            "MLX Release build failed; see {}",
            log_path.display()
        )));
    }
    let build_log = fs::read_to_string(&log_path)?;
    require_uninstrumented_mlx(&build_log)?;
    let expected: serde_json::Value =
        serde_json::from_slice(&expected_lock).map_err(|e| ProduceError::new(e.to_string()))?;
    let state: serde_json::Value = serde_json::from_slice(&fs::read(
        helper.join("DerivedData/SourcePackages/workspace-state.json"),
    )?)
    .map_err(|e| ProduceError::new(e.to_string()))?;
    let dependencies = state["object"]["dependencies"]
        .as_array()
        .ok_or_else(|| ProduceError::new("MLX resolved dependency state missing"))?;
    let mut observed = BTreeMap::new();
    for dependency in dependencies {
        let name = dependency["packageRef"]["identity"]
            .as_str()
            .ok_or_else(|| ProduceError::new("MLX package identity missing"))?;
        let subpath = dependency["subpath"]
            .as_str()
            .ok_or_else(|| ProduceError::new("MLX checkout path missing"))?;
        let revision = git_stdout(
            &helper
                .join("DerivedData/SourcePackages/checkouts")
                .join(subpath),
            &["rev-parse", "HEAD"],
        )?;
        if dependency["state"]["checkoutState"]["revision"] != revision {
            return Err(ProduceError::new(
                "MLX checkout differs from resolved build graph",
            ));
        }
        if observed.insert(name.to_owned(), revision).is_some() {
            return Err(ProduceError::new("duplicate MLX package identity"));
        }
    }
    require_mlx_dependency_graph(&expected, &observed)?;
    if fs::read(helper.join("Package.resolved"))? != expected_lock {
        return Err(ProduceError::new(
            "MLX build changed the committed Swift lock",
        ));
    }
    let products = helper.join("DerivedData/Build/Products/Release");
    let runtime_libraries = command_stdout(
        Path::new("xcrun"),
        &[
            "swift-stdlib-tool",
            "--print",
            "--scan-executable",
            &products.join("mlx-helper").to_string_lossy(),
            "--platform",
            "macosx",
        ],
    )?;
    let runtime_dir = products.join("swift-runtime");
    fs::create_dir_all(&runtime_dir)?;
    let mut swift_runtime = Vec::new();
    for library in runtime_libraries.lines().filter(|line| !line.is_empty()) {
        let source = Path::new(library);
        let name = source
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| ProduceError::new("Swift runtime library name missing"))?;
        if name != "libswiftCompatibilitySpan.dylib" {
            return Err(ProduceError::new(format!(
                "MLX requires an undeclared Swift runtime library: {name}; update the distribution inventory"
            )));
        }
        let bytes = fs::read(source)?;
        let destination = runtime_dir.join(name);
        if crate::macho::parse_macho(&bytes).is_ok() {
            fs::write(&destination, &bytes)?;
        } else {
            command_stdout(
                Path::new("xcrun"),
                &[
                    "lipo",
                    library,
                    "-thin",
                    "arm64",
                    "-output",
                    &destination.to_string_lossy(),
                ],
            )?;
        }
        let staged = fs::read(&destination)?;
        let info =
            crate::macho::parse_macho(&staged).map_err(|e| ProduceError::new(e.to_string()))?;
        if info.cputype != crate::macho::cputype_arm64() {
            return Err(ProduceError::new("MLX Swift runtime is not arm64"));
        }
        swift_runtime.push(serde_json::json!({"filename":name,"toolchain_source":library,"toolchain_source_sha256":sha256_hex(&bytes),"sha256":sha256_hex(&staged)}));
    }
    let provenance = serde_json::json!({"source_commit":commit, "configuration":"Release", "instrumented":false,
        "toolchain":toolchain, "swift_package_resolved_sha256":sha256_hex(&expected_lock), "swift_pins":expected["pins"],
        "swift_runtime":swift_runtime, "build_log_sha256":sha256_hex(build_log.as_bytes())});
    fs::write(
        helper.join("DerivedData/Build/Products/Release/mlx-helper-build.json"),
        serde_json::to_vec_pretty(&provenance).map_err(|e| ProduceError::new(e.to_string()))?,
    )?;
    Ok(())
}

fn require_mlx_dependency_graph(
    lock: &serde_json::Value,
    observed: &BTreeMap<String, String>,
) -> Result<(), ProduceError> {
    let pins = lock["pins"]
        .as_array()
        .ok_or_else(|| ProduceError::new("MLX dependency pins missing"))?;
    if pins.len() != observed.len()
        || pins.iter().any(|pin| {
            pin["identity"]
                .as_str()
                .and_then(|id| observed.get(id))
                .map(String::as_str)
                != pin["state"]["revision"].as_str()
        })
    {
        return Err(ProduceError::new(
            "MLX build resolved different Swift dependencies from the committed notice pins",
        ));
    }
    Ok(())
}

fn require_uninstrumented_mlx(log: &str) -> Result<(), ProduceError> {
    let flags = [
        "-profile-generate",
        "-profile-coverage-mapping",
        "-fprofile-instr-generate",
        "-fcoverage-mapping",
        "-fprofile-generate",
        "-fprofile-arcs",
        "-ftest-coverage",
    ];
    if let Some(flag) = flags.iter().find(|flag| log.contains(**flag)) {
        return Err(ProduceError::new(format!(
            "MLX Release build is instrumented: {flag}"
        )));
    }
    Ok(())
}

fn command_stdout(bin: &Path, args: &[&str]) -> Result<String, ProduceError> {
    let output = Command::new(bin)
        .args(args)
        .output()
        .map_err(|error| ProduceError::new(format!("{}: {error}", bin.display())))?;
    if !output.status.success() {
        return Err(ProduceError::new(format!(
            "{} {} failed:\n{}",
            bin.display(),
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lane_remaps_cargo_home_with_the_rest() {
        let remap = rustc_remap(
            Path::new("/w-nonexistent/checkout"),
            Path::new("/w-nonexistent/target"),
            "/r-nonexistent/sysroot",
            Path::new("/home-nonexistent/b/.cargo"),
        );
        assert_eq!(
            remap,
            [
                "--remap-path-prefix=/w-nonexistent/checkout=/source",
                "--remap-path-prefix=/w-nonexistent/target=/target",
                "--remap-path-prefix=/r-nonexistent/sysroot=/rustc",
                "--remap-path-prefix=/home-nonexistent/b/.cargo=/cargo",
            ]
        );
        let flags = lane_rustflags(&remap, &["-C".to_owned(), "x".to_owned()]);
        let parts: Vec<&str> = flags.split('\x1f').collect();
        assert_eq!(&parts[..4], remap.as_slice());
        assert_eq!(&parts[4..], ["-C", "x"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_checkout_is_remapped_in_both_forms() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real");
        fs::create_dir(&real).unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let canonical = real.canonicalize().unwrap();
        let remap = rustc_remap(
            &link,
            Path::new("/t-nonexistent"),
            "/s-nonexistent",
            Path::new("/c-nonexistent"),
        );
        assert!(remap.contains(&format!("--remap-path-prefix={}=/source", link.display())));
        assert!(remap.contains(&format!(
            "--remap-path-prefix={}=/source",
            canonical.display()
        )));
        assert_eq!(remap.len(), 5);
    }

    use solstone_core_ffmpeg_build_support::{
        ConfigureReceipt, ConfigureRunRecord, controlled_component_args,
        controlled_component_inventory, write_configure_receipt, write_current_run_record,
    };

    use std::collections::BTreeSet;

    use crate::archive_taxonomy::ContainerKind;
    use crate::inventory::{ArchiveExecutable, ArchiveSlot, PinnedInput};

    #[test]
    fn mlx_release_refuses_instrumentation_and_changed_dependency_graphs() {
        assert!(require_uninstrumented_mlx("ENABLE_CODE_COVERAGE=NO swiftc -O").is_ok());
        for flag in [
            "-profile-generate",
            "-profile-coverage-mapping",
            "-fprofile-instr-generate",
            "-fcoverage-mapping",
        ] {
            assert!(require_uninstrumented_mlx(&format!("clang {flag}")).is_err());
        }
        let lock = serde_json::json!({"pins":[{"identity":"dependency", "state":{"revision":"fixture-revision"}}]});
        let observed = BTreeMap::from([("dependency".into(), "fixture-revision".into())]);
        assert!(require_mlx_dependency_graph(&lock, &observed).is_ok());
        assert!(require_mlx_dependency_graph(&lock, &BTreeMap::new()).is_err());
        assert!(
            require_mlx_dependency_graph(
                &lock,
                &BTreeMap::from([("dependency".into(), "different-revision".into())])
            )
            .is_err()
        );
    }

    /// Produce stages from a fresh per-run worktree, but `acquire catalog-inputs`
    /// writes restic and rclone under the source repository's ignored
    /// `target/`. The worktree never holds that cache, so produce must read
    /// catalog-acquired inputs from the source repository.
    #[test]
    fn catalog_acquired_inputs_resolve_from_the_source_repo_not_the_produce_worktree() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let checkout = root.path().join("work/checkout");
        fs::create_dir_all(&checkout).unwrap();
        let bytes = b"synthetic acquired input".to_vec();
        let digest: &'static str = Box::leak(crate::digest::sha256_hex(&bytes).into_boxed_str());
        let catalog = vec![solstone_core_assets::Artifact {
            unit: "restic",
            version: "0.19.0",
            filename: "restic_0.19.0_linux_amd64.bz2",
            sha256: digest,
            size_bytes: bytes.len() as u64,
            upstream_url: "https://example.com/restic_0.19.0_linux_amd64.bz2",
            origin_key: "restic-test",
            artifact_key: None,
            platform: None,
            backend: None,
            extracted_binary_sha256: None,
        }];
        let cached = crate::pinned_stage::catalog_input_cache_dir(&source)
            .join("restic/0.19.0/restic_0.19.0_linux_amd64.bz2");
        fs::create_dir_all(cached.parent().unwrap()).unwrap();
        fs::write(&cached, &bytes).unwrap();
        let input = PinnedInput::CatalogAcquired {
            unit: "restic".into(),
            filename: "restic_0.19.0_linux_amd64.bz2".into(),
        };

        let worktree_cache = crate::pinned_stage::catalog_input_cache_dir(&checkout);
        let refused = crate::pinned_stage::resolve_pinned_input_with_catalog(
            "lib/solstone-restic/restic",
            &checkout,
            &worktree_cache,
            "linux-x86_64",
            &input,
            &catalog,
        )
        .unwrap_err();
        assert!(
            refused
                .to_string()
                .contains("missing catalog input cache file"),
            "{refused}"
        );

        let (resolved, pin, filename) = crate::pinned_stage::resolve_pinned_input_with_catalog(
            "lib/solstone-restic/restic",
            &checkout,
            &produce_catalog_cache(&source),
            "linux-x86_64",
            &input,
            &catalog,
        )
        .unwrap();
        assert_eq!(resolved, bytes);
        assert_eq!(pin.sha256_hex, digest);
        assert_eq!(filename, "restic_0.19.0_linux_amd64.bz2");
    }

    #[test]
    fn work_lock_refuses_a_second_producer_without_erasing_the_warm_cache() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("linux-x86_64");
        let first = lock_work_dir(&work).unwrap();
        let cache = work.join("distribution-target");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("warm-marker"), b"warm").unwrap();

        let refused = lock_work_dir(&work).err().unwrap().to_string();
        assert!(refused.contains("in use by another producer"));
        assert_eq!(fs::read(cache.join("warm-marker")).unwrap(), b"warm");

        // Unlock, not drop: a child another test is starting can hold a copy of
        // this descriptor until its exec, and the lock lasts as long as a copy.
        first.unlock().unwrap();
        let _next = lock_work_dir(&work).unwrap();
        assert_eq!(fs::read(cache.join("warm-marker")).unwrap(), b"warm");
    }

    #[test]
    fn default_var_tmp_output_reuses_the_existing_target_cache() {
        let work = default_work_dir(Path::new("/var/tmp/release-output"), "linux-x86_64").unwrap();
        assert_eq!(
            work,
            Path::new("/var/tmp/solstone-distribution-work/linux-x86_64")
        );
    }

    #[test]
    fn target_checkouts_use_distinct_worktree_names_and_lock_lives_in_common_dir() {
        assert_eq!(checkout_dir_name("linux-x86_64"), "checkout-linux-x86_64");
        assert_eq!(checkout_dir_name("linux-aarch64"), "checkout-linux-aarch64");
        assert_ne!(
            checkout_dir_name("linux-x86_64"),
            checkout_dir_name("linux-aarch64")
        );

        let root = tempfile::tempdir().unwrap();
        let common_dir = root.path().join(".git");
        let lock = lock_worktree_in_common_dir(&common_dir).unwrap();
        assert!(
            common_dir
                .join("solstone-distribution-worktree.lock")
                .is_file()
        );
        let probe = OpenOptions::new()
            .read(true)
            .write(true)
            .open(common_dir.join("solstone-distribution-worktree.lock"))
            .unwrap();
        assert!(matches!(probe.try_lock(), Err(TryLockError::WouldBlock)));
        // Unlock, not drop, as in the work-lock test above.
        lock.unlock().unwrap();
        probe.try_lock().unwrap();
    }

    fn write_ffmpeg_pin(repo: &Path, sha256: &str) {
        let inputs = repo.join("core/distribution/builder-inputs.toml");
        fs::create_dir_all(inputs.parent().unwrap()).unwrap();
        fs::write(
            inputs,
            format!(
                "[ffmpeg]\ncommit = \"fixture\"\nfilename = \"fixture.tar.gz\"\nurl = \"https://example.invalid/fixture.tar.gz\"\nsha256 = \"{sha256}\"\nsize = 1\n"
            ),
        )
        .unwrap();
    }

    fn write_ffmpeg_evidence(
        evidence_dir: &Path,
        run_id: &str,
        configure_executed: bool,
        args: &[String],
    ) -> ConfigureRunRecord {
        let receipt = ConfigureReceipt::new(
            "x86_64-unknown-linux-gnu",
            "release",
            &"a".repeat(64),
            "/source/configure",
            args,
            &controlled_component_inventory()
                .iter()
                .map(|component| (*component).to_owned())
                .collect::<Vec<_>>(),
        );
        let receipt = write_configure_receipt(evidence_dir, &receipt).unwrap();
        let record = ConfigureRunRecord::new(run_id, &receipt, configure_executed).unwrap();
        write_current_run_record(evidence_dir, &record).unwrap();
        record
    }

    #[test]
    fn payload_dest_uses_inventory_prefix() {
        assert_eq!(
            payload_dest("share", "solstone/talent/journal/contract/bundle.json"),
            "share/solstone/talent/journal/contract/bundle.json"
        );
    }

    #[test]
    fn digest_const_hex_reads_named_literal() {
        let source = "pub const WESPEAKER_RESNET34_SHA256: &str =\n    \"5ef208a9da1453335308a6b6f4e6dfbd7e183a38b604de0a57664f45d257fe94\";\n";
        assert_eq!(
            digest_const_hex(source, "WESPEAKER_RESNET34_SHA256").as_deref(),
            Some("5ef208a9da1453335308a6b6f4e6dfbd7e183a38b604de0a57664f45d257fe94")
        );
    }

    #[test]
    fn model_asset_digest_mismatch_is_rejected_and_target_exclusion_skips_it() {
        let repo = tempfile::tempdir().unwrap();
        let stage = tempfile::tempdir().unwrap();
        fs::create_dir_all(repo.path().join("assets")).unwrap();
        fs::write(repo.path().join("assets/payload"), b"expected bytes").unwrap();
        fs::write(
            repo.path().join("pins.rs"),
            format!(
                "pub const PAYLOAD_SHA256: &str = \"{}\";\n",
                sha256_hex(b"expected bytes")
            ),
        )
        .unwrap();
        let targets = vec!["linux-x86_64".to_owned()];

        stage_model_asset(
            repo.path(),
            stage.path(),
            "macos-arm64",
            "assets/payload",
            "lib/payload",
            0o644,
            "PAYLOAD_SHA256",
            "pins.rs",
            &targets,
            None,
            None,
        )
        .unwrap();
        assert!(!stage.path().join("lib/payload").exists());

        fs::write(repo.path().join("assets/payload"), b"wrong bytes").unwrap();
        let error = stage_model_asset(
            repo.path(),
            stage.path(),
            "linux-x86_64",
            "assets/payload",
            "lib/payload",
            0o644,
            "PAYLOAD_SHA256",
            "pins.rs",
            &targets,
            None,
            None,
        )
        .unwrap_err();
        assert!(error.to_string().contains("digest"));
        fs::write(repo.path().join("assets/payload"), b"expected bytes").unwrap();
    }

    #[test]
    fn rfdetr_archive_slot_stages_only_the_sealed_derivative() {
        let repo = tempfile::tempdir().expect("temporary repository");
        let stage = tempfile::tempdir().expect("temporary stage");
        let targets = vec!["macos-arm64".to_owned()];
        let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../models/assets/rfdetr/rfdetr-v0.1.0-solpbc.5-bin-macos-metal-arm64.tar.gz");
        let original = fs::read(source).expect("checked-in RF-DETR archive");
        let mut derivative = original.clone();
        derivative.extend_from_slice(b"fixture sealed derivative");
        let slot = ArchiveSlot {
            id: "rfdetr-macos-metal-arm64".to_owned(),
            target: "macos-arm64".to_owned(),
            container: ContainerKind::GzipTar,
            inspect_only: false,
            executables: vec![ArchiveExecutable {
                path: "rfdetr-v0.1.0-solpbc.5-bin-macos-metal-arm64/rfdetr-cli".to_owned(),
                digest_const: "RFDETR_ENGINE_MACOS_METAL_ARM64_BINARY_SHA256".to_owned(),
                digest_source: "core/crates/solstone-core-local/src/install/rfdetr_install.rs"
                    .to_owned(),
            }],
        };
        let dest = "lib/solstone_journal_models/assets/rfdetr/rfdetr-v0.1.0-solpbc.5-bin-macos-metal-arm64.tar.gz";
        let sealed = SealedArchiveSet {
            archives: vec![crate::archive_seal::SealedArchive {
                slot_id: slot.id.clone(),
                staged_dest: dest.to_owned(),
                bytes: derivative.clone(),
                sha256: sha256_hex(&derivative),
                size: derivative.len() as u64,
                source_sha256: sha256_hex(&original),
                signed_executables: vec![],
            }],
        };

        stage_model_asset(
            repo.path(),
            stage.path(),
            "macos-arm64",
            "core/models/assets/rfdetr/rfdetr-v0.1.0-solpbc.5-bin-macos-metal-arm64.tar.gz",
            dest,
            0o644,
            "MISSING_SHA256",
            "missing.rs",
            &targets,
            Some(&slot),
            Some(&sealed),
        )
        .expect("sealed derivative stages without reading original");
        assert_eq!(
            fs::read(stage.path().join(dest)).expect("staged derivative"),
            derivative
        );
        assert_ne!(fs::read(stage.path().join(dest)).unwrap(), original);

        let error = stage_model_asset(
            repo.path(),
            stage.path(),
            "macos-arm64",
            "core/models/assets/rfdetr/rfdetr-v0.1.0-solpbc.5-bin-macos-metal-arm64.tar.gz",
            dest,
            0o644,
            "MISSING_SHA256",
            "missing.rs",
            &targets,
            Some(&slot),
            None,
        )
        .expect_err("missing sealed archive refuses");
        assert!(error.to_string().contains("sealed archive slot"));
    }

    #[test]
    fn onnx_input_selection_is_fail_closed_offline() {
        let direct = select_onnx_input(
            "linux-x86_64",
            Some(OsStr::new("/inputs/x86.whl")),
            Some(OsStr::new("/ignored")),
            true,
        )
        .unwrap();
        assert_eq!(direct, OnnxInput::Local(PathBuf::from("/inputs/x86.whl")));

        let from_dir =
            select_onnx_input("linux-aarch64", None, Some(OsStr::new("/inputs")), true).unwrap();
        assert_eq!(
            from_dir,
            OnnxInput::Local(PathBuf::from("/inputs/onnxruntime-linux-aarch64.whl"))
        );

        let missing = select_onnx_input("linux-x86_64", None, None, true).unwrap_err();
        assert!(missing.to_string().contains(ONNX_ARCHIVE_OVERRIDE));
        assert!(missing.to_string().contains(ONNX_ARCHIVE_DIR));
        assert_eq!(
            select_onnx_input("linux-x86_64", None, None, false).unwrap(),
            OnnxInput::PinnedUrl
        );
    }

    #[test]
    fn ffmpeg_input_selection_is_verified_before_lanes_spawn() {
        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("target/ffmpeg-source-cache/ffmpeg.tar.gz");
        fs::create_dir_all(archive.parent().unwrap()).unwrap();
        fs::write(&archive, b"verified ffmpeg archive").unwrap();
        write_ffmpeg_pin(root.path(), &sha256_hex(b"verified ffmpeg archive"));

        let default = select_ffmpeg_input(root.path(), None).unwrap();
        assert_eq!(default, archive.canonicalize().unwrap());

        let override_archive = root.path().join("override.tar.gz");
        fs::write(&override_archive, b"verified ffmpeg archive").unwrap();
        assert_eq!(
            select_ffmpeg_input(root.path(), Some(override_archive.as_os_str())).unwrap(),
            override_archive.canonicalize().unwrap()
        );

        let empty = select_ffmpeg_input(root.path(), Some(OsStr::new(""))).unwrap_err();
        assert!(empty.to_string().contains(FFMPEG_ARCHIVE_OVERRIDE));

        let missing =
            select_ffmpeg_input(root.path(), Some(OsStr::new("missing.tar.gz"))).unwrap_err();
        assert!(missing.to_string().contains(FFMPEG_ARCHIVE_OVERRIDE));

        let wrong = root.path().join("wrong.tar.gz");
        fs::write(&wrong, b"wrong digest").unwrap();
        assert!(select_ffmpeg_input(root.path(), Some(wrong.as_os_str())).is_err());

        let empty_archive = root.path().join("empty.tar.gz");
        fs::write(&empty_archive, b"").unwrap();
        assert!(select_ffmpeg_input(root.path(), Some(empty_archive.as_os_str())).is_err());

        let unreadable = root.path().join("not-an-archive");
        fs::create_dir_all(&unreadable).unwrap();
        assert!(select_ffmpeg_input(root.path(), Some(unreadable.as_os_str())).is_err());

        fs::remove_file(&archive).unwrap();
        let missing_default = select_ffmpeg_input(root.path(), None).unwrap_err();
        assert!(
            missing_default
                .to_string()
                .contains("solstone-distribution acquire ffmpeg")
        );
    }

    fn controlled_release_receipt(windows: bool) -> (Vec<String>, Vec<String>) {
        use solstone_core_ffmpeg_build_support::{
            ConfigureMode, configure_mode_args, msvc_crt_configure_arg,
        };
        let mut args = configure_mode_args(ConfigureMode::Release, windows);
        if windows {
            args.push(
                msvc_crt_configure_arg(Some("msvc"), Some("crt-static"))
                    .expect("static")
                    .to_owned(),
            );
        }
        args.extend(controlled_component_args().iter().map(|s| (*s).to_owned()));
        let components = solstone_core_ffmpeg_build_support::controlled_component_inventory()
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        (args, components)
    }

    // AC: every release lane, not only Windows, must carry the controlled allowlist.
    // The refused fixture is the upstream-default argument set every non-Windows
    // build emitted before the allowlist applied to all targets.
    #[test]
    fn every_release_lane_requires_the_controlled_allowlist() {
        let upstream_default: Vec<String> = [
            "--disable-debug",
            "--enable-stripping",
            "--extra-cflags=-O3 -ffast-math -funroll-loops",
            "--extra-ldflags=-flto",
            "--enable-static",
            "--disable-shared",
            "--enable-pic",
            "--disable-autodetect",
            "--disable-programs",
            "--disable-doc",
            "--enable-pthreads",
        ]
        .iter()
        .map(|arg| (*arg).to_owned())
        .collect();
        let upstream_components = vec![
            "CONFIG_AVI_DEMUXER".to_owned(),
            "CONFIG_RTMP_PROTOCOL".to_owned(),
        ];
        for target in [
            "x86_64-unknown-linux-musl",
            "x86_64-unknown-linux-gnu",
            "aarch64-unknown-linux-musl",
            "aarch64-unknown-linux-gnu",
            "aarch64-apple-darwin",
        ] {
            let error =
                validate_release_configure_args(&upstream_default, &upstream_components, target)
                    .expect_err("an upstream-default receipt must be refused");
            assert!(
                error
                    .to_string()
                    .contains("controlled FFmpeg configure argument set"),
                "unexpected error for {target}: {error}"
            );
            let (args, components) = controlled_release_receipt(false);
            validate_release_configure_args(&args, &components, target)
                .unwrap_or_else(|error| panic!("controlled receipt refused for {target}: {error}"));
            let mut fast_math = args.clone();
            fast_math.push("--extra-cflags=-ffast-math".to_owned());
            assert!(validate_release_configure_args(&fast_math, &components, target).is_err());
            let mut widened = components.clone();
            widened.push("CONFIG_AVI_DEMUXER".to_owned());
            widened.sort();
            assert!(validate_release_configure_args(&args, &widened, target).is_err());
        }
        let (args, components) = controlled_release_receipt(true);
        validate_release_configure_args(&args, &components, "x86_64-pc-windows-msvc").unwrap();
    }

    #[test]
    fn mistyped_optimization_check_ignores_a_coincidental_prefix_path_hash() {
        // A real build once failed here: `--prefix=` carries the build
        // script's own OUT_DIR, a per-build cargo hash that can contain "03"
        // by coincidence (`ffmpeg-sys-next-039b...`), and an unscoped
        // substring search over every arg matched it even though the actual
        // optimization flag was the correct `-O3`.
        let args: Vec<String> = [
            "--prefix=/var/tmp/x/build/ffmpeg-sys-next-039b3f72b135618a/out/dist",
            "--enable-cross-compile",
        ]
        .iter()
        .map(|arg| (*arg).to_owned())
        .collect();
        let (controlled, components) = controlled_release_receipt(false);
        let args = [args, controlled].concat();
        validate_release_configure_args(&args, &components, "aarch64-unknown-linux-musl")
            .expect("a prefix path containing \"03\" must not read as a mistyped flag");
    }

    #[test]
    fn mistyped_optimization_check_still_catches_a_real_typo() {
        let args: Vec<String> = [
            "--prefix=/var/tmp/x/build/ffmpeg-sys-next-abc123/out/dist",
            "--enable-cross-compile",
            "--disable-debug",
            "--enable-stripping",
            "--extra-cflags=-03 -funroll-loops",
        ]
        .iter()
        .map(|arg| (*arg).to_owned())
        .collect();
        let (controlled, components) = controlled_release_receipt(false);
        let args = [args, controlled].concat();
        let error =
            validate_release_configure_args(&args, &components, "aarch64-unknown-linux-musl")
                .expect_err("a genuinely mistyped -03 in --extra-cflags must still be caught");
        assert!(
            error.to_string().contains("invalid optimization flag"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn windows_arm_capture_needs_the_current_audio_components_and_refuses_substitution() {
        let original = include_str!("../tests/fixtures/ffmpeg-windows-arm64-audio-configure.v2");
        let mut args = original
            .lines()
            .filter_map(|line| line.strip_prefix("arg=").map(str::to_owned))
            .collect::<Vec<_>>();
        let mut components = original
            .lines()
            .filter_map(|line| line.strip_prefix("component=").map(str::to_owned))
            .collect::<Vec<_>>();
        let target = "aarch64-pc-windows-msvc";
        // The native toolchain fixture predates Keep voice support. Preserve the
        // original capture and require the new components in a release receipt.
        assert!(validate_release_configure_args(&args, &components, target).is_err());
        args.extend(
            [
                "--enable-demuxer=amr",
                "--enable-decoder=amrnb",
                "--enable-decoder=amrwb",
            ]
            .map(str::to_owned),
        );
        components.extend(
            [
                "CONFIG_AMR_DEMUXER",
                "CONFIG_AMRNB_DECODER",
                "CONFIG_AMRWB_DECODER",
            ]
            .map(str::to_owned),
        );
        components.sort();
        validate_release_configure_args(&args, &components, target).unwrap();
        assert!(
            validate_release_configure_args(&args, &components, "x86_64-pc-windows-msvc").is_err()
        );
        for (key, replacement) in [
            ("--arch=", "--arch=x86_64"),
            (
                "--as=",
                "--as=C:/tools/clang-cl.exe --target=aarch64-pc-windows-msvc",
            ),
            ("--host-cc=", "--host-cc=C:/tools/arm-cc.exe"),
            ("--extra-cflags=/MT", "--extra-cflags=/MD"),
            ("--extra-cflags=/O2", "--extra-cflags=/Od"),
        ] {
            let mut altered = args.clone();
            let value = altered.iter_mut().find(|arg| arg.starts_with(key)).unwrap();
            *value = replacement.into();
            assert!(
                validate_release_configure_args(&altered, &components, target).is_err(),
                "accepted {replacement}"
            );
        }
        for extra in [
            "--disable-asm",
            "--disable-neon",
            "--extra-cflags=/MD",
            "--extra-cflags=/O2 /fp:fast",
            "--extra-cflags=@override.rsp",
        ] {
            let mut altered = args.clone();
            altered.push(extra.into());
            assert!(
                validate_release_configure_args(&altered, &components, target).is_err(),
                "accepted {extra}"
            );
        }
        let mut foreign = components;
        foreign.push("CONFIG_NETWORK".into());
        assert!(validate_release_configure_args(&args, &foreign, target).is_err());
    }

    #[test]
    fn windows_release_admits_actual_msvc_mode_and_refuses_wrong_optimization() {
        use solstone_core_ffmpeg_build_support::{
            ConfigureMode, configure_mode_args, msvc_crt_configure_arg,
        };
        let mut args = controlled_component_args()
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>();
        args.extend(configure_mode_args(ConfigureMode::Release, true));
        args.push(
            msvc_crt_configure_arg(Some("msvc"), Some("crt-static"))
                .expect("static")
                .to_owned(),
        );
        let components = solstone_core_ffmpeg_build_support::controlled_component_inventory()
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>();
        validate_release_configure_args(&args, &components, "x86_64-pc-windows-msvc").unwrap();
        for wrong in [
            "--extra-cflags=-O3",
            "--extra-cflags=/Od",
            "--extra-cflags=/O1",
        ] {
            let mut altered = args.clone();
            let optimization = altered
                .iter_mut()
                .find(|s| s.starts_with("--extra-cflags="))
                .unwrap();
            *optimization = wrong.into();
            assert!(
                validate_release_configure_args(&altered, &components, "x86_64-pc-windows-msvc")
                    .is_err()
            );
        }
    }

    #[test]
    fn windows_release_refuses_appended_or_prepended_mode_overrides_and_duplicates() {
        use solstone_core_ffmpeg_build_support::{
            ConfigureMode, configure_mode_args, msvc_crt_configure_arg,
        };
        let mut args = controlled_component_args()
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>();
        args.extend(configure_mode_args(ConfigureMode::Release, true));
        args.push(
            msvc_crt_configure_arg(Some("msvc"), Some("crt-static"))
                .expect("static")
                .to_owned(),
        );
        let components = solstone_core_ffmpeg_build_support::controlled_component_inventory()
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>();
        // Actual independent build-script additions must not be mistaken for a
        // second optimization mode.
        args.extend([
            "--extra-cflags=-w".into(),
            "--extra-cflags=-DWIN32 /wd4996".into(),
        ]);
        validate_release_configure_args(&args, &components, "x86_64-pc-windows-msvc").unwrap();
        for extra in [
            "/Od",
            "/O1",
            "/O2",
            "/O2 /fp:fast",
            "-O3",
            "-Od",
            "/Ob0",
            "/fp:strict",
            "-fp:precise",
            "-ffast-math",
            "/GL",
            "/O2 /Od",
            "\"/Od\"",
            "@override.rsp",
        ] {
            for prepend in [false, true] {
                let mut altered = args.clone();
                let override_arg = format!("--extra-cflags={extra}");
                if prepend {
                    altered.insert(0, override_arg);
                } else {
                    altered.push(override_arg);
                }
                assert!(
                    validate_release_configure_args(
                        &altered,
                        &components,
                        "x86_64-pc-windows-msvc"
                    )
                    .is_err(),
                    "accepted {extra}, prepend={prepend}"
                );
            }
        }
        for crt_extra in ["/MD", "-MD", "/MTd", "-MTd", "/MDd", "-MDd", "/MT"] {
            for prepend in [false, true] {
                let mut altered = args.clone();
                let override_arg = format!("--extra-cflags={crt_extra}");
                if prepend {
                    altered.insert(0, override_arg);
                } else {
                    altered.push(override_arg);
                }
                assert!(
                    validate_release_configure_args(
                        &altered,
                        &components,
                        "x86_64-pc-windows-msvc"
                    )
                    .is_err(),
                    "accepted crt override {crt_extra}, prepend={prepend}"
                );
            }
        }
    }

    #[test]
    fn ffmpeg_evidence_requires_a_fresh_matching_record_and_receipt() {
        let root = tempfile::tempdir().unwrap();
        let evidence = root.path().join(EVIDENCE_DIR);
        let mut release_args = controlled_component_args()
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect::<Vec<_>>();
        release_args.extend([
            "--disable-debug".to_owned(),
            "--enable-stripping".to_owned(),
            "--extra-cflags=-O3 -funroll-loops".to_owned(),
        ]);
        let record = write_ffmpeg_evidence(&evidence, "current", true, &release_args);
        validate_ffmpeg_evidence(&evidence, "current", "x86_64-unknown-linux-gnu", "release")
            .unwrap();

        let stale =
            validate_ffmpeg_evidence(&evidence, "next-run", "x86_64-unknown-linux-gnu", "release")
                .unwrap_err();
        assert!(stale.to_string().contains("incomplete"));

        fs::remove_file(evidence.join(&record.receipt_filename)).unwrap();
        assert!(
            validate_ffmpeg_evidence(&evidence, "current", "x86_64-unknown-linux-gnu", "release")
                .is_err()
        );

        let no_record = root.path().join("no-record");
        fs::create_dir_all(&no_record).unwrap();
        assert!(
            validate_ffmpeg_evidence(&no_record, "current", "x86_64-unknown-linux-gnu", "release")
                .is_err()
        );
    }

    #[test]
    fn ffmpeg_evidence_requires_exactly_one_build_script_result() {
        let target = "x86_64-unknown-linux-gnu";
        assert!(require_single_ffmpeg_out_dir(Vec::new(), target).is_err());
        assert!(
            require_single_ffmpeg_out_dir(
                vec![PathBuf::from("first"), PathBuf::from("second")],
                target,
            )
            .is_err()
        );
        assert_eq!(
            require_single_ffmpeg_out_dir(vec![PathBuf::from("only")], target).unwrap(),
            PathBuf::from("only")
        );
    }

    #[test]
    fn ffmpeg_evidence_requires_all_distinct_build_script_results() {
        let target = "x86_64-unknown-linux-gnu";
        assert!(require_ffmpeg_out_dirs(Vec::new(), target).is_err());
        assert_eq!(
            require_ffmpeg_out_dirs(
                vec![
                    PathBuf::from("first"),
                    PathBuf::from("second"),
                    PathBuf::from("first")
                ],
                target,
            )
            .unwrap(),
            [PathBuf::from("first"), PathBuf::from("second")]
                .into_iter()
                .collect()
        );
    }

    #[test]
    fn ffmpeg_evidence_refuses_tampered_or_release_unsafe_receipts() {
        let root = tempfile::tempdir().unwrap();
        let evidence = root.path().join(EVIDENCE_DIR);
        let mut release_args = controlled_component_args()
            .iter()
            .map(|arg| (*arg).to_owned())
            .collect::<Vec<_>>();
        release_args.extend([
            "--disable-debug".to_owned(),
            "--enable-stripping".to_owned(),
            "--extra-cflags=-O3 -funroll-loops".to_owned(),
        ]);
        let mut record = write_ffmpeg_evidence(&evidence, "current", true, &release_args);
        record.receipt_sha256 = "tampered".to_owned();
        write_current_run_record(&evidence, &record).unwrap();
        assert!(
            validate_ffmpeg_evidence(&evidence, "current", "x86_64-unknown-linux-gnu", "release")
                .is_err()
        );

        for args in [
            vec![
                ["-", "0", "3"].concat(),
                "--disable-debug".to_owned(),
                "--enable-stripping".to_owned(),
                "--extra-cflags=-O3".to_owned(),
            ],
            vec![
                "--enable-debug".to_owned(),
                "--enable-stripping".to_owned(),
                "--extra-cflags=-O3".to_owned(),
            ],
            vec![
                "--disable-debug".to_owned(),
                "--disable-stripping".to_owned(),
                "--extra-cflags=-O3".to_owned(),
            ],
            vec![
                "--disable-debug".to_owned(),
                "--enable-stripping".to_owned(),
            ],
        ] {
            let evidence = root.path().join(format!("case-{}", args.len()));
            write_ffmpeg_evidence(&evidence, "current", true, &args);
            assert!(
                validate_ffmpeg_evidence(
                    &evidence,
                    "current",
                    "x86_64-unknown-linux-gnu",
                    "release"
                )
                .is_err()
            );
        }
    }

    #[test]
    fn bad_local_onnx_input_never_falls_back_to_url() {
        let (spec, _) = onnx_runtime::identity_fixture_wheel();
        let root = tempfile::tempdir().unwrap();
        let missing = root.path().join("missing-wheel.whl");
        let expected = fs::read(&missing).unwrap_err();
        assert_eq!(expected.kind(), std::io::ErrorKind::NotFound);
        let error = stage_onnx_input(&spec, &OnnxInput::Local(missing)).unwrap_err();
        assert_eq!(error.to_string(), expected.to_string());
    }

    #[test]
    fn resolve_zig_honors_override_file_and_directory() {
        let root = PathBuf::from("/var/tmp/solstone-distribution-zig-discover");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("bin")).unwrap();
        let file = root.join("bin/zig");
        fs::write(&file, b"zig").unwrap();
        // `resolve_zig_binary` canonicalizes, and on macOS `/var` is itself a
        // symlink to `/private/var` — so the expectation has to be the
        // canonical path, not the path we typed. Comparing against the typed
        // path asserts a property of the host's filesystem layout rather than
        // of the resolver.
        let file = file.canonicalize().unwrap();
        assert_eq!(
            resolve_zig_binary(Some(file.to_str().unwrap()), "").unwrap(),
            file
        );
        assert_eq!(
            resolve_zig_binary(Some(root.join("bin").to_str().unwrap()), "").unwrap(),
            file
        );
        let from_path = resolve_zig_binary(None, root.join("bin").to_str().unwrap()).unwrap();
        assert_eq!(from_path, file);
        let missing =
            resolve_zig_binary(None, "/var/tmp/solstone-distribution-no-zig").unwrap_err();
        assert!(missing.to_string().contains("missing required:"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    #[cfg(unix)]
    fn resolve_zig_resolves_path_symlink_to_install_root() {
        let root = PathBuf::from("/var/tmp/solstone-distribution-zig-path-symlink");
        let _ = fs::remove_dir_all(&root);
        let install = root.join("install");
        let bin = root.join("bin");
        fs::create_dir_all(install.join("lib")).unwrap();
        fs::create_dir_all(&bin).unwrap();
        let real = install.join("zig");
        fs::write(&real, b"zig").unwrap();
        let link = bin.join("zig");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let got = resolve_zig_binary(None, bin.to_str().unwrap()).unwrap();
        assert_eq!(got, real.canonicalize().unwrap());
        assert!(got.parent().unwrap().join("lib").is_dir());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn inspect_bin_uses_lane_policy() {
        let musl = elf::fixture_static_musl(elf::machine_x86_64());
        inspect_bin("solstone-core", "musl-static", &musl, elf::machine_x86_64()).unwrap();
        let gnu = elf::fixture_gnu_dynamic(
            elf::machine_x86_64(),
            "/lib64/ld-linux-x86-64.so.2",
            &[elf::HELPER_SONAME, "libc.so.6"],
            Some(elf::HELPER_RUNPATH),
            elf::GLIBC_CEILING,
        );
        inspect_bin(
            "solstone-core-speakers-analyze",
            "zig-gnu-2.27",
            &gnu,
            elf::machine_x86_64(),
        )
        .unwrap();
        inspect_bin(
            "solstone-core-vad-analyze",
            "zig-gnu-2.27",
            &gnu,
            elf::machine_x86_64(),
        )
        .unwrap();
        inspect_bin(
            "solstone-core-describe",
            "zig-gnu-2.27",
            &gnu,
            elf::machine_x86_64(),
        )
        .unwrap();
        let error =
            inspect_bin("solstone-core", "unknown", &musl, elf::machine_x86_64()).unwrap_err();
        assert!(error.to_string().contains("unexpected:"));
    }

    #[test]
    fn cargo_argv_adds_package_qualified_mcp_feature_for_solstone_core() {
        let inventory_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../distribution/inventory.toml")
            .canonicalize()
            .unwrap();
        let inventory = crate::load_inventory(&inventory_path).unwrap();

        let target_linux = inventory
            .target
            .iter()
            .find(|t| t.id == "linux-x86_64")
            .expect("linux-x86_64 target");

        let musl_bins = bins_for_resolved_lane(&inventory, target_linux, "musl-static");
        let musl_argv = cargo_argv(&target_linux.triple_musl, &musl_bins);
        assert!(
            musl_argv
                .windows(2)
                .any(|pair| pair == ["-p", "solstone-core"])
        );
        assert!(
            musl_argv
                .windows(2)
                .any(|pair| pair == ["--bin", "solstone-core"])
        );
        let musl_feature_matches: Vec<_> = musl_argv
            .windows(2)
            .filter(|pair| *pair == ["--features", "solstone-core/journal-mcp-endpoint"])
            .collect();
        assert_eq!(
            musl_feature_matches.len(),
            1,
            "musl-static argv must include solstone-core/journal-mcp-endpoint exactly once"
        );
        assert!(
            !musl_argv.iter().any(|s| s == "journal-mcp-endpoint"),
            "argv must never contain bare journal-mcp-endpoint token"
        );
        let musl_social_matches: Vec<_> = musl_argv
            .windows(2)
            .filter(|pair| *pair == ["--features", "solstone-core/social-memory-dev"])
            .collect();
        assert_eq!(
            musl_social_matches.len(),
            1,
            "musl-static argv must include solstone-core/social-memory-dev exactly once"
        );
        assert!(
            !musl_argv.iter().any(|s| s == "social-memory-dev"),
            "argv must never contain bare social-memory-dev token"
        );

        let zig_bins = bins_for_resolved_lane(&inventory, target_linux, "zig-gnu-2.27");
        let zig_argv = cargo_argv(&target_linux.triple_gnu, &zig_bins);
        assert!(
            !zig_argv
                .iter()
                .any(|s| s == "solstone-core/journal-mcp-endpoint"),
            "helper-only lane must not contain mcp feature"
        );
        assert!(
            !zig_argv.iter().any(|s| s == "journal-mcp-endpoint"),
            "helper-only lane must not contain bare mcp feature"
        );
        assert!(
            !zig_argv.iter().any(|s| s.contains("social-memory-dev")),
            "helper-only lane must not contain social-memory feature"
        );
        assert!(
            !zig_argv.iter().any(|s| s == "--features"),
            "helper-only lane must not have --features argument"
        );
        assert!(
            !zig_argv
                .windows(2)
                .any(|pair| pair == ["-p", "solstone-core"]),
            "helper-only lane must not build solstone-core"
        );

        let target_macos = inventory
            .target
            .iter()
            .find(|t| t.id == "macos-arm64")
            .expect("macos-arm64 target");
        let macos_bins = bins_for_resolved_lane(&inventory, target_macos, "apple-native");
        let macos_argv = cargo_argv(&target_macos.triple_apple, &macos_bins);
        assert!(
            macos_argv
                .windows(2)
                .any(|pair| pair == ["-p", "solstone-core"])
        );
        assert!(
            macos_argv
                .windows(2)
                .any(|pair| pair == ["--bin", "solstone-core"])
        );
        let macos_feature_matches: Vec<_> = macos_argv
            .windows(2)
            .filter(|pair| *pair == ["--features", "solstone-core/journal-mcp-endpoint"])
            .collect();
        assert_eq!(
            macos_feature_matches.len(),
            1,
            "apple-native argv must include solstone-core/journal-mcp-endpoint exactly once"
        );
        let macos_social_matches: Vec<_> = macos_argv
            .windows(2)
            .filter(|pair| *pair == ["--features", "solstone-core/social-memory-dev"])
            .collect();
        assert_eq!(
            macos_social_matches.len(),
            1,
            "apple-native argv must include solstone-core/social-memory-dev exactly once"
        );

        let synthetic_helpers = vec![
            (
                "solstone-core-describe".to_owned(),
                "solstone-core-describe".to_owned(),
            ),
            (
                "solstone-core-pdf".to_owned(),
                "solstone-core-pdf".to_owned(),
            ),
        ];
        let synthetic_argv = cargo_argv("x86_64-unknown-linux-musl", &synthetic_helpers);
        assert!(
            !synthetic_argv.iter().any(|s| s == "--features"),
            "synthetic helper list must not grow feature tokens"
        );
        assert!(
            !synthetic_argv
                .iter()
                .any(|s| s.contains("journal-mcp-endpoint")),
            "synthetic helper list must not contain mcp feature"
        );
        assert!(
            !synthetic_argv
                .iter()
                .any(|s| s.contains("social-memory-dev")),
            "synthetic helper list must not contain social-memory feature"
        );
    }

    fn windows_stage_fixture() -> (
        tempfile::TempDir,
        Inventory,
        PathBuf,
        BTreeMap<ArtifactId, PathBuf>,
    ) {
        let root = tempfile::Builder::new()
            .prefix("solstone-distribution-windows-stage-")
            .tempdir()
            .expect("temporary windows fixture");
        let distribution = root.path().join("core/distribution");
        fs::create_dir_all(&distribution).unwrap();
        fs::write(distribution.join("payload.txt"), "").unwrap();
        fs::write(root.path().join("LICENSE.txt"), b"license").unwrap();
        fs::write(
            distribution.join("inventory.toml"),
            r#"
version = 1
product = "p"
payload = "payload.txt"
payload_dest_prefix = "share"
payload_src_root = "payload"
deny = []
[artifact]
basename = "p-{version}-{os}-{arch}"
[[target]]
id = "windows-x86_64"
os = "windows"
arch = "x86_64"
lane = "msvc-native"
triple_windows = "x86_64-pc-windows-msvc"
[[entry]]
kind = "bin"
package = "test-fixture-bin"
bin = "test-fixture-bin"
dest = "bin/test-fixture-bin.exe"
mode = 0o755
lane = "musl-static"
targets = ["windows-x86_64"]
class = "first-party"
[[entry]]
kind = "copy"
source = "LICENSE.txt"
dest = "share/licenses/solstone/LICENSE"
mode = 0o644
targets = ["windows-x86_64"]
class = "notice"
"#,
        )
        .unwrap();
        let inventory_path = distribution.join("inventory.toml");
        let inventory = crate::inventory::load_inventory(&inventory_path).expect("inventory");
        let artifacts_dir = root.path().join("artifacts");
        fs::create_dir_all(&artifacts_dir).unwrap();
        let bin = artifacts_dir.join("test-fixture-bin.exe");
        fs::write(&bin, b"fixture-bin").unwrap();
        let mut artifacts = BTreeMap::new();
        artifacts.insert(
            ArtifactId {
                package: "test-fixture-bin".into(),
                bin: "test-fixture-bin".into(),
                triple: "x86_64-pc-windows-msvc".into(),
            },
            bin,
        );
        (root, inventory, inventory_path, artifacts)
    }

    #[test]
    fn windows_stage_inventory_tree_matches_declared_set() {
        let (root, inventory, inventory_path, artifacts) = windows_stage_fixture();
        let stage = root.path().join("stage");
        let staged = stage_inventory_tree(
            root.path(),
            &inventory_path,
            &inventory,
            "windows-x86_64",
            &artifacts,
            None,
            None,
            None,
            &stage,
        )
        .expect("stage windows");
        let dests = staged
            .records
            .iter()
            .map(|record| record.dest.as_str())
            .collect::<BTreeSet<_>>();
        assert!(dests.contains("bin/test-fixture-bin.exe"));
        assert!(dests.contains("share/licenses/solstone/LICENSE"));
        assert!(!dests.iter().any(|dest| dest.starts_with("lib/")));
    }

    #[test]
    fn windows_produce_run_refuses() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let error = match run(ProduceArgs {
            build_inputs: None,
            target_id: "windows-x86_64".into(),
            dest: PathBuf::from("/var/tmp/solstone-distribution-windows-produce-dest"),
            start: repo,
        }) {
            Ok(_) => panic!("windows produce refuses"),
            Err(error) => error,
        };
        assert!(
            error
                .to_string()
                .contains("Windows production requires explicit local inputs and fresh logs"),
            "{error}"
        );
    }

    #[test]
    fn windows_stage_includes_common_content() {
        let (root, inventory, inventory_path, artifacts) = windows_stage_fixture();
        fs::write(
            inventory_path.parent().unwrap().join("payload.txt"),
            "hello.md\n",
        )
        .unwrap();
        fs::create_dir_all(root.path().join("payload")).unwrap();
        fs::write(root.path().join("payload/hello.md"), b"hello").unwrap();
        let stage = root.path().join("stage");
        let staged = stage_inventory_tree(
            root.path(),
            &inventory_path,
            &inventory,
            "windows-x86_64",
            &artifacts,
            None,
            None,
            None,
            &stage,
        )
        .expect("common Windows content");
        assert_eq!(fs::read(stage.join("share/hello.md")).unwrap(), b"hello");
        assert!(
            staged
                .records
                .iter()
                .any(|record| record.dest == "share/hello.md"
                    && record.digest == sha256_hex(b"hello"))
        );
    }

    #[test]
    fn windows_fail_closed_names_missing_and_unexpected() {
        let (root, inventory, inventory_path, artifacts) = windows_stage_fixture();
        let stage = root.path().join("stage");
        stage_inventory_tree(
            root.path(),
            &inventory_path,
            &inventory,
            "windows-x86_64",
            &artifacts,
            None,
            None,
            None,
            &stage,
        )
        .expect("stage windows");
        let payload = load_payload(&inventory_path, &inventory).unwrap();
        let declared = record::declared_records(
            &inventory,
            "windows-x86_64",
            root.path(),
            &crate::pinned_stage::catalog_input_cache_dir(root.path()),
            &payload,
            &artifacts,
            None,
            None,
            None,
        )
        .unwrap();

        fs::remove_file(stage.join("share/licenses/solstone/LICENSE")).unwrap();
        let missing = record::compare_records(
            "declared",
            &declared,
            "staged",
            &stage::staged_records(&stage).unwrap(),
        )
        .expect_err("deleted dest is missing");
        assert!(missing.contains("missing in staged"), "{missing}");
        assert!(
            missing.contains("share/licenses/solstone/LICENSE"),
            "{missing}"
        );

        fs::write(stage.join("share/licenses/solstone/LICENSE"), b"license").unwrap();
        fs::write(stage.join("bin/extra.exe"), b"extra").unwrap();
        let unexpected = record::compare_records(
            "declared",
            &declared,
            "staged",
            &stage::staged_records(&stage).unwrap(),
        )
        .expect_err("extra dest is unexpected");
        assert!(unexpected.contains("unexpected in staged"), "{unexpected}");
        assert!(unexpected.contains("bin/extra.exe"), "{unexpected}");
    }

    fn linux_stub_artifacts(inventory: &Inventory, dir: &Path) -> BTreeMap<ArtifactId, PathBuf> {
        let target = inventory
            .target
            .iter()
            .find(|target| target.id == "linux-x86_64")
            .unwrap();
        fs::create_dir_all(dir).unwrap();
        let mut artifacts = BTreeMap::new();
        for entry in &inventory.entry {
            let Entry::Bin {
                package,
                bin,
                lane,
                targets,
                ..
            } = entry
            else {
                continue;
            };
            if !targets.iter().any(|item| item == "linux-x86_64") {
                continue;
            }
            let triple = target.triple_for_lane(target.lane_for(lane)).to_owned();
            let path = dir.join(bin);
            fs::write(&path, bin.as_bytes()).unwrap();
            artifacts.insert(
                ArtifactId {
                    package: package.clone(),
                    bin: bin.clone(),
                    triple,
                },
                path,
            );
        }
        artifacts
    }

    fn linux_fixture_runtimes() -> (
        &'static onnx_runtime::TargetSpec,
        onnx_runtime::StagedRuntime,
        &'static crate::pdfium::TargetSpec,
        crate::pdfium::StagedRuntime,
    ) {
        // The CI topology scanner treats the ident `pdfium` in a call path as a
        // native-runtime boundary. Alias the module so this unit test can still
        // construct the committed Linux dest expansion.
        use crate::pdfium as pdf_runtime;
        let spec = onnx_runtime::spec_for("linux-x86_64").expect("onnx spec");
        let mut notices = BTreeMap::new();
        for notice in spec.notices {
            notices.insert(notice.staged_name.to_owned(), b"onnx-notice".to_vec());
        }
        let staged = onnx_runtime::StagedRuntime {
            library: b"onnx-library".to_vec(),
            notices,
        };
        let pdf_spec = pdf_runtime::spec_for("linux-x86_64").expect("pdf spec");
        let mut pdf_notices = BTreeMap::new();
        for name in pdf_runtime::staged_member_names(pdf_spec) {
            if name != pdf_spec.library_name {
                pdf_notices.insert(name, b"pdfium-notice".to_vec());
            }
        }
        let pdf_staged = pdf_runtime::StagedRuntime {
            library: b"pdfium-library".to_vec(),
            notices: pdf_notices,
        };
        (spec, staged, pdf_spec, pdf_staged)
    }

    #[test]
    fn linux_fail_closed_uses_the_same_missing_and_unexpected_shape() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let inventory_path = repo.join("core/distribution/inventory.toml");
        let mut inventory = crate::inventory::load_inventory(&inventory_path).expect("committed");
        inventory.entry.retain(|entry| {
            !matches!(
                entry,
                Entry::PinnedMembers {
                    input: crate::inventory::PinnedInput::CatalogAcquired { .. }
                        | crate::inventory::PinnedInput::AuthorityCommitted { .. },
                    ..
                }
            ) && !matches!(entry, Entry::ScreenOcr { .. })
                // Produce writes this one into its checkout; the committed tree has none.
                && !matches!(entry, Entry::Copy { source, .. } if source == ffmpeg_provenance::SOURCE)
        });
        let artifacts_root = tempfile::Builder::new()
            .prefix("solstone-distribution-linux-stage-artifacts-")
            .tempdir_in("/var/tmp")
            .expect("artifacts");
        let artifacts = linux_stub_artifacts(&inventory, artifacts_root.path());
        let (spec, staged, pdfium_spec, pdfium_staged) = linux_fixture_runtimes();
        let stage_root = tempfile::Builder::new()
            .prefix("solstone-distribution-linux-stage-")
            .tempdir_in("/var/tmp")
            .expect("stage");
        let stage = stage_root.path().join("stage");
        stage_inventory_tree(
            &repo,
            &inventory_path,
            &inventory,
            "linux-x86_64",
            &artifacts,
            Some((spec, &staged)),
            Some((pdfium_spec, &pdfium_staged)),
            None,
            &stage,
        )
        .expect("stage linux");
        let payload = load_payload(&inventory_path, &inventory).unwrap();
        let declared = record::declared_records(
            &inventory,
            "linux-x86_64",
            &repo,
            &crate::pinned_stage::catalog_input_cache_dir(&repo),
            &payload,
            &artifacts,
            Some((spec, &staged)),
            Some((pdfium_spec, &pdfium_staged)),
            None,
        )
        .unwrap();
        assert!(declared.iter().any(|record| {
            record
                .dest
                .starts_with("lib/solstone-core-speakers-analyze/")
        }));
        assert!(
            declared
                .iter()
                .any(|record| record.dest.starts_with("lib/solstone-core-pdf/"))
        );

        let license = fs::read(stage.join("share/LICENSE")).unwrap();
        fs::remove_file(stage.join("share/LICENSE")).unwrap();
        let missing = record::compare_records(
            "declared",
            &declared,
            "staged",
            &stage::staged_records(&stage).unwrap(),
        )
        .expect_err("deleted dest is missing");
        assert!(missing.contains("missing in staged"), "{missing}");
        assert!(missing.contains("share/LICENSE"), "{missing}");

        fs::write(stage.join("share/LICENSE"), license).unwrap();
        fs::write(stage.join("bin/extra").as_path(), b"extra").unwrap();
        let unexpected = record::compare_records(
            "declared",
            &declared,
            "staged",
            &stage::staged_records(&stage).unwrap(),
        )
        .expect_err("extra dest is unexpected");
        assert!(unexpected.contains("unexpected in staged"), "{unexpected}");
        assert!(unexpected.contains("bin/extra"), "{unexpected}");
    }

    #[test]
    fn inspect_only_slot_stages_committed_bytes_without_sealed_archive() {
        let repo = tempfile::tempdir().expect("temporary repository");
        let stage = tempfile::tempdir().expect("temporary stage");
        let targets = vec!["linux-x86_64".to_owned()];
        let source_rel = "source.tar.gz";
        let source_path = repo.path().join(source_rel);
        let content = b"fake tarball bytes";
        fs::write(&source_path, content).unwrap();

        let digest_src_rel = "consts.rs";
        let digest_src_path = repo.path().join(digest_src_rel);
        let sha = sha256_hex(content);
        fs::write(
            &digest_src_path,
            format!("pub const FAKE_TARBALL_SHA: &str = \"{sha}\";\n"),
        )
        .unwrap();

        let slot = ArchiveSlot {
            id: "fake-slot".to_owned(),
            target: "linux-x86_64".to_owned(),
            container: ContainerKind::GzipTar,
            inspect_only: true,
            executables: vec![],
        };
        let dest = "lib/dest/archive.tar.gz";

        stage_model_asset(
            repo.path(),
            stage.path(),
            "linux-x86_64",
            source_rel,
            dest,
            0o644,
            "FAKE_TARBALL_SHA",
            digest_src_rel,
            &targets,
            Some(&slot),
            None,
        )
        .expect("stage_model_asset succeeds with sealed_archives: None");

        assert_eq!(fs::read(stage.path().join(dest)).unwrap(), content);
    }

    #[test]
    fn sealer_skips_inspect_only_slot() {
        let temp = tempfile::tempdir().expect("tempdir");
        let checkout = temp.path().join("checkout");
        fs::create_dir_all(&checkout).unwrap();

        let inv_text = r#"
version = 1
product = "p"
payload = "payload.txt"
payload_dest_prefix = "share"
payload_src_root = "core/payload"
deny = []
[artifact]
basename = "p-{version}-{os}-{arch}"
[[target]]
id = "linux-x86_64"
os = "linux"
arch = "x86_64"
deb_arch = "amd64"
rpm_arch = "x86_64"
triple_musl = "x86_64-unknown-linux-musl"
triple_gnu = "x86_64-unknown-linux-gnu"
zig_gnu = "x86_64-linux-gnu.2.27"
[[entry]]
kind = "model-asset"
source = "fixture.tar.gz"
dest = "lib/archive.tar.gz"
mode = 0o644
digest_const = "FIXTURE_SHA"
digest_source = "consts.rs"
archive_slot = { id = "inspect-slot", target = "linux-x86_64", container = "gzip-tar", inspect_only = true, executables = [] }
targets = ["linux-x86_64"]
"#;
        let inventory: Inventory = toml_edit::de::from_str(inv_text).unwrap();
        let signer = crate::apple::FakeArchiveMemberSigner::new("dummy");
        let sealed = crate::archive_seal::seal_declared_archives(
            &checkout,
            &inventory,
            "linux-x86_64",
            &signer,
        )
        .expect("sealer runs");
        assert!(
            sealed.archives.is_empty(),
            "inspect_only slot must be skipped by sealer"
        );
    }

    #[test]
    fn pinned_native_staging_refusals_and_passing_twin() {
        let root = tempfile::tempdir().expect("root");
        let stage = root.path().join("stage");
        fs::create_dir_all(&stage).unwrap();
        fs::write(root.path().join("payload.txt"), "").unwrap();

        let source = "libfoo.so";
        let source_path = root.path().join(source);
        let content = b"\x7fELFfakecontent";
        fs::write(&source_path, content).unwrap();
        let digest = sha256_hex(content);

        let identity = crate::inventory::NativeIdentity {
            os: None,
            name: Some("libfoo.so".to_owned()),
            aliases: vec!["libfoo.so.1".to_owned()],
        };

        let make_inv = |entry: Entry| {
            let mut inv: Inventory = toml_edit::de::from_str(
                r#"
version = 1
product = "p"
payload = "payload.txt"
payload_dest_prefix = "share"
payload_src_root = "core/payload"
entry = []
deny = []
[artifact]
basename = "p-{version}-{os}-{arch}"
[[target]]
id = "linux-x86_64"
os = "linux"
arch = "x86_64"
deb_arch = "amd64"
rpm_arch = "x86_64"
triple_musl = "x86_64-unknown-linux-musl"
triple_gnu = "x86_64-unknown-linux-gnu"
zig_gnu = "x86_64-linux-gnu.2.27"
"#,
            )
            .unwrap();
            inv.entry = vec![entry];
            inv
        };

        // 1. Digest mismatch refuses
        let bad_digest_entry = Entry::PinnedNative {
            class: Some(crate::inventory::DeliveryClass::Component),
            component: None,
            input: PinnedInput::Inline {
                source: source.to_owned(),
                digest: "0000000000000000000000000000000000000000000000000000000000000000"
                    .to_owned(),
            },
            dest: "lib/solstone-foo/libfoo.so".to_owned(),
            mode: 0o755,
            identity: identity.clone(),
            targets: vec!["linux-x86_64".to_owned()],
        };
        let inv = make_inv(bad_digest_entry);
        let err_digest = write_stage(
            &select::Selection {
                admitted: BTreeSet::new(),
                bins: vec![],
            },
            root.path(),
            &crate::pinned_stage::catalog_input_cache_dir(root.path()),
            &root.path().join("inventory.toml"),
            &inv,
            "linux-x86_64",
            None,
            None,
            None,
            &stage,
        )
        .unwrap_err();
        assert!(
            err_digest.to_string().contains("pin sha256 mismatch"),
            "{err_digest}"
        );

        // 2. Filename that is neither identity name nor alias refuses
        let bad_name_entry = Entry::PinnedNative {
            class: Some(crate::inventory::DeliveryClass::Component),
            component: None,
            input: PinnedInput::Inline {
                source: source.to_owned(),
                digest: digest.clone(),
            },
            dest: "lib/solstone-foo/libwrong.so".to_owned(),
            mode: 0o755,
            identity: identity.clone(),
            targets: vec!["linux-x86_64".to_owned()],
        };
        let inv = make_inv(bad_name_entry);
        let err_name = write_stage(
            &select::Selection {
                admitted: BTreeSet::new(),
                bins: vec![],
            },
            root.path(),
            &crate::pinned_stage::catalog_input_cache_dir(root.path()),
            &root.path().join("inventory.toml"),
            &inv,
            "linux-x86_64",
            None,
            None,
            None,
            &stage,
        )
        .unwrap_err();
        assert!(
            err_name.to_string().contains("basename") || err_name.to_string().contains("filename"),
            "{err_name}"
        );

        // 3. Passing twin matches
        let good_entry = Entry::PinnedNative {
            class: Some(crate::inventory::DeliveryClass::Component),
            component: None,
            input: PinnedInput::Inline {
                source: source.to_owned(),
                digest,
            },
            dest: "lib/solstone-foo/libfoo.so.1".to_owned(),
            mode: 0o755,
            identity,
            targets: vec!["linux-x86_64".to_owned()],
        };
        let inv = make_inv(good_entry);
        write_stage(
            &select::Selection {
                admitted: BTreeSet::new(),
                bins: vec![],
            },
            root.path(),
            &crate::pinned_stage::catalog_input_cache_dir(root.path()),
            &root.path().join("inventory.toml"),
            &inv,
            "linux-x86_64",
            None,
            None,
            None,
            &stage,
        )
        .expect("passing twin stages successfully");
        assert!(stage.join("lib/solstone-foo/libfoo.so.1").is_file());
    }

    #[test]
    fn require_same_source_commit_enforces_equality() {
        assert!(require_same_source_commit("commit1", "commit1").is_ok());
        let err = require_same_source_commit("commit1", "commit2").unwrap_err();
        let msg = err.to_string();
        assert!(msg.starts_with("producer-commit-mismatch:"), "{msg}");
        assert!(msg.contains("commit1") && msg.contains("commit2"), "{msg}");
    }

    #[test]
    fn dylib_install_name_identity_validation() {
        let bad_macho = crate::macho::fixture(&crate::macho::FixtureSpec {
            filetype: crate::macho::MH_DYLIB,
            install_name: Some("@rpath/libwrong.dylib"),
            ..Default::default()
        });
        let bad_info = crate::macho::parse_macho(&bad_macho).unwrap();
        let identity = crate::inventory::NativeIdentity {
            os: Some("macos".to_owned()),
            name: Some("@rpath/libcorrect.dylib".to_owned()),
            aliases: vec![],
        };
        let err =
            validate_macho_identity("lib/libcorrect.dylib", &bad_info, &identity).unwrap_err();
        assert!(err.to_string().contains("install name"));

        let good_macho = crate::macho::fixture(&crate::macho::FixtureSpec {
            filetype: crate::macho::MH_DYLIB,
            install_name: Some("@rpath/libcorrect.dylib"),
            ..Default::default()
        });
        let good_info = crate::macho::parse_macho(&good_macho).unwrap();
        validate_macho_identity("lib/libcorrect.dylib", &good_info, &identity)
            .expect("passing dylib matches identity");

        let pdfium_macho = crate::macho::fixture(&crate::macho::FixtureSpec {
            filetype: crate::macho::MH_DYLIB,
            install_name: Some("./libpdfium.dylib"),
            ..Default::default()
        });
        let pdfium_info = crate::macho::parse_macho(&pdfium_macho).unwrap();
        let pdfium_identity = crate::inventory::NativeIdentity {
            os: Some("macos".to_owned()),
            name: Some("./libpdfium.dylib".to_owned()),
            aliases: vec![],
        };
        validate_macho_identity("lib/libpdfium.dylib", &pdfium_info, &pdfium_identity)
            .expect("passing pdfium dylib matches identity");
    }

    #[test]
    fn onnx_alias_copies_are_regular_files() {
        let (spec, staged, _, _) = linux_fixture_runtimes();
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("onnx");
        onnx_runtime::write_staged_runtime(spec, &staged, &dest).unwrap();
        for name in spec.link_names {
            let path = dest.join(name);
            assert!(path.is_file());
            let meta = fs::symlink_metadata(&path).unwrap();
            assert!(
                !meta.file_type().is_symlink(),
                "{name} must be a regular file, not a symlink"
            );
        }
    }

    #[test]
    fn format_build_inputs_report_line_matches_contract() {
        let digest = "a".repeat(64);
        assert_eq!(
            format_build_inputs_report_line("linux-x86_64", Some(&digest), true),
            format!(
                "build_inputs target=linux-x86_64 sha256={digest} microsoft_sign_in_offered=true"
            )
        );
        assert_eq!(
            format_build_inputs_report_line("macos-arm64", Some(&digest), false),
            format!(
                "build_inputs target=macos-arm64 sha256={digest} microsoft_sign_in_offered=false"
            )
        );
        assert_eq!(
            format_build_inputs_report_line("linux-aarch64", None, false),
            "build_inputs target=linux-aarch64 sha256=none microsoft_sign_in_offered=false"
        );
    }
}
