// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Isolated native speech recognition worker (`SPCH` v1).
//!
//! Communicates exclusively over inherited stdin/stdout framed pipes.
//! Loads ONLY the verified private ONNX Runtime library located beside the
//! worker executable (never from ambient search paths or model caches), sets
//! telemetry off before any ORT initialization, validates model digests and
//! ONNX external-data headers before opening sessions, and runs strictly on CPU.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use sha2::{Digest, Sha256};
use solstone_core_speech_wire::onnx_inspect::{
    inspect_and_verify_onnx_graph, verify_adapter_graph_metadata,
};
use solstone_core_speech_wire::text::normalize_sherpa_output_for_adapter;
use solstone_core_speech_wire::{
    AdapterKind, CloseAck, DEFAULT_MAX_OUTPUT_BYTES, DecodeRequest, DecodeResponseHeader,
    ErrorCode, ErrorResponse, Frame, MemoryProfile, MessageKind, ModelRole, OpenRequest,
    PROTOCOL_VERSION, ReadyResponse, Suppression, VerifiedMemberDigest, decode_pcm_f32le,
    read_worker_request_frame, resolve_memory_profile, validate_decode_payload,
    validate_open_request, write_frame,
};

#[cfg(feature = "native-cohere")]
mod cohere;

const MAX_GRAPH_HEADER_BYTES: u64 = 64 * 1024 * 1024;
const WORKER_VERSION: &str = env!("CARGO_PKG_VERSION");

struct RawDecodeOutput {
    text: String,
    tokens: Vec<String>,
    timestamps: Vec<f32>,
    durations: Vec<f32>,
    /// Why the recognizer returned no text on purpose, when it says.
    suppression: Option<Suppression>,
}

struct RuntimeIdentity {
    component_root: PathBuf,
    worker_sha256: String,
    ort_sha256: String,
    ort_version: String,
    sherpa_version: String,
}

trait RecognizerInstance {
    fn decode(&mut self, sample_rate: u32, samples: &[f32]) -> Result<RawDecodeOutput, String>;
}

trait SpeechBackend {
    fn host_total_memory_bytes(&self) -> Option<u64> {
        None
    }
    #[allow(clippy::too_many_arguments)]
    fn open_cohere(
        &self,
        _encoder: &Path,
        _decoder: &Path,
        _tokens: &Path,
        _alignment: &Path,
        _language_tag: Option<&str>,
        _threads: u16,
        _memory_profile: MemoryProfile,
    ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
        Err((
            ErrorCode::ModelLoadFailed,
            "Cohere support unavailable".into(),
        ))
    }
    fn runtime_identity(&self) -> Result<&RuntimeIdentity, (ErrorCode, String)>;
    fn open_nemo_ctc(
        &self,
        graph_path: &Path,
        tokens_path: &Path,
        num_threads: u16,
        sample_rate: u32,
        memory_profile: MemoryProfile,
    ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)>;
    fn open_omnilingual_ctc(
        &self,
        graph_path: &Path,
        tokens_path: &Path,
        num_threads: u16,
        sample_rate: u32,
        memory_profile: MemoryProfile,
    ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)>;
    #[allow(clippy::too_many_arguments)]
    fn open_transducer(
        &self,
        encoder_path: &Path,
        decoder_path: &Path,
        joiner_path: &Path,
        tokens_path: &Path,
        model_type: &str,
        num_threads: u16,
        sample_rate: u32,
        memory_profile: MemoryProfile,
    ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)>;
}

#[cfg(feature = "native-sherpa")]
mod native_backend {
    use std::ffi::{CStr, CString, c_char};
    use std::fs;
    use std::path::Path;

    use super::{
        ErrorCode, MemoryProfile, RawDecodeOutput, RecognizerInstance, RuntimeIdentity,
        SpeechBackend, hash_regular_file, is_reparse_or_symlink,
    };

    #[repr(C)]
    struct SolstoneRecognizerHandle {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct SolstoneDecodeResult {
        text: *const c_char,
        token_count: i32,
        tokens: *const *const c_char,
        timestamps: *const f32,
        durations: *const f32,
        raw: *const std::ffi::c_void,
    }

    unsafe extern "C" {
        fn solstone_speech_last_error() -> *const c_char;
        fn solstone_speech_sherpa_version() -> *const c_char;
        fn solstone_speech_ort_version() -> *const c_char;
        fn solstone_speech_host_total_memory_bytes() -> u64;
        fn solstone_speech_init_ort(ort_library_path: *const c_char) -> i32;
        fn solstone_speech_open_nemo_ctc(
            model_path: *const c_char,
            tokens_path: *const c_char,
            num_threads: i32,
            sample_rate: i32,
            low_ram: i32,
        ) -> *mut SolstoneRecognizerHandle;
        fn solstone_speech_open_omnilingual_ctc(
            model_path: *const c_char,
            tokens_path: *const c_char,
            num_threads: i32,
            sample_rate: i32,
            low_ram: i32,
        ) -> *mut SolstoneRecognizerHandle;
        fn solstone_speech_open_transducer(
            encoder_path: *const c_char,
            decoder_path: *const c_char,
            joiner_path: *const c_char,
            tokens_path: *const c_char,
            model_type: *const c_char,
            num_threads: i32,
            sample_rate: i32,
            low_ram: i32,
        ) -> *mut SolstoneRecognizerHandle;
        fn solstone_speech_close(handle: *mut SolstoneRecognizerHandle);
        fn solstone_speech_decode(
            handle: *mut SolstoneRecognizerHandle,
            sample_rate: i32,
            samples: *const f32,
            n_samples: i32,
        ) -> *mut SolstoneDecodeResult;
        fn solstone_speech_free_result(res: *mut SolstoneDecodeResult);
    }

    struct NativeRecognizer(*mut SolstoneRecognizerHandle);

    impl Drop for NativeRecognizer {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { solstone_speech_close(self.0) };
            }
        }
    }

    fn c_last_error() -> String {
        unsafe {
            let ptr = solstone_speech_last_error();
            if ptr.is_null() {
                "unknown native error".to_owned()
            } else {
                CStr::from_ptr(ptr).to_string_lossy().into_owned()
            }
        }
    }

    fn c_str_to_string(ptr: *const c_char) -> String {
        if ptr.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
        }
    }

    fn expected_private_ort_filename() -> &'static str {
        #[cfg(target_os = "linux")]
        {
            if cfg!(feature = "native-cohere") {
                "libonnxruntime.so.1.32.0"
            } else {
                "libonnxruntime.so.1.31.0"
            }
        }
        #[cfg(target_os = "macos")]
        {
            if cfg!(feature = "native-cohere") {
                "libonnxruntime.1.32.0.dylib"
            } else {
                "libonnxruntime.1.31.0.dylib"
            }
        }
        #[cfg(target_os = "windows")]
        {
            "onnxruntime.dll"
        }
    }

    pub struct NativeSherpaBackend {
        identity: RuntimeIdentity,
    }

    impl NativeSherpaBackend {
        pub fn init() -> Result<Self, String> {
            // Must execute before any ORT library load or thread creation.
            unsafe {
                std::env::set_var("ORT_DISABLE_TELEMETRY", "1");
                std::env::remove_var("ORT_DYLIB_PATH");
            }

            let exe = std::env::current_exe()
                .and_then(|p| p.canonicalize())
                .map_err(|_| "could not resolve worker executable".to_owned())?;
            let component_root = exe
                .parent()
                .ok_or_else(|| "worker executable has no parent directory".to_owned())?
                .to_path_buf();

            let (_, worker_sha256) = hash_regular_file(&exe)?;

            let ort_candidate = component_root.join(expected_private_ort_filename());
            let ort_meta = fs::symlink_metadata(&ort_candidate)
                .map_err(|_| "private ONNX Runtime library missing beside worker".to_owned())?;
            if !ort_meta.is_file() || is_reparse_or_symlink(&ort_meta) {
                return Err(
                    "private ONNX Runtime library must be a regular non-symlink file".to_owned(),
                );
            }
            let ort_canonical = ort_candidate
                .canonicalize()
                .map_err(|_| "failed to canonicalize private ONNX Runtime library".to_owned())?;
            if ort_canonical.parent() != Some(component_root.as_path()) {
                return Err("private ONNX Runtime library escapes component root".to_owned());
            }
            let (_, ort_sha256) = hash_regular_file(&ort_canonical)?;

            let ort_utf8 = ort_canonical
                .to_str()
                .ok_or_else(|| "ORT library path is not valid UTF-8".to_owned())?;
            let ort_c =
                CString::new(ort_utf8).map_err(|_| "ORT library path contains NUL".to_owned())?;

            let rc = unsafe { solstone_speech_init_ort(ort_c.as_ptr()) };
            if rc != 0 {
                return Err(format!("ORT init failed ({rc}): {}", c_last_error()));
            }

            let ort_version = c_str_to_string(unsafe { solstone_speech_ort_version() });
            let sherpa_version = c_str_to_string(unsafe { solstone_speech_sherpa_version() });

            Ok(Self {
                identity: RuntimeIdentity {
                    component_root,
                    worker_sha256,
                    ort_sha256,
                    ort_version,
                    sherpa_version,
                },
            })
        }
    }

    impl SpeechBackend for NativeSherpaBackend {
        fn host_total_memory_bytes(&self) -> Option<u64> {
            let bytes = unsafe { solstone_speech_host_total_memory_bytes() };
            (bytes > 0).then_some(bytes)
        }

        #[cfg(feature = "native-cohere")]
        fn open_cohere(
            &self,
            encoder: &Path,
            decoder: &Path,
            tokens: &Path,
            alignment: &Path,
            language_tag: Option<&str>,
            threads: u16,
            memory_profile: MemoryProfile,
        ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
            super::cohere::open(
                encoder,
                decoder,
                tokens,
                alignment,
                language_tag,
                threads,
                memory_profile.is_low_ram(),
            )
            .map_err(|e| (ErrorCode::ModelLoadFailed, e))
        }
        fn runtime_identity(&self) -> Result<&RuntimeIdentity, (ErrorCode, String)> {
            Ok(&self.identity)
        }

        fn open_nemo_ctc(
            &self,
            graph_path: &Path,
            tokens_path: &Path,
            num_threads: u16,
            sample_rate: u32,
            memory_profile: MemoryProfile,
        ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
            let graph_c = CString::new(graph_path.to_str().ok_or_else(|| {
                (
                    ErrorCode::ModelLoadFailed,
                    "non-UTF-8 graph path".to_owned(),
                )
            })?)
            .map_err(|_| (ErrorCode::ModelLoadFailed, "NUL in graph path".to_owned()))?;
            let tokens_c = CString::new(tokens_path.to_str().ok_or_else(|| {
                (
                    ErrorCode::ModelLoadFailed,
                    "non-UTF-8 tokens path".to_owned(),
                )
            })?)
            .map_err(|_| (ErrorCode::ModelLoadFailed, "NUL in tokens path".to_owned()))?;

            let rec_ptr = unsafe {
                solstone_speech_open_nemo_ctc(
                    graph_c.as_ptr(),
                    tokens_c.as_ptr(),
                    i32::from(num_threads),
                    sample_rate as i32,
                    i32::from(memory_profile.is_low_ram()),
                )
            };
            if rec_ptr.is_null() {
                return Err((
                    ErrorCode::ModelLoadFailed,
                    format!("model open failed: {}", c_last_error()),
                ));
            }
            Ok(Box::new(NativeRecognizer(rec_ptr)))
        }

        fn open_omnilingual_ctc(
            &self,
            graph_path: &Path,
            tokens_path: &Path,
            num_threads: u16,
            sample_rate: u32,
            memory_profile: MemoryProfile,
        ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
            let graph_c = CString::new(graph_path.to_str().ok_or_else(|| {
                (
                    ErrorCode::ModelLoadFailed,
                    "non-UTF-8 graph path".to_owned(),
                )
            })?)
            .map_err(|_| (ErrorCode::ModelLoadFailed, "NUL in graph path".to_owned()))?;
            let tokens_c = CString::new(tokens_path.to_str().ok_or_else(|| {
                (
                    ErrorCode::ModelLoadFailed,
                    "non-UTF-8 tokens path".to_owned(),
                )
            })?)
            .map_err(|_| (ErrorCode::ModelLoadFailed, "NUL in tokens path".to_owned()))?;

            let rec_ptr = unsafe {
                solstone_speech_open_omnilingual_ctc(
                    graph_c.as_ptr(),
                    tokens_c.as_ptr(),
                    i32::from(num_threads),
                    sample_rate as i32,
                    i32::from(memory_profile.is_low_ram()),
                )
            };
            if rec_ptr.is_null() {
                return Err((
                    ErrorCode::ModelLoadFailed,
                    format!("omnilingual CTC open failed: {}", c_last_error()),
                ));
            }
            Ok(Box::new(NativeRecognizer(rec_ptr)))
        }

        fn open_transducer(
            &self,
            encoder_path: &Path,
            decoder_path: &Path,
            joiner_path: &Path,
            tokens_path: &Path,
            model_type: &str,
            num_threads: u16,
            sample_rate: u32,
            memory_profile: MemoryProfile,
        ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
            let path_to_c = |p: &Path, label: &str| -> Result<CString, (ErrorCode, String)> {
                let utf8 = p.to_str().ok_or_else(|| {
                    (
                        ErrorCode::ModelLoadFailed,
                        format!("non-UTF-8 {label} path"),
                    )
                })?;
                CString::new(utf8)
                    .map_err(|_| (ErrorCode::ModelLoadFailed, format!("NUL in {label} path")))
            };
            let encoder_c = path_to_c(encoder_path, "encoder")?;
            let decoder_c = path_to_c(decoder_path, "decoder")?;
            let joiner_c = path_to_c(joiner_path, "joiner")?;
            let tokens_c = path_to_c(tokens_path, "tokens")?;
            let model_type_c = CString::new(model_type)
                .map_err(|_| (ErrorCode::ModelLoadFailed, "NUL in model_type".to_owned()))?;

            let rec_ptr = unsafe {
                solstone_speech_open_transducer(
                    encoder_c.as_ptr(),
                    decoder_c.as_ptr(),
                    joiner_c.as_ptr(),
                    tokens_c.as_ptr(),
                    model_type_c.as_ptr(),
                    i32::from(num_threads),
                    sample_rate as i32,
                    i32::from(memory_profile.is_low_ram()),
                )
            };
            if rec_ptr.is_null() {
                return Err((
                    ErrorCode::ModelLoadFailed,
                    format!("transducer open failed: {}", c_last_error()),
                ));
            }
            Ok(Box::new(NativeRecognizer(rec_ptr)))
        }
    }

    impl RecognizerInstance for NativeRecognizer {
        fn decode(&mut self, sample_rate: u32, samples: &[f32]) -> Result<RawDecodeOutput, String> {
            let n_samples =
                i32::try_from(samples.len()).map_err(|_| "sample count overflow".to_owned())?;
            let res_ptr = unsafe {
                solstone_speech_decode(self.0, sample_rate as i32, samples.as_ptr(), n_samples)
            };
            if res_ptr.is_null() {
                return Err(format!("decode failed: {}", c_last_error()));
            }
            let out = unsafe {
                let r = &*res_ptr;
                let text = c_str_to_string(r.text);
                let count = usize::try_from(r.token_count.max(0)).unwrap_or(0);
                let mut tokens = Vec::with_capacity(count);
                if count > 0 && !r.tokens.is_null() {
                    let slice = std::slice::from_raw_parts(r.tokens, count);
                    for &p in slice {
                        tokens.push(c_str_to_string(p));
                    }
                }
                let timestamps = if count > 0 && !r.timestamps.is_null() {
                    std::slice::from_raw_parts(r.timestamps, count).to_vec()
                } else {
                    Vec::new()
                };
                let durations = if count > 0 && !r.durations.is_null() {
                    std::slice::from_raw_parts(r.durations, count).to_vec()
                } else {
                    Vec::new()
                };
                solstone_speech_free_result(res_ptr);
                RawDecodeOutput {
                    text,
                    tokens,
                    timestamps,
                    durations,
                    suppression: None,
                }
            };
            Ok(out)
        }
    }
}

#[cfg(any(not(feature = "native-sherpa"), test))]
struct UnavailableBackend;

#[cfg(any(not(feature = "native-sherpa"), test))]
impl SpeechBackend for UnavailableBackend {
    fn runtime_identity(&self) -> Result<&RuntimeIdentity, (ErrorCode, String)> {
        Err((
            ErrorCode::RuntimeLoadFailed,
            "native sherpa-onnx backend not enabled in this build".to_owned(),
        ))
    }

    fn open_nemo_ctc(
        &self,
        _graph_path: &Path,
        _tokens_path: &Path,
        _num_threads: u16,
        _sample_rate: u32,
        _memory_profile: MemoryProfile,
    ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
        Err((
            ErrorCode::RuntimeLoadFailed,
            "native sherpa-onnx backend not enabled in this build".to_owned(),
        ))
    }

    fn open_omnilingual_ctc(
        &self,
        _graph_path: &Path,
        _tokens_path: &Path,
        _num_threads: u16,
        _sample_rate: u32,
        _memory_profile: MemoryProfile,
    ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
        Err((
            ErrorCode::RuntimeLoadFailed,
            "native sherpa-onnx backend not enabled in this build".to_owned(),
        ))
    }

    fn open_transducer(
        &self,
        _encoder_path: &Path,
        _decoder_path: &Path,
        _joiner_path: &Path,
        _tokens_path: &Path,
        _model_type: &str,
        _num_threads: u16,
        _sample_rate: u32,
        _memory_profile: MemoryProfile,
    ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
        Err((
            ErrorCode::RuntimeLoadFailed,
            "native sherpa-onnx backend not enabled in this build".to_owned(),
        ))
    }
}

/// Protect binary protocol output on Unix by duping FD 1 to a private File
/// and redirecting FD 1 -> FD 2 so no C/C++ stdout log can ever corrupt frames.
#[cfg(unix)]
fn detach_protocol_stdout() -> io::Result<Box<dyn Write>> {
    use std::os::unix::io::FromRawFd;
    unsafe extern "C" {
        fn dup(fd: i32) -> i32;
        fn dup2(oldfd: i32, newfd: i32) -> i32;
    }
    let proto_fd = unsafe { dup(1) };
    if proto_fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let rc = unsafe { dup2(2, 1) };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    let file = unsafe { File::from_raw_fd(proto_fd) };
    Ok(Box::new(BufWriter::new(file)))
}

#[cfg(not(unix))]
fn detach_protocol_stdout() -> io::Result<Box<dyn Write>> {
    Ok(Box::new(BufWriter::new(io::stdout())))
}

fn is_reparse_or_symlink(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x0400 != 0 {
            return true;
        }
    }
    false
}

fn read_and_hash_regular_file(
    path: &Path,
    max_bytes: u64,
) -> Result<(Vec<u8>, u64, String), String> {
    let meta = fs::symlink_metadata(path).map_err(|_| "member unreadable".to_owned())?;
    if !meta.is_file() || is_reparse_or_symlink(&meta) {
        return Err("member is not a plain regular file".to_owned());
    }
    if meta.len() > max_bytes {
        return Err("graph header exceeds pre-parse limit".to_owned());
    }
    let file = File::open(path).map_err(|_| "failed to open file".to_owned())?;
    let mut bytes = Vec::with_capacity(meta.len().min(max_bytes) as usize);
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| "failed reading file".to_owned())?;
    if bytes.len() as u64 > max_bytes {
        return Err("graph header exceeds pre-parse limit".to_owned());
    }
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    let total = bytes.len() as u64;
    Ok((bytes, total, hex))
}

fn hash_regular_file(path: &Path) -> Result<(u64, String), String> {
    let meta = fs::symlink_metadata(path).map_err(|_| "member unreadable".to_owned())?;
    if !meta.is_file() || is_reparse_or_symlink(&meta) {
        return Err("member is not a plain regular file".to_owned());
    }
    let mut file = File::open(path).map_err(|_| "failed to open file".to_owned())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|_| "failed reading file".to_owned())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok((total, hex))
}

fn send_error(
    writer: &mut dyn Write,
    request_id: Option<u64>,
    code: ErrorCode,
    retryable: bool,
    message: impl Into<String>,
) {
    let resp = ErrorResponse::new(request_id, code, retryable, message);
    if let Ok(frame) = Frame::encode_json(MessageKind::ErrorResponse, &resp, Vec::new()) {
        let _ = write_frame(writer, &frame, 0);
    }
}

struct OpenedSession {
    profile_id: String,
    adapter: AdapterKind,
    sample_rate: u32,
    max_window_samples: u32,
    last_request_id: u64,
    recognizer: Box<dyn RecognizerInstance>,
}

fn handle_open(
    backend: &dyn SpeechBackend,
    req: &OpenRequest,
) -> Result<(OpenedSession, ReadyResponse), (ErrorCode, String)> {
    let runtime = backend.runtime_identity()?;
    validate_open_request(req).map_err(|e| (ErrorCode::BadRequest, e.to_string()))?;

    let gen_path = Path::new(&req.generation_dir);
    let gen_meta = fs::symlink_metadata(gen_path).map_err(|_| {
        (
            ErrorCode::VerificationFailed,
            "generation_dir missing".to_owned(),
        )
    })?;
    if !gen_meta.is_dir() || is_reparse_or_symlink(&gen_meta) {
        return Err((
            ErrorCode::VerificationFailed,
            "generation_dir must be a plain directory".to_owned(),
        ));
    }
    let gen_canonical = gen_path.canonicalize().map_err(|_| {
        (
            ErrorCode::VerificationFailed,
            "generation_dir canonicalize failed".to_owned(),
        )
    })?;

    // Strict isolation between executable install authority and model data cache.
    if gen_canonical == runtime.component_root
        || gen_canonical.starts_with(&runtime.component_root)
        || runtime.component_root.starts_with(&gen_canonical)
    {
        return Err((
            ErrorCode::VerificationFailed,
            "generation_dir must be disjoint from executable component root".to_owned(),
        ));
    }

    let mut verified = Vec::with_capacity(req.members.len());
    let mut external_sizes: BTreeMap<String, u64> = BTreeMap::new();
    let mut graph_path: Option<PathBuf> = None;
    let mut encoder_path: Option<PathBuf> = None;
    let mut decoder_path: Option<PathBuf> = None;
    let mut joiner_path: Option<PathBuf> = None;
    let mut alignment_path = None;
    let mut tokens_path: Option<PathBuf> = None;
    let mut graphs_to_inspect: Vec<(ModelRole, Vec<u8>)> = Vec::new();

    for member in &req.members {
        let candidate = gen_canonical.join(&member.filename);
        let meta = fs::symlink_metadata(&candidate).map_err(|_| {
            (
                ErrorCode::VerificationFailed,
                format!("model member missing: {}", member.filename),
            )
        })?;
        if !meta.is_file() || is_reparse_or_symlink(&meta) {
            return Err((
                ErrorCode::VerificationFailed,
                format!("model member is not a plain file: {}", member.filename),
            ));
        }
        let canonical = candidate.canonicalize().map_err(|_| {
            (
                ErrorCode::VerificationFailed,
                format!("model member canonicalize failed: {}", member.filename),
            )
        })?;
        if canonical.parent() != Some(gen_canonical.as_path()) {
            return Err((
                ErrorCode::VerificationFailed,
                format!("model member escapes generation_dir: {}", member.filename),
            ));
        }
        let is_graph = matches!(
            member.role,
            ModelRole::Graph
                | ModelRole::EncoderGraph
                | ModelRole::DecoderGraph
                | ModelRole::JoinerGraph
        );
        let (actual_size, actual_sha256, graph_bytes) = if is_graph {
            if member.size_bytes > MAX_GRAPH_HEADER_BYTES {
                return Err((
                    ErrorCode::VerificationFailed,
                    "graph header exceeds pre-parse limit".to_owned(),
                ));
            }
            let (bytes, sz, sha) = read_and_hash_regular_file(&canonical, MAX_GRAPH_HEADER_BYTES)
                .map_err(|e| (ErrorCode::VerificationFailed, e))?;
            (sz, sha, Some(bytes))
        } else {
            let (sz, sha) =
                hash_regular_file(&canonical).map_err(|e| (ErrorCode::VerificationFailed, e))?;
            (sz, sha, None)
        };
        if actual_size != member.size_bytes || actual_sha256 != member.sha256 {
            return Err((
                ErrorCode::VerificationFailed,
                format!("model member digest/size mismatch: {}", member.filename),
            ));
        }
        match member.role {
            ModelRole::Graph => {
                graphs_to_inspect.push((ModelRole::Graph, graph_bytes.expect("graph bytes")));
                graph_path = Some(canonical);
            }
            ModelRole::EncoderGraph => {
                graphs_to_inspect
                    .push((ModelRole::EncoderGraph, graph_bytes.expect("encoder bytes")));
                encoder_path = Some(canonical);
            }
            ModelRole::DecoderGraph => {
                graphs_to_inspect
                    .push((ModelRole::DecoderGraph, graph_bytes.expect("decoder bytes")));
                decoder_path = Some(canonical);
            }
            ModelRole::JoinerGraph => {
                graphs_to_inspect
                    .push((ModelRole::JoinerGraph, graph_bytes.expect("joiner bytes")));
                joiner_path = Some(canonical);
            }
            ModelRole::Alignment => alignment_path = Some(canonical),
            ModelRole::Tokens => tokens_path = Some(canonical),
            ModelRole::ExternalWeights => {
                external_sizes.insert(member.filename.clone(), actual_size);
            }
        }
        verified.push(VerifiedMemberDigest {
            role: member.role,
            filename: member.filename.clone(),
            size_bytes: actual_size,
            sha256: actual_sha256,
        });
    }

    let tokens_path = tokens_path.ok_or_else(|| {
        (
            ErrorCode::VerificationFailed,
            "missing tokens member".to_owned(),
        )
    })?;

    // Inspect EVERY already-hashed ONNX ModelProto buffer in memory before ORT touches disk:
    // eliminates TOCTOU / double-read overhead and rejects custom op domains, path traversal,
    // undeclared external weight files, oversized headers, out-of-bounds tensor offsets, and
    // adapter metadata mismatches. Drop each buffer as it finishes before ORT loads weights.
    for (role, graph_bytes) in graphs_to_inspect {
        let summary =
            inspect_and_verify_onnx_graph(&graph_bytes, &external_sizes).map_err(|e| {
                (
                    ErrorCode::VerificationFailed,
                    format!("ONNX inspection failed: {e}"),
                )
            })?;
        verify_adapter_graph_metadata(
            req.adapter,
            role,
            &summary,
            req.expected_vocab_size,
            req.expected_subsampling_factor,
        )
        .map_err(|e| (ErrorCode::VerificationFailed, e.to_string()))?;
    }

    let memory_profile =
        resolve_memory_profile(req.memory_profile, backend.host_total_memory_bytes());

    let recognizer = match req.adapter {
        AdapterKind::SherpaCohereV1 => {
            let missing = || {
                (
                    ErrorCode::VerificationFailed,
                    "incomplete Cohere pack".to_owned(),
                )
            };
            backend.open_cohere(
                encoder_path.as_deref().ok_or_else(missing)?,
                decoder_path.as_deref().ok_or_else(missing)?,
                &tokens_path,
                alignment_path.as_deref().ok_or_else(missing)?,
                req.language_tag.as_deref(),
                req.num_threads,
                memory_profile,
            )?
        }
        AdapterKind::SherpaNemoCtcV1 => {
            let graph_path = graph_path.ok_or_else(|| {
                (
                    ErrorCode::VerificationFailed,
                    "missing graph member".to_owned(),
                )
            })?;
            backend.open_nemo_ctc(
                &graph_path,
                &tokens_path,
                req.num_threads,
                req.sample_rate,
                memory_profile,
            )?
        }
        AdapterKind::SherpaOmnilingualCtcV1 => {
            let graph_path = graph_path.ok_or_else(|| {
                (
                    ErrorCode::VerificationFailed,
                    "missing graph member".to_owned(),
                )
            })?;
            backend.open_omnilingual_ctc(
                &graph_path,
                &tokens_path,
                req.num_threads,
                req.sample_rate,
                memory_profile,
            )?
        }
        AdapterKind::SherpaNemoTransducerV1 | AdapterKind::SherpaZipformerTransducerV1 => {
            let encoder_path = encoder_path.ok_or_else(|| {
                (
                    ErrorCode::VerificationFailed,
                    "missing encoder_graph member".to_owned(),
                )
            })?;
            let decoder_path = decoder_path.ok_or_else(|| {
                (
                    ErrorCode::VerificationFailed,
                    "missing decoder_graph member".to_owned(),
                )
            })?;
            let joiner_path = joiner_path.ok_or_else(|| {
                (
                    ErrorCode::VerificationFailed,
                    "missing joiner_graph member".to_owned(),
                )
            })?;
            let model_type = match req.adapter {
                AdapterKind::SherpaNemoTransducerV1 => "nemo_transducer",
                AdapterKind::SherpaZipformerTransducerV1 => "transducer",
                AdapterKind::SherpaCohereV1
                | AdapterKind::SherpaNemoCtcV1
                | AdapterKind::SherpaOmnilingualCtcV1 => {
                    unreachable!()
                }
            };
            backend.open_transducer(
                &encoder_path,
                &decoder_path,
                &joiner_path,
                &tokens_path,
                model_type,
                req.num_threads,
                req.sample_rate,
                memory_profile,
            )?
        }
    };

    let ready = ReadyResponse {
        protocol_version: PROTOCOL_VERSION,
        helper_protocol: req.helper_protocol,
        profile_id: req.profile_id.clone(),
        generation_id: req.generation_id.clone(),
        adapter: req.adapter,
        worker_version: WORKER_VERSION.to_owned(),
        worker_sha256: runtime.worker_sha256.clone(),
        sherpa_version: runtime.sherpa_version.clone(),
        ort_version: runtime.ort_version.clone(),
        ort_sha256: runtime.ort_sha256.clone(),
        provider: "cpu".to_owned(),
        memory_profile: Some(memory_profile),
        telemetry_disabled: true,
        threads: req.num_threads,
        sample_rate: req.sample_rate,
        max_window_samples: req.max_window_samples,
        max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES as u32,
        member_digests: verified,
        pid: std::process::id(),
    };

    let session = OpenedSession {
        profile_id: req.profile_id.clone(),
        adapter: req.adapter,
        sample_rate: req.sample_rate,
        max_window_samples: req.max_window_samples,
        last_request_id: 0,
        recognizer,
    };
    Ok((session, ready))
}

fn handle_decode(
    session: &mut OpenedSession,
    req: &DecodeRequest,
    body: &[u8],
) -> Result<(DecodeResponseHeader, Vec<u8>), (ErrorCode, String)> {
    if req.request_id == 0 || req.request_id <= session.last_request_id {
        return Err((
            ErrorCode::BadRequest,
            "request_id must strictly increase".to_owned(),
        ));
    }
    if req.profile_id != session.profile_id {
        return Err((ErrorCode::BadRequest, "profile_id mismatch".to_owned()));
    }
    let samples = decode_pcm_f32le(req, body, session.max_window_samples as usize)
        .map_err(|e| (e.to_error_code(), e.to_string()))?;

    let started = Instant::now();
    let raw = session
        .recognizer
        .decode(session.sample_rate, &samples)
        .map_err(|msg| (ErrorCode::InferenceFailed, msg))?;

    let mut payload = normalize_sherpa_output_for_adapter(
        session.adapter,
        &raw.text,
        &raw.tokens,
        &raw.timestamps,
        &raw.durations,
        req.samples_len,
    )
    .map_err(|e| (ErrorCode::InvalidOutput, e.to_string()))?;
    if payload.text.is_empty() {
        payload.suppression = raw.suppression;
    }
    validate_decode_payload(&payload, req.samples_len)
        .map_err(|e| (ErrorCode::InvalidOutput, e.to_string()))?;

    let body_bytes = serde_json::to_vec(&payload)
        .map_err(|_| (ErrorCode::InternalError, "serialize failed".to_owned()))?;
    if body_bytes.len() > DEFAULT_MAX_OUTPUT_BYTES {
        return Err((
            ErrorCode::OutputTooLarge,
            "decode payload exceeds output byte cap".to_owned(),
        ));
    }

    session.last_request_id = req.request_id;
    let header = DecodeResponseHeader {
        request_id: req.request_id,
        profile_id: session.profile_id.clone(),
        audio_sha256: req.audio_sha256.clone(),
        samples_len: req.samples_len,
        elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    };
    Ok((header, body_bytes))
}

/// Core protocol loop returning process exit code (`0` on clean `Close` or EOF).
fn run_worker_loop<R: Read>(
    backend: &dyn SpeechBackend,
    reader: &mut R,
    out: &mut dyn Write,
) -> i32 {
    let mut session: Option<OpenedSession> = None;

    loop {
        let active_max_window = session.as_ref().map(|s| s.max_window_samples);
        let frame = match read_worker_request_frame(reader, active_max_window) {
            Ok(Some(f)) => f,
            Ok(None) => return 0,
            Err(err) => {
                send_error(out, None, err.code, false, err.message);
                return 4;
            }
        };

        match frame.kind {
            MessageKind::OpenRequest => {
                if session.is_some() {
                    send_error(
                        out,
                        None,
                        ErrorCode::AlreadyOpen,
                        false,
                        "session already open",
                    );
                    return 4;
                }
                let req: OpenRequest = match frame.decode_header() {
                    Ok(r) => r,
                    Err(e) => {
                        send_error(out, None, e.to_error_code(), false, e.to_string());
                        return 4;
                    }
                };
                match handle_open(backend, &req) {
                    Ok((opened, ready)) => {
                        session = Some(opened);
                        if let Ok(resp_frame) =
                            Frame::encode_json(MessageKind::ReadyResponse, &ready, Vec::new())
                        {
                            if write_frame(out, &resp_frame, 0).is_err() {
                                return 4;
                            }
                        } else {
                            return 4;
                        }
                    }
                    Err((code, msg)) => {
                        send_error(out, None, code, false, msg);
                        return 5;
                    }
                }
            }
            MessageKind::DecodeRequest => {
                let Some(active) = session.as_mut() else {
                    send_error(
                        out,
                        None,
                        ErrorCode::NotReady,
                        false,
                        "decode received before Open/Ready",
                    );
                    return 4;
                };
                let req: DecodeRequest = match frame.decode_header() {
                    Ok(r) => r,
                    Err(e) => {
                        send_error(out, None, e.to_error_code(), false, e.to_string());
                        return 4;
                    }
                };
                match handle_decode(active, &req, &frame.body) {
                    Ok((hdr, payload_bytes)) => {
                        if let Ok(resp_frame) =
                            Frame::encode_json(MessageKind::DecodeResponse, &hdr, payload_bytes)
                        {
                            if write_frame(out, &resp_frame, DEFAULT_MAX_OUTPUT_BYTES).is_err() {
                                return 4;
                            }
                        } else {
                            return 4;
                        }
                    }
                    Err((code, msg)) => {
                        send_error(out, Some(req.request_id), code, false, msg);
                        return 6;
                    }
                }
            }
            MessageKind::CloseRequest => {
                drop(session.take());
                if let Ok(ack) = Frame::encode_json(MessageKind::CloseAck, &CloseAck {}, Vec::new())
                {
                    let _ = write_frame(out, &ack, 0);
                }
                return 0;
            }
            _ => {
                send_error(
                    out,
                    None,
                    ErrorCode::BadRequest,
                    false,
                    "unexpected frame kind",
                );
                return 4;
            }
        }
    }
}

fn main() {
    if std::env::args_os().len() > 1 {
        eprintln!("solstone-speech-worker: unexpected arguments");
        std::process::exit(2);
    }

    let mut out = match detach_protocol_stdout() {
        Ok(w) => w,
        Err(_) => {
            eprintln!("solstone-speech-worker: failed to initialize protocol pipe");
            std::process::exit(2);
        }
    };

    let mut stdin = BufReader::new(io::stdin().lock());

    #[cfg(feature = "native-sherpa")]
    let code = {
        let backend = match native_backend::NativeSherpaBackend::init() {
            Ok(b) => b,
            Err(msg) => {
                eprintln!("solstone-speech-worker: runtime init error: {msg}");
                std::process::exit(3);
            }
        };
        run_worker_loop(&backend, &mut stdin, &mut *out)
    };

    #[cfg(not(feature = "native-sherpa"))]
    let code = {
        let backend = UnavailableBackend;
        run_worker_loop(&backend, &mut stdin, &mut *out)
    };

    if code != 0 {
        std::process::exit(code);
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::sync::atomic::{AtomicU64, Ordering};

    use solstone_core_speech_wire::{
        CloseRequest, DecodePayload, HelperProtocol, MAX_REQUEST_BODY_BYTES, ModelMember,
        NativePrecision, PROTOCOL_MAGIC, SAMPLE_RATE, encode_pcm_f32le, read_frame, sha256_hex,
        validate_ready_response,
    };

    use super::*;

    static NEXT_TMP: AtomicU64 = AtomicU64::new(1);

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(label: &str) -> Self {
            let id = NEXT_TMP.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "solstone-speech-worker-test-{}-{}-{id}",
                std::process::id(),
                label
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn hex_sha(fill: char) -> String {
        std::iter::repeat_n(fill, 64).collect()
    }

    fn encode_varint(mut v: u64, out: &mut Vec<u8>) {
        loop {
            let mut b = (v & 0x7f) as u8;
            v >>= 7;
            if v != 0 {
                b |= 0x80;
            }
            out.push(b);
            if v == 0 {
                break;
            }
        }
    }

    fn encode_len_field(field: u64, payload: &[u8], out: &mut Vec<u8>) {
        encode_varint((field << 3) | 2, out);
        encode_varint(payload.len() as u64, out);
        out.extend_from_slice(payload);
    }

    fn encode_varint_field(field: u64, val: u64, out: &mut Vec<u8>) {
        encode_varint(field << 3, out);
        encode_varint(val, out);
    }

    fn encode_string_entry(k: &str, v: &str) -> Vec<u8> {
        let mut out = Vec::new();
        encode_len_field(1, k.as_bytes(), &mut out);
        encode_len_field(2, v.as_bytes(), &mut out);
        out
    }

    fn build_minimal_onnx_bytes(weights_name: &str, weights_len: usize) -> Vec<u8> {
        let mut tensor = Vec::new();
        encode_len_field(
            13,
            &encode_string_entry("location", weights_name),
            &mut tensor,
        );
        encode_len_field(13, &encode_string_entry("offset", "0"), &mut tensor);
        encode_len_field(
            13,
            &encode_string_entry("length", &weights_len.to_string()),
            &mut tensor,
        );
        encode_varint_field(14, 1, &mut tensor);

        let mut graph = Vec::new();
        encode_len_field(5, &tensor, &mut graph);

        let mut opset = Vec::new();
        encode_varint_field(2, 16, &mut opset);

        let mut model = Vec::new();
        encode_varint_field(1, 9, &mut model);
        encode_len_field(7, &graph, &mut model);
        encode_len_field(8, &opset, &mut model);
        encode_len_field(14, &encode_string_entry("vocab_size", "5633"), &mut model);
        encode_len_field(
            14,
            &encode_string_entry("subsampling_factor", "8"),
            &mut model,
        );
        model
    }

    struct MockRecognizer {
        decode_calls: std::sync::Arc<AtomicU64>,
    }

    impl RecognizerInstance for MockRecognizer {
        fn decode(
            &mut self,
            _sample_rate: u32,
            _samples: &[f32],
        ) -> Result<RawDecodeOutput, String> {
            self.decode_calls.fetch_add(1, Ordering::Relaxed);
            Ok(RawDecodeOutput {
                text: "hello world".to_owned(),
                tokens: vec!["▁hello".to_owned(), "▁".to_owned(), "world".to_owned()],
                timestamps: vec![0.02, 0.04, 0.06],
                durations: Vec::new(),
                suppression: None,
            })
        }
    }

    struct MockBackend {
        identity: RuntimeIdentity,
        host_total_memory_bytes: Option<u64>,
        last_model_type: std::sync::Mutex<Option<String>>,
        last_memory_profile: std::sync::Mutex<Option<MemoryProfile>>,
        last_language_tag: std::sync::Mutex<Option<Option<String>>>,
        decode_calls: std::sync::Arc<AtomicU64>,
    }

    impl MockBackend {
        fn new(component_root: PathBuf, host_total_memory_bytes: Option<u64>) -> Self {
            Self {
                identity: RuntimeIdentity {
                    component_root,
                    worker_sha256: hex_sha('1'),
                    ort_sha256: hex_sha('2'),
                    ort_version: "1.31.0".to_owned(),
                    sherpa_version: "2.0.3".to_owned(),
                },
                host_total_memory_bytes,
                last_model_type: std::sync::Mutex::new(None),
                last_memory_profile: std::sync::Mutex::new(None),
                last_language_tag: std::sync::Mutex::new(None),
                decode_calls: std::sync::Arc::new(AtomicU64::new(0)),
            }
        }
    }

    impl SpeechBackend for MockBackend {
        fn host_total_memory_bytes(&self) -> Option<u64> {
            self.host_total_memory_bytes
        }

        fn runtime_identity(&self) -> Result<&RuntimeIdentity, (ErrorCode, String)> {
            Ok(&self.identity)
        }

        fn open_cohere(
            &self,
            _encoder: &Path,
            _decoder: &Path,
            _tokens: &Path,
            _alignment: &Path,
            language_tag: Option<&str>,
            _threads: u16,
            memory_profile: MemoryProfile,
        ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
            *self.last_model_type.lock().unwrap() = Some("cohere".to_owned());
            *self.last_memory_profile.lock().unwrap() = Some(memory_profile);
            *self.last_language_tag.lock().unwrap() = Some(language_tag.map(str::to_owned));
            Ok(Box::new(MockRecognizer {
                decode_calls: std::sync::Arc::clone(&self.decode_calls),
            }))
        }

        fn open_nemo_ctc(
            &self,
            _graph_path: &Path,
            _tokens_path: &Path,
            _num_threads: u16,
            _sample_rate: u32,
            memory_profile: MemoryProfile,
        ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
            *self.last_model_type.lock().unwrap() = Some("nemo_ctc".to_owned());
            *self.last_memory_profile.lock().unwrap() = Some(memory_profile);
            Ok(Box::new(MockRecognizer {
                decode_calls: std::sync::Arc::clone(&self.decode_calls),
            }))
        }

        fn open_omnilingual_ctc(
            &self,
            _graph_path: &Path,
            _tokens_path: &Path,
            _num_threads: u16,
            _sample_rate: u32,
            memory_profile: MemoryProfile,
        ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
            *self.last_model_type.lock().unwrap() = Some("omnilingual_ctc".to_owned());
            *self.last_memory_profile.lock().unwrap() = Some(memory_profile);
            Ok(Box::new(MockRecognizer {
                decode_calls: std::sync::Arc::clone(&self.decode_calls),
            }))
        }

        fn open_transducer(
            &self,
            _encoder_path: &Path,
            _decoder_path: &Path,
            _joiner_path: &Path,
            _tokens_path: &Path,
            model_type: &str,
            _num_threads: u16,
            _sample_rate: u32,
            memory_profile: MemoryProfile,
        ) -> Result<Box<dyn RecognizerInstance>, (ErrorCode, String)> {
            *self.last_model_type.lock().unwrap() = Some(model_type.to_owned());
            *self.last_memory_profile.lock().unwrap() = Some(memory_profile);
            Ok(Box::new(MockRecognizer {
                decode_calls: std::sync::Arc::clone(&self.decode_calls),
            }))
        }
    }

    fn make_valid_open(gen_dir: &Path) -> OpenRequest {
        let weights = b"weights-payload-bytes";
        let graph = build_minimal_onnx_bytes("indic-conformer-600m.int8.weights", weights.len());
        let tokens = b"<blk> 0\n";
        fs::write(gen_dir.join("te.int8.onnx"), &graph).unwrap();
        fs::write(gen_dir.join("hi.int8.onnx"), b"sibling").unwrap();
        fs::write(gen_dir.join("indic-conformer-600m.int8.weights"), weights).unwrap();
        fs::write(gen_dir.join("tokens.txt"), tokens).unwrap();
        fs::write(gen_dir.join("NOTICE.txt"), b"MIT").unwrap();
        fs::write(gen_dir.join(".generation.json"), b"{}").unwrap();

        OpenRequest {
            protocol_version: PROTOCOL_VERSION,
            helper_protocol: HelperProtocol::SpeechWorkerV1,
            profile_id: "indic-600m-ext2-r1-te".to_owned(),
            generation_id: Some(hex_sha('9')),
            adapter: AdapterKind::SherpaNemoCtcV1,
            generation_dir: gen_dir.to_str().unwrap().to_owned(),
            members: vec![
                ModelMember {
                    role: ModelRole::Graph,
                    filename: "te.int8.onnx".to_owned(),
                    size_bytes: graph.len() as u64,
                    sha256: sha256_hex(&graph),
                },
                ModelMember {
                    role: ModelRole::ExternalWeights,
                    filename: "indic-conformer-600m.int8.weights".to_owned(),
                    size_bytes: weights.len() as u64,
                    sha256: sha256_hex(weights),
                },
                ModelMember {
                    role: ModelRole::Tokens,
                    filename: "tokens.txt".to_owned(),
                    size_bytes: tokens.len() as u64,
                    sha256: sha256_hex(tokens),
                },
            ],
            num_threads: 2,
            sample_rate: SAMPLE_RATE,
            max_window_samples: 240_000,
            expected_vocab_size: Some(5633),
            expected_subsampling_factor: Some(8),
            memory_profile: None,
            language_tag: None,
        }
    }

    #[test]
    fn unavailable_backend_fails_closed_with_runtime_load_failed() {
        let gen_dir = TempDirGuard::new("unavail");
        let open = make_valid_open(&gen_dir.0);
        let mut input = Vec::new();
        let f = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut input, &f, 0).unwrap();

        let mut output = Vec::new();
        let rc = run_worker_loop(&UnavailableBackend, &mut Cursor::new(&input), &mut output);
        assert_eq!(rc, 5);
        let resp = read_frame(&mut Cursor::new(&output), 0).unwrap().unwrap();
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::RuntimeLoadFailed);
    }

    #[test]
    fn mock_backend_full_open_decode_close_loop_and_guards() {
        let comp = TempDirGuard::new("comp");
        let gen_dir = TempDirGuard::new("gen");
        let open = make_valid_open(&gen_dir.0);
        let backend = MockBackend::new(comp.0.canonicalize().unwrap(), None);

        // 1. Happy path: Open -> Decode -> Close.
        let mut input = Vec::new();
        let f_open = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut input, &f_open, 0).unwrap();
        let (pcm, sha) = encode_pcm_f32le(&[0.0; 1600], 240_000).unwrap();
        let dec = DecodeRequest {
            request_id: 1,
            profile_id: open.profile_id.clone(),
            sample_rate: SAMPLE_RATE,
            samples_len: 1600,
            audio_sha256: sha,
        };
        let f_dec = Frame::encode_json(MessageKind::DecodeRequest, &dec, pcm).unwrap();
        write_frame(&mut input, &f_dec, MAX_REQUEST_BODY_BYTES).unwrap();
        let f_close =
            Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new()).unwrap();
        write_frame(&mut input, &f_close, 0).unwrap();

        let mut output = Vec::new();
        let rc = run_worker_loop(&backend, &mut Cursor::new(&input), &mut output);
        assert_eq!(rc, 0);

        let mut cur = Cursor::new(&output);
        let ready_f = read_frame(&mut cur, 0).unwrap().unwrap();
        assert_eq!(ready_f.kind, MessageKind::ReadyResponse);
        let ready: ReadyResponse = ready_f.decode_header().unwrap();
        validate_ready_response(&open, &ready).unwrap();
        assert_eq!(ready.memory_profile, Some(MemoryProfile::Balanced));
        assert_eq!(
            *backend.last_memory_profile.lock().unwrap(),
            Some(MemoryProfile::Balanced)
        );

        let dec_f = read_frame(&mut cur, DEFAULT_MAX_OUTPUT_BYTES)
            .unwrap()
            .unwrap();
        assert_eq!(dec_f.kind, MessageKind::DecodeResponse);
        let payload: DecodePayload = serde_json::from_slice(&dec_f.body).unwrap();
        assert_eq!(payload.precision, NativePrecision::TokenOnset);
        assert_eq!(payload.text, "hello world");

        let ack_f = read_frame(&mut cur, 0).unwrap().unwrap();
        assert_eq!(ack_f.kind, MessageKind::CloseAck);

        // 1b. Explicit LowRam propagates through open_nemo_ctc and ReadyResponse.
        let mut open_low = open.clone();
        open_low.memory_profile = Some(MemoryProfile::LowRam);
        let mut in_low = Vec::new();
        write_frame(
            &mut in_low,
            &Frame::encode_json(MessageKind::OpenRequest, &open_low, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        write_frame(
            &mut in_low,
            &Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out_low = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&in_low), &mut out_low),
            0
        );
        let ready_low: ReadyResponse = read_frame(&mut Cursor::new(&out_low), 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        validate_ready_response(&open_low, &ready_low).unwrap();
        assert_eq!(ready_low.memory_profile, Some(MemoryProfile::LowRam));
        assert_eq!(
            *backend.last_memory_profile.lock().unwrap(),
            Some(MemoryProfile::LowRam)
        );

        // 2. Decode before Open -> NotReady; Oversize frame -> TooLarge.
        let mut dec_only = Vec::new();
        write_frame(&mut dec_only, &f_dec, MAX_REQUEST_BODY_BYTES).unwrap();
        let mut out_nr = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&dec_only), &mut out_nr),
            4
        );
        let err_nr: ErrorResponse = read_frame(&mut Cursor::new(&out_nr), 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_nr.code, ErrorCode::NotReady);

        let mut oversize = Vec::new();
        let hdr = b"{}";
        oversize.extend_from_slice(&PROTOCOL_MAGIC);
        oversize.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        oversize.extend_from_slice(&(MessageKind::DecodeRequest as u16).to_be_bytes());
        oversize.extend_from_slice(&(hdr.len() as u32).to_be_bytes());
        oversize.extend_from_slice(hdr);
        oversize.extend_from_slice(&((MAX_REQUEST_BODY_BYTES as u32) + 4).to_be_bytes());
        let mut out_big = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&oversize), &mut out_big),
            4
        );
        let err_big: ErrorResponse = read_frame(&mut Cursor::new(&out_big), 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_big.code, ErrorCode::TooLarge);
    }

    fn build_custom_onnx(
        opset_domain: &str,
        opset_version: u64,
        ext_ref: Option<(&str, usize)>,
        meta: &[(&str, &str)],
    ) -> Vec<u8> {
        let mut graph = Vec::new();
        if let Some((weights_name, weights_len)) = ext_ref {
            let mut tensor = Vec::new();
            encode_len_field(
                13,
                &encode_string_entry("location", weights_name),
                &mut tensor,
            );
            encode_len_field(13, &encode_string_entry("offset", "0"), &mut tensor);
            encode_len_field(
                13,
                &encode_string_entry("length", &weights_len.to_string()),
                &mut tensor,
            );
            encode_varint_field(14, 1, &mut tensor);
            encode_len_field(5, &tensor, &mut graph);
        }
        let mut opset = Vec::new();
        if !opset_domain.is_empty() {
            encode_len_field(1, opset_domain.as_bytes(), &mut opset);
        }
        encode_varint_field(2, opset_version, &mut opset);

        let mut model = Vec::new();
        encode_varint_field(1, 9, &mut model);
        encode_len_field(7, &graph, &mut model);
        encode_len_field(8, &opset, &mut model);
        for &(k, v) in meta {
            encode_len_field(14, &encode_string_entry(k, v), &mut model);
        }
        model
    }

    #[test]
    fn mock_backend_transducer_open_dispatch_and_pre_ort_decoder_joiner_rejection() {
        let comp = TempDirGuard::new("comp-tr");
        let backend = MockBackend::new(comp.0.canonicalize().unwrap(), None);

        // 1. NeMo transducer (Pathumma shape): encoder carries vocab_size=2048 & subsampling=8,
        //    decoder/joiner carry empty metadata; dispatches model_type="nemo_transducer".
        let gen_th = TempDirGuard::new("gen-th");
        let weights = b"thai-encoder-weights";
        let enc = build_custom_onnx(
            "",
            17,
            Some(("encoder.int8.weights", weights.len())),
            &[
                ("vocab_size", "2048"),
                ("subsampling_factor", "8"),
                ("model_type", "EncDecRNNTBPEModel"),
            ],
        );
        let dec = build_custom_onnx("", 17, None, &[]);
        let joi = build_custom_onnx("", 17, None, &[]);
        let tok = b"<blk> 0\n";
        fs::write(gen_th.0.join("encoder.int8.weights"), weights).unwrap();
        fs::write(gen_th.0.join("encoder.int8.onnx"), &enc).unwrap();
        fs::write(gen_th.0.join("decoder.onnx"), &dec).unwrap();
        fs::write(gen_th.0.join("joiner.onnx"), &joi).unwrap();
        fs::write(gen_th.0.join("tokens.txt"), tok).unwrap();

        let open_th = OpenRequest {
            protocol_version: PROTOCOL_VERSION,
            helper_protocol: HelperProtocol::SpeechWorkerV1,
            profile_id: "pathumma-0.6b-ext2-r1-th".to_owned(),
            generation_id: Some(hex_sha('a')),
            adapter: AdapterKind::SherpaNemoTransducerV1,
            generation_dir: gen_th.0.to_str().unwrap().to_owned(),
            members: vec![
                ModelMember {
                    role: ModelRole::EncoderGraph,
                    filename: "encoder.int8.onnx".to_owned(),
                    size_bytes: enc.len() as u64,
                    sha256: sha256_hex(&enc),
                },
                ModelMember {
                    role: ModelRole::ExternalWeights,
                    filename: "encoder.int8.weights".to_owned(),
                    size_bytes: weights.len() as u64,
                    sha256: sha256_hex(weights),
                },
                ModelMember {
                    role: ModelRole::DecoderGraph,
                    filename: "decoder.onnx".to_owned(),
                    size_bytes: dec.len() as u64,
                    sha256: sha256_hex(&dec),
                },
                ModelMember {
                    role: ModelRole::JoinerGraph,
                    filename: "joiner.onnx".to_owned(),
                    size_bytes: joi.len() as u64,
                    sha256: sha256_hex(&joi),
                },
                ModelMember {
                    role: ModelRole::Tokens,
                    filename: "tokens.txt".to_owned(),
                    size_bytes: tok.len() as u64,
                    sha256: sha256_hex(tok),
                },
            ],
            num_threads: 4,
            sample_rate: SAMPLE_RATE,
            max_window_samples: 480_000,
            expected_vocab_size: Some(2048),
            expected_subsampling_factor: Some(8),
            memory_profile: None,
            language_tag: None,
        };

        let mut input = Vec::new();
        write_frame(
            &mut input,
            &Frame::encode_json(MessageKind::OpenRequest, &open_th, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        write_frame(
            &mut input,
            &Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&input), &mut out),
            0
        );
        assert_eq!(
            backend.last_model_type.lock().unwrap().as_deref(),
            Some("nemo_transducer")
        );
        assert_eq!(
            *backend.last_memory_profile.lock().unwrap(),
            Some(MemoryProfile::Balanced)
        );

        // 2. Zipformer transducer (X-ASR-zh-en shape): vocab_size=5000 on decoder, model_type=zipformer2
        //    on encoder; dispatches model_type="transducer".
        let gen_zh = TempDirGuard::new("gen-zh");
        let z_enc = build_custom_onnx(
            "",
            13,
            Some(("encoder.int8.weights", weights.len())),
            &[("model_type", "zipformer2")],
        );
        let z_dec = build_custom_onnx("", 13, None, &[("vocab_size", "5000")]);
        let z_joi = build_custom_onnx("", 13, None, &[]);
        fs::write(gen_zh.0.join("encoder.int8.weights"), weights).unwrap();
        fs::write(gen_zh.0.join("encoder.int8.onnx"), &z_enc).unwrap();
        fs::write(gen_zh.0.join("decoder.onnx"), &z_dec).unwrap();
        fs::write(gen_zh.0.join("joiner.int8.onnx"), &z_joi).unwrap();
        fs::write(gen_zh.0.join("tokens.txt"), tok).unwrap();

        let open_zh = OpenRequest {
            profile_id: "x-asr-zh-en-ext2-r1-zh-hans".to_owned(),
            adapter: AdapterKind::SherpaZipformerTransducerV1,
            generation_dir: gen_zh.0.to_str().unwrap().to_owned(),
            members: vec![
                ModelMember {
                    role: ModelRole::EncoderGraph,
                    filename: "encoder.int8.onnx".to_owned(),
                    size_bytes: z_enc.len() as u64,
                    sha256: sha256_hex(&z_enc),
                },
                ModelMember {
                    role: ModelRole::ExternalWeights,
                    filename: "encoder.int8.weights".to_owned(),
                    size_bytes: weights.len() as u64,
                    sha256: sha256_hex(weights),
                },
                ModelMember {
                    role: ModelRole::DecoderGraph,
                    filename: "decoder.onnx".to_owned(),
                    size_bytes: z_dec.len() as u64,
                    sha256: sha256_hex(&z_dec),
                },
                ModelMember {
                    role: ModelRole::JoinerGraph,
                    filename: "joiner.int8.onnx".to_owned(),
                    size_bytes: z_joi.len() as u64,
                    sha256: sha256_hex(&z_joi),
                },
                ModelMember {
                    role: ModelRole::Tokens,
                    filename: "tokens.txt".to_owned(),
                    size_bytes: tok.len() as u64,
                    sha256: sha256_hex(tok),
                },
            ],
            expected_vocab_size: Some(5000),
            expected_subsampling_factor: None,
            memory_profile: Some(MemoryProfile::LowRam),
            ..open_th.clone()
        };
        let mut input_zh = Vec::new();
        write_frame(
            &mut input_zh,
            &Frame::encode_json(MessageKind::OpenRequest, &open_zh, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        write_frame(
            &mut input_zh,
            &Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out_zh = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&input_zh), &mut out_zh),
            0
        );
        assert_eq!(
            *backend.last_memory_profile.lock().unwrap(),
            Some(MemoryProfile::LowRam)
        );
        assert_eq!(
            backend.last_model_type.lock().unwrap().as_deref(),
            Some("transducer")
        );

        // 3. Contrib op domain (com.microsoft) inside decoder.onnx MUST fail closed BEFORE open_transducer!
        *backend.last_model_type.lock().unwrap() = None;
        let bad_dec = build_custom_onnx("com.microsoft", 1, None, &[]);
        fs::write(gen_th.0.join("decoder.onnx"), &bad_dec).unwrap();
        let mut open_bad_dec = open_th.clone();
        open_bad_dec.members[2].size_bytes = bad_dec.len() as u64;
        open_bad_dec.members[2].sha256 = sha256_hex(&bad_dec);
        let mut in_bad = Vec::new();
        write_frame(
            &mut in_bad,
            &Frame::encode_json(MessageKind::OpenRequest, &open_bad_dec, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out_bad = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&in_bad), &mut out_bad),
            5
        );
        let err_bad: ErrorResponse = read_frame(&mut Cursor::new(&out_bad), 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_bad.code, ErrorCode::VerificationFailed);
        assert!(
            backend.last_model_type.lock().unwrap().is_none(),
            "open_transducer must never be called when decoder fails pre-ORT domain inspection"
        );

        // 4. Out-of-bounds external data ref inside joiner.onnx MUST fail closed BEFORE open_transducer!
        fs::write(gen_th.0.join("decoder.onnx"), &dec).unwrap();
        let bad_joi = build_custom_onnx(
            "",
            17,
            Some(("encoder.int8.weights", weights.len() + 4)),
            &[],
        );
        fs::write(gen_th.0.join("joiner.onnx"), &bad_joi).unwrap();
        let mut open_bad_joi = open_th;
        open_bad_joi.members[3].size_bytes = bad_joi.len() as u64;
        open_bad_joi.members[3].sha256 = sha256_hex(&bad_joi);
        let mut in_bad_j = Vec::new();
        write_frame(
            &mut in_bad_j,
            &Frame::encode_json(MessageKind::OpenRequest, &open_bad_joi, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out_bad_j = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&in_bad_j), &mut out_bad_j),
            5
        );
        let err_bad_j: ErrorResponse = read_frame(&mut Cursor::new(&out_bad_j), 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_bad_j.code, ErrorCode::VerificationFailed);
        assert!(backend.last_model_type.lock().unwrap().is_none());
    }

    fn build_omnilingual_onnx(
        ext_ref: Option<(&str, usize)>,
        output_dims: &[Option<u64>],
        meta: &[(&str, &str)],
    ) -> Vec<u8> {
        let mut graph = Vec::new();
        if let Some((weights_name, weights_len)) = ext_ref {
            let mut tensor = Vec::new();
            encode_len_field(
                13,
                &encode_string_entry("location", weights_name),
                &mut tensor,
            );
            encode_len_field(13, &encode_string_entry("offset", "0"), &mut tensor);
            encode_len_field(
                13,
                &encode_string_entry("length", &weights_len.to_string()),
                &mut tensor,
            );
            encode_varint_field(14, 1, &mut tensor);
            encode_len_field(5, &tensor, &mut graph);
        }
        let mut shape = Vec::new();
        for dim in output_dims {
            let mut d = Vec::new();
            match dim {
                Some(v) => encode_varint_field(1, *v, &mut d),
                None => encode_len_field(2, b"frames", &mut d),
            }
            encode_len_field(1, &d, &mut shape);
        }
        let mut tensor_type = Vec::new();
        encode_varint_field(1, 1, &mut tensor_type);
        encode_len_field(2, &shape, &mut tensor_type);
        let mut type_proto = Vec::new();
        encode_len_field(1, &tensor_type, &mut type_proto);
        let mut value_info = Vec::new();
        encode_len_field(1, b"logits", &mut value_info);
        encode_len_field(2, &type_proto, &mut value_info);
        encode_len_field(12, &value_info, &mut graph);

        let mut opset = Vec::new();
        encode_varint_field(2, 17, &mut opset);

        let mut model = Vec::new();
        encode_varint_field(1, 8, &mut model);
        encode_len_field(7, &graph, &mut model);
        encode_len_field(8, &opset, &mut model);
        for &(k, v) in meta {
            encode_len_field(14, &encode_string_entry(k, v), &mut model);
        }
        model
    }

    #[test]
    fn mock_backend_omnilingual_ctc_open_rank3_vocab_and_10s_cap_guards() {
        let comp = TempDirGuard::new("comp-omni");
        let gen_dir = TempDirGuard::new("gen-omni");
        let weights = b"nara-sar-weights-payload";
        let graph = build_omnilingual_onnx(
            Some(("acoustic.int8.weights", weights.len())),
            &[Some(1), None, Some(9865)],
            &[("onnx.infer", "onnxruntime.quant")],
        );
        let tokens = b"<s> 0\n";
        fs::write(gen_dir.0.join("acoustic.int8.weights"), weights).unwrap();
        fs::write(gen_dir.0.join("acoustic.int8.onnx"), &graph).unwrap();
        fs::write(gen_dir.0.join("tokens.txt"), tokens).unwrap();

        let backend = MockBackend::new(comp.0.canonicalize().unwrap(), None);

        let open_ok = OpenRequest {
            protocol_version: PROTOCOL_VERSION,
            helper_protocol: HelperProtocol::SpeechWorkerV1,
            profile_id: "nara-sar-ext2-r1-my".to_owned(),
            generation_id: Some(hex_sha('b')),
            adapter: AdapterKind::SherpaOmnilingualCtcV1,
            generation_dir: gen_dir.0.to_str().unwrap().to_owned(),
            members: vec![
                ModelMember {
                    role: ModelRole::Graph,
                    filename: "acoustic.int8.onnx".to_owned(),
                    size_bytes: graph.len() as u64,
                    sha256: sha256_hex(&graph),
                },
                ModelMember {
                    role: ModelRole::ExternalWeights,
                    filename: "acoustic.int8.weights".to_owned(),
                    size_bytes: weights.len() as u64,
                    sha256: sha256_hex(weights),
                },
                ModelMember {
                    role: ModelRole::Tokens,
                    filename: "tokens.txt".to_owned(),
                    size_bytes: tokens.len() as u64,
                    sha256: sha256_hex(tokens),
                },
            ],
            num_threads: 4,
            sample_rate: SAMPLE_RATE,
            max_window_samples: 160_000,
            expected_vocab_size: Some(9865),
            expected_subsampling_factor: None,
            memory_profile: Some(MemoryProfile::LowRam),
            language_tag: None,
        };

        // 1. Happy path: Open -> Decode <= 10s -> Close (verifying LowRam propagation).
        let mut input = Vec::new();
        write_frame(
            &mut input,
            &Frame::encode_json(MessageKind::OpenRequest, &open_ok, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let (pcm, sha) = encode_pcm_f32le(&[0.0; 1600], 160_000).unwrap();
        let dec = DecodeRequest {
            request_id: 1,
            profile_id: open_ok.profile_id.clone(),
            sample_rate: SAMPLE_RATE,
            samples_len: 1600,
            audio_sha256: sha,
        };
        write_frame(
            &mut input,
            &Frame::encode_json(MessageKind::DecodeRequest, &dec, pcm).unwrap(),
            MAX_REQUEST_BODY_BYTES,
        )
        .unwrap();
        write_frame(
            &mut input,
            &Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&input), &mut out),
            0
        );
        assert_eq!(
            backend.last_model_type.lock().unwrap().as_deref(),
            Some("omnilingual_ctc")
        );
        assert_eq!(
            *backend.last_memory_profile.lock().unwrap(),
            Some(MemoryProfile::LowRam)
        );
        assert_eq!(backend.decode_calls.load(Ordering::Relaxed), 1);

        // 2. Wrong expected_vocab_size fails BEFORE open_omnilingual_ctc with VerificationFailed.
        *backend.last_model_type.lock().unwrap() = None;
        let mut open_wrong_vocab = open_ok.clone();
        open_wrong_vocab.expected_vocab_size = Some(10288);
        let mut in_wv = Vec::new();
        write_frame(
            &mut in_wv,
            &Frame::encode_json(MessageKind::OpenRequest, &open_wrong_vocab, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out_wv = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&in_wv), &mut out_wv),
            5
        );
        let err_wv: ErrorResponse = read_frame(&mut Cursor::new(&out_wv), 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_wv.code, ErrorCode::VerificationFailed);
        assert!(backend.last_model_type.lock().unwrap().is_none());

        // 3. Rank-2 [1, 9865] ONNX graph fails BEFORE open_omnilingual_ctc with VerificationFailed.
        let bad_rank_graph = build_omnilingual_onnx(
            Some(("acoustic.int8.weights", weights.len())),
            &[Some(1), Some(9865)],
            &[],
        );
        fs::write(gen_dir.0.join("bad_rank.onnx"), &bad_rank_graph).unwrap();
        let mut open_bad_rank = open_ok.clone();
        open_bad_rank.members[0].filename = "bad_rank.onnx".to_owned();
        open_bad_rank.members[0].size_bytes = bad_rank_graph.len() as u64;
        open_bad_rank.members[0].sha256 = sha256_hex(&bad_rank_graph);
        let mut in_br = Vec::new();
        write_frame(
            &mut in_br,
            &Frame::encode_json(MessageKind::OpenRequest, &open_bad_rank, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out_br = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&in_br), &mut out_br),
            5
        );
        let err_br: ErrorResponse = read_frame(&mut Cursor::new(&out_br), 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_br.code, ErrorCode::VerificationFailed);
        assert!(backend.last_model_type.lock().unwrap().is_none());

        // 4. Open 160_000-sample session rejects a raw 640_004-byte frame with TooLarge
        //    BEFORE calling backend.decode.
        backend.decode_calls.store(0, Ordering::Relaxed);
        let mut in_raw_big = Vec::new();
        write_frame(
            &mut in_raw_big,
            &Frame::encode_json(MessageKind::OpenRequest, &open_ok, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let hdr_raw = br#"{"request_id":1,"profile_id":"nara-sar-ext2-r1-my","sample_rate":16000,"samples_len":160001,"audio_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#;
        in_raw_big.extend_from_slice(&PROTOCOL_MAGIC);
        in_raw_big.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        in_raw_big.extend_from_slice(&(MessageKind::DecodeRequest as u16).to_be_bytes());
        in_raw_big.extend_from_slice(&(hdr_raw.len() as u32).to_be_bytes());
        in_raw_big.extend_from_slice(hdr_raw);
        in_raw_big.extend_from_slice(&(160_001u32 * 4).to_be_bytes());
        let mut out_raw_big = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&in_raw_big), &mut out_raw_big),
            4
        );
        let mut cur_rb = Cursor::new(&out_raw_big);
        let rdy_rb = read_frame(&mut cur_rb, 0).unwrap().unwrap();
        assert_eq!(rdy_rb.kind, MessageKind::ReadyResponse);
        let err_rb: ErrorResponse = read_frame(&mut cur_rb, 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_rb.code, ErrorCode::TooLarge);
        assert_eq!(backend.decode_calls.load(Ordering::Relaxed), 0);

        // 5. Open 160_000-sample session rejects a spoofed samples_len=160_001 header
        //    with a 4-byte body via AudioTooLong BEFORE calling backend.decode.
        backend.decode_calls.store(0, Ordering::Relaxed);
        let mut in_spoof = Vec::new();
        write_frame(
            &mut in_spoof,
            &Frame::encode_json(MessageKind::OpenRequest, &open_ok, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let tiny_body = 0.0_f32.to_le_bytes().to_vec();
        let spoof_req = DecodeRequest {
            request_id: 1,
            profile_id: open_ok.profile_id.clone(),
            sample_rate: SAMPLE_RATE,
            samples_len: 160_001,
            audio_sha256: sha256_hex(&tiny_body),
        };
        write_frame(
            &mut in_spoof,
            &Frame::encode_json(MessageKind::DecodeRequest, &spoof_req, tiny_body).unwrap(),
            MAX_REQUEST_BODY_BYTES,
        )
        .unwrap();
        let mut out_spoof = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&in_spoof), &mut out_spoof),
            6
        );
        let mut cur_sp = Cursor::new(&out_spoof);
        let rdy_sp = read_frame(&mut cur_sp, 0).unwrap().unwrap();
        assert_eq!(rdy_sp.kind, MessageKind::ReadyResponse);
        let err_sp: ErrorResponse = read_frame(&mut cur_sp, 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_sp.code, ErrorCode::AudioTooLong);
        assert_eq!(backend.decode_calls.load(Ordering::Relaxed), 0);

        // 6. OpenRequest with max_window_samples = 160_001 (> 10s ceiling) fails closed
        //    with BadRequest BEFORE touching disk or calling open_omnilingual_ctc.
        *backend.last_model_type.lock().unwrap() = None;
        let mut open_over_10s = open_ok;
        open_over_10s.max_window_samples = 160_001;
        let mut in_o10 = Vec::new();
        write_frame(
            &mut in_o10,
            &Frame::encode_json(MessageKind::OpenRequest, &open_over_10s, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out_o10 = Vec::new();
        assert_eq!(
            run_worker_loop(&backend, &mut Cursor::new(&in_o10), &mut out_o10),
            5
        );
        let err_o10: ErrorResponse = read_frame(&mut Cursor::new(&out_o10), 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_o10.code, ErrorCode::BadRequest);
        assert!(backend.last_model_type.lock().unwrap().is_none());
    }

    #[test]
    fn mock_backend_cohere_language_tag_and_memory_profile_dispatch() {
        let comp = TempDirGuard::new("comp-cohere");
        let gen_dir = TempDirGuard::new("gen-cohere");
        let weights = b"cohere-nano-weights-payload";
        let enc = build_custom_onnx(
            "",
            17,
            Some(("model.weights", weights.len())),
            &[
                ("model_type", "cohere-transcribe-2.0-nano"),
                ("graph_role", "encoder"),
                ("vocab_size", "14965"),
                ("subsampling_factor", "8"),
            ],
        );
        let dec = build_custom_onnx(
            "",
            17,
            Some(("model.weights", weights.len())),
            &[
                ("model_type", "cohere-transcribe-2.0-nano"),
                ("graph_role", "decoder"),
                ("vocab_size", "14965"),
                ("subsampling_factor", "8"),
            ],
        );
        let tok = b"<|ko|> 110\n<|en|> 62\n";
        let align = br#"{"model":{"vocab":{},"merges":[]}}"#;
        fs::write(gen_dir.0.join("model.weights"), weights).unwrap();
        fs::write(gen_dir.0.join("encoder.onnx"), &enc).unwrap();
        fs::write(gen_dir.0.join("decoder.onnx"), &dec).unwrap();
        fs::write(gen_dir.0.join("tokens.txt"), tok).unwrap();
        fs::write(gen_dir.0.join("alignment.json"), align).unwrap();

        let base_open = OpenRequest {
            protocol_version: PROTOCOL_VERSION,
            helper_protocol: HelperProtocol::SpeechWorkerV1,
            profile_id: "ko-nano-ext-r1-ko".to_owned(),
            generation_id: Some(hex_sha('d')),
            adapter: AdapterKind::SherpaCohereV1,
            generation_dir: gen_dir.0.to_str().unwrap().to_owned(),
            members: vec![
                ModelMember {
                    role: ModelRole::EncoderGraph,
                    filename: "encoder.onnx".to_owned(),
                    size_bytes: enc.len() as u64,
                    sha256: sha256_hex(&enc),
                },
                ModelMember {
                    role: ModelRole::DecoderGraph,
                    filename: "decoder.onnx".to_owned(),
                    size_bytes: dec.len() as u64,
                    sha256: sha256_hex(&dec),
                },
                ModelMember {
                    role: ModelRole::ExternalWeights,
                    filename: "model.weights".to_owned(),
                    size_bytes: weights.len() as u64,
                    sha256: sha256_hex(weights),
                },
                ModelMember {
                    role: ModelRole::Tokens,
                    filename: "tokens.txt".to_owned(),
                    size_bytes: tok.len() as u64,
                    sha256: sha256_hex(tok),
                },
                ModelMember {
                    role: ModelRole::Alignment,
                    filename: "alignment.json".to_owned(),
                    size_bytes: align.len() as u64,
                    sha256: sha256_hex(align),
                },
            ],
            num_threads: 4,
            sample_rate: SAMPLE_RATE,
            max_window_samples: 480_000,
            expected_vocab_size: Some(14965),
            expected_subsampling_factor: Some(8),
            memory_profile: None,
            language_tag: None,
        };

        let run_open = |backend: &MockBackend, open: &OpenRequest| -> ReadyResponse {
            let mut input = Vec::new();
            write_frame(
                &mut input,
                &Frame::encode_json(MessageKind::OpenRequest, open, Vec::new()).unwrap(),
                0,
            )
            .unwrap();
            write_frame(
                &mut input,
                &Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new())
                    .unwrap(),
                0,
            )
            .unwrap();
            let mut out = Vec::new();
            assert_eq!(
                run_worker_loop(backend, &mut Cursor::new(&input), &mut out),
                0
            );
            let ready: ReadyResponse = read_frame(&mut Cursor::new(&out), 0)
                .unwrap()
                .unwrap()
                .decode_header()
                .unwrap();
            validate_ready_response(open, &ready).unwrap();
            ready
        };

        // 1. <= 8 GiB host auto-selects LowRam; omitted language_tag forwards None.
        let gib = 1024 * 1024 * 1024u64;
        let low_host = MockBackend::new(comp.0.canonicalize().unwrap(), Some(8 * gib));
        let ready_low = run_open(&low_host, &base_open);
        assert_eq!(ready_low.memory_profile, Some(MemoryProfile::LowRam));
        assert_eq!(
            *low_host.last_memory_profile.lock().unwrap(),
            Some(MemoryProfile::LowRam)
        );
        assert_eq!(*low_host.last_language_tag.lock().unwrap(), Some(None));

        // 2. > 8 GiB host auto-selects Balanced; explicit language_tag="en" forwards Some("en").
        let high_host = MockBackend::new(comp.0.canonicalize().unwrap(), Some(16 * gib));
        let mut open_en = base_open.clone();
        open_en.language_tag = Some("en".to_owned());
        let ready_en = run_open(&high_host, &open_en);
        assert_eq!(ready_en.memory_profile, Some(MemoryProfile::Balanced));
        assert_eq!(
            *high_host.last_memory_profile.lock().unwrap(),
            Some(MemoryProfile::Balanced)
        );
        assert_eq!(
            *high_host.last_language_tag.lock().unwrap(),
            Some(Some("en".to_owned()))
        );

        // 3. Explicit memory_profile overrides host RAM detection in both directions.
        let mut open_force_balanced = base_open.clone();
        open_force_balanced.memory_profile = Some(MemoryProfile::Balanced);
        let ready_fb = run_open(&low_host, &open_force_balanced);
        assert_eq!(ready_fb.memory_profile, Some(MemoryProfile::Balanced));
        assert_eq!(
            *low_host.last_memory_profile.lock().unwrap(),
            Some(MemoryProfile::Balanced)
        );
        let mut open_force_low = base_open.clone();
        open_force_low.memory_profile = Some(MemoryProfile::LowRam);
        let ready_fl = run_open(&high_host, &open_force_low);
        assert_eq!(ready_fl.memory_profile, Some(MemoryProfile::LowRam));
        assert_eq!(
            *high_host.last_memory_profile.lock().unwrap(),
            Some(MemoryProfile::LowRam)
        );

        // 4. Invalid language_tag ("auto") fails closed with BadRequest BEFORE touching disk
        //    or calling open_cohere.
        let bad_host = MockBackend::new(comp.0.canonicalize().unwrap(), Some(16 * gib));
        let mut open_bad_lang = base_open;
        open_bad_lang.generation_dir = "/nonexistent/never/touched".to_owned();
        open_bad_lang.language_tag = Some("auto".to_owned());
        let mut in_bad = Vec::new();
        write_frame(
            &mut in_bad,
            &Frame::encode_json(MessageKind::OpenRequest, &open_bad_lang, Vec::new()).unwrap(),
            0,
        )
        .unwrap();
        let mut out_bad = Vec::new();
        assert_eq!(
            run_worker_loop(&bad_host, &mut Cursor::new(&in_bad), &mut out_bad),
            5
        );
        let err_bad: ErrorResponse = read_frame(&mut Cursor::new(&out_bad), 0)
            .unwrap()
            .unwrap()
            .decode_header()
            .unwrap();
        assert_eq!(err_bad.code, ErrorCode::BadRequest);
        assert!(bad_host.last_model_type.lock().unwrap().is_none());
    }

    struct SuppressingRecognizer(Option<Suppression>);

    impl RecognizerInstance for SuppressingRecognizer {
        fn decode(
            &mut self,
            _sample_rate: u32,
            _samples: &[f32],
        ) -> Result<RawDecodeOutput, String> {
            Ok(RawDecodeOutput {
                text: String::new(),
                tokens: Vec::new(),
                timestamps: Vec::new(),
                durations: Vec::new(),
                suppression: self.0,
            })
        }
    }

    #[test]
    fn an_intentionally_empty_window_names_its_reason_on_the_wire() {
        for reason in [
            None,
            Some(Suppression::Silence),
            Some(Suppression::Runaway),
            Some(Suppression::MaxTokens),
        ] {
            let mut session = OpenedSession {
                profile_id: "cohere-test".to_owned(),
                adapter: AdapterKind::SherpaCohereV1,
                sample_rate: SAMPLE_RATE,
                max_window_samples: 16_000,
                last_request_id: 0,
                recognizer: Box::new(SuppressingRecognizer(reason)),
            };
            let (pcm, sha) = encode_pcm_f32le(&[0.0; 1600], 16_000).unwrap();
            let req = DecodeRequest {
                request_id: 1,
                profile_id: "cohere-test".to_owned(),
                sample_rate: SAMPLE_RATE,
                samples_len: 1600,
                audio_sha256: sha,
            };
            let (_, body) = handle_decode(&mut session, &req, &pcm).unwrap();
            let payload: DecodePayload = serde_json::from_slice(&body).unwrap();
            assert_eq!(payload.suppression, reason);
            assert!(payload.text.is_empty() && payload.fragments.is_empty());
            // Without a reason the body stays byte-identical to what v1-v3 workers send.
            assert_eq!(
                reason.is_none(),
                !String::from_utf8(body).unwrap().contains("suppression")
            );
        }
    }
}
