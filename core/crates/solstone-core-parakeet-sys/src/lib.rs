// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Runtime dynamic-loading bindings for the controlled `libparakeet` C API (ABI v10).
//!
//! Confines all `unsafe` FFI calls and `libloading` usage to this leaf crate so helper
//! binaries stay `unsafe_code = "forbid"` and static musl binaries never pull `libloading`.

use std::ffi::{CStr, CString};
use std::fmt;
use std::num::TryFromIntError;
use std::os::raw::{c_char, c_int, c_void};
use std::path::Path;
use std::ptr::NonNull;

use libloading::Library;

/// Pinned `parakeet.cpp` C API ABI version supported by this crate.
pub const EXPECTED_ABI_VERSION: i32 = 10;

type AbiVersionFn = unsafe extern "C" fn() -> c_int;
type VersionFn = unsafe extern "C" fn() -> *const c_char;
type LoadFn = unsafe extern "C" fn(*const c_char) -> *mut c_void;
type LoadErrorFn = unsafe extern "C" fn() -> *const c_char;
type FreeFn = unsafe extern "C" fn(*mut c_void);
type TranscribePcmBatchJsonFn =
    unsafe extern "C" fn(*mut c_void, *const f32, *const c_int, c_int, c_int, c_int) -> *mut c_char;
type LastErrorFn = unsafe extern "C" fn(*mut c_void) -> *const c_char;
type FreeStringFn = unsafe extern "C" fn(*mut c_char);
type SetThreadsFn = unsafe extern "C" fn(c_int) -> c_int;
type GetThreadsFn = unsafe extern "C" fn() -> c_int;
type ShutdownBackendFn = unsafe extern "C" fn();
type BackendDeviceFn = unsafe extern "C" fn() -> *const c_char;

/// Structured classification for dynamic-loader failures (`dlopen` / `LoadLibraryExW`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LibraryErrorKind {
    OpenMpUnavailable,
    GpuLoaderUnavailable,
    Other,
}

/// Classify a dynamic loader error string for host-runtime diagnostics.
#[must_use]
pub fn classify_loader_error(detail: &str) -> LibraryErrorKind {
    if detail.contains("libgomp.so.1") {
        LibraryErrorKind::OpenMpUnavailable
    } else if detail.contains("libvulkan.so.1") {
        LibraryErrorKind::GpuLoaderUnavailable
    } else {
        LibraryErrorKind::Other
    }
}

#[derive(Debug)]
pub enum ParakeetSysError {
    Library {
        kind: LibraryErrorKind,
        detail: String,
    },
    Symbol {
        name: &'static str,
        detail: String,
    },
    AbiMismatch {
        actual: i32,
    },
    ThreadBudget {
        detail: String,
    },
    BackendDevice {
        detail: String,
    },
    ModelPath {
        detail: String,
    },
    ModelLoad {
        detail: String,
    },
    InvalidSamples {
        detail: String,
    },
    Transcribe {
        detail: String,
    },
    InvalidUtf8 {
        detail: String,
    },
}

impl fmt::Display for ParakeetSysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Library { detail, .. }
            | Self::ThreadBudget { detail }
            | Self::BackendDevice { detail }
            | Self::ModelPath { detail }
            | Self::ModelLoad { detail }
            | Self::InvalidSamples { detail }
            | Self::Transcribe { detail }
            | Self::InvalidUtf8 { detail } => f.write_str(detail),
            Self::Symbol { name, detail } => {
                write!(f, "missing parakeet C API symbol {name}: {detail}")
            }
            Self::AbiMismatch { actual } => write!(
                f,
                "parakeet C API ABI mismatch: expected {EXPECTED_ABI_VERSION}, got {actual}"
            ),
        }
    }
}

impl std::error::Error for ParakeetSysError {}

struct Symbols {
    abi_version: AbiVersionFn,
    version: VersionFn,
    load: LoadFn,
    load_error: LoadErrorFn,
    free: FreeFn,
    transcribe_pcm_batch_json: TranscribePcmBatchJsonFn,
    last_error: LastErrorFn,
    free_string: FreeStringFn,
    set_threads: SetThreadsFn,
    get_threads: GetThreadsFn,
    shutdown_backend: ShutdownBackendFn,
    backend_device: BackendDeviceFn,
}

/// Loaded `libparakeet` shared library with ABI v10 and all required symbols verified.
pub struct ParakeetLibrary {
    // On Windows, unloading ggml-backed DLLs after inference can crash process teardown
    // even after model cleanup. Keep the loader reference alive until process exit while
    // contexts, strings, and explicit backend shutdown still run normally.
    #[cfg(windows)]
    _library: std::mem::ManuallyDrop<Library>,
    #[cfg(not(windows))]
    _library: Library,
    symbols: Symbols,
}

impl ParakeetLibrary {
    /// Open `path`, eagerly resolve all 12 C API symbols, and assert `abi_version == 10`.
    pub fn open(path: &Path) -> Result<Self, ParakeetSysError> {
        let library = open_library(path)?;
        #[cfg(windows)]
        let library = std::mem::ManuallyDrop::new(library);
        let symbols = Symbols {
            abi_version: load_symbol(
                &library,
                b"parakeet_capi_abi_version\0",
                "parakeet_capi_abi_version",
            )?,
            version: load_symbol(&library, b"parakeet_version\0", "parakeet_version")?,
            load: load_symbol(&library, b"parakeet_capi_load\0", "parakeet_capi_load")?,
            load_error: load_symbol(
                &library,
                b"parakeet_capi_load_error\0",
                "parakeet_capi_load_error",
            )?,
            free: load_symbol(&library, b"parakeet_capi_free\0", "parakeet_capi_free")?,
            transcribe_pcm_batch_json: load_symbol(
                &library,
                b"parakeet_capi_transcribe_pcm_batch_json\0",
                "parakeet_capi_transcribe_pcm_batch_json",
            )?,
            last_error: load_symbol(
                &library,
                b"parakeet_capi_last_error\0",
                "parakeet_capi_last_error",
            )?,
            free_string: load_symbol(
                &library,
                b"parakeet_capi_free_string\0",
                "parakeet_capi_free_string",
            )?,
            set_threads: load_symbol(
                &library,
                b"parakeet_capi_set_threads\0",
                "parakeet_capi_set_threads",
            )?,
            get_threads: load_symbol(
                &library,
                b"parakeet_capi_get_threads\0",
                "parakeet_capi_get_threads",
            )?,
            shutdown_backend: load_symbol(
                &library,
                b"parakeet_capi_shutdown_backend\0",
                "parakeet_capi_shutdown_backend",
            )?,
            backend_device: load_symbol(
                &library,
                b"parakeet_capi_backend_device\0",
                "parakeet_capi_backend_device",
            )?,
        };
        // SAFETY: `abi_version` is a validated no-argument C ABI probe.
        let actual = unsafe { (symbols.abi_version)() };
        if actual != EXPECTED_ABI_VERSION {
            return Err(ParakeetSysError::AbiMismatch { actual });
        }
        Ok(Self {
            _library: library,
            symbols,
        })
    }

    #[must_use]
    pub fn abi_version(&self) -> i32 {
        EXPECTED_ABI_VERSION
    }

    /// Version string reported by `parakeet_version()`.
    #[must_use]
    pub fn version(&self) -> String {
        // SAFETY: `parakeet_version` returns a static NUL-terminated string (or NULL).
        let ptr = unsafe { (self.symbols.version)() };
        NonNull::new(ptr.cast_mut())
            .map(|p| {
                unsafe { CStr::from_ptr(p.as_ptr()) }
                    .to_string_lossy()
                    .into_owned()
            })
            .unwrap_or_else(|| "unknown".to_owned())
    }

    /// Set the single shared backend's compute thread count (call only between complete calls).
    pub fn set_threads(&self, threads: i32) -> Result<i32, ParakeetSysError> {
        if threads < 1 {
            return Err(ParakeetSysError::ThreadBudget {
                detail: format!("thread budget must be >= 1, got {threads}"),
            });
        }
        // SAFETY: validated extern "C" function returning applied count or 0 on error.
        let actual = unsafe { (self.symbols.set_threads)(threads) };
        if actual <= 0 {
            return Err(ParakeetSysError::ThreadBudget {
                detail: self.load_error_or("parakeet_capi_set_threads failed"),
            });
        }
        Ok(actual)
    }

    /// Read the active shared backend's thread count.
    pub fn get_threads(&self) -> Result<i32, ParakeetSysError> {
        // SAFETY: validated extern "C" function returning live count or 0 on error.
        let actual = unsafe { (self.symbols.get_threads)() };
        if actual <= 0 {
            return Err(ParakeetSysError::ThreadBudget {
                detail: self.load_error_or("parakeet_capi_get_threads failed"),
            });
        }
        Ok(actual)
    }

    /// Read the active compute backend device name (e.g. `"cpu"` / `"CPU"` / `"Vulkan0"`).
    pub fn backend_device(&self) -> Result<String, ParakeetSysError> {
        // SAFETY: returns thread-local NUL-terminated device string or NULL on error.
        let ptr = unsafe { (self.symbols.backend_device)() };
        let Some(ptr) = NonNull::new(ptr.cast_mut()) else {
            return Err(ParakeetSysError::BackendDevice {
                detail: self.load_error_or("parakeet_capi_backend_device returned NULL"),
            });
        };
        let text = unsafe { CStr::from_ptr(ptr.as_ptr()) }
            .to_string_lossy()
            .trim()
            .to_owned();
        if text.is_empty() {
            return Err(ParakeetSysError::BackendDevice {
                detail: "parakeet_capi_backend_device returned empty string".to_owned(),
            });
        }
        Ok(text)
    }

    /// Release the process-global compute backend before exit (call after dropping all contexts).
    pub fn shutdown_backend(&self) {
        // SAFETY: validated extern "C" cleanup entry point; caller owns thread serialization.
        unsafe { (self.symbols.shutdown_backend)() };
    }

    /// Load a GGUF model file into an RAII `!Send`/`!Sync` transcription context.
    pub fn load_model(&self, model_path: &Path) -> Result<ParakeetContext<'_>, ParakeetSysError> {
        let model_cstr = path_to_cstring(model_path)?;
        // SAFETY: `model_cstr` is a live NUL-terminated path; returns owning pointer or NULL.
        let raw = unsafe { (self.symbols.load)(model_cstr.as_ptr()) };
        let raw = NonNull::new(raw).ok_or_else(|| ParakeetSysError::ModelLoad {
            detail: self.load_error_or("parakeet_capi_load returned NULL"),
        })?;
        Ok(ParakeetContext { library: self, raw })
    }

    fn load_error_or(&self, fallback: &str) -> String {
        // SAFETY: thread-local error pointer valid until next load-class call on this thread.
        let ptr = unsafe { (self.symbols.load_error)() };
        NonNull::new(ptr.cast_mut())
            .map(|p| {
                unsafe { CStr::from_ptr(p.as_ptr()) }
                    .to_string_lossy()
                    .into_owned()
            })
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| fallback.to_owned())
    }

    fn last_error_or(&self, ctx: *mut c_void, fallback: &str) -> String {
        // SAFETY: `ctx` is a live owning context pointer.
        let ptr = unsafe { (self.symbols.last_error)(ctx) };
        NonNull::new(ptr.cast_mut())
            .map(|p| {
                unsafe { CStr::from_ptr(p.as_ptr()) }
                    .to_string_lossy()
                    .into_owned()
            })
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| fallback.to_owned())
    }
}

/// RAII-owned `parakeet_ctx*`. Deliberately `!Send` and `!Sync` via `NonNull<c_void>`.
pub struct ParakeetContext<'lib> {
    library: &'lib ParakeetLibrary,
    raw: NonNull<c_void>,
}

impl ParakeetContext<'_> {
    /// Run single-clip batched PCM transcription returning the raw UTF-8 JSON array string.
    pub fn transcribe_pcm_json(
        &self,
        samples: &[f32],
        sample_rate: i32,
        decoder: i32,
    ) -> Result<String, ParakeetSysError> {
        if samples.is_empty() {
            return Err(ParakeetSysError::InvalidSamples {
                detail: "audio sample slice is empty".to_owned(),
            });
        }
        if sample_rate <= 0 {
            return Err(ParakeetSysError::InvalidSamples {
                detail: format!("invalid sample rate {sample_rate}"),
            });
        }
        if let Some(index) = samples.iter().position(|sample| !sample.is_finite()) {
            return Err(ParakeetSysError::InvalidSamples {
                detail: format!("non-finite float sample at index {index}"),
            });
        }
        let n_samples = c_int::try_from(samples.len()).map_err(sample_count_error)?;
        let lengths = [n_samples];
        // SAFETY: `samples` is non-empty with exactly `lengths[0]` finite floats; `n_clips == 1`.
        let ptr = unsafe {
            (self.library.symbols.transcribe_pcm_batch_json)(
                self.raw.as_ptr(),
                samples.as_ptr(),
                lengths.as_ptr(),
                1,
                sample_rate,
                decoder,
            )
        };
        let ptr = NonNull::new(ptr).ok_or_else(|| ParakeetSysError::Transcribe {
            detail: self
                .library
                .last_error_or(self.raw.as_ptr(), "parakeet transcription returned NULL"),
        })?;
        let owned = OwnedCString {
            library: self.library,
            raw: ptr,
        };
        // SAFETY: `ptr` is a malloc'd NUL-terminated string freed by `OwnedCString::drop`.
        let text = unsafe { CStr::from_ptr(owned.raw.as_ptr()) }
            .to_str()
            .map(str::to_owned)
            .map_err(|error| ParakeetSysError::InvalidUtf8 {
                detail: format!("parakeet returned invalid UTF-8 JSON: {error}"),
            });
        drop(owned);
        text
    }
}

impl Drop for ParakeetContext<'_> {
    fn drop(&mut self) {
        // SAFETY: `self.raw` is uniquely owned and released exactly once here.
        unsafe { (self.library.symbols.free)(self.raw.as_ptr()) };
    }
}

struct OwnedCString<'lib> {
    library: &'lib ParakeetLibrary,
    raw: NonNull<c_char>,
}

impl Drop for OwnedCString<'_> {
    fn drop(&mut self) {
        // SAFETY: `self.raw` came from `parakeet_capi_transcribe_pcm_batch_json`.
        unsafe { (self.library.symbols.free_string)(self.raw.as_ptr()) };
    }
}

/// Immediately terminate the process with exit code `124` without running C++ static
/// destructors or acquiring potentially held backend mutexes (used by deadline watchdog).
pub fn hard_exit_deadline() -> ! {
    #[cfg(unix)]
    unsafe {
        libc::_exit(124);
    }
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
        TerminateProcess(GetCurrentProcess(), 124);
        std::process::abort();
    }
    #[cfg(not(any(unix, windows)))]
    {
        std::process::exit(124);
    }
}

fn path_to_cstring(path: &Path) -> Result<CString, ParakeetSysError> {
    #[cfg(unix)]
    let bytes = {
        use std::os::unix::ffi::OsStrExt;
        path.as_os_str().as_bytes()
    };
    #[cfg(not(unix))]
    let utf8 = path.to_str().ok_or_else(|| ParakeetSysError::ModelPath {
        detail: "model path is not valid UTF-8".to_owned(),
    })?;
    #[cfg(not(unix))]
    let bytes = utf8.as_bytes();

    CString::new(bytes).map_err(|error| ParakeetSysError::ModelPath {
        detail: format!("model path contains a NUL byte: {error}"),
    })
}

fn open_library(path: &Path) -> Result<Library, ParakeetSysError> {
    #[cfg(windows)]
    {
        use solstone_core_win_dll_load::{LoadPolicy, load_dll, restrict_default_dll_directories};

        restrict_default_dll_directories().map_err(|error| ParakeetSysError::Library {
            kind: LibraryErrorKind::Other,
            detail: format!("could not restrict DLL search before loading parakeet: {error}"),
        })?;
        load_dll(LoadPolicy::DllLoadDir, path).map_err(|error| {
            let detail = format!(
                "could not load parakeet library {}: {error}",
                path.display()
            );
            ParakeetSysError::Library {
                kind: classify_loader_error(&detail),
                detail,
            }
        })
    }
    #[cfg(not(windows))]
    {
        // SAFETY: explicit-path dynamic load on non-Windows hosts; Windows uses LoadLibraryExW above.
        unsafe { Library::new(path) }.map_err(|error| {
            let detail = format!(
                "could not load parakeet library {}: {error}",
                path.display()
            );
            ParakeetSysError::Library {
                kind: classify_loader_error(&detail),
                detail,
            }
        })
    }
}

fn load_symbol<T: Copy>(
    library: &Library,
    name: &'static [u8],
    display_name: &'static str,
) -> Result<T, ParakeetSysError> {
    // SAFETY: symbol names and caller-supplied function signatures match ABI v10 header.
    let symbol = unsafe { library.get::<T>(name) }.map_err(|error| ParakeetSysError::Symbol {
        name: display_name,
        detail: error.to_string(),
    })?;
    Ok(*symbol)
}

fn sample_count_error(error: TryFromIntError) -> ParakeetSysError {
    ParakeetSysError::InvalidSamples {
        detail: format!("sample count exceeds C int range: {error}"),
    }
}
