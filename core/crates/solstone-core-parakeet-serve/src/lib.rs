// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Persistent owner-scoped IPC helper wrapping `libparakeet` (C API ABI v10).
//!
//! Designed to run in a dynamically linked build lane so static musl core binaries
//! stay free of `dlopen` / `libloading` while isolating native memory and hangs.

use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};
use solstone_core_parakeet_sys::{
    EXPECTED_ABI_VERSION, LibraryErrorKind, ParakeetLibrary, ParakeetSysError,
};
use solstone_core_parakeet_wire::{
    DEFAULT_DEADLINE_MS, DEFAULT_MAX_AUDIO_SECONDS, DEFAULT_MAX_OUTPUT_BYTES,
    DEFAULT_MAX_REQUEST_BODY_BYTES, SAMPLE_RATE,
};

pub const HELPER_NAME: &str = "solstone-core-parakeet-serve";
pub const EXIT_OK: u8 = 0;
pub const EXIT_FAILURE: u8 = 1;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_HOST_UNAVAILABLE: u8 = 69;

#[cfg(windows)]
pub const WINDOWS_PARAKEET_LIBRARY_MEMBER: &str =
    solstone_core_installed_payload::windows_payload::WINDOWS_PARAKEET_LIBRARY;
#[cfg(not(windows))]
pub const WINDOWS_PARAKEET_LIBRARY_MEMBER: &str = "lib/solstone-native/parakeet.dll";
#[cfg(windows)]
pub const WINDOWS_PARAKEET_MODEL_MEMBER: &str =
    solstone_core_installed_payload::windows_payload::WINDOWS_PARAKEET_MODEL;
#[cfg(not(windows))]
pub const WINDOWS_PARAKEET_MODEL_MEMBER: &str =
    "lib/solstone_journal_models/assets/parakeet/tdt-0.6b-v3-q8_0.gguf";

/// Release SHA-256 pins for bundled Linux `libparakeet.so` builds (`v0.6.1-sol1`).
/// `None` fails closed in release builds when a target/backend pair is unsealed.
pub const LINUX_CPU_X64_SHA256: Option<&str> =
    Some("f3a99b5fa27ec235d3d03d93925d3f203055f0ef180ec64ba6b6a24ac4dd75ea");
pub const LINUX_CPU_ARM64_SHA256: Option<&str> =
    Some("a51b7c5bf8bcc77e401a92eee7d9c32081ac470d92ba585af024cac1334a8d99");
pub const LINUX_VULKAN_X64_SHA256: Option<&str> =
    Some("da164d29ee2f70f1b9fef0dbb090f69d58f0021eb34a489bf0515411dc3537fc");
pub const LINUX_VULKAN_ARM64_SHA256: Option<&str> =
    Some("ba0b280bdc0e5b8993028c8e254d0e6c17303f982c3e15d06b592dd91d3e70bb");

pub const USAGE: &str = "\
Usage:
  solstone-core-parakeet-serve --version
  solstone-core-parakeet-serve --help
  solstone-core-parakeet-serve probe --backend <cpu|vulkan>
  solstone-core-parakeet-serve serve --journal <dir> --model <path> --backend <cpu|vulkan> --threads <N>
      [--max-audio-seconds 300] [--max-request-bytes 20971520]
      [--max-output-bytes 8388608] [--deadline-ms 300000]";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BackendKind {
    Cpu,
    Vulkan,
}

impl BackendKind {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "cpu" => Ok(Self::Cpu),
            "vulkan" => Ok(Self::Vulkan),
            other => Err(format!(
                "invalid --backend '{other}' (expected cpu or vulkan)"
            )),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Vulkan => "vulkan",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeOptions {
    pub backend: BackendKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServeOptions {
    pub journal: PathBuf,
    pub model: PathBuf,
    pub backend: BackendKind,
    pub threads: i32,
    pub max_audio_seconds: u32,
    pub max_request_bytes: usize,
    pub max_output_bytes: usize,
    pub deadline_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CliCommand {
    Version,
    Help,
    Probe(ProbeOptions),
    Serve(ServeOptions),
}

#[derive(Debug, Serialize)]
struct ProbeOkOutput {
    ok: bool,
    abi_version: i32,
    lib_version: String,
    backend: &'static str,
}

#[derive(Debug, Serialize)]
struct ProbeErrOutput {
    ok: bool,
    error_code: &'static str,
    backend: &'static str,
    detail: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PinError {
    Unsealed,
    HashMismatch { expected: String, actual: String },
    Unreadable { detail: String },
    ManifestRejected { detail: String },
    UnsupportedPlatform,
}

impl PinError {
    #[must_use]
    pub const fn error_code(&self) -> &'static str {
        match self {
            Self::Unsealed => "unsealed_library_pin",
            Self::HashMismatch { .. } => "library_hash_mismatch",
            Self::Unreadable { .. } => "library_unreadable",
            Self::ManifestRejected { .. } => "manifest_rejected",
            Self::UnsupportedPlatform => "unsupported_platform",
        }
    }
}

impl fmt::Display for PinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsealed => f.write_str("parakeet library SHA-256 pin is not sealed"),
            Self::HashMismatch { expected, actual } => {
                write!(
                    f,
                    "parakeet library SHA-256 mismatch (expected {expected}, got {actual})"
                )
            }
            Self::Unreadable { detail } => write!(f, "could not read parakeet library: {detail}"),
            Self::ManifestRejected { detail } => {
                write!(
                    f,
                    "signed package verification rejected parakeet asset: {detail}"
                )
            }
            Self::UnsupportedPlatform => {
                f.write_str("solstone-core-parakeet-serve is unsupported on this platform")
            }
        }
    }
}

impl std::error::Error for PinError {}

/// Parse CLI arguments (`argv[1..]`). Pure and side-effect-free.
pub fn parse_args(args: &[String]) -> Result<CliCommand, String> {
    if args.is_empty() {
        return Err("missing command".to_owned());
    }
    match args[0].as_str() {
        "--version" | "-V" if args.len() == 1 => Ok(CliCommand::Version),
        "--help" | "-h" if args.len() == 1 => Ok(CliCommand::Help),
        "probe" => parse_probe_args(&args[1..]),
        "serve" => parse_serve_args(&args[1..]),
        other => Err(format!("unknown argument or command '{other}'")),
    }
}

fn parse_probe_args(args: &[String]) -> Result<CliCommand, String> {
    let mut backend = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--backend" => {
                let value = next_arg(args, &mut i, "--backend")?;
                backend = Some(BackendKind::parse(value)?);
            }
            "--help" | "-h" => return Ok(CliCommand::Help),
            other => return Err(format!("unknown probe flag '{other}'")),
        }
        i += 1;
    }
    let backend = backend.ok_or_else(|| "probe requires --backend <cpu|vulkan>".to_owned())?;
    Ok(CliCommand::Probe(ProbeOptions { backend }))
}

fn parse_serve_args(args: &[String]) -> Result<CliCommand, String> {
    let mut journal: Option<PathBuf> = None;
    let mut model: Option<PathBuf> = None;
    let mut backend: Option<BackendKind> = None;
    let mut threads: Option<i32> = None;
    let mut max_audio_seconds = DEFAULT_MAX_AUDIO_SECONDS;
    let mut max_request_bytes = DEFAULT_MAX_REQUEST_BODY_BYTES;
    let mut max_output_bytes = DEFAULT_MAX_OUTPUT_BYTES;
    let mut deadline_ms = DEFAULT_DEADLINE_MS;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--journal" => journal = Some(PathBuf::from(next_arg(args, &mut i, "--journal")?)),
            "--model" => model = Some(PathBuf::from(next_arg(args, &mut i, "--model")?)),
            "--backend" => {
                backend = Some(BackendKind::parse(next_arg(args, &mut i, "--backend")?)?)
            }
            "--threads" => {
                let raw = next_arg(args, &mut i, "--threads")?;
                let val: i32 = raw
                    .parse()
                    .map_err(|_| format!("invalid --threads '{raw}'"))?;
                if val < 1 {
                    return Err("--threads must be >= 1".to_owned());
                }
                threads = Some(val);
            }
            "--max-audio-seconds" => {
                let raw = next_arg(args, &mut i, "--max-audio-seconds")?;
                max_audio_seconds = raw
                    .parse()
                    .map_err(|_| format!("invalid --max-audio-seconds '{raw}'"))?;
                if max_audio_seconds == 0 {
                    return Err("--max-audio-seconds must be >= 1".to_owned());
                }
            }
            "--max-request-bytes" => {
                let raw = next_arg(args, &mut i, "--max-request-bytes")?;
                max_request_bytes = raw
                    .parse()
                    .map_err(|_| format!("invalid --max-request-bytes '{raw}'"))?;
                if max_request_bytes == 0 {
                    return Err("--max-request-bytes must be >= 1".to_owned());
                }
            }
            "--max-output-bytes" => {
                let raw = next_arg(args, &mut i, "--max-output-bytes")?;
                max_output_bytes = raw
                    .parse()
                    .map_err(|_| format!("invalid --max-output-bytes '{raw}'"))?;
                if max_output_bytes == 0 {
                    return Err("--max-output-bytes must be >= 1".to_owned());
                }
            }
            "--deadline-ms" => {
                let raw = next_arg(args, &mut i, "--deadline-ms")?;
                deadline_ms = raw
                    .parse()
                    .map_err(|_| format!("invalid --deadline-ms '{raw}'"))?;
                if deadline_ms == 0 {
                    return Err("--deadline-ms must be >= 1".to_owned());
                }
            }
            "--help" | "-h" => return Ok(CliCommand::Help),
            other => return Err(format!("unknown serve flag '{other}'")),
        }
        i += 1;
    }

    let journal = journal.ok_or_else(|| "serve requires --journal <dir>".to_owned())?;
    let model = model.ok_or_else(|| "serve requires --model <path>".to_owned())?;
    let backend = backend.ok_or_else(|| "serve requires --backend <cpu|vulkan>".to_owned())?;
    let threads = threads.ok_or_else(|| "serve requires --threads <N>".to_owned())?;

    if journal.as_os_str().is_empty() || model.as_os_str().is_empty() {
        return Err("--journal and --model must be non-empty paths".to_owned());
    }
    let min_pcm_bytes = (max_audio_seconds as usize)
        .checked_mul(SAMPLE_RATE as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "--max-audio-seconds overflows sample byte count".to_owned())?;
    if max_request_bytes < min_pcm_bytes {
        return Err(format!(
            "--max-request-bytes ({max_request_bytes}) is smaller than {max_audio_seconds}s of PCM ({min_pcm_bytes} bytes)"
        ));
    }
    Ok(CliCommand::Serve(ServeOptions {
        journal,
        model,
        backend,
        threads,
        max_audio_seconds,
        max_request_bytes,
        max_output_bytes,
        deadline_ms,
    }))
}

fn next_arg<'a>(args: &'a [String], index: &mut usize, flag: &str) -> Result<&'a str, String> {
    *index += 1;
    args.get(*index)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value for {flag}"))
}

/// Validate placement environment variables required before opening `libparakeet`.
pub fn validate_placement_env(
    backend: BackendKind,
    mut lookup: impl FnMut(&str) -> Option<String>,
) -> Result<(), String> {
    if lookup("PARAKEET_ATT_CONTEXT").as_deref() != Some("128") {
        return Err("PARAKEET_ATT_CONTEXT must be set to '128'".to_owned());
    }
    if backend == BackendKind::Cpu {
        if lookup("PARAKEET_SUBSAMPLING_TILE").as_deref() != Some("256") {
            return Err(
                "PARAKEET_SUBSAMPLING_TILE must be set to '256' for cpu backend".to_owned(),
            );
        }
        let device = lookup("PARAKEET_DEVICE");
        if !device
            .as_deref()
            .is_some_and(|value| value.eq_ignore_ascii_case("cpu"))
        {
            return Err("PARAKEET_DEVICE must be set to 'cpu' for cpu backend".to_owned());
        }
    }
    Ok(())
}

/// Look up the compiled-in Linux SHA-256 pin for `(arch, backend)`.
#[must_use]
pub const fn linux_library_pin(arch: &str, backend: BackendKind) -> Option<&'static str> {
    match (arch.as_bytes(), backend) {
        (b"x86_64", BackendKind::Cpu) => LINUX_CPU_X64_SHA256,
        (b"aarch64", BackendKind::Cpu) => LINUX_CPU_ARM64_SHA256,
        (b"x86_64", BackendKind::Vulkan) => LINUX_VULKAN_X64_SHA256,
        (b"aarch64", BackendKind::Vulkan) => LINUX_VULKAN_ARM64_SHA256,
        _ => None,
    }
}

/// Verify a file's SHA-256 in 64 KiB streaming chunks against an expected lowercase hex pin.
pub fn verify_pinned_file(path: &Path, expected_pin: Option<&str>) -> Result<(), PinError> {
    let Some(expected) = expected_pin else {
        return Err(PinError::Unsealed);
    };
    let mut file = File::open(path).map_err(|error| PinError::Unreadable {
        detail: error.to_string(),
    })?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 64 * 1024];
    loop {
        let count = file.read(&mut buf).map_err(|error| PinError::Unreadable {
            detail: error.to_string(),
        })?;
        if count == 0 {
            break;
        }
        hasher.update(&buf[..count]);
    }
    let digest = hasher.finalize();
    let mut actual = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut actual, "{byte:02x}");
    }
    if actual != expected.to_ascii_lowercase() {
        return Err(PinError::HashMismatch {
            expected: expected.to_ascii_lowercase(),
            actual,
        });
    }
    Ok(())
}

/// Compare two paths for drive-component (on Windows) and canonical identity agreement,
/// rejecting traversal, mismatched segments, or external aliases.
#[cfg(any(windows, test))]
#[must_use]
pub fn matches_declared_member_path(requested: &Path, declared: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::path::{Component, Prefix};

        fn drive_components(path: &Path) -> Option<(u8, Vec<&OsStr>)> {
            let mut parts = path.components();
            let Some(Component::Prefix(prefix)) = parts.next() else {
                return None;
            };
            let drive = match prefix.kind() {
                Prefix::Disk(d) | Prefix::VerbatimDisk(d) => d.to_ascii_uppercase(),
                _ => return None,
            };
            if parts.next() != Some(Component::RootDir) {
                return None;
            }
            let names = parts
                .map(|part| match part {
                    Component::Normal(name) => Some(name),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?;
            Some((drive, names))
        }

        let (Some((req_drive, req_names)), Some((decl_drive, decl_names))) =
            (drive_components(requested), drive_components(declared))
        else {
            return false;
        };
        if req_drive != decl_drive
            || req_names.len() != decl_names.len()
            || !req_names.iter().zip(&decl_names).all(|(a, b)| {
                a == b
                    || matches!((a.to_str(), b.to_str()), (Some(a), Some(b)) if a.eq_ignore_ascii_case(b))
            })
        {
            return false;
        }
    }
    #[cfg(not(windows))]
    {
        use std::path::Component;
        if requested
            .components()
            .any(|c| matches!(c, Component::ParentDir))
            || declared
                .components()
                .any(|c| matches!(c, Component::ParentDir))
        {
            return false;
        }
    }
    match (requested.canonicalize(), declared.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Admit `requested_lib` (and optional `requested_model`) strictly against verified
/// declared package paths before any loader invocation.
#[cfg(any(windows, test))]
pub fn open_admitted_library<T, F>(
    requested_lib: &Path,
    requested_model: Option<&Path>,
    verified: Result<(PathBuf, Option<PathBuf>), String>,
    loader: F,
) -> Result<(T, Option<PathBuf>), PinError>
where
    F: FnOnce(&Path) -> Result<T, PinError>,
{
    let (declared_lib, declared_model) =
        verified.map_err(|detail| PinError::ManifestRejected { detail })?;
    if !matches_declared_member_path(requested_lib, &declared_lib) {
        return Err(PinError::ManifestRejected {
            detail: "requested library path does not match declared signed member".to_owned(),
        });
    }
    let admitted_model = match (requested_model, declared_model) {
        (Some(req), Some(decl)) => {
            if !matches_declared_member_path(req, &decl) {
                return Err(PinError::ManifestRejected {
                    detail: "requested model path does not match declared signed member".to_owned(),
                });
            }
            Some(decl)
        }
        (Some(_), None) => {
            return Err(PinError::ManifestRejected {
                detail: "signed package manifest did not declare a model path".to_owned(),
            });
        }
        (None, _) => None,
    };
    let loaded = loader(&declared_lib)?;
    Ok((loaded, admitted_model))
}

/// True iff `device` satisfies the requested `backend` placement (case-insensitive `"cpu"`).
#[must_use]
pub fn backend_device_matches(backend: BackendKind, device: &str) -> bool {
    let trimmed = device.trim();
    if trimmed.is_empty() {
        return false;
    }
    match backend {
        BackendKind::Cpu => trimmed.eq_ignore_ascii_case("cpu"),
        BackendKind::Vulkan => !trimmed.eq_ignore_ascii_case("cpu"),
    }
}

/// Verify and resolve the native `libparakeet` path (and Windows admitted model path)
/// strictly from `current_exe()`'s install tree in release builds. Test environment
/// overrides exist only under `#[cfg(any(debug_assertions, test))]`.
pub fn resolve_and_verify_assets(
    backend: BackendKind,
    requested_model: Option<&Path>,
) -> Result<(PathBuf, Option<PathBuf>), PinError> {
    #[cfg(windows)]
    {
        // Windows admits one library from the install manifest; placement is not a path input.
        let _ = backend;
        solstone_core_win_dll_load::restrict_default_dll_directories().map_err(|error| {
            PinError::ManifestRejected {
                detail: format!("could not restrict default DLL search directories: {error}"),
            }
        })?;
        #[cfg(any(debug_assertions, test))]
        if let Some(root) = std::env::var_os("SOLSTONE_PARAKEET_TEST_MANIFEST_ROOT") {
            let root = PathBuf::from(root);
            let verified = verify_windows_manifest_at(&root, requested_model.is_some());
            let req_lib = std::env::var_os("SOLSTONE_PARAKEET_LIB")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join(WINDOWS_PARAKEET_LIBRARY_MEMBER));
            return open_admitted_library(&req_lib, requested_model, verified, |path| {
                Ok(path.to_path_buf())
            });
        }
        #[cfg(any(debug_assertions, test))]
        if let Some(override_lib) = std::env::var_os("SOLSTONE_PARAKEET_LIB") {
            let path = PathBuf::from(override_lib);
            if let Some(expected) = std::env::var_os("SOLSTONE_PARAKEET_EXPECTED_SHA256") {
                let expected = expected.to_string_lossy().into_owned();
                verify_pinned_file(&path, Some(&expected))?;
            }
            return Ok((path, requested_model.map(Path::to_path_buf)));
        }
        let exe = std::env::current_exe().map_err(|error| PinError::Unreadable {
            detail: error.to_string(),
        })?;
        let bin = exe.parent().ok_or_else(|| PinError::ManifestRejected {
            detail: "helper executable has no parent directory".to_owned(),
        })?;
        if bin.file_name() != Some(std::ffi::OsStr::new("bin")) {
            return Err(PinError::ManifestRejected {
                detail: "helper executable must reside in an install bin directory".to_owned(),
            });
        }
        let root = bin.parent().ok_or_else(|| PinError::ManifestRejected {
            detail: "helper install bin directory has no parent root".to_owned(),
        })?;
        let verified = verify_windows_manifest_at(root, requested_model.is_some());
        let req_lib = root.join(WINDOWS_PARAKEET_LIBRARY_MEMBER);
        open_admitted_library(&req_lib, requested_model, verified, |path| {
            Ok(path.to_path_buf())
        })
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        #[cfg(any(debug_assertions, test))]
        if let Some(override_lib) = std::env::var_os("SOLSTONE_PARAKEET_LIB") {
            let path = PathBuf::from(override_lib);
            if !path.is_file() {
                return Err(PinError::Unreadable {
                    detail: format!("library path is not a regular file: {}", path.display()),
                });
            }
            if let Some(expected) = std::env::var_os("SOLSTONE_PARAKEET_EXPECTED_SHA256") {
                let expected = expected.to_string_lossy().into_owned();
                verify_pinned_file(&path, Some(&expected))?;
            }
            return Ok((path, requested_model.map(Path::to_path_buf)));
        }
        let exe = std::env::current_exe().map_err(|error| PinError::Unreadable {
            detail: error.to_string(),
        })?;
        let bin = exe.parent().ok_or_else(|| PinError::Unreadable {
            detail: "helper executable has no parent directory".to_owned(),
        })?;
        let root = bin.parent().unwrap_or(bin);
        let filename = if cfg!(target_os = "macos") {
            "libparakeet.dylib"
        } else {
            "libparakeet.so"
        };
        let lib_path = root
            .join("lib")
            .join("solstone-parakeet")
            .join(backend.as_str())
            .join(filename);
        let pin = if cfg!(target_os = "linux") {
            linux_library_pin(std::env::consts::ARCH, backend)
        } else {
            None
        };
        verify_pinned_file(&lib_path, pin)?;
        Ok((lib_path, requested_model.map(Path::to_path_buf)))
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = (backend, requested_model);
        Err(PinError::UnsupportedPlatform)
    }
}

#[cfg(windows)]
fn verify_windows_manifest_at(
    root: &Path,
    include_model: bool,
) -> Result<(PathBuf, Option<PathBuf>), String> {
    let payload = solstone_core_installed_payload::windows_payload::verify_windows_payload(root)
        .map_err(|error| error.to_string())?;
    let lib = payload
        .declared_path(WINDOWS_PARAKEET_LIBRARY_MEMBER)
        .map_err(|error| error.to_string())?;
    let model = if include_model {
        Some(
            payload
                .declared_path(WINDOWS_PARAKEET_MODEL_MEMBER)
                .map_err(|error| error.to_string())?,
        )
    } else {
        None
    };
    Ok((lib, model))
}

/// Entry point wired from `src/main.rs`.
pub fn run_cli(args: &[String]) -> u8 {
    let command = match parse_args(args) {
        Ok(cmd) => cmd,
        Err(detail) => {
            eprintln!("{HELPER_NAME}: {detail}\n{USAGE}");
            return EXIT_USAGE;
        }
    };
    match command {
        CliCommand::Version => {
            println!("{HELPER_NAME} {}", env!("CARGO_PKG_VERSION"));
            EXIT_OK
        }
        CliCommand::Help => {
            println!("{USAGE}");
            EXIT_OK
        }
        CliCommand::Probe(opts) => run_probe(&opts),
        CliCommand::Serve(opts) => run_serve_cli(opts),
    }
}

fn run_probe(opts: &ProbeOptions) -> u8 {
    let (lib_path, _) = match resolve_and_verify_assets(opts.backend, None) {
        Ok(resolved) => resolved,
        Err(error) => {
            let exit = match error {
                PinError::Unreadable { .. } => EXIT_HOST_UNAVAILABLE,
                _ => EXIT_FAILURE,
            };
            print_probe_err(opts.backend, error.error_code(), error.to_string());
            return exit;
        }
    };
    match ParakeetLibrary::open(&lib_path) {
        Ok(library) => {
            let out = ProbeOkOutput {
                ok: true,
                abi_version: library.abi_version(),
                lib_version: library.version(),
                backend: opts.backend.as_str(),
            };
            println!(
                "{}",
                serde_json::to_string(&out).expect("serializing probe response")
            );
            EXIT_OK
        }
        Err(ParakeetSysError::Library {
            kind: LibraryErrorKind::OpenMpUnavailable,
            detail,
        }) => {
            print_probe_err(opts.backend, "openmp_runtime_unavailable", detail);
            EXIT_HOST_UNAVAILABLE
        }
        Err(ParakeetSysError::Library {
            kind: LibraryErrorKind::GpuLoaderUnavailable,
            detail,
        }) => {
            print_probe_err(opts.backend, "vulkan_loader_unavailable", detail);
            EXIT_HOST_UNAVAILABLE
        }
        Err(ParakeetSysError::AbiMismatch { actual }) => {
            print_probe_err(
                opts.backend,
                "abi_mismatch",
                format!("expected ABI {EXPECTED_ABI_VERSION}, got {actual}"),
            );
            EXIT_FAILURE
        }
        Err(ParakeetSysError::Symbol { name, detail }) => {
            print_probe_err(
                opts.backend,
                "missing_symbol",
                format!("missing symbol {name}: {detail}"),
            );
            EXIT_FAILURE
        }
        Err(other) => {
            print_probe_err(opts.backend, "library_load_failed", other.to_string());
            EXIT_FAILURE
        }
    }
}

fn print_probe_err(backend: BackendKind, error_code: &'static str, detail: String) {
    let out = ProbeErrOutput {
        ok: false,
        error_code,
        backend: backend.as_str(),
        detail,
    };
    println!(
        "{}",
        serde_json::to_string(&out).expect("serializing probe error")
    );
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn run_serve_cli(_opts: ServeOptions) -> u8 {
    eprintln!("{HELPER_NAME}: unsupported on this platform");
    EXIT_FAILURE
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn run_serve_cli(opts: ServeOptions) -> u8 {
    if !opts.model.is_file() {
        eprintln!("{HELPER_NAME}: model path is not an existing regular file");
        return EXIT_USAGE;
    }
    if let Err(detail) = validate_placement_env(opts.backend, |k| std::env::var(k).ok()) {
        eprintln!("{HELPER_NAME}: {detail}");
        return EXIT_USAGE;
    }
    let (lib_path, admitted_model) =
        match resolve_and_verify_assets(opts.backend, Some(&opts.model)) {
            Ok(resolved) => resolved,
            Err(error) => {
                eprintln!("{HELPER_NAME}: {error}");
                return EXIT_FAILURE;
            }
        };
    let model_path = admitted_model.unwrap_or_else(|| opts.model.clone());
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(error) => {
            eprintln!("{HELPER_NAME}: failed to build async runtime: {error}");
            return EXIT_FAILURE;
        }
    };
    match runtime.block_on(server::serve_cli_async(opts, lib_path, model_path)) {
        Ok(()) => EXIT_OK,
        Err(error) => {
            eprintln!("{HELPER_NAME}: {error}");
            EXIT_FAILURE
        }
    }
}

/// Reusable single-thread deadline watchdog using a `Condvar` (zero thread leak across calls).
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub mod watchdog {
    use std::sync::{Arc, Condvar, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    struct State {
        generation: u64,
        armed: Option<(u64, Instant)>,
        stop: bool,
    }

    pub struct DeadlineWatchdog {
        shared: Arc<(Mutex<State>, Condvar)>,
        handle: Option<JoinHandle<()>>,
    }

    pub struct WatchdogGuard {
        shared: Arc<(Mutex<State>, Condvar)>,
        generation: u64,
    }

    impl DeadlineWatchdog {
        /// Spawn one reusable watchdog thread that invokes `on_expire` when an armed
        /// deadline elapses before its guard drops.
        pub fn new(on_expire: impl Fn() + Send + Sync + 'static) -> std::io::Result<Self> {
            let shared = Arc::new((
                Mutex::new(State {
                    generation: 0,
                    armed: None,
                    stop: false,
                }),
                Condvar::new(),
            ));
            let worker_shared = Arc::clone(&shared);
            let handle = thread::Builder::new()
                .name("parakeet-deadline".to_owned())
                .spawn(move || {
                    let (lock, cvar) = &*worker_shared;
                    let mut guard = lock.lock().expect("watchdog mutex");
                    loop {
                        if guard.stop {
                            return;
                        }
                        let Some((gen_id, deadline)) = guard.armed else {
                            guard = cvar.wait(guard).expect("watchdog wait");
                            continue;
                        };
                        let now = Instant::now();
                        if now >= deadline {
                            guard.armed = None;
                            drop(guard);
                            on_expire();
                            return;
                        }
                        let (next_guard, _) = cvar
                            .wait_timeout(guard, deadline - now)
                            .expect("watchdog wait_timeout");
                        guard = next_guard;
                        if !guard.stop
                            && guard
                                .armed
                                .is_some_and(|(cur, dl)| cur == gen_id && Instant::now() >= dl)
                        {
                            guard.armed = None;
                            drop(guard);
                            on_expire();
                            return;
                        }
                    }
                })?;
            Ok(Self {
                shared,
                handle: Some(handle),
            })
        }

        #[must_use]
        pub fn arm(&self, duration: Duration) -> WatchdogGuard {
            let (lock, cvar) = &*self.shared;
            let mut guard = lock.lock().expect("watchdog mutex");
            guard.generation = guard.generation.wrapping_add(1);
            let generation = guard.generation;
            guard.armed = Some((generation, Instant::now() + duration));
            cvar.notify_one();
            WatchdogGuard {
                shared: Arc::clone(&self.shared),
                generation,
            }
        }
    }

    impl Drop for WatchdogGuard {
        fn drop(&mut self) {
            let (lock, cvar) = &*self.shared;
            let mut guard = lock.lock().expect("watchdog mutex");
            if guard.armed.is_some_and(|(cur, _)| cur == self.generation) {
                guard.armed = None;
                cvar.notify_one();
            }
        }
    }

    impl Drop for DeadlineWatchdog {
        fn drop(&mut self) {
            {
                let (lock, cvar) = &*self.shared;
                let mut guard = lock.lock().expect("watchdog mutex");
                guard.stop = true;
                guard.armed = None;
                cvar.notify_one();
            }
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub mod server {
    use std::io;
    use std::path::PathBuf;
    use std::pin::pin;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, RwLock, mpsc};
    use std::time::{Duration, Instant};

    use solstone_core_parakeet_sys::{EXPECTED_ABI_VERSION, ParakeetLibrary, hard_exit_deadline};
    use solstone_core_parakeet_wire::{
        ErrorCode, ErrorResponse, Frame, HealthResponse, HealthStatus, MessageKind, SAMPLE_RATE,
        ShutdownAck, TranscribePcmRequest, TranscribePcmResponse, decode_pcm_f32le,
        normalize_capi_batch_json, read_frame, write_frame,
    };
    use tokio::io::{AsyncRead, AsyncWrite};
    use tokio::sync::{Notify, Semaphore, oneshot};

    use super::watchdog::DeadlineWatchdog;
    use super::{BackendKind, ServeOptions, backend_device_matches};

    const MAX_CONNECTIONS: usize = 16;
    const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);
    #[cfg(windows)]
    const PIPE_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

    #[derive(Clone)]
    struct ReadyInfo {
        lib_version: String,
        device: String,
        threads: i32,
    }

    struct Job {
        request_id: u64,
        audio_sha256: String,
        samples: Vec<f32>,
        reply: oneshot::Sender<Result<(TranscribePcmResponse, Vec<u8>), ErrorResponse>>,
    }

    struct SharedState {
        opts: ServeOptions,
        ready: RwLock<Option<ReadyInfo>>,
        in_flight: AtomicBool,
        shutdown_flag: AtomicBool,
        shutdown_notify: Notify,
        job_tx: std::sync::Mutex<Option<mpsc::SyncSender<Job>>>,
    }

    struct InFlightGuard(Arc<SharedState>);

    impl Drop for InFlightGuard {
        fn drop(&mut self) {
            self.0.in_flight.store(false, Ordering::Release);
        }
    }

    impl SharedState {
        fn health_response(&self) -> HealthResponse {
            let guard = self.ready.read().expect("ready rwlock");
            match guard.as_ref() {
                Some(info) => HealthResponse {
                    status: HealthStatus::Ready,
                    abi_version: EXPECTED_ABI_VERSION,
                    lib_version: info.lib_version.clone(),
                    backend: self.opts.backend.as_str().to_owned(),
                    device: info.device.clone(),
                    threads: info.threads,
                    pid: std::process::id(),
                    max_audio_seconds: self.opts.max_audio_seconds,
                    max_request_bytes: self.opts.max_request_bytes,
                    max_output_bytes: self.opts.max_output_bytes,
                },
                None => HealthResponse {
                    status: HealthStatus::Loading,
                    abi_version: EXPECTED_ABI_VERSION,
                    lib_version: String::new(),
                    backend: self.opts.backend.as_str().to_owned(),
                    device: String::new(),
                    threads: self.opts.threads,
                    pid: std::process::id(),
                    max_audio_seconds: self.opts.max_audio_seconds,
                    max_request_bytes: self.opts.max_request_bytes,
                    max_output_bytes: self.opts.max_output_bytes,
                },
            }
        }

        fn request_shutdown(&self) {
            self.shutdown_flag.store(true, Ordering::Release);
            let _ = self.job_tx.lock().expect("job_tx mutex").take();
            // The one waiter is the server's loop. It starts a new wait on each turn,
            // and the old one can end unread. This wake is kept for the next wait.
            self.shutdown_notify.notify_one();
        }
    }

    pub(super) async fn serve_cli_async(
        opts: ServeOptions,
        lib_path: PathBuf,
        model_path: PathBuf,
    ) -> Result<(), String> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            use solstone_core_parakeet_wire::transport::unix::{
                peer_is_this_account, resolve_unix_socket_path,
            };

            let resolved = resolve_unix_socket_path(&opts.journal)
                .map_err(|error| format!("resolve socket path: {error}"))?;
            let refused = Arc::new(AtomicU64::new(0));
            serve_unix_with_admission(
                opts,
                lib_path,
                model_path,
                resolved,
                Arc::new(peer_is_this_account),
                refused,
            )
            .await
        }
        #[cfg(windows)]
        {
            serve_windows(opts, lib_path, model_path).await
        }
    }

    type WorkerChannels = (oneshot::Receiver<Result<(), String>>, mpsc::Receiver<()>);

    fn spawn_inference_worker(
        shared: Arc<SharedState>,
        lib_path: PathBuf,
        model_path: PathBuf,
        job_rx: mpsc::Receiver<Job>,
        cleanup_before_exit: Arc<dyn Fn() + Send + Sync>,
    ) -> io::Result<WorkerChannels> {
        let (load_tx, load_rx) = oneshot::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let deadline_ms = shared.opts.deadline_ms;
        let max_output_bytes = shared.opts.max_output_bytes;
        let backend = shared.opts.backend;
        let threads = shared.opts.threads;

        std::thread::Builder::new()
            .name("parakeet-infer".to_owned())
            .spawn(move || {
                let _done = DoneSignal(done_tx);
                let mut load_tx = Some(load_tx);
                let result = (|| -> Result<(), String> {
                    if shared.shutdown_flag.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    let library = ParakeetLibrary::open(&lib_path)
                        .map_err(|error| format!("open library: {error}"))?;
                    let mut backend_initialized = false;
                    if backend == BackendKind::Cpu {
                        let applied = library
                            .set_threads(threads)
                            .map_err(|error| format!("set_threads: {error}"))?;
                        backend_initialized = true;
                        if applied != threads {
                            library.shutdown_backend();
                            return Err(format!(
                                "requested {threads} compute threads, library applied {applied}"
                            ));
                        }
                    }
                    let ctx = match library.load_model(&model_path) {
                        Ok(ctx) => ctx,
                        Err(error) => {
                            if backend_initialized {
                                library.shutdown_backend();
                            }
                            return Err(format!("load model: {error}"));
                        }
                    };
                    if shared.shutdown_flag.load(Ordering::Acquire) {
                        drop(ctx);
                        library.shutdown_backend();
                        return Ok(());
                    }
                    let device = match library.backend_device() {
                        Ok(device) => device,
                        Err(error) => {
                            drop(ctx);
                            library.shutdown_backend();
                            return Err(format!("query backend device: {error}"));
                        }
                    };
                    if !backend_device_matches(backend, &device) {
                        drop(ctx);
                        library.shutdown_backend();
                        return Err(format!(
                            "backend placement mismatch: requested {}, library selected '{device}'",
                            backend.as_str()
                        ));
                    }
                    let reported_threads = if backend == BackendKind::Cpu {
                        let actual = match library.get_threads() {
                            Ok(val) => val,
                            Err(error) => {
                                drop(ctx);
                                library.shutdown_backend();
                                return Err(format!("verify threads after load: {error}"));
                            }
                        };
                        if actual != threads {
                            drop(ctx);
                            library.shutdown_backend();
                            return Err(format!(
                                "compute thread count drifted after load: expected {threads}, got {actual}"
                            ));
                        }
                        actual
                    } else {
                        threads
                    };

                    let expire_cleanup = Arc::clone(&cleanup_before_exit);
                    let watchdog = match DeadlineWatchdog::new(move || {
                        expire_cleanup();
                        eprintln!(
                            "solstone-core-parakeet-serve: inference deadline exceeded; terminating"
                        );
                        hard_exit_deadline();
                    }) {
                        Ok(wd) => wd,
                        Err(error) => {
                            drop(ctx);
                            library.shutdown_backend();
                            return Err(format!("spawn deadline watchdog: {error}"));
                        }
                    };

                    {
                        let mut ready_guard = shared.ready.write().expect("ready rwlock");
                        *ready_guard = Some(ReadyInfo {
                            lib_version: library.version(),
                            device,
                            threads: reported_threads,
                        });
                    }
                    if let Some(tx) = load_tx.take() {
                        let _ = tx.send(Ok(()));
                    }

                    while let Ok(job) = job_rx.recv() {
                        if shared.shutdown_flag.load(Ordering::Acquire) {
                            let _ = job.reply.send(Err(ErrorResponse::new(
                                Some(job.request_id),
                                ErrorCode::NotReady,
                                "helper shutting down",
                            )));
                            break;
                        }
                        let started = Instant::now();
                        let duration_sec = job.samples.len() as f64 / f64::from(SAMPLE_RATE);
                        let guard = watchdog.arm(Duration::from_millis(deadline_ms));
                        let raw_res =
                            ctx.transcribe_pcm_json(&job.samples, SAMPLE_RATE as i32, 0);
                        drop(guard);
                        let elapsed_ms = started.elapsed().as_millis() as u64;
                        let reply = match raw_res {
                            Err(_) => Err(ErrorResponse::new(
                                Some(job.request_id),
                                ErrorCode::InferenceError,
                                "native transcription failed",
                            )),
                            Ok(raw) => match normalize_capi_batch_json(&raw, duration_sec) {
                                Err(norm_err) => Err(ErrorResponse::new(
                                    Some(job.request_id),
                                    ErrorCode::InferenceError,
                                    norm_err.to_string(),
                                )),
                                Ok(normalized) => match serde_json::to_vec(&normalized) {
                                    Err(_) => Err(ErrorResponse::new(
                                        Some(job.request_id),
                                        ErrorCode::InferenceError,
                                        "failed to serialize normalized transcript",
                                    )),
                                    Ok(bytes) if bytes.len() > max_output_bytes => {
                                        Err(ErrorResponse::new(
                                            Some(job.request_id),
                                            ErrorCode::OutputTooLarge,
                                            format!(
                                                "transcript JSON exceeded output limit ({} > {max_output_bytes} bytes)",
                                                bytes.len()
                                            ),
                                        ))
                                    }
                                    Ok(bytes) => Ok((
                                        TranscribePcmResponse {
                                            request_id: job.request_id,
                                            audio_sha256: job.audio_sha256,
                                            duration_sec,
                                            elapsed_ms,
                                        },
                                        bytes,
                                    )),
                                },
                            },
                        };
                        let _ = job.reply.send(reply);
                    }

                    drop(watchdog);
                    drop(ctx);
                    library.shutdown_backend();
                    Ok(())
                })();

                if let (Err(err), Some(tx)) = (result, load_tx.take()) {
                    let _ = tx.send(Err(err));
                }
            })?;
        Ok((load_rx, done_rx))
    }

    struct DoneSignal(mpsc::Sender<()>);

    impl Drop for DoneSignal {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    /// Run the Unix domain socket server with an injectable peer-admission check
    /// (production uses `peer_is_this_account`; tests can simulate foreign UID refusal).
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub async fn serve_unix_with_admission(
        opts: ServeOptions,
        lib_path: PathBuf,
        model_path: PathBuf,
        resolved: solstone_core_parakeet_wire::transport::unix::ResolvedUnixSocket,
        admit_peer: Arc<dyn Fn(&tokio::net::UnixStream) -> bool + Send + Sync>,
        refused_peers: Arc<AtomicU64>,
    ) -> Result<(), String> {
        use solstone_core_parakeet_wire::transport::unix::UnixSocketLease;
        use std::os::unix::fs::MetadataExt;

        let lease = UnixSocketLease::bind(&resolved)
            .await
            .map_err(|error| format!("bind Unix socket: {error}"))?;
        let unlink_path = lease.path().to_path_buf();
        let unlink_identity = lease.identity();
        let cleanup_before_exit: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            if std::fs::symlink_metadata(&unlink_path)
                .is_ok_and(|meta| (meta.dev(), meta.ino()) == unlink_identity)
            {
                let _ = std::fs::remove_file(&unlink_path);
            }
        });

        let (job_tx, job_rx) = mpsc::sync_channel::<Job>(1);
        let shared = Arc::new(SharedState {
            opts,
            ready: RwLock::new(None),
            in_flight: AtomicBool::new(false),
            shutdown_flag: AtomicBool::new(false),
            shutdown_notify: Notify::new(),
            job_tx: std::sync::Mutex::new(Some(job_tx)),
        });
        let (mut load_rx, done_rx) = spawn_inference_worker(
            Arc::clone(&shared),
            lib_path,
            model_path,
            job_rx,
            cleanup_before_exit,
        )
        .map_err(|error| format!("spawn inference worker: {error}"))?;

        let sem = Arc::new(Semaphore::new(MAX_CONNECTIONS));
        let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .map_err(|error| format!("register SIGTERM handler: {error}"))?;
        let mut load_done = false;
        let mut load_error: Option<String> = None;
        // One wait for all turns, since a new one doesn't hear an earlier Ctrl-C.
        let mut ctrl_c = pin!(tokio::signal::ctrl_c());

        loop {
            tokio::select! {
                _ = shared.shutdown_notify.notified() => break,
                _ = &mut ctrl_c => {
                    shared.request_shutdown();
                    break;
                }
                _ = sigterm.recv() => {
                    shared.request_shutdown();
                    break;
                }
                res = &mut load_rx, if !load_done => {
                    load_done = true;
                    match res {
                        Ok(Ok(())) => {}
                        Ok(Err(detail)) => {
                            load_error = Some(detail);
                            shared.request_shutdown();
                            break;
                        }
                        Err(_) => {
                            if !shared.shutdown_flag.load(Ordering::Acquire) {
                                load_error = Some("inference worker exited during load".to_owned());
                            }
                            shared.request_shutdown();
                            break;
                        }
                    }
                }
                accepted = lease.listener().accept() => {
                    let (stream, _) = match accepted {
                        Ok(pair) => pair,
                        Err(_) => continue,
                    };
                    if !admit_peer(&stream) {
                        if refused_peers.fetch_add(1, Ordering::AcqRel) == 0 {
                            eprintln!("solstone-core-parakeet-serve: refused connection from another account");
                        }
                        drop(stream);
                        continue;
                    }
                    let Ok(permit) = Arc::clone(&sem).try_acquire_owned() else {
                        drop(stream);
                        continue;
                    };
                    let conn_shared = Arc::clone(&shared);
                    tokio::spawn(async move {
                        let _permit = permit;
                        handle_connection(stream, conn_shared).await;
                    });
                }
            }
        }

        // Release socket lease before waiting/exiting so a forced deadline exit never leaks it.
        drop(lease);
        wait_worker_shutdown(done_rx);
        match load_error {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }

    #[cfg(windows)]
    pub async fn serve_windows(
        opts: ServeOptions,
        lib_path: PathBuf,
        model_path: PathBuf,
    ) -> Result<(), String> {
        use solstone_core_callosum::private_pipe::AsyncPrivatePipeListener;
        use solstone_core_parakeet_wire::transport::logical_socket_path;

        let logical = logical_socket_path(&opts.journal);
        if let Some(parent) = logical.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("create health directory: {error}"))?;
        }
        let mut listener = AsyncPrivatePipeListener::bind(&logical)
            .map_err(|error| format!("bind named pipe: {error}"))?;

        let (job_tx, job_rx) = mpsc::sync_channel::<Job>(1);
        let shared = Arc::new(SharedState {
            opts,
            ready: RwLock::new(None),
            in_flight: AtomicBool::new(false),
            shutdown_flag: AtomicBool::new(false),
            shutdown_notify: Notify::new(),
            job_tx: std::sync::Mutex::new(Some(job_tx)),
        });
        let (mut load_rx, done_rx) = spawn_inference_worker(
            Arc::clone(&shared),
            lib_path,
            model_path,
            job_rx,
            Arc::new(|| {}),
        )
        .map_err(|error| format!("spawn inference worker: {error}"))?;

        let sem = Arc::new(Semaphore::new(MAX_CONNECTIONS));
        let mut load_done = false;
        let mut load_error: Option<String> = None;
        // One wait for all turns, since a new one doesn't hear an earlier Ctrl-C.
        let mut ctrl_c = pin!(tokio::signal::ctrl_c());

        loop {
            tokio::select! {
                _ = shared.shutdown_notify.notified() => break,
                _ = &mut ctrl_c => {
                    shared.request_shutdown();
                    break;
                }
                res = &mut load_rx, if !load_done => {
                    load_done = true;
                    match res {
                        Ok(Ok(())) => {}
                        Ok(Err(detail)) => {
                            load_error = Some(detail);
                            shared.request_shutdown();
                            break;
                        }
                        Err(_) => {
                            if !shared.shutdown_flag.load(Ordering::Acquire) {
                                load_error = Some("inference worker exited during load".to_owned());
                            }
                            shared.request_shutdown();
                            break;
                        }
                    }
                }
                accepted = listener.accept() => {
                    let pending = match accepted {
                        Ok(pending) => pending,
                        Err(_) => continue,
                    };
                    let Ok(permit) = Arc::clone(&sem).try_acquire_owned() else {
                        drop(pending);
                        continue;
                    };
                    let conn_shared = Arc::clone(&shared);
                    tokio::spawn(async move {
                        let _permit = permit;
                        let Ok(stream) = pending.admit(PIPE_HANDSHAKE_TIMEOUT).await else {
                            return;
                        };
                        handle_connection(stream, conn_shared).await;
                    });
                }
            }
        }

        drop(listener);
        wait_worker_shutdown(done_rx);
        match load_error {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }

    fn wait_worker_shutdown(done_rx: mpsc::Receiver<()>) {
        if done_rx.recv_timeout(SHUTDOWN_GRACE).is_err() {
            eprintln!("solstone-core-parakeet-serve: worker did not stop within grace period");
            hard_exit_deadline();
        }
    }

    async fn handle_connection<S: AsyncRead + AsyncWrite + Unpin>(
        mut stream: S,
        shared: Arc<SharedState>,
    ) {
        let io_timeout = Duration::from_millis(shared.opts.deadline_ms);
        let max_req = shared.opts.max_request_bytes;
        let max_out = shared.opts.max_output_bytes;

        loop {
            let frame = match tokio::time::timeout(io_timeout, read_frame(&mut stream, max_req))
                .await
            {
                Ok(Ok(frame)) => frame,
                Ok(Err(err)) => {
                    if !matches!(
                        err,
                        solstone_core_parakeet_wire::FrameError::Io(ref io_err)
                            if matches!(
                                io_err.kind(),
                                io::ErrorKind::UnexpectedEof
                                    | io::ErrorKind::BrokenPipe
                                    | io::ErrorKind::ConnectionReset
                            )
                    ) {
                        let resp = ErrorResponse::new(None, err.to_error_code(), err.to_string());
                        if let Ok(out) =
                            Frame::encode_json(MessageKind::ErrorResponse, &resp, Vec::new())
                        {
                            let _ = tokio::time::timeout(
                                io_timeout,
                                write_frame(&mut stream, &out, max_out),
                            )
                            .await;
                        }
                    }
                    return;
                }
                Err(_) => return,
            };

            let (reply, should_shutdown) = match frame.kind {
                MessageKind::HealthRequest => {
                    let health = shared.health_response();
                    match Frame::encode_json(MessageKind::HealthResponse, &health, Vec::new()) {
                        Ok(f) => (f, false),
                        Err(_) => return,
                    }
                }
                MessageKind::ShutdownRequest => {
                    // Send and flush ShutdownAck BEFORE signaling shutdown & waiting on worker.
                    match Frame::encode_json(MessageKind::ShutdownAck, &ShutdownAck {}, Vec::new())
                    {
                        Ok(f) => (f, true),
                        Err(_) => {
                            shared.request_shutdown();
                            return;
                        }
                    }
                }
                MessageKind::TranscribePcmRequest => {
                    (dispatch_transcribe(frame, &shared).await, false)
                }
                _ => {
                    let err = ErrorResponse::new(
                        None,
                        ErrorCode::BadRequest,
                        "unsupported request message kind",
                    );
                    match Frame::encode_json(MessageKind::ErrorResponse, &err, Vec::new()) {
                        Ok(f) => (f, false),
                        Err(_) => return,
                    }
                }
            };

            if !matches!(
                tokio::time::timeout(io_timeout, write_frame(&mut stream, &reply, max_out)).await,
                Ok(Ok(()))
            ) {
                if should_shutdown {
                    shared.request_shutdown();
                }
                return;
            }
            if should_shutdown {
                shared.request_shutdown();
                return;
            }
        }
    }

    async fn dispatch_transcribe(frame: Frame, shared: &Arc<SharedState>) -> Frame {
        let req = match frame.decode_header::<TranscribePcmRequest>() {
            Ok(req) => req,
            Err(err) => {
                return encode_error(None, err.to_error_code(), err.to_string());
            }
        };
        if shared.ready.read().expect("ready rwlock").is_none() {
            return encode_error(
                Some(req.request_id),
                ErrorCode::NotReady,
                "model is still loading",
            );
        }
        let samples = match decode_pcm_f32le(&req, &frame.body, shared.opts.max_audio_seconds) {
            Ok(samples) => samples,
            Err(err) => {
                return encode_error(Some(req.request_id), err.to_error_code(), err.to_string());
            }
        };
        // Strict concurrency 1, queue depth 0: reject immediately while another call runs.
        if shared
            .in_flight
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return encode_error(
                Some(req.request_id),
                ErrorCode::Busy,
                "another transcription request is currently running",
            );
        }
        let _in_flight_guard = InFlightGuard(Arc::clone(shared));
        let (reply_tx, reply_rx) = oneshot::channel();
        let job = Job {
            request_id: req.request_id,
            audio_sha256: req.audio_sha256,
            samples,
            reply: reply_tx,
        };
        let tx_opt = shared.job_tx.lock().expect("job_tx mutex").clone();
        let Some(tx) = tx_opt else {
            return encode_error(
                Some(req.request_id),
                ErrorCode::NotReady,
                "helper shutting down",
            );
        };
        if tx.try_send(job).is_err() {
            return encode_error(
                Some(req.request_id),
                ErrorCode::Busy,
                "helper worker queue is busy",
            );
        }
        match reply_rx.await {
            Ok(Ok((meta, body))) => {
                Frame::encode_json(MessageKind::TranscribePcmResponse, &meta, body).unwrap_or_else(
                    |_| {
                        encode_error(
                            Some(req.request_id),
                            ErrorCode::InferenceError,
                            "failed to encode response frame",
                        )
                    },
                )
            }
            Ok(Err(err)) => Frame::encode_json(MessageKind::ErrorResponse, &err, Vec::new())
                .expect("error frame"),
            Err(_) => encode_error(
                Some(req.request_id),
                ErrorCode::NotReady,
                "helper worker terminated",
            ),
        }
    }

    fn encode_error(request_id: Option<u64>, code: ErrorCode, message: impl Into<String>) -> Frame {
        let err = ErrorResponse::new(request_id, code, message);
        Frame::encode_json(MessageKind::ErrorResponse, &err, Vec::new()).expect("error frame")
    }

    #[cfg(test)]
    mod tests {
        use std::future::Future;
        use std::task::{Context, Waker};

        use super::*;

        #[test]
        fn a_shutdown_outlives_the_wait_that_another_event_ended() {
            let shared = SharedState {
                opts: ServeOptions {
                    journal: PathBuf::new(),
                    model: PathBuf::new(),
                    backend: BackendKind::Cpu,
                    threads: 1,
                    max_audio_seconds: 1,
                    max_request_bytes: 1,
                    max_output_bytes: 1,
                    deadline_ms: 1,
                },
                ready: RwLock::new(None),
                in_flight: AtomicBool::new(false),
                shutdown_flag: AtomicBool::new(false),
                shutdown_notify: Notify::new(),
                job_tx: std::sync::Mutex::new(None),
            };
            let mut cx = Context::from_waker(Waker::noop());
            {
                let mut wait = pin!(shared.shutdown_notify.notified());
                assert!(wait.as_mut().poll(&mut cx).is_pending());
                shared.request_shutdown();
                // The server takes a new caller first, which drops this wait unread.
            }
            let next_wait = pin!(shared.shutdown_notify.notified());
            assert!(next_wait.poll(&mut cx).is_ready());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, Ordering};

    use solstone_core_parakeet_sys::classify_loader_error;

    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn cli_argument_parsing_covers_valid_and_invalid_forms() {
        assert_eq!(parse_args(&s(&["--version"])).unwrap(), CliCommand::Version);
        assert_eq!(parse_args(&s(&["--help"])).unwrap(), CliCommand::Help);
        assert_eq!(
            parse_args(&s(&["probe", "--backend", "cpu"])).unwrap(),
            CliCommand::Probe(ProbeOptions {
                backend: BackendKind::Cpu
            })
        );
        assert!(parse_args(&s(&["probe"])).is_err());
        assert!(parse_args(&s(&["probe", "--backend", "cuda"])).is_err());
        assert!(
            parse_args(&s(&[
                "serve",
                "--journal",
                "/j",
                "--model",
                "/m",
                "--backend",
                "cpu",
                "--threads",
                "0"
            ]))
            .is_err()
        );
        assert!(
            parse_args(&s(&[
                "serve",
                "--journal",
                "/j",
                "--model",
                "/m",
                "--backend",
                "cpu",
                "--threads",
                "4",
                "--max-audio-seconds",
                "10",
                "--max-request-bytes",
                "100"
            ]))
            .is_err()
        );
        let parsed = parse_args(&s(&[
            "serve",
            "--journal",
            "/j",
            "--model",
            "/m",
            "--backend",
            "cpu",
            "--threads",
            "4",
        ]))
        .unwrap();
        assert!(matches!(parsed, CliCommand::Serve(o) if o.threads == 4));
    }

    #[test]
    fn placement_env_and_case_insensitive_device_matching() {
        let mut env = HashMap::new();
        assert!(validate_placement_env(BackendKind::Cpu, |k| env.get(k).cloned()).is_err());
        env.insert("PARAKEET_ATT_CONTEXT", "128".to_owned());
        assert!(validate_placement_env(BackendKind::Vulkan, |k| env.get(k).cloned()).is_ok());
        assert!(validate_placement_env(BackendKind::Cpu, |k| env.get(k).cloned()).is_err());
        env.insert("PARAKEET_SUBSAMPLING_TILE", "256".to_owned());
        assert!(validate_placement_env(BackendKind::Cpu, |k| env.get(k).cloned()).is_err());
        env.insert("PARAKEET_DEVICE", "CPU".to_owned());
        assert!(validate_placement_env(BackendKind::Cpu, |k| env.get(k).cloned()).is_ok());

        assert!(backend_device_matches(BackendKind::Cpu, "cpu"));
        assert!(backend_device_matches(BackendKind::Cpu, "CPU"));
        assert!(!backend_device_matches(BackendKind::Cpu, "GPU0"));
        assert!(!backend_device_matches(BackendKind::Vulkan, "cpu"));
        assert!(!backend_device_matches(BackendKind::Vulkan, "CPU"));
        assert!(!backend_device_matches(BackendKind::Vulkan, ""));
        assert!(backend_device_matches(BackendKind::Vulkan, "Vulkan0"));
    }

    #[test]
    fn unsealed_pin_and_hash_mismatch_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("lib.so");
        std::fs::write(&file, b"fixture library bytes").unwrap();

        assert_eq!(linux_library_pin("riscv64", BackendKind::Cpu), None);
        assert!(linux_library_pin("x86_64", BackendKind::Cpu).is_some());
        assert!(linux_library_pin("x86_64", BackendKind::Vulkan).is_some());
        assert!(linux_library_pin("aarch64", BackendKind::Cpu).is_some());
        assert!(linux_library_pin("aarch64", BackendKind::Vulkan).is_some());
        assert_eq!(verify_pinned_file(&file, None), Err(PinError::Unsealed));

        let good = solstone_core_parakeet_wire::sha256_hex(b"fixture library bytes");
        assert!(verify_pinned_file(&file, Some(&good)).is_ok());
        assert!(matches!(
            verify_pinned_file(&file, Some(&"0".repeat(64))),
            Err(PinError::HashMismatch { .. })
        ));
    }

    #[test]
    fn loader_error_classifier_identifies_missing_shared_runtimes() {
        assert_eq!(
            classify_loader_error("libgomp.so.1: cannot open shared object file: No such file"),
            LibraryErrorKind::OpenMpUnavailable
        );
        assert_eq!(
            classify_loader_error("libvulkan.so.1: cannot open shared object file: No such file"),
            LibraryErrorKind::GpuLoaderUnavailable
        );
        assert_eq!(
            classify_loader_error("libfoo.so: cannot open shared object file"),
            LibraryErrorKind::Other
        );
    }

    #[test]
    fn manifest_admission_gate_never_invokes_loader_on_rejection_or_escape() {
        let dir = tempfile::tempdir().unwrap();
        let declared_lib = dir.path().join("parakeet.dll");
        let other_lib = dir.path().join("rogue.dll");
        let declared_model = dir.path().join("model.gguf");
        std::fs::write(&declared_lib, b"good").unwrap();
        std::fs::write(&other_lib, b"bad").unwrap();
        std::fs::write(&declared_model, b"weights").unwrap();

        // Rejected signature/manifest -> loader never called.
        let called = AtomicBool::new(false);
        let res = open_admitted_library(
            &declared_lib,
            Some(&declared_model),
            Err("tampered manifest digest".to_owned()),
            |_| {
                called.store(true, Ordering::SeqCst);
                Ok(())
            },
        );
        assert!(matches!(res, Err(PinError::ManifestRejected { .. })));
        assert!(!called.load(Ordering::SeqCst));

        // Escaped library path -> loader never called.
        let res = open_admitted_library(
            &other_lib,
            Some(&declared_model),
            Ok((declared_lib.clone(), Some(declared_model.clone()))),
            |_| {
                called.store(true, Ordering::SeqCst);
                Ok(())
            },
        );
        assert!(matches!(res, Err(PinError::ManifestRejected { .. })));
        assert!(!called.load(Ordering::SeqCst));

        // Matching paths -> loader called once with declared path.
        let res = open_admitted_library(
            &declared_lib,
            Some(&declared_model),
            Ok((declared_lib.clone(), Some(declared_model.clone()))),
            |path| {
                called.store(true, Ordering::SeqCst);
                assert_eq!(path, declared_lib);
                Ok(42)
            },
        );
        assert_eq!(res.unwrap(), (42, Some(declared_model)));
        assert!(called.load(Ordering::SeqCst));
    }
}
