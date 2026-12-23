// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Tolerant readers with an explicit malformed-data posture.

use std::fs;
use std::io;
#[cfg(unix)]
use std::io::Read;
#[cfg(unix)]
use std::os::fd::AsFd;
use std::path::Path;

#[cfg(unix)]
use nix::errno::Errno;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::errors::{MalformedDataError, ReadError};
use crate::jsonl_integrity::{classify_line, jsonl_lines};
use crate::operational_log::{
    OplogNameClassification, classify_oplog_name, validate_oplog_admission,
};

/// Response to malformed non-empty JSON data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MalformedPolicy {
    /// Omit malformed data without emitting a log record.
    Skip,
    /// Omit malformed data and emit a warning.
    WarnAndSkip,
    /// Return a typed read error.
    Raise,
}

/// A JSONL value with its one-based source line number; `0` marks a caller-supplied default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonlRecord<T> {
    pub value: T,
    pub line_number: usize,
}

/// Tolerant JSONL read results, including omitted malformed-record count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonlReadReport<T> {
    pub records: Vec<JsonlRecord<T>>,
    pub malformed_line_count: usize,
}

/// Ordered checkpoints for an identity-stable descriptor-bound byte read.
#[cfg(unix)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoundReadPrimitive {
    /// The initial `fstatat` no-follow observation of the bound name.
    InitialNameObserve,
    /// The `openat` no-follow, nonblocking open of the observed name.
    Open,
    /// The `fstat` observation of the newly opened handle.
    OpenedHandleObserve,
    /// The `read_to_end` through the admitted handle.
    Read,
    /// The final `fstat` observation of the admitted handle.
    FinalHandleObserve,
    /// The final `fstatat` no-follow observation of the bound name.
    FinalNameObserve,
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
struct BoundReadTraceState {
    attempted: Vec<BoundReadPrimitive>,
    fault: Option<BoundReadFault>,
    fault_consumed: bool,
    barriers: Vec<BoundReadBarrier>,
    barriers_fired: usize,
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
struct BoundReadFault {
    primitive: BoundReadPrimitive,
    ordinal: usize,
    error: Errno,
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
struct BoundReadBarrier {
    primitive: BoundReadPrimitive,
    ordinal: usize,
    callback: Box<dyn FnOnce()>,
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
thread_local! {
    static BOUND_READ_TRACE: std::cell::RefCell<Option<BoundReadTraceState>> = const {
        std::cell::RefCell::new(None)
    };
}

/// Run `op` with one injected errno at an ordinal bound-read checkpoint.
#[cfg(all(unix, any(test, feature = "test-hooks")))]
pub fn run_with_bound_read_fault<T>(
    primitive: BoundReadPrimitive,
    ordinal: usize,
    raw_errno: i32,
    op: impl FnOnce() -> T,
) -> (T, bool) {
    BOUND_READ_TRACE.with(|trace| {
        assert!(
            trace.borrow().is_none(),
            "bound read trace is already active"
        );
        *trace.borrow_mut() = Some(BoundReadTraceState {
            attempted: Vec::new(),
            fault: Some(BoundReadFault {
                primitive,
                ordinal,
                error: Errno::from_raw(raw_errno),
            }),
            fault_consumed: false,
            barriers: Vec::new(),
            barriers_fired: 0,
        });
    });
    let result = op();
    let state = BOUND_READ_TRACE.with(|trace| {
        trace
            .borrow_mut()
            .take()
            .expect("bound read trace remains active")
    });
    (result, state.fault_consumed)
}

/// Run `op` with one injected errno and return its attempted checkpoint trace.
#[cfg(all(unix, any(test, feature = "test-hooks")))]
pub fn run_with_bound_read_fault_trace<T>(
    primitive: BoundReadPrimitive,
    ordinal: usize,
    raw_errno: i32,
    op: impl FnOnce() -> T,
) -> (T, Vec<BoundReadPrimitive>) {
    BOUND_READ_TRACE.with(|trace| {
        assert!(
            trace.borrow().is_none(),
            "bound read trace is already active"
        );
        *trace.borrow_mut() = Some(BoundReadTraceState {
            attempted: Vec::new(),
            fault: Some(BoundReadFault {
                primitive,
                ordinal,
                error: Errno::from_raw(raw_errno),
            }),
            fault_consumed: false,
            barriers: Vec::new(),
            barriers_fired: 0,
        });
    });
    let result = op();
    let state = BOUND_READ_TRACE.with(|trace| {
        trace
            .borrow_mut()
            .take()
            .expect("bound read trace remains active")
    });
    (result, state.attempted)
}

/// Run `op` with one deterministic bound-read barrier callback.
#[cfg(all(unix, any(test, feature = "test-hooks")))]
pub fn run_with_bound_read_barrier<T>(
    primitive: BoundReadPrimitive,
    ordinal: usize,
    callback: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> (T, bool) {
    BOUND_READ_TRACE.with(|trace| {
        assert!(
            trace.borrow().is_none(),
            "bound read trace is already active"
        );
        *trace.borrow_mut() = Some(BoundReadTraceState {
            attempted: Vec::new(),
            fault: None,
            fault_consumed: false,
            barriers: vec![BoundReadBarrier {
                primitive,
                ordinal,
                callback: Box::new(callback),
            }],
            barriers_fired: 0,
        });
    });
    let result = op();
    let state = BOUND_READ_TRACE.with(|trace| {
        trace
            .borrow_mut()
            .take()
            .expect("bound read trace remains active")
    });
    (result, state.barriers_fired == 1)
}

/// Run `op` with two deterministic bound-read barrier callbacks.
#[cfg(all(unix, any(test, feature = "test-hooks")))]
pub fn run_with_two_bound_read_barriers<T>(
    first_primitive: BoundReadPrimitive,
    first_ordinal: usize,
    first_callback: impl FnOnce() + 'static,
    second_primitive: BoundReadPrimitive,
    second_ordinal: usize,
    second_callback: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> (T, usize) {
    BOUND_READ_TRACE.with(|trace| {
        assert!(
            trace.borrow().is_none(),
            "bound read trace is already active"
        );
        *trace.borrow_mut() = Some(BoundReadTraceState {
            attempted: Vec::new(),
            fault: None,
            fault_consumed: false,
            barriers: vec![
                BoundReadBarrier {
                    primitive: first_primitive,
                    ordinal: first_ordinal,
                    callback: Box::new(first_callback),
                },
                BoundReadBarrier {
                    primitive: second_primitive,
                    ordinal: second_ordinal,
                    callback: Box::new(second_callback),
                },
            ],
            barriers_fired: 0,
        });
    });
    let result = op();
    let state = BOUND_READ_TRACE.with(|trace| {
        trace
            .borrow_mut()
            .take()
            .expect("bound read trace remains active")
    });
    (result, state.barriers_fired)
}

/// Read JSON, treating missing or empty files as `default` before malformed policy.
pub fn read_json<T: DeserializeOwned>(
    path: impl AsRef<Path>,
    default: T,
    on_error: MalformedPolicy,
) -> Result<T, ReadError> {
    let path = path.as_ref();
    let contents = read_missing_as_empty(path)?;
    if contents.is_empty() {
        return Ok(default);
    }
    match serde_json::from_slice(&contents) {
        Ok(value) => Ok(value),
        Err(source) => malformed_or_default(path, None, source, default, on_error),
    }
}

/// Read JSONL, omitting blank lines and applying malformed policy per record.
pub fn read_jsonl<T: DeserializeOwned>(
    path: impl AsRef<Path>,
    default: Vec<T>,
    on_error: MalformedPolicy,
) -> Result<Vec<T>, ReadError> {
    Ok(read_jsonl_with_report(path, default, on_error)?
        .records
        .into_iter()
        .map(|record| record.value)
        .collect())
}

/// Read JSONL with source line numbers and malformed-record accounting.
pub fn read_jsonl_with_report<T: DeserializeOwned>(
    path: impl AsRef<Path>,
    default: Vec<T>,
    on_error: MalformedPolicy,
) -> Result<JsonlReadReport<T>, ReadError> {
    let path = path.as_ref();
    let contents = read_missing_as_empty(path)?;
    if contents.is_empty() {
        return Ok(JsonlReadReport {
            records: default
                .into_iter()
                .map(|value| JsonlRecord {
                    value,
                    line_number: 0,
                })
                .collect(),
            malformed_line_count: 0,
        });
    }
    let mut records = Vec::new();
    let malformed_line_count =
        visit_jsonl_bytes(path, &contents, on_error, false, |bytes, line_number| {
            let value = serde_json::from_slice(bytes)?;
            records.push(JsonlRecord { value, line_number });
            Ok(())
        })?;
    Ok(JsonlReadReport {
        records,
        malformed_line_count,
    })
}

/// Read an append-only log's rows without changing the file.
///
/// The reading half of [`crate::append_jsonl`]'s rule: a last line with no
/// newline that isn't valid JSON is a stopped write's remains and isn't a row,
/// and any other line that isn't valid JSON fails the read. A missing file has
/// no rows.
pub fn read_jsonl_log(path: impl AsRef<Path>) -> Result<Vec<JsonlRecord<Value>>, ReadError> {
    let path = path.as_ref();
    let contents = read_missing_as_empty(path)?;
    let mut rows = Vec::new();
    for line in jsonl_lines(&contents).filter(|line| !line.is_blank()) {
        match serde_json::from_slice(line.content()) {
            Ok(value) => rows.push(JsonlRecord {
                value,
                line_number: line.number,
            }),
            Err(_) if !line.terminated && classify_line(&line).is_some() => {}
            Err(source) => {
                return Err(ReadError::Malformed(MalformedDataError {
                    path: path.to_path_buf(),
                    line: Some(line.number),
                    source,
                }));
            }
        }
    }
    Ok(rows)
}

/// Read health events for work discovery, tolerating an interrupted final
/// append only in a validated JSONL oplog. Leave the bytes intact for diagnostics.
pub fn read_health_log_with_report<T: DeserializeOwned>(
    path: &Path,
) -> Result<JsonlReadReport<T>, ReadError> {
    let mut records = Vec::new();
    let malformed_line_count = visit_health_log_with_report(path, |bytes, line_number| {
        let value = serde_json::from_slice(bytes)?;
        records.push(JsonlRecord { value, line_number });
        Ok(())
    })?;
    Ok(JsonlReadReport {
        records,
        malformed_line_count,
    })
}

/// Stream health-log lines through `parse`, owning oplog-admission skipping,
/// torn-append recovery on validated `.jsonl` oplogs, and silent malformed-line
/// counting (`MalformedPolicy::Skip`). Returns the malformed-line count.
pub fn visit_health_log_with_report<F>(path: &Path, parse: F) -> Result<usize, ReadError>
where
    F: FnMut(&[u8], usize) -> Result<(), serde_json::Error>,
{
    let contents = read_missing_as_empty(path)?;
    if contents.is_empty() {
        return Ok(0);
    }
    visit_jsonl_bytes(path, &contents, MalformedPolicy::Skip, true, parse)
}

fn visit_jsonl_bytes<F>(
    path: &Path,
    contents: &[u8],
    on_error: MalformedPolicy,
    tolerate_torn_append: bool,
    mut parse: F,
) -> Result<usize, ReadError>
where
    F: FnMut(&[u8], usize) -> Result<(), serde_json::Error>,
{
    let admitted = oplog_payload(path, contents);
    let recover_tail = tolerate_torn_append
        && admitted.is_some()
        && path.extension().is_some_and(|ext| ext == "jsonl");
    let (payload, first_line) = admitted.unwrap_or((contents, 1));
    let mut malformed_line_count = 0;
    for line in crate::jsonl_integrity::jsonl_lines(payload) {
        let line_number = first_line + line.number - 1;
        let tail = recover_tail && !line.terminated;
        let mut bytes = line.bytes;
        if tail && bytes.ends_with(&[0]) {
            // A power loss can leave the end of the file zero-filled.
            log::debug!("zero padding at end of health log, line {line_number}");
            let end = bytes.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
            bytes = &bytes[..end];
        }
        if bytes.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        match parse(bytes, line_number) {
            Ok(()) => {}
            Err(source) if tail && source.is_eof() && is_event_prefix(bytes) => {
                log::debug!("incomplete health event at end of log, line {line_number}");
            }
            Err(source) => match on_error {
                MalformedPolicy::Raise => {
                    return Err(ReadError::Malformed(MalformedDataError {
                        path: path.to_path_buf(),
                        line: Some(line_number),
                        source,
                    }));
                }
                MalformedPolicy::Skip => {
                    malformed_line_count += 1;
                }
                MalformedPolicy::WarnAndSkip => {
                    malformed_line_count += 1;
                    log::warn!(
                        "malformed JSONL record in {} at line {}: {source}",
                        path.display(),
                        line_number
                    );
                }
            },
        }
    }
    Ok(malformed_line_count)
}

// The parser can report EOF inside a string before checking its UTF-8
// or the digits of a short Unicode escape. Reject already-invalid bytes.
fn is_event_prefix(bytes: &[u8]) -> bool {
    if !bytes.trim_ascii_start().starts_with(b"{")
        || std::str::from_utf8(bytes).is_err_and(|e| e.error_len().is_some())
    {
        return false;
    }
    let Some(i) = bytes.windows(2).rposition(|pair| pair == br"\u") else {
        return true;
    };
    let digits = &bytes[i + 2..];
    digits.len() >= 4
        || digits.iter().all(u8::is_ascii_hexdigit)
        || bytes[..i].iter().rev().take_while(|&&b| b == b'\\').count() % 2 == 1
}

/// Return the payload after a validated canonical oplog admission record.
///
/// Ordinary JSONL remains byte-for-byte compatible.  A merely similar first
/// JSON object is never suppressed: both the canonical leaf and its admission
/// record must validate under the operational-log grammar.
fn oplog_payload<'a>(path: &Path, contents: &'a [u8]) -> Option<(&'a [u8], usize)> {
    let leaf = path.file_name()?;
    let OplogNameClassification::Candidate(Ok(_)) = classify_oplog_name(leaf) else {
        return None;
    };
    let admission = validate_oplog_admission(leaf, contents).ok()?;
    Some((&contents[admission.header_len()..], 2))
}

/// Read UTF-8 text, treating a missing path as `default`.
pub fn read_text(path: impl AsRef<Path>, default: String) -> Result<String, ReadError> {
    Ok(read_optional_text(path)?.unwrap_or(default))
}

/// Read text while preserving the distinction between an absent and an empty file.
pub fn read_optional_text(path: impl AsRef<Path>) -> Result<Option<String>, ReadError> {
    let path = path.as_ref();
    match fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(io_error(path, source)),
    }
}

/// Read an identity-stable regular file beneath an already-bound parent.
///
/// `Ok(None)` is returned only when the initial no-follow name observation is
/// absent. This never opens a parent via `AT_FDCWD`; any later disappearance,
/// substitution, or non-regular entry is an error. The checks do not guarantee
/// stable bytes against an in-place rewrite of the same inode, or protect
/// against privileged-device substitution beyond the initial type rejection.
#[cfg(unix)]
pub fn read_bytes_bound(
    directory: &impl AsFd,
    name: &std::ffi::OsStr,
) -> Result<Option<Vec<u8>>, ReadError> {
    use nix::fcntl::{AtFlags, OFlag, openat};
    use nix::sys::stat::{FileStat, Mode, SFlag, fstat, fstatat};

    let path = Path::new(name);
    let checkpoint_error = |primitive| {
        checkpoint(primitive)
            .map_err(|source| io_error(path, io::Error::from_raw_os_error(source as i32)))
    };
    let require_regular = |status: &FileStat| {
        if SFlag::from_bits_truncate(status.st_mode) & SFlag::S_IFMT == SFlag::S_IFREG {
            Ok(())
        } else {
            Err(io_error(
                path,
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "bound name is not a regular file",
                ),
            ))
        }
    };
    let same_identity = |status: &FileStat, expected| (status.st_dev, status.st_ino) == expected;

    checkpoint_error(BoundReadPrimitive::InitialNameObserve)?;
    let initial = match fstatat(directory, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Err(Errno::ENOENT) => return Ok(None),
        Err(source) => {
            return Err(io_error(path, io::Error::from_raw_os_error(source as i32)));
        }
        Ok(status) => status,
    };
    require_regular(&initial)?;
    let expected = (initial.st_dev, initial.st_ino);

    checkpoint_error(BoundReadPrimitive::Open)?;
    let fd = match openat(
        directory,
        name,
        OFlag::O_RDONLY | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC | OFlag::O_NOFOLLOW,
        Mode::empty(),
    ) {
        Ok(fd) => fd,
        Err(source) => {
            return Err(io_error(path, io::Error::from_raw_os_error(source as i32)));
        }
    };
    checkpoint_error(BoundReadPrimitive::OpenedHandleObserve)?;
    let opened =
        fstat(&fd).map_err(|source| io_error(path, io::Error::from_raw_os_error(source as i32)))?;
    require_regular(&opened)?;
    if !same_identity(&opened, expected) {
        return Err(bound_read_identity_changed(path));
    }
    let mut file = std::fs::File::from(fd);
    let mut bytes = Vec::new();
    checkpoint_error(BoundReadPrimitive::Read)?;
    file.read_to_end(&mut bytes)
        .map_err(|source| io_error(path, source))?;

    checkpoint_error(BoundReadPrimitive::FinalHandleObserve)?;
    let final_handle = fstat(&file)
        .map_err(|source| io_error(path, io::Error::from_raw_os_error(source as i32)))?;
    require_regular(&final_handle)?;
    if !same_identity(&final_handle, expected) {
        return Err(bound_read_identity_changed(path));
    }

    checkpoint_error(BoundReadPrimitive::FinalNameObserve)?;
    let final_name = fstatat(directory, name, AtFlags::AT_SYMLINK_NOFOLLOW)
        .map_err(|source| io_error(path, io::Error::from_raw_os_error(source as i32)))?;
    require_regular(&final_name)?;
    if !same_identity(&final_name, expected) {
        return Err(bound_read_identity_changed(path));
    }
    Ok(Some(bytes))
}

#[cfg(unix)]
fn bound_read_identity_changed(path: &Path) -> ReadError {
    io_error(
        path,
        io::Error::new(
            io::ErrorKind::InvalidData,
            "bound name changed while reading",
        ),
    )
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
fn checkpoint(primitive: BoundReadPrimitive) -> Result<(), Errno> {
    let (fault, barrier) = BOUND_READ_TRACE.with(|trace| {
        let mut trace = trace.borrow_mut();
        let Some(state) = trace.as_mut() else {
            return (None, None);
        };
        state.attempted.push(primitive);
        let ordinal = state
            .attempted
            .iter()
            .filter(|candidate| **candidate == primitive)
            .count();
        let inject = state
            .fault
            .as_ref()
            .is_some_and(|fault| fault.primitive == primitive && fault.ordinal == ordinal);
        if inject {
            let fault = state.fault.take().expect("matching fault is present");
            state.fault_consumed = true;
            (Some(fault.error), None)
        } else {
            let barrier = state
                .barriers
                .iter()
                .position(|barrier| barrier.primitive == primitive && barrier.ordinal == ordinal);
            if let Some(index) = barrier {
                let barrier = state.barriers.remove(index);
                state.barriers_fired += 1;
                (None, Some(barrier.callback))
            } else {
                (None, None)
            }
        }
    });
    if let Some(error) = fault {
        return Err(error);
    }
    if let Some(callback) = barrier {
        callback();
    }
    Ok(())
}

#[cfg(all(unix, not(any(test, feature = "test-hooks"))))]
fn checkpoint(_primitive: BoundReadPrimitive) -> Result<(), Errno> {
    Ok(())
}

/// Read raw bytes, treating a missing path as `default`.
pub fn read_bytes(path: impl AsRef<Path>, default: Vec<u8>) -> Result<Vec<u8>, ReadError> {
    let path = path.as_ref();
    match fs::read(path) {
        Ok(contents) => Ok(contents),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(default),
        Err(source) => Err(io_error(path, source)),
    }
}

/// Read a bounded regular descendant through retained native directory handles.
/// Refuse substituted components and return absence without creating ancestry.
#[cfg(any(unix, windows))]
pub fn read_relative_file_bounded(
    root: &crate::journal_root::JournalRoot,
    relative: &Path,
    maximum: usize,
) -> Result<Option<crate::observation::FileObservation>, crate::errors::FlatDirectoryError> {
    use crate::errors::FlatDirectoryError;
    let invalid = || FlatDirectoryError::InvalidRelativePath {
        path: relative.to_path_buf(),
        reason: "expected a regular filename below a nonempty relative directory",
    };
    if relative
        .components()
        .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        return Err(invalid());
    }
    let parent = relative
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(invalid)?;
    let name = relative.file_name().ok_or_else(invalid)?;
    #[cfg(unix)]
    {
        let directory = match crate::flat_directory::FlatDirectory::open(root, parent) {
            Ok(directory) => directory,
            Err(FlatDirectoryError::Io { source, .. })
                if source.kind() == io::ErrorKind::NotFound =>
            {
                return Ok(None);
            }
            Err(error) => return Err(error),
        };
        crate::flat_directory::read_observed_file_bounded(&directory, name, maximum)
    }
    #[cfg(windows)]
    {
        use crate::windows_sync_dir::{
            WindowsFlatDirectory, open_windows_flat_directory_bound,
            read_windows_observed_file_bounded,
        };
        let mut opened: Option<WindowsFlatDirectory> = None;
        let mut diagnostic = root.canonical_path().to_path_buf();
        for component in parent.components() {
            let next = match &opened {
                Some(directory) => {
                    open_windows_flat_directory_bound(directory, component.as_os_str(), &diagnostic)
                }
                None => open_windows_flat_directory_bound(root, component.as_os_str(), &diagnostic),
            }?;
            let Some(next) = next else {
                return Ok(None);
            };
            opened = Some(next);
            diagnostic.push(component);
        }
        let directory = opened.ok_or_else(invalid)?;
        read_windows_observed_file_bounded(&directory, name, maximum)
    }
}

/// Read a small regular file, opened once without following a Unix symlink and
/// never blocking on a Unix FIFO. Return the whole file within the byte cap.
pub fn read_regular_file_capped(
    path: impl AsRef<Path>,
    max_bytes: u64,
) -> Result<Vec<u8>, ReadError> {
    let path = path.as_ref();
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .custom_flags((nix::fcntl::OFlag::O_NOFOLLOW | nix::fcntl::OFlag::O_NONBLOCK).bits());
    }
    let file = options
        .open(path)
        .map_err(|source| io_error(path, source))?;
    let metadata = file.metadata().map_err(|source| io_error(path, source))?;
    if !metadata.is_file() {
        return Err(io_error(
            path,
            io::Error::new(io::ErrorKind::InvalidInput, "not a regular file"),
        ));
    }
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(file, max_bytes + 1), &mut bytes)
        .map_err(|source| io_error(path, source))?;
    if bytes.len() as u64 > max_bytes {
        return Err(io_error(
            path,
            io::Error::new(io::ErrorKind::InvalidData, "file is larger than allowed"),
        ));
    }
    Ok(bytes)
}

fn read_missing_as_empty(path: &Path) -> Result<Vec<u8>, ReadError> {
    match fs::read(path) {
        Ok(contents) => Ok(contents),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(source) => Err(io_error(path, source)),
    }
}

fn malformed_or_default<T>(
    path: &Path,
    line: Option<usize>,
    source: serde_json::Error,
    default: T,
    on_error: MalformedPolicy,
) -> Result<T, ReadError> {
    match on_error {
        MalformedPolicy::Raise => Err(ReadError::Malformed(MalformedDataError {
            path: path.to_path_buf(),
            line,
            source,
        })),
        MalformedPolicy::Skip => Ok(default),
        MalformedPolicy::WarnAndSkip => {
            log::warn!("malformed JSON data in {}: {source}", path.display());
            Ok(default)
        }
    }
}

fn io_error(path: &Path, source: io::Error) -> ReadError {
    ReadError::Io {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod relative_tests {
    use super::*;
    use crate::JournalRoot;

    #[test]
    fn bounded_descendant_read_preserves_bytes_refuses_growth_and_does_not_create_absence() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-relative-read-")
            .tempdir()
            .unwrap();
        fs::create_dir_all(journal.path().join("a/b")).unwrap();
        fs::write(journal.path().join("a/b/note.txt"), b"\r\n\0exact").unwrap();
        let root = JournalRoot::open(journal.path()).unwrap();
        let relative = Path::new("a/b/note.txt");
        assert_eq!(
            read_relative_file_bounded(&root, relative, 8)
                .unwrap()
                .unwrap()
                .bytes,
            b"\r\n\0exact"
        );
        assert!(read_relative_file_bounded(&root, relative, 7).is_err());
        assert!(
            read_relative_file_bounded(&root, Path::new("a/missing/note.txt"), 8)
                .unwrap()
                .is_none()
        );
        assert!(!journal.path().join("a/missing").exists());
        assert!(read_relative_file_bounded(&root, Path::new("../note.txt"), 8).is_err());
        assert!(read_relative_file_bounded(&root, Path::new("a/b"), 8).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn bounded_descendant_read_refuses_both_linked_parents_and_linked_leaves() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-relative-links-")
            .tempdir()
            .unwrap();
        let outside = tempfile::Builder::new()
            .prefix("solstone-relative-outside-")
            .tempdir()
            .unwrap();
        fs::create_dir(journal.path().join("a")).unwrap();
        fs::write(outside.path().join("note.txt"), b"outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), journal.path().join("a/linked")).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("note.txt"),
            journal.path().join("a/note.txt"),
        )
        .unwrap();
        let root = JournalRoot::open(journal.path()).unwrap();
        assert!(read_relative_file_bounded(&root, Path::new("a/linked/note.txt"), 64).is_err());
        assert!(read_relative_file_bounded(&root, Path::new("a/note.txt"), 64).is_err());
        assert_eq!(
            fs::read(outside.path().join("note.txt")).unwrap(),
            b"outside"
        );
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::ffi::OsStr;
    use std::fs;
    use std::io::Write;
    use std::sync::{Mutex, Once, OnceLock};

    use jiff::civil::date;
    use jiff::tz::{Offset, TimeZone};
    use log::{Level, LevelFilter, Log, Metadata, Record};
    use nix::errno::Errno;
    use nix::fcntl::{AT_FDCWD, OFlag, openat};
    use nix::sys::stat::Mode;
    #[cfg(target_os = "linux")]
    use nix::sys::stat::{SFlag, makedev, mknod};
    use nix::unistd::mkfifo;

    use super::*;
    use crate::test_support::TempDir;

    /// The reader and [`crate::append_jsonl`] agree on what a last line is, and
    /// the reader never writes.
    #[test]
    fn a_log_read_ignores_only_a_last_line_cut_short() {
        let directory = TempDir::new();
        let path = directory.path().join("log.jsonl");
        assert!(read_jsonl_log(&path).unwrap().is_empty());
        let e_acute = "é".as_bytes();
        let cases: [(&str, Vec<u8>, Result<usize, usize>); 6] = [
            ("complete", b"{\"a\":1}\n\n{\"a\":2}\n".to_vec(), Ok(2)),
            ("no newline", b"{\"a\":1}\n{\"a\":2}".to_vec(), Ok(2)),
            ("cut", b"{\"a\":1}\n{\"a\":".to_vec(), Ok(1)),
            (
                "cut inside a character",
                [b"{\"a\":1}\n{\"a\":\"", &e_acute[..1]].concat(),
                Ok(1),
            ),
            (
                "damaged last line",
                b"{\"a\":1}\n{\"a\":\n".to_vec(),
                Err(2),
            ),
            (
                "damaged middle line",
                [b"{\"a\":\"", &e_acute[..1], b"\"}\n{\"a\":2}\n"].concat(),
                Err(1),
            ),
        ];
        for (what, bytes, expected) in cases {
            fs::write(&path, &bytes).unwrap();
            let read = read_jsonl_log(&path)
                .map(|rows| rows.len())
                .map_err(|error| {
                    let ReadError::Malformed(error) = error else {
                        panic!("{what}: {error}");
                    };
                    error.line.unwrap()
                });
            assert_eq!(read, expected, "{what}");
            assert_eq!(fs::read(&path).unwrap(), bytes, "{what}");
            if let Ok(rows) = expected {
                crate::append_jsonl(&path, &3).unwrap();
                assert_eq!(read_jsonl_log(&path).unwrap().len(), rows + 1, "{what}");
            }
        }
    }

    struct TestLogger;

    static LOGGER: TestLogger = TestLogger;
    static LOGGER_INIT: Once = Once::new();
    static LOGS: OnceLock<Mutex<Vec<String>>> = OnceLock::new();

    impl Log for TestLogger {
        fn enabled(&self, metadata: &Metadata<'_>) -> bool {
            metadata.level() <= Level::Warn
        }

        fn log(&self, record: &Record<'_>) {
            if self.enabled(record.metadata()) {
                LOGS.get_or_init(|| Mutex::new(Vec::new()))
                    .lock()
                    .unwrap()
                    .push(record.args().to_string());
            }
        }

        fn flush(&self) {}
    }

    fn install_logger() {
        LOGGER_INIT.call_once(|| {
            log::set_logger(&LOGGER).unwrap();
            log::set_max_level(LevelFilter::Warn);
        });
        LOGS.get_or_init(|| Mutex::new(Vec::new()))
            .lock()
            .unwrap()
            .clear();
    }

    #[test]
    fn optional_text_distinguishes_absence_empty_content_and_read_errors() {
        let temporary = TempDir::new();
        let path = temporary.path().join("owner.txt");
        assert_eq!(read_optional_text(&path).unwrap(), None);
        assert_eq!(read_text(&path, "default".into()).unwrap(), "default");
        fs::write(&path, "").unwrap();
        assert_eq!(read_optional_text(&path).unwrap(), Some(String::new()));
        assert_eq!(read_text(&path, "default".into()).unwrap(), "");
        fs::write(&path, "saved owner content").unwrap();
        assert_eq!(
            read_optional_text(&path).unwrap().as_deref(),
            Some("saved owner content")
        );
        fs::write(&path, [0xff]).unwrap();
        assert!(matches!(
            read_optional_text(&path),
            Err(ReadError::Io { .. })
        ));
        assert!(matches!(
            read_optional_text(temporary.path()),
            Err(ReadError::Io { .. })
        ));
    }

    #[test]
    fn capped_read_returns_a_whole_small_regular_file_and_nothing_else() {
        let temporary = TempDir::new();
        let path = temporary.path().join("entity.json");
        fs::write(&path, b"12345").unwrap();
        assert_eq!(read_regular_file_capped(&path, 5).unwrap(), b"12345");
        assert!(matches!(
            read_regular_file_capped(&path, 4),
            Err(ReadError::Io { .. })
        ));
        let link = temporary.path().join("link.json");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(read_regular_file_capped(&link, 5).is_err());
        let pipe = temporary.path().join("pipe.json");
        mkfifo(&pipe, Mode::S_IRUSR | Mode::S_IWUSR).unwrap();
        assert!(read_regular_file_capped(&pipe, 5).is_err());
        assert!(read_regular_file_capped(temporary.path(), 5).is_err());
        assert!(read_regular_file_capped(temporary.path().join("missing"), 5).is_err());
    }

    #[test]
    fn missing_and_empty_json_return_defaults_before_policy() {
        let temporary = TempDir::new();
        let missing = temporary.path().join("missing.json");
        let empty = temporary.path().join("empty.json");
        fs::write(&empty, []).unwrap();

        assert_eq!(
            read_json::<Vec<u8>>(&missing, vec![1], MalformedPolicy::Raise).unwrap(),
            vec![1]
        );
        assert_eq!(
            read_json::<Vec<u8>>(&empty, vec![2], MalformedPolicy::Raise).unwrap(),
            vec![2]
        );
        assert_eq!(
            read_jsonl::<u8>(&missing, vec![3], MalformedPolicy::Raise).unwrap(),
            vec![3]
        );
        assert_eq!(
            read_jsonl::<u8>(&empty, vec![4], MalformedPolicy::Raise).unwrap(),
            vec![4]
        );
    }

    #[test]
    fn read_bytes_preserves_binary_contents_and_uses_missing_default() {
        let temporary = TempDir::new();
        let path = temporary.path().join("data.bin");
        fs::write(&path, [0, 255, 1]).unwrap();

        assert_eq!(read_bytes(&path, Vec::new()).unwrap(), vec![0, 255, 1]);
        assert_eq!(
            read_bytes(temporary.path().join("missing.bin"), vec![9]).unwrap(),
            vec![9]
        );
    }

    #[test]
    fn read_bytes_bound_returns_none_when_missing() {
        use nix::fcntl::{AT_FDCWD, OFlag, openat};
        use nix::sys::stat::Mode;

        let temporary = TempDir::new();
        fs::write(temporary.path().join("data.bin"), [0, 255, 1]).unwrap();
        let directory = openat(
            AT_FDCWD,
            temporary.path(),
            OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC | OFlag::O_NOFOLLOW,
            Mode::empty(),
        )
        .unwrap();
        assert_eq!(
            read_bytes_bound(&directory, std::ffi::OsStr::new("data.bin")).unwrap(),
            Some(vec![0, 255, 1])
        );
        assert_eq!(
            read_bytes_bound(&directory, std::ffi::OsStr::new("missing.bin")).unwrap(),
            None
        );
    }

    #[test]
    fn malformed_jsonl_policy_controls_omission_and_line_number() {
        install_logger();
        let temporary = TempDir::new();
        let path = temporary.path().join("records.jsonl");
        fs::write(&path, b"1\nnot-json\n2\n").unwrap();

        let error = read_jsonl::<u8>(&path, Vec::new(), MalformedPolicy::Raise).unwrap_err();
        match error {
            ReadError::Malformed(error) => assert_eq!(error.line, Some(2)),
            ReadError::Io { .. } => panic!("expected malformed data"),
        }
        assert_eq!(
            read_jsonl::<u8>(&path, Vec::new(), MalformedPolicy::Skip).unwrap(),
            vec![1, 2]
        );
        let report =
            read_jsonl_with_report::<u8>(&path, Vec::new(), MalformedPolicy::Skip).unwrap();
        assert_eq!(report.malformed_line_count, 1);
        assert_eq!(
            report.records,
            vec![
                JsonlRecord {
                    value: 1,
                    line_number: 1,
                },
                JsonlRecord {
                    value: 2,
                    line_number: 3,
                },
            ]
        );
        assert_eq!(
            read_jsonl::<u8>(&path, Vec::new(), MalformedPolicy::WarnAndSkip).unwrap(),
            vec![1, 2]
        );
        assert!(
            LOGS.get()
                .unwrap()
                .lock()
                .unwrap()
                .iter()
                .any(|entry| entry.contains("line 2"))
        );
    }

    #[test]
    fn valid_oplog_admission_is_not_a_jsonl_payload_record() {
        let temporary = TempDir::new();
        let opened = solstone_core_time::from_local(
            &TimeZone::fixed(Offset::UTC),
            date(2026, 8, 7).at(12, 0, 0, 0),
        )
        .single()
        .unwrap();
        let mut writer = crate::operational_log::create_oplog_at(
            crate::JournalRoot::open(temporary.path()).unwrap(),
            "think",
            "daily",
            crate::operational_log::OplogFormat::Jsonl,
            &opened,
        )
        .unwrap();
        let path = temporary
            .path()
            .join("chronicle/20260807/health")
            .join(writer.leaf_name());
        writer.write_all(b"1\nnot-json\n2\n").unwrap();
        drop(writer);

        let report =
            read_jsonl_with_report::<u8>(&path, Vec::new(), MalformedPolicy::Skip).unwrap();
        assert_eq!(report.malformed_line_count, 1);
        assert_eq!(
            report.records,
            vec![
                JsonlRecord {
                    value: 1,
                    line_number: 2,
                },
                JsonlRecord {
                    value: 2,
                    line_number: 4,
                },
            ]
        );
    }

    fn open_bound_directory(path: &std::path::Path) -> std::os::fd::OwnedFd {
        openat(
            AT_FDCWD,
            path,
            OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC | OFlag::O_NOFOLLOW,
            Mode::empty(),
        )
        .expect("open bound test directory")
    }

    fn read_bound(directory: &std::os::fd::OwnedFd) -> Result<Option<Vec<u8>>, ReadError> {
        read_bytes_bound(directory, OsStr::new("record"))
    }

    fn write_record(root: &std::path::Path, bytes: &[u8]) {
        fs::write(root.join("record"), bytes).expect("test record writes");
    }

    #[test]
    fn read_bytes_bound_rejects_initial_fifo_without_opening() {
        let fifo = TempDir::new();
        mkfifo(&fifo.path().join("record"), Mode::from_bits_truncate(0o600)).expect("FIFO creates");
        let directory = open_bound_directory(fifo.path());
        let (result, open_attempted) =
            run_with_bound_read_fault(BoundReadPrimitive::Open, 1, Errno::EIO as i32, || {
                read_bound(&directory)
            });
        assert!(result.is_err());
        assert!(!open_attempted, "initial FIFO must not reach open");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn read_bytes_bound_rejects_initial_device_when_the_fixture_is_permitted() {
        let temporary = TempDir::new();
        let device = temporary.path().join("record");
        match mknod(
            &device,
            SFlag::S_IFCHR,
            Mode::from_bits_truncate(0o600),
            makedev(1, 3),
        ) {
            Ok(()) => {}
            Err(Errno::EPERM | Errno::EACCES) => return,
            Err(error) => panic!("device fixture creates: {error}"),
        }
        let directory = open_bound_directory(temporary.path());
        let (result, open_attempted) =
            run_with_bound_read_fault(BoundReadPrimitive::Open, 1, Errno::EIO as i32, || {
                read_bound(&directory)
            });
        assert!(result.is_err());
        assert!(!open_attempted, "initial device must not reach open");
    }

    #[test]
    fn read_bytes_bound_rejects_fifo_and_removal_before_open() {
        let fifo = TempDir::new();
        write_record(fifo.path(), b"original");
        let fifo_path = fifo.path().join("record");
        let directory = open_bound_directory(fifo.path());
        let (result, fired) = run_with_bound_read_barrier(
            BoundReadPrimitive::Open,
            1,
            move || {
                fs::remove_file(&fifo_path).expect("record removes");
                mkfifo(&fifo_path, Mode::from_bits_truncate(0o600)).expect("FIFO creates");
            },
            || read_bound(&directory),
        );
        assert!(fired);
        assert!(result.is_err());

        let removed = TempDir::new();
        write_record(removed.path(), b"original");
        let removed_path = removed.path().join("record");
        let directory = open_bound_directory(removed.path());
        let (result, fired) = run_with_bound_read_barrier(
            BoundReadPrimitive::Open,
            1,
            move || fs::remove_file(&removed_path).expect("record removes"),
            || read_bound(&directory),
        );
        assert!(fired);
        assert!(result.is_err());
    }

    #[test]
    fn read_bytes_bound_rejects_different_inode_replacement_before_open() {
        let temporary = TempDir::new();
        write_record(temporary.path(), b"original");
        let replacement = temporary.path().join("replacement");
        fs::write(&replacement, b"replacement").expect("replacement writes");
        let target = temporary.path().join("record");
        let directory = open_bound_directory(temporary.path());
        let (result, fired) = run_with_bound_read_barrier(
            BoundReadPrimitive::Open,
            1,
            move || fs::rename(&replacement, &target).expect("replacement installs"),
            || read_bound(&directory),
        );
        assert!(fired);
        assert!(result.is_err());
    }

    #[test]
    fn read_bytes_bound_rejects_name_removal_and_replacement_after_open() {
        let removed = TempDir::new();
        write_record(removed.path(), b"original");
        let removed_path = removed.path().join("record");
        let directory = open_bound_directory(removed.path());
        let (result, fired) = run_with_bound_read_barrier(
            BoundReadPrimitive::Read,
            1,
            move || fs::remove_file(&removed_path).expect("record removes"),
            || read_bound(&directory),
        );
        assert!(fired);
        assert!(result.is_err());

        let replaced = TempDir::new();
        write_record(replaced.path(), b"original");
        let target = replaced.path().join("record");
        let aside = replaced.path().join("record.aside");
        let replacement = replaced.path().join("replacement");
        fs::write(&replacement, b"replacement").expect("replacement writes");
        let expected_replacement = replacement.clone();
        let directory = open_bound_directory(replaced.path());
        let (result, barriers_fired) = run_with_two_bound_read_barriers(
            BoundReadPrimitive::Read,
            1,
            move || {
                fs::rename(&target, &aside).expect("original moves aside");
                fs::rename(&replacement, &target).expect("replacement installs");
            },
            BoundReadPrimitive::FinalNameObserve,
            1,
            move || assert!(!expected_replacement.exists(), "replacement was installed"),
            || read_bound(&directory),
        );
        assert_eq!(barriers_fired, 2);
        assert!(result.is_err());
    }

    #[test]
    fn read_bytes_bound_fault_traces_match_protocol_prefixes() {
        let primitives = [
            BoundReadPrimitive::InitialNameObserve,
            BoundReadPrimitive::Open,
            BoundReadPrimitive::OpenedHandleObserve,
            BoundReadPrimitive::Read,
            BoundReadPrimitive::FinalHandleObserve,
            BoundReadPrimitive::FinalNameObserve,
        ];
        for raw_errno in [Errno::EIO as i32, Errno::EACCES as i32] {
            for (index, primitive) in primitives.iter().copied().enumerate() {
                let temporary = TempDir::new();
                write_record(temporary.path(), b"original");
                let directory = open_bound_directory(temporary.path());
                let (result, attempted) =
                    run_with_bound_read_fault_trace(primitive, 1, raw_errno, || {
                        read_bound(&directory)
                    });
                assert!(
                    result.is_err(),
                    "{primitive:?} fault unexpectedly read bytes"
                );
                assert_eq!(
                    attempted,
                    primitives[..=index].to_vec(),
                    "{primitive:?} trace did not end at its injected checkpoint"
                );
            }
        }
    }

    #[test]
    fn read_bytes_bound_preserves_initial_absence_and_unchanged_bytes() {
        let absent = TempDir::new();
        let directory = open_bound_directory(absent.path());
        assert_eq!(read_bound(&directory).unwrap(), None);

        let present = TempDir::new();
        write_record(present.path(), &[0, 255, 1]);
        let directory = open_bound_directory(present.path());
        assert_eq!(read_bound(&directory).unwrap(), Some(vec![0, 255, 1]));
    }
}
