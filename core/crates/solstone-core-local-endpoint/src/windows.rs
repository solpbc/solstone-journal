// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Windows: the owner's private pipe, and the account check on the browser port.
//!
//! Two facts keep a second account out. The pipe's name carries this account's
//! SID and its DACL admits only that SID. Every client opens the pipe with
//! `SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION` and verifies the server's
//! owner SID before writing any byte. On the browser port, Windows can say
//! which process holds the far end of a loopback TCP connection; another
//! account's process can't be opened from here, so the lookup fails, and
//! failing means no.
//!
//! The connection state column is never read: it was measured to mislabel a
//! closing client, and it says nothing about who the client is.
#![allow(unsafe_code)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::mem::{size_of, zeroed};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use tokio::net::windows::named_pipe::{NamedPipeServer, PipeMode, ServerOptions};
use ureq::Error;
use ureq::unversioned::transport::time::Duration as TransportDuration;
use ureq::unversioned::transport::{
    Buffers, ConnectionDetails, Connector, LazyBuffers, NextTimeout, Transport,
};
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_BROKEN_PIPE, ERROR_FILE_NOT_FOUND, ERROR_INSUFFICIENT_BUFFER,
    ERROR_IO_PENDING, ERROR_OPERATION_ABORTED, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED,
    ERROR_PIPE_NOT_CONNECTED, ERROR_SEM_TIMEOUT, GENERIC_READ, GENERIC_WRITE, GetLastError,
    INVALID_HANDLE_VALUE, LocalFree, NO_ERROR, WAIT_TIMEOUT,
};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCP6TABLE_OWNER_PID, MIB_TCPROW_OWNER_PID,
    MIB_TCPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_ALL,
};
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{
    GetLengthSid, GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FlushFileBuffers,
    OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT,
    WriteFile,
};
use windows_sys::Win32::System::IO::{
    CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED,
};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeServerProcessId, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
    WaitNamedPipeW,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, GetCurrentProcess, INFINITE, OpenMutexW, OpenProcess,
    OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION, ResetEvent,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::{INTERNAL_PORT_ENV, INTERNAL_ROOT_ENV, RUNTIME_ROUTE, RuntimeRecord, SOCKET_ENV};

const PIPE_PREFIX: &str = r"\\.\pipe\solstone-journal-";
const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const RUNTIME_BODY_LIMIT: u64 = 16384;
const PIPE_IO_BUFFER_BYTES: u32 = 64 * 1024;

/// This account's SID in binary form, read once.
fn owner_sid_bytes() -> io::Result<&'static [u8]> {
    static OWNER: OnceLock<Result<Vec<u8>, i32>> = OnceLock::new();
    OWNER
        .get_or_init(|| {
            // SAFETY: GetCurrentProcess returns a pseudo-handle valid for this call.
            current_token(unsafe { GetCurrentProcess() })
                .and_then(|token| token_sid(&token))
                .map_err(|error| error.raw_os_error().unwrap_or(-1))
        })
        .as_ref()
        .map(Vec::as_slice)
        .map_err(|code| io::Error::from_raw_os_error(*code))
}

fn current_token(process: *mut core::ffi::c_void) -> io::Result<OwnedHandle> {
    let mut token = null_mut();
    // SAFETY: process is a valid process handle and token points to writable storage.
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 || token.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: OpenProcessToken returned an owned, non-null handle.
    Ok(unsafe { OwnedHandle::from_raw_handle(token) })
}

fn token_sid(token: &OwnedHandle) -> io::Result<Vec<u8>> {
    let mut required = 0_u32;
    // SAFETY: the documented sizing call, with a live token and a null buffer.
    let first = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            null_mut(),
            0,
            &mut required,
        )
    };
    // SAFETY: reads the error from the sizing call just above.
    if first != 0
        || unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER
        || (required as usize) < size_of::<TOKEN_USER>()
    {
        return Err(io::Error::last_os_error());
    }
    // A u64 buffer keeps TOKEN_USER's pointer field aligned.
    let mut buffer = vec![0_u64; (required as usize).div_ceil(size_of::<u64>())];
    // SAFETY: the buffer holds at least `required` bytes.
    if unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            required,
            &mut required,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: GetTokenInformation wrote a TOKEN_USER at the start of the aligned buffer.
    let user = unsafe { &*buffer.as_ptr().cast::<TOKEN_USER>() };
    if user.User.Sid.is_null() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "null token SID"));
    }
    // SAFETY: the SID points into the live buffer, and its length comes from the SID itself.
    Ok(unsafe {
        std::slice::from_raw_parts(
            user.User.Sid.cast::<u8>(),
            GetLengthSid(user.User.Sid) as usize,
        )
    }
    .to_vec())
}

/// This account's SID as text, as a pipe name and a DACL write it.
pub fn owner_sid() -> io::Result<String> {
    let sid = owner_sid_bytes()?;
    let mut text = null_mut();
    // SAFETY: sid is a valid SID that outlives the call, and text points to writable storage.
    if unsafe { ConvertSidToStringSidW(sid.as_ptr().cast_mut().cast(), &mut text) } == 0
        || text.is_null()
    {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call returned a NUL-terminated UTF-16 LocalAlloc buffer. Its length is bounded
    // by that terminator, and it is released exactly once, after the copy.
    let result = unsafe {
        let length = (0..).take_while(|index| *text.add(*index) != 0).count();
        let copied = String::from_utf16(std::slice::from_raw_parts(text, length));
        LocalFree(text.cast());
        copied
    };
    result.map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "SID is not UTF-16"))
}

const JOURNAL_CLAIM: &str = r"Global\solstone-journal";
/// Asks only whether a named object exists and may be opened.
const SYNCHRONIZE: u32 = 0x0010_0000;

fn wide_text(text: &str) -> Vec<u16> {
    std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(Some(0))
        .collect()
}

fn wide_pipe_path(path: &Path) -> io::Result<Vec<u16>> {
    let text = path
        .to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "pipe path is not UTF-8"))?;
    if text.is_empty() || text.contains('\0') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "pipe path must be non-empty without NUL bytes",
        ));
    }
    Ok(wide_text(text))
}

fn clamp_timeout_ms(duration: Duration) -> u32 {
    duration.as_millis().clamp(1, u128::from(u32::MAX - 1)) as u32
}

fn raw_os_io_error(code: u32) -> io::Error {
    if code == ERROR_SEM_TIMEOUT || code == WAIT_TIMEOUT {
        return io::Error::new(io::ErrorKind::TimedOut, "named pipe operation timed out");
    }
    io::Error::from_raw_os_error(code as i32)
}

fn canonical_root(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

/// Claim this computer's one journal for this account, for the life of this
/// process. Windows releases the claim when the process ends, however it ends.
///
/// False only when another account holds it: the object's default DACL refuses
/// a different account. A claim this account already holds, or a failure that
/// says nothing about another account, leaves the rest of startup to decide.
pub fn claim_journal_on_this_computer() -> bool {
    let name = wide_text(JOURNAL_CLAIM);
    // SAFETY: name is NUL-terminated, and a null attributes pointer means the default DACL.
    let handle = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
    if handle.is_null() {
        // SAFETY: reads the error from the call just above.
        return unsafe { GetLastError() } != ERROR_ACCESS_DENIED;
    }
    // Held on purpose until this process ends.
    static CLAIM: OnceLock<usize> = OnceLock::new();
    let _ = CLAIM.set(handle as usize);
    true
}

/// Whether another account's journal holds this computer right now.
pub fn other_account_journal_running() -> bool {
    let name = wide_text(JOURNAL_CLAIM);
    // SAFETY: name is NUL-terminated.
    let handle = unsafe { OpenMutexW(SYNCHRONIZE, 0, name.as_ptr()) };
    if handle.is_null() {
        // SAFETY: reads the error from the call just above.
        return unsafe { GetLastError() } == ERROR_ACCESS_DENIED;
    }
    // SAFETY: OpenMutexW returned an owned handle, closed here on drop.
    drop(unsafe { OwnedHandle::from_raw_handle(handle) });
    false
}

/// Hand a page to the default browser, directly and never through a shell.
pub fn open_in_browser(url: &str) -> bool {
    let (verb, file) = (wide_text("open"), wide_text(url));
    // SAFETY: both strings are NUL-terminated and outlive the call; the rest are optional.
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecute reports success as a value above 32.
    result as usize > 32
}

/// The DACL of anything private to this account: the owner alone.
fn owner_only_descriptor(sid: &str) -> String {
    format!("D:P(A;;GA;;;{sid})")
}

/// The pipe this account's journal listens on, or none when turned off by env.
pub fn socket_path() -> io::Result<Option<PathBuf>> {
    match std::env::var_os(SOCKET_ENV) {
        Some(value) if value.is_empty() => Ok(None),
        Some(value) => {
            let path = PathBuf::from(value);
            let _ = wide_pipe_path(&path)?;
            Ok(Some(path))
        }
        None => Ok(Some(PathBuf::from(format!(
            "{PIPE_PREFIX}{}",
            owner_sid()?
        )))),
    }
}

/// The pipe for any journal this account runs. One journal runs on a computer at
/// a time, and the first to bind the name holds it.
pub fn socket_for_journal(_journal: &Path) -> io::Result<Option<PathBuf>> {
    socket_path()
}

/// Whether `path` exists as a named pipe without consuming a server accept slot.
///
/// Uses `WaitNamedPipeW(..., 1)` (`FSCTL_PIPE_WAIT`) rather than
/// `GetFileAttributesW`, because `GetFileAttributesW` opens and closes NPFS
/// pipes and wakes a pending `ConnectNamedPipe` with a zero-byte client.
/// Returns `false` only on `ERROR_FILE_NOT_FOUND` (or an invalid path). Busy,
/// pre-listen, or access-denied pipes return `true` so callers stay on the
/// verified pipe path and fail closed instead of downgrading to TCP.
pub fn pipe_exists(path: &Path) -> bool {
    let Ok(wide) = wide_pipe_path(path) else {
        return false;
    };
    // SAFETY: wide is NUL-terminated for the duration of the call.
    if unsafe { WaitNamedPipeW(wide.as_ptr(), 1) } != 0 {
        return true;
    }
    // SAFETY: reads the error from WaitNamedPipeW just above.
    let last = unsafe { GetLastError() };
    last != ERROR_FILE_NOT_FOUND
}

/// A security descriptor that frees itself, built from SDDL text.
struct Descriptor(*mut core::ffi::c_void);

impl Descriptor {
    fn new(sddl: &str) -> io::Result<Self> {
        let wide = wide_text(sddl);
        let mut descriptor = null_mut();
        // SAFETY: wide is NUL-terminated, and descriptor points to writable storage.
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(descriptor))
    }
}

impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: allocated by ConvertString...W with LocalAlloc, and released once here.
        unsafe {
            LocalFree(self.0);
        }
    }
}

/// The owner's pipe: every instance is created private to this account.
pub struct PipeListener {
    name: String,
    next: NamedPipeServer,
}

impl PipeListener {
    /// Claim the name. Fails when anything already holds it.
    pub fn bind(name: &Path) -> io::Result<Self> {
        let name = name
            .to_str()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "pipe name isn't text"))?
            .to_owned();
        if name.is_empty() || name.contains('\0') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "pipe name must be non-empty without NUL bytes",
            ));
        }
        let next = create_instance(&name, true)?;
        Ok(Self { name, next })
    }

    /// Wait for a client. A fresh instance is ready before this returns, and
    /// after a failed connect too, so one bad client can't end the listener.
    pub async fn accept(&mut self) -> io::Result<NamedPipeServer> {
        let connected = self.next.connect().await;
        let fresh = create_instance(&self.name, false)?;
        let instance = std::mem::replace(&mut self.next, fresh);
        connected.map(|()| instance)
    }
}

fn create_instance(name: &str, first: bool) -> io::Result<NamedPipeServer> {
    let descriptor = Descriptor::new(&owner_only_descriptor(&owner_sid()?))?;
    let mut attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: 0,
    };
    // SAFETY: attributes and its descriptor outlive this call, which copies them into the pipe.
    unsafe {
        ServerOptions::new()
            .first_pipe_instance(first)
            .reject_remote_clients(true)
            .pipe_mode(PipeMode::Byte)
            .create_with_security_attributes_raw(
                name,
                (&raw mut attributes).cast::<core::ffi::c_void>(),
            )
    }
}

/// Verify process `pid` belongs to binary `owner` SID by opening its token
/// (without any self-PID fast path so same-process tests exercise the full check).
fn verify_pid_owner(pid: u32, owner: &[u8]) -> bool {
    if pid == 0 || pid == 4 {
        return false;
    }
    // SAFETY: OpenProcess takes no pointers; a null return is handled just below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return false;
    }
    // SAFETY: OpenProcess returned an owned, non-null handle.
    let process = unsafe { OwnedHandle::from_raw_handle(process) };
    current_token(process.as_raw_handle())
        .and_then(|token| token_sid(&token))
        .is_ok_and(|sid| sid == owner)
}

fn verify_pipe_server_owner_expected(handle: &OwnedHandle, expected_sid: &[u8]) -> io::Result<()> {
    let mut pid = 0_u32;
    // SAFETY: handle is a live named-pipe client handle and pid is writable.
    if unsafe { GetNamedPipeServerProcessId(handle.as_raw_handle(), &mut pid) } == 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "could not verify journal pipe server process",
        ));
    }
    if !verify_pid_owner(pid, expected_sid) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "journal pipe is not owned by this account",
        ));
    }
    Ok(())
}

/// Open `path` with overlapped I/O and `SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION`,
/// verifying the server's owner SID (account-scoped across logon sessions) before
/// returning the handle so zero bytes can reach an unverified peer.
pub fn open_verified_pipe(path: &Path, connect_timeout: Duration) -> io::Result<OwnedHandle> {
    open_verified_pipe_expected(path, connect_timeout, owner_sid_bytes()?)
}

fn open_verified_pipe_expected(
    path: &Path,
    connect_timeout: Duration,
    expected_sid: &[u8],
) -> io::Result<OwnedHandle> {
    let wide = wide_pipe_path(path)?;
    let deadline = Instant::now() + connect_timeout;
    let flags = FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION;
    let handle = loop {
        // SAFETY: wide is NUL-terminated for the duration of the call.
        let raw = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                null(),
                OPEN_EXISTING,
                flags,
                null_mut(),
            )
        };
        if raw != INVALID_HANDLE_VALUE && !raw.is_null() {
            // SAFETY: CreateFileW returned a fresh owned handle.
            break unsafe { OwnedHandle::from_raw_handle(raw) };
        }
        // SAFETY: reads the Win32 error from CreateFileW just above.
        let code = unsafe { GetLastError() };
        if code == ERROR_FILE_NOT_FOUND {
            return Err(io::Error::from_raw_os_error(ERROR_FILE_NOT_FOUND as i32));
        }
        if code == ERROR_PIPE_BUSY {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "journal pipe stayed busy past connect timeout",
                ));
            }
            let wait_ms = clamp_timeout_ms(remaining);
            // SAFETY: wide is NUL-terminated; wait_ms is clamped to 1..=(u32::MAX - 1).
            if unsafe { WaitNamedPipeW(wide.as_ptr(), wait_ms) } == 0 {
                // SAFETY: reads the Win32 error from WaitNamedPipeW just above.
                let wait_err = unsafe { GetLastError() };
                return Err(raw_os_io_error(wait_err));
            }
            continue;
        }
        return Err(raw_os_io_error(code));
    };
    verify_pipe_server_owner_expected(&handle, expected_sid)?;
    Ok(handle)
}

fn timeout_option(timeout: NextTimeout) -> Result<Option<Duration>, Error> {
    match timeout.after {
        TransportDuration::NotHappening => Ok(None),
        TransportDuration::Exact(d) if d.is_zero() => Err(Error::Timeout(timeout.reason)),
        TransportDuration::Exact(d) => Ok(Some(d)),
    }
}

fn map_io(error: io::Error, timeout: NextTimeout) -> Error {
    match error.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Error::Timeout(timeout.reason),
        _ => error.into(),
    }
}

/// Streaming `ureq` connector over a verified Windows named pipe.
#[derive(Debug, Clone)]
pub struct NamedPipeConnector(pub PathBuf);

impl<In: Transport> Connector<In> for NamedPipeConnector {
    type Out = PipeTransport;

    fn connect(
        &self,
        details: &ConnectionDetails,
        _: Option<In>,
    ) -> Result<Option<Self::Out>, Error> {
        if details.uri.scheme_str() != Some("http") || details.uri.host() != Some("localhost") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "named pipe transport requires http://localhost",
            )
            .into());
        }
        let connect_timeout = timeout_option(details.timeout)?.unwrap_or(DEFAULT_CONNECT_TIMEOUT);
        let handle =
            open_verified_pipe(&self.0, connect_timeout).map_err(|e| map_io(e, details.timeout))?;
        let transport = PipeTransport::from_handle(
            handle,
            details.config.input_buffer_size(),
            details.config.output_buffer_size(),
        )?;
        Ok(Some(transport))
    }
}

/// Overlapped synchronous `ureq` transport over a verified Windows named pipe.
///
/// Works safely both inside a Tokio runtime and on plain OS threads, supports
/// unbounded streaming (`> 16 MiB`, chunked, SSE with `NotHappening` -> `INFINITE`),
/// and cancels + waits (`CancelIoEx` + blocking `GetOverlappedResult`) before
/// returning on timeout so no stack buffer or `OVERLAPPED` outlives a call.
#[derive(Debug)]
pub struct PipeTransport {
    // Declared first so the pipe handle closes before its manual-reset event.
    handle: OwnedHandle,
    event: OwnedHandle,
    buffers: LazyBuffers,
}

impl PipeTransport {
    fn from_handle(
        handle: OwnedHandle,
        input_buffer_size: usize,
        output_buffer_size: usize,
    ) -> io::Result<Self> {
        // SAFETY: creating an unnamed manual-reset initially non-signaled event.
        let raw_event = unsafe { CreateEventW(null(), 1, 0, null()) };
        if raw_event.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: CreateEventW returned a fresh owned event handle.
        let event = unsafe { OwnedHandle::from_raw_handle(raw_event) };
        Ok(Self {
            handle,
            event,
            buffers: LazyBuffers::new(input_buffer_size, output_buffer_size),
        })
    }

    fn finish_overlapped(
        handle: &OwnedHandle,
        overlapped: &mut OVERLAPPED,
        timeout_ms: u32,
        eof_on_broken_pipe: bool,
    ) -> io::Result<usize> {
        let mut transferred = 0_u32;
        // SAFETY: handle and overlapped remain valid until this call finishes or cancels+waits.
        let ok = unsafe {
            GetOverlappedResultEx(
                handle.as_raw_handle(),
                overlapped,
                &mut transferred,
                timeout_ms,
                0,
            )
        };
        if ok != 0 {
            return Ok(transferred as usize);
        }
        // SAFETY: reads the error from GetOverlappedResultEx just above.
        let code = unsafe { GetLastError() };
        if eof_on_broken_pipe && (code == ERROR_BROKEN_PIPE || code == ERROR_PIPE_NOT_CONNECTED) {
            return Ok(0);
        }
        if code == WAIT_TIMEOUT {
            // SAFETY: request cancellation for this exact pending overlapped I/O.
            unsafe {
                let _ = CancelIoEx(handle.as_raw_handle(), overlapped);
            }
            // SAFETY: unconditionally wait for kernel completion so the buffer and
            // OVERLAPPED struct are never touched after this frame returns.
            let done = unsafe {
                GetOverlappedResult(handle.as_raw_handle(), overlapped, &mut transferred, 1)
            };
            if done != 0 {
                return Ok(transferred as usize);
            }
            // SAFETY: reads the error from blocking GetOverlappedResult just above.
            let cancel_code = unsafe { GetLastError() };
            if eof_on_broken_pipe
                && (cancel_code == ERROR_BROKEN_PIPE || cancel_code == ERROR_PIPE_NOT_CONNECTED)
            {
                return Ok(0);
            }
            if cancel_code == ERROR_OPERATION_ABORTED {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "named pipe I/O timed out",
                ));
            }
            return Err(raw_os_io_error(cancel_code));
        }
        Err(raw_os_io_error(code))
    }

    fn read_overlapped(&mut self, timeout: Option<Duration>) -> io::Result<usize> {
        let timeout_ms = match timeout {
            None => INFINITE,
            Some(d) if d.is_zero() => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "named pipe read deadline expired",
                ));
            }
            Some(d) => clamp_timeout_ms(d),
        };
        let buf = self.buffers.input_append_buf();
        if buf.is_empty() {
            return Ok(0);
        }
        let len = buf.len().min(u32::MAX as usize) as u32;
        // SAFETY: manual-reset event owned by self, no overlapped I/O currently pending.
        if unsafe { ResetEvent(self.event.as_raw_handle()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: OVERLAPPED is a plain C struct where zero-initialization is valid.
        let mut overlapped: OVERLAPPED = unsafe { zeroed() };
        overlapped.hEvent = self.event.as_raw_handle();
        let mut transferred = 0_u32;
        // SAFETY: buf and overlapped live until synchronous completion or finish_overlapped.
        let ok = unsafe {
            ReadFile(
                self.handle.as_raw_handle(),
                buf.as_mut_ptr(),
                len,
                &mut transferred,
                &mut overlapped,
            )
        };
        if ok != 0 {
            return Ok(transferred as usize);
        }
        // SAFETY: reads the error from ReadFile just above.
        let code = unsafe { GetLastError() };
        if code == ERROR_IO_PENDING {
            return Self::finish_overlapped(&self.handle, &mut overlapped, timeout_ms, true);
        }
        if code == ERROR_BROKEN_PIPE || code == ERROR_PIPE_NOT_CONNECTED {
            return Ok(0);
        }
        Err(raw_os_io_error(code))
    }

    fn write_once_overlapped(
        handle: &OwnedHandle,
        event: &OwnedHandle,
        slice: &[u8],
        timeout: Option<Duration>,
    ) -> io::Result<usize> {
        if slice.is_empty() {
            return Ok(0);
        }
        let timeout_ms = match timeout {
            None => INFINITE,
            Some(d) if d.is_zero() => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "named pipe write deadline expired",
                ));
            }
            Some(d) => clamp_timeout_ms(d),
        };
        let len = slice.len().min(u32::MAX as usize) as u32;
        // SAFETY: manual-reset event owned by self, no overlapped I/O currently pending.
        if unsafe { ResetEvent(event.as_raw_handle()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: OVERLAPPED is a plain C struct where zero-initialization is valid.
        let mut overlapped: OVERLAPPED = unsafe { zeroed() };
        overlapped.hEvent = event.as_raw_handle();
        let mut transferred = 0_u32;
        // SAFETY: slice and overlapped live until synchronous completion or finish_overlapped.
        let ok = unsafe {
            WriteFile(
                handle.as_raw_handle(),
                slice.as_ptr(),
                len,
                &mut transferred,
                &mut overlapped,
            )
        };
        if ok != 0 {
            return Ok(transferred as usize);
        }
        // SAFETY: reads the error from WriteFile just above.
        let code = unsafe { GetLastError() };
        if code == ERROR_IO_PENDING {
            return Self::finish_overlapped(handle, &mut overlapped, timeout_ms, false);
        }
        Err(raw_os_io_error(code))
    }
}

impl Transport for PipeTransport {
    fn buffers(&mut self) -> &mut dyn Buffers {
        &mut self.buffers
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), Error> {
        let initial = timeout_option(timeout)?;
        let deadline = initial.map(|d| Instant::now() + d);
        let mut written = 0;
        while written < amount {
            let remaining = match deadline {
                None => None,
                Some(end) => {
                    let left = end.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        return Err(Error::Timeout(timeout.reason));
                    }
                    Some(left)
                }
            };
            let slice = &self.buffers.output()[written..amount];
            let n = Self::write_once_overlapped(&self.handle, &self.event, slice, remaining)
                .map_err(|e| map_io(e, timeout))?;
            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "failed to write whole buffer to named pipe",
                )
                .into());
            }
            written += n;
        }
        Ok(())
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, Error> {
        let bound = timeout_option(timeout)?;
        let n = self
            .read_overlapped(bound)
            .map_err(|e| map_io(e, timeout))?;
        self.buffers.input_appended(n);
        Ok(n > 0)
    }

    fn is_open(&mut self) -> bool {
        // Each request opens a fresh connection to the selected named pipe.
        false
    }
}

/// Build a short-lived `ureq::Agent` targeting a verified Windows named pipe.
pub fn socket_agent(path: &Path, timeout: Duration) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .timeout_connect(Some(timeout))
        .timeout_global(Some(timeout))
        .build();
    ureq::Agent::with_parts(
        config,
        NamedPipeConnector(path.to_owned()),
        ureq::unversioned::resolver::DefaultResolver::default(),
    )
}

fn ureq_to_io_error(error: ureq::Error) -> io::Error {
    match error {
        ureq::Error::Io(io_err) => io_err,
        ureq::Error::Timeout(_) => {
            io::Error::new(io::ErrorKind::TimedOut, "the journal did not answer")
        }
        ureq::Error::BodyExceedsLimit(_) => io::Error::new(
            io::ErrorKind::InvalidData,
            "the journal's answer is too long",
        ),
        other => io::Error::other(other.to_string()),
    }
}

/// A complete answer from the journal over its pipe.
#[derive(Debug)]
pub struct PipeResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

/// One HTTP request over the owner's pipe, routed through [`NamedPipeConnector`]
/// (`SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION` + server SID check).
/// Unframed or truncated responses return an error rather than a partial body.
pub fn pipe_request(
    pipe: &Path,
    method: &str,
    path: &str,
    body: Option<&[u8]>,
    timeout: Duration,
) -> io::Result<PipeResponse> {
    pipe_request_with_headers(pipe, method, path, &[], body, timeout)
}

/// One HTTP request over the owner's pipe with additional request headers.
pub fn pipe_request_with_headers(
    pipe: &Path,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
    timeout: Duration,
) -> io::Result<PipeResponse> {
    if !path.starts_with('/') || path.contains(['\r', '\n']) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid HTTP request path",
        ));
    }
    let mut has_content_type = false;
    for &(name, value) in headers {
        if name.is_empty() || name.contains(['\r', '\n', ':']) || value.contains(['\r', '\n']) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid HTTP request header",
            ));
        }
        if name.eq_ignore_ascii_case("content-type") {
            has_content_type = true;
        }
    }
    let agent = socket_agent(pipe, timeout);
    let url = format!("http://localhost{path}");
    let mut response = match method {
        "GET" | "HEAD" | "DELETE" => {
            let mut req = match method {
                "GET" => agent.get(&url),
                "HEAD" => agent.head(&url),
                _ => agent.delete(&url),
            };
            if !has_content_type && body.is_some() {
                req = req.header("Content-Type", "application/json");
            }
            for &(name, value) in headers {
                req = req.header(name, value);
            }
            req.call().map_err(ureq_to_io_error)?
        }
        "POST" | "PUT" | "PATCH" => {
            let mut req = match method {
                "POST" => agent.post(&url),
                "PUT" => agent.put(&url),
                _ => agent.patch(&url),
            };
            if !has_content_type {
                req = req.header("Content-Type", "application/json");
            }
            for &(name, value) in headers {
                req = req.header(name, value);
            }
            match body {
                Some(bytes) => req.send(bytes),
                None => req.send_empty(),
            }
            .map_err(ureq_to_io_error)?
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsupported HTTP method",
            ));
        }
    };
    let status = response.status().as_u16();
    if status != 204
        && status != 304
        && !response.headers().contains_key("content-length")
        && !response.headers().contains_key("transfer-encoding")
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "response lacks Content-Length or Transfer-Encoding framing",
        ));
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_RESPONSE_BYTES as u64)
        .read_to_vec()
        .map_err(ureq_to_io_error)?;
    Ok(PipeResponse { status, body })
}

/// Read the journal's runtime metadata over its verified named pipe, preserving
/// the underlying [`io::ErrorKind`] (`NotFound`, `PermissionDenied`, `TimedOut`).
pub fn read_runtime(pipe: &Path, timeout: Duration) -> io::Result<RuntimeRecord> {
    let agent = socket_agent(pipe, timeout);
    let url = format!("http://localhost{RUNTIME_ROUTE}");
    let mut response = agent
        .get(&url)
        .header("User-Agent", "solstone-internal")
        .call()
        .map_err(ureq_to_io_error)?;
    if response.status() != 200 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("runtime endpoint returned {}", response.status()),
        ));
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(RUNTIME_BODY_LIMIT)
        .read_to_vec()
        .map_err(ureq_to_io_error)?;
    serde_json::from_slice(&bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Verify the responding journal matches `journal` (canonicalized for `\\?\`
/// verbatim prefix parity) and optional `generation`.
pub fn ping(pipe: Option<&Path>, port: u16, journal: &Path, generation: Option<&str>) -> bool {
    let timeout = Duration::from_millis(250);
    let record = match pipe {
        Some(path) => match read_runtime(path, timeout) {
            Ok(record) => record,
            Err(_) => return false,
        },
        None => {
            let agent = ureq::Agent::new_with_config(
                ureq::Agent::config_builder()
                    .http_status_as_error(false)
                    .proxy(None)
                    .max_redirects(0)
                    .timeout_global(Some(timeout))
                    .build(),
            );
            let url = format!("http://127.0.0.1:{port}{RUNTIME_ROUTE}");
            let Ok(mut response) = agent
                .get(&url)
                .header("User-Agent", "solstone-internal")
                .call()
            else {
                return false;
            };
            if response.status() != 200 {
                return false;
            }
            let Ok(bytes) = response
                .body_mut()
                .with_config()
                .limit(RUNTIME_BODY_LIMIT)
                .read_to_vec()
            else {
                return false;
            };
            let Ok(record) = serde_json::from_slice::<RuntimeRecord>(&bytes) else {
                return false;
            };
            record
        }
    };
    canonical_root(&record.journal_root) == canonical_root(journal)
        && generation.is_none_or(|expected| expected == record.generation)
}

/// Supervised checks verify the journal's own root over its named pipe first,
/// falling back to `health/convey.port` only when the pipe is absent or declined.
pub fn journal_is_up(journal: &Path) -> bool {
    let root = canonical_root(journal);
    if let Ok(Some(pipe)) = socket_for_journal(&root)
        && ping(Some(&pipe), 0, &root, None)
    {
        return true;
    }
    let port = fs::read_to_string(root.join("health/convey.port"))
        .ok()
        .and_then(|s| s.trim().parse().ok());
    port.is_some_and(|port| ping(None, port, &root, None))
}

/// Resolve the endpoint published for `journal`, never pointing a child at a
/// different journal's pipe. On a transient probe timeout, keep `SOCKET_ENV`
/// populated so the child re-checks `INTERNAL_ROOT_ENV` at request time instead
/// of being permanently pinned off the pipe.
pub fn internal_environment(journal: &Path) -> BTreeMap<OsString, OsString> {
    let root = canonical_root(journal);
    let recorded_port = fs::read_to_string(root.join("health/convey.port"))
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());

    let selected_pipe =
        socket_for_journal(&root).ok().flatten().filter(|path| {
            match read_runtime(path, Duration::from_millis(500)) {
                Ok(record) => canonical_root(&record.journal_root) == root,
                Err(error) => error.kind() == io::ErrorKind::TimedOut,
            }
        });

    let mut environment = BTreeMap::new();
    environment.insert(INTERNAL_ROOT_ENV.into(), root.into_os_string());
    if let Some(ref port) = recorded_port {
        environment.insert(INTERNAL_PORT_ENV.into(), port.into());
    }
    if let Some(pipe) = selected_pipe {
        environment.insert(SOCKET_ENV.into(), pipe.into_os_string());
    } else {
        environment.insert(SOCKET_ENV.into(), OsString::new());
        if let Some(port) = recorded_port {
            environment.insert("SOLSTONE_CONVEY_PORT".into(), port.into());
        }
    }
    environment
}

/// Synchronous named-pipe server helper for workspace integration tests in
/// crates without a `tokio` dev-dependency or `unsafe` allowance.
#[doc(hidden)]
pub struct BlockingPipeServer {
    name_wide: Vec<u16>,
    next: OwnedHandle,
}

impl BlockingPipeServer {
    pub fn bind(path: &Path) -> io::Result<Self> {
        let name_wide = wide_pipe_path(path)?;
        let next = create_blocking_instance(&name_wide, true)?;
        Ok(Self { name_wide, next })
    }

    pub fn accept(&mut self) -> io::Result<fs::File> {
        // SAFETY: self.next is a live synchronous server pipe handle.
        let connected = unsafe { ConnectNamedPipe(self.next.as_raw_handle(), null_mut()) };
        let connect_result = if connected != 0 {
            Ok(())
        } else {
            // SAFETY: reads error from ConnectNamedPipe just above.
            let code = unsafe { GetLastError() };
            if code == ERROR_PIPE_CONNECTED {
                Ok(())
            } else {
                Err(io::Error::from_raw_os_error(code as i32))
            }
        };
        let fresh = create_blocking_instance(&self.name_wide, false)?;
        let instance = std::mem::replace(&mut self.next, fresh);
        connect_result.map(|()| fs::File::from(instance))
    }

    pub fn flush_file(file: &fs::File) {
        // SAFETY: file wraps a live named-pipe server handle.
        unsafe {
            let _ = FlushFileBuffers(file.as_raw_handle());
        }
    }
}

fn create_blocking_instance(name_wide: &[u16], first: bool) -> io::Result<OwnedHandle> {
    let descriptor = Descriptor::new(&owner_only_descriptor(&owner_sid()?))?;
    let mut attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: 0,
    };
    let open_mode = if first {
        PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE
    } else {
        PIPE_ACCESS_DUPLEX
    };
    // SAFETY: name_wide is NUL-terminated and attributes/descriptor outlive the call.
    let raw = unsafe {
        CreateNamedPipeW(
            name_wide.as_ptr(),
            open_mode,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_UNLIMITED_INSTANCES,
            PIPE_IO_BUFFER_BYTES,
            PIPE_IO_BUFFER_BYTES,
            0,
            &raw mut attributes,
        )
    };
    if raw == INVALID_HANDLE_VALUE || raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: CreateNamedPipeW returned a fresh owned handle.
    Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
}

/// Whether this account holds the far end of an accepted loopback connection.
/// Blocking, about 10 ms with thousands of connections open: call it off the
/// async runtime. Anything short of a positive answer is no.
pub fn connection_is_owner(server: SocketAddr, client: SocketAddr) -> bool {
    let Ok(owner) = owner_sid_bytes() else {
        return false;
    };
    let Ok(pids) = client_pids(server, client) else {
        return false;
    };
    !pids.is_empty() && pids.into_iter().all(|pid| process_is_owner(pid, owner))
}

fn process_is_owner(pid: u32, owner: &[u8]) -> bool {
    if pid == std::process::id() {
        return true;
    }
    verify_pid_owner(pid, owner)
}

fn client_pids(server: SocketAddr, client: SocketAddr) -> io::Result<Vec<u32>> {
    let family = if server.is_ipv4() { AF_INET } else { AF_INET6 };
    Ok(rows(family)?
        .into_iter()
        // The client's row reads from its side: its address is local, ours is remote.
        .filter(|row| row.local == client && row.remote == server && row.pid != 0)
        .map(|row| row.pid)
        .collect())
}

struct TcpRow {
    local: SocketAddr,
    remote: SocketAddr,
    pid: u32,
}

fn port(raw: u32) -> u16 {
    u16::from_be(raw as u16)
}

fn rows(family: u16) -> io::Result<Vec<TcpRow>> {
    let table = tcp_table(family)?;
    let mut rows = Vec::new();
    if family == AF_INET {
        // SAFETY: tcp_table returned a buffer the API filled, aligned for this table.
        let header = unsafe { &*table.as_ptr().cast::<MIB_TCPTABLE_OWNER_PID>() };
        // SAFETY: the API wrote dwNumEntries rows after the count, inside the buffer.
        let entries = unsafe {
            std::slice::from_raw_parts::<MIB_TCPROW_OWNER_PID>(
                header.table.as_ptr(),
                header.dwNumEntries as usize,
            )
        };
        for row in entries {
            let address = |raw: u32| IpAddr::V4(Ipv4Addr::from(u32::from_be(raw)));
            rows.push(TcpRow {
                local: SocketAddr::new(address(row.dwLocalAddr), port(row.dwLocalPort)),
                remote: SocketAddr::new(address(row.dwRemoteAddr), port(row.dwRemotePort)),
                pid: row.dwOwningPid,
            });
        }
    } else {
        // SAFETY: as above, for the IPv6 table this family requested.
        let header = unsafe { &*table.as_ptr().cast::<MIB_TCP6TABLE_OWNER_PID>() };
        // SAFETY: as above.
        let entries = unsafe {
            std::slice::from_raw_parts::<MIB_TCP6ROW_OWNER_PID>(
                header.table.as_ptr(),
                header.dwNumEntries as usize,
            )
        };
        for row in entries {
            let address = |raw: [u8; 16]| IpAddr::V6(Ipv6Addr::from(raw));
            rows.push(TcpRow {
                local: SocketAddr::new(address(row.ucLocalAddr), port(row.dwLocalPort)),
                remote: SocketAddr::new(address(row.ucRemoteAddr), port(row.dwRemotePort)),
                pid: row.dwOwningPid,
            });
        }
    }
    Ok(rows)
}

fn tcp_table(family: u16) -> io::Result<Vec<u32>> {
    let mut size = 0_u32;
    // The table can grow between the sizing call and the read, so try a few times.
    for _ in 0..8 {
        let mut buffer = vec![0_u32; (size as usize).div_ceil(size_of::<u32>()).max(1)];
        // SAFETY: buffer holds at least `size` bytes, or size is 0 for the sizing call.
        let result = unsafe {
            GetExtendedTcpTable(
                buffer.as_mut_ptr().cast(),
                &mut size,
                0,
                u32::from(family),
                TCP_TABLE_OWNER_PID_ALL,
                0,
            )
        };
        if result == NO_ERROR {
            return Ok(buffer);
        }
        if result != ERROR_INSUFFICIENT_BUFFER {
            return Err(io::Error::from_raw_os_error(result as i32));
        }
    }
    Err(io::Error::other("the TCP table kept growing"))
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use windows_sys::Win32::Security::{
        RevertToSelf, SecurityIdentification, TokenImpersonationLevel,
    };
    use windows_sys::Win32::System::Pipes::ImpersonateNamedPipeClient;
    use windows_sys::Win32::System::Threading::{GetCurrentThread, OpenThreadToken};

    use super::*;

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn unique_pipe(tag: &str) -> PathBuf {
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        PathBuf::from(format!(
            r"\\.\pipe\solstone-journal-{tag}-{}-{n}",
            std::process::id()
        ))
    }

    fn read_client_impersonation_level(handle: *mut core::ffi::c_void) -> i32 {
        assert_ne!(unsafe { ImpersonateNamedPipeClient(handle) }, 0);
        let mut token = null_mut();
        let opened = unsafe { OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, 1, &mut token) };
        let mut level = -1_i32;
        let mut returned = 0_u32;
        if opened != 0 && !token.is_null() {
            let token = unsafe { OwnedHandle::from_raw_handle(token) };
            let _ = unsafe {
                GetTokenInformation(
                    token.as_raw_handle(),
                    TokenImpersonationLevel,
                    (&raw mut level).cast(),
                    size_of::<i32>() as u32,
                    &mut returned,
                )
            };
        }
        assert_ne!(unsafe { RevertToSelf() }, 0);
        assert_ne!(opened, 0);
        level
    }

    #[test]
    fn a_claim_this_account_holds_is_not_another_accounts() {
        assert!(claim_journal_on_this_computer());
        assert!(!other_account_journal_running());
        assert!(claim_journal_on_this_computer());
    }

    #[test]
    fn verify_pid_owner_executes_real_token_check_without_self_shortcut() {
        let owner = owner_sid_bytes().unwrap();
        assert!(verify_pid_owner(std::process::id(), owner));
        let mut wrong = owner.to_vec();
        wrong[0] ^= 0xff;
        assert!(!verify_pid_owner(std::process::id(), &wrong));
        assert!(!verify_pid_owner(0, owner));
        assert!(!verify_pid_owner(4, owner));
        assert!(!verify_pid_owner(u32::MAX - 1, owner));
    }

    #[test]
    fn invalid_pipe_paths_fail_closed() {
        assert_eq!(
            wide_pipe_path(Path::new("")).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            wide_pipe_path(Path::new("\\\\.\\pipe\\bad\0name"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn timeout_option_rejects_expired_zero_and_preserves_not_happening() {
        let zero = NextTimeout {
            after: TransportDuration::Exact(Duration::ZERO),
            reason: ureq::Timeout::Global,
        };
        assert!(matches!(
            timeout_option(zero),
            Err(Error::Timeout(ureq::Timeout::Global))
        ));
        let infinite = NextTimeout {
            after: TransportDuration::NotHappening,
            reason: ureq::Timeout::RecvBody,
        };
        assert_eq!(timeout_option(infinite).unwrap(), None);
        let nonzero = NextTimeout {
            after: TransportDuration::Exact(Duration::from_millis(50)),
            reason: ureq::Timeout::RecvResponse,
        };
        assert_eq!(
            timeout_option(nonzero).unwrap(),
            Some(Duration::from_millis(50))
        );
    }

    #[tokio::test]
    async fn the_pipe_serves_its_owner_with_identification_sqos_and_refuses_mismatch() {
        let name = unique_pipe("owner-sqos");
        assert!(!pipe_exists(&name));
        let mut listener = PipeListener::bind(&name).unwrap();
        assert!(pipe_exists(&name));
        assert!(PipeListener::bind(&name).is_err());

        let observed_mismatch_bytes = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&observed_mismatch_bytes);
        let server = tokio::spawn(async move {
            // 1. Valid client request
            let mut stream = listener.accept().await.unwrap();
            let mut chunk = [0_u8; 4096];
            let n = stream.read(&mut chunk).await.unwrap();
            assert!(n > 0);
            // ImpersonateNamedPipeClient requires reading at least one byte first.
            assert_eq!(
                read_client_impersonation_level(stream.as_raw_handle()),
                SecurityIdentification
            );
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
                .await
                .unwrap();
            drop(stream);

            // 2. Wrong-SID client must close with 0 bytes written
            let mut stream = listener.accept().await.unwrap();
            let n = stream.read(&mut chunk).await.unwrap_or(0);
            seen.store(n, Ordering::SeqCst);
        });

        let client_name = name.clone();
        let response = tokio::task::spawn_blocking(move || {
            pipe_request(&client_name, "GET", "/", None, Duration::from_secs(5))
        })
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            (response.status, response.body.as_slice()),
            (200, &b"ok"[..])
        );

        let mismatch_name = name.clone();
        let err = tokio::task::spawn_blocking(move || {
            let mut wrong = owner_sid_bytes().unwrap().to_vec();
            wrong[0] ^= 0xff;
            open_verified_pipe_expected(&mismatch_name, Duration::from_secs(2), &wrong)
        })
        .await
        .unwrap()
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);

        server.await.unwrap();
        assert_eq!(observed_mismatch_bytes.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn pipe_request_with_headers_forwards_extra_headers_rejects_crlf_and_unframed() {
        let name = unique_pipe("headers");
        let invalid = pipe_request_with_headers(
            &name,
            "POST",
            "/_solstone/browser-link",
            &[("X-Solstone-Locale", "en-XA\r\nX-Injected: 1")],
            Some(br#"{"path":"/"}"#),
            Duration::from_secs(1),
        );
        assert_eq!(invalid.unwrap_err().kind(), io::ErrorKind::InvalidInput);

        let mut listener = PipeListener::bind(&name).unwrap();
        let server = tokio::spawn(async move {
            let mut stream = listener.accept().await.unwrap();
            let mut chunk = [0_u8; 4096];
            let read = stream.read(&mut chunk).await.unwrap();
            let raw = String::from_utf8_lossy(&chunk[..read]).into_owned();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
                .await
                .unwrap();
            drop(stream);

            // Second response lacks Content-Length and Transfer-Encoding -> refused
            let mut stream = listener.accept().await.unwrap();
            let _ = stream.read(&mut chunk).await.unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nunframed")
                .await
                .unwrap();
            raw
        });
        let client_name = name.clone();
        let response = tokio::task::spawn_blocking(move || {
            pipe_request_with_headers(
                &client_name,
                "POST",
                "/_solstone/browser-link",
                &[("X-Solstone-Locale", "en-XA")],
                Some(br#"{"path":"/"}"#),
                Duration::from_secs(5),
            )
        })
        .await
        .unwrap()
        .unwrap();
        assert_eq!(response.status, 200);

        let unframed_name = name.clone();
        let unframed_err = tokio::task::spawn_blocking(move || {
            pipe_request(&unframed_name, "GET", "/", None, Duration::from_secs(5))
        })
        .await
        .unwrap()
        .unwrap_err();
        assert_eq!(unframed_err.kind(), io::ErrorKind::InvalidData);

        let captured = server.await.unwrap();
        assert!(
            captured
                .to_ascii_lowercase()
                .contains("x-solstone-locale: en-xa\r\n"),
            "missing locale header in {captured:?}"
        );
    }

    #[test]
    fn connector_handles_large_chunked_sse_truncation_busy_and_timeouts() {
        let name = unique_pipe("streaming");
        let mut server = BlockingPipeServer::bind(&name).unwrap();
        let large_len: usize = 17 * 1024 * 1024;
        let server_thread = std::thread::spawn(move || {
            let read_req = |conn: &mut fs::File| {
                let mut req = Vec::new();
                let mut buf = [0_u8; 4096];
                while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                    let n = conn.read(&mut buf).unwrap();
                    if n == 0 {
                        break;
                    }
                    req.extend_from_slice(&buf[..n]);
                }
                req
            };

            // 1. 17 MiB deterministic response (> 16 MiB)
            let mut c = server.accept().unwrap();
            let _ = read_req(&mut c);
            write!(
                c,
                "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {large_len}\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            let block: Vec<u8> = (0..65536).map(|i| (i % 251) as u8).collect();
            let mut remaining = large_len;
            while remaining > 0 {
                let take = remaining.min(block.len());
                c.write_all(&block[..take]).unwrap();
                remaining -= take;
            }
            BlockingPipeServer::flush_file(&c);
            drop(c);

            // 2. Chunked streaming response with non-JSON Content-Type
            let mut c = server.accept().unwrap();
            let req = read_req(&mut c);
            assert!(
                String::from_utf8_lossy(&req)
                    .to_ascii_lowercase()
                    .contains("multipart/form-data")
            );
            c.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n",
            )
            .unwrap();
            BlockingPipeServer::flush_file(&c);
            drop(c);

            // 3. Abruptly truncated chunked body (missing 0\r\n\r\n)
            let mut c = server.accept().unwrap();
            let _ = read_req(&mut c);
            c.write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n")
                .unwrap();
            BlockingPipeServer::flush_file(&c);
            drop(c);

            // 4. Truncated Content-Length body
            let mut c = server.accept().unwrap();
            let _ = read_req(&mut c);
            c.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nshort",
            )
            .unwrap();
            BlockingPipeServer::flush_file(&c);
            drop(c);

            // 5. Incremental SSE stream (two delayed events before EOF)
            let mut c = server.accept().unwrap();
            let _ = read_req(&mut c);
            c.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\ndata: one\n\n")
                .unwrap();
            BlockingPipeServer::flush_file(&c);
            std::thread::sleep(Duration::from_millis(80));
            c.write_all(b"data: two\n\n").unwrap();
            BlockingPipeServer::flush_file(&c);
            drop(c);

            // 6. Stalled server triggers overlapped CancelIoEx read timeout
            let mut c = server.accept().unwrap();
            let _ = read_req(&mut c);
            std::thread::sleep(Duration::from_millis(300));
            drop(c);
        });

        // Plain OS thread: 17 MiB body
        let stream_agent = ureq::Agent::with_parts(
            ureq::Agent::config_builder()
                .http_status_as_error(false)
                .proxy(None)
                .timeout_connect(Some(Duration::from_secs(2)))
                .timeout_recv_response(None)
                .timeout_recv_body(None)
                .timeout_global(None)
                .build(),
            NamedPipeConnector(name.clone()),
            ureq::unversioned::resolver::DefaultResolver::default(),
        );
        let mut resp = stream_agent.get("http://localhost/big").call().unwrap();
        assert_eq!(resp.status(), 200);
        let mut got = Vec::new();
        resp.body_mut().as_reader().read_to_end(&mut got).unwrap();
        assert_eq!(got.len(), large_len);
        assert!(
            got.chunks(65536)
                .all(|chunk| { chunk.iter().enumerate().all(|(i, &b)| b == (i % 251) as u8) })
        );

        // Multipart request -> chunked text/html response
        let mut resp = stream_agent
            .post("http://localhost/upload")
            .header("Content-Type", "multipart/form-data; boundary=abc")
            .send(b"--abc--\r\n".as_slice())
            .unwrap();
        assert_eq!(resp.body_mut().read_to_string().unwrap(), "hello world");

        // Truncated chunked -> error
        let mut resp = stream_agent
            .get("http://localhost/bad-chunk")
            .call()
            .unwrap();
        assert!(resp.body_mut().read_to_string().is_err());

        // Truncated Content-Length -> error
        let mut resp = stream_agent.get("http://localhost/bad-cl").call().unwrap();
        assert!(resp.body_mut().read_to_string().is_err());

        // Incremental SSE with read: None, total: None
        let mut resp = stream_agent.get("http://localhost/sse").call().unwrap();
        let mut reader = resp.body_mut().as_reader();
        let mut first = [0_u8; 64];
        let n1 = reader.read(&mut first).unwrap();
        assert!(
            std::str::from_utf8(&first[..n1])
                .unwrap()
                .contains("data: one")
        );
        let mut rest = String::new();
        reader.read_to_string(&mut rest).unwrap();
        assert!(rest.contains("data: two"));

        // Timeout fires cleanly inside a single-threaded Tokio runtime context too
        let fast_agent = socket_agent(&name, Duration::from_millis(80));
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let timed_out = rt.block_on(async move {
            tokio::task::spawn_blocking(move || fast_agent.get("http://localhost/slow").call())
                .await
                .unwrap()
        });
        assert!(matches!(timed_out, Err(ureq::Error::Timeout(_))));

        server_thread.join().unwrap();

        // Absent pipe -> immediate NotFound
        let missing = unique_pipe("missing");
        assert!(!pipe_exists(&missing));
        let err = open_verified_pipe(&missing, Duration::from_secs(2)).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);

        // Single-instance busy pipe -> pipe_exists == true without consuming slot,
        // and second client hits bounded TimedOut.
        let busy_path = unique_pipe("busy");
        let busy_wide = wide_pipe_path(&busy_path).unwrap();
        let single_server = {
            let descriptor =
                Descriptor::new(&owner_only_descriptor(&owner_sid().unwrap())).unwrap();
            let mut attrs = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor.0,
                bInheritHandle: 0,
            };
            let raw = unsafe {
                CreateNamedPipeW(
                    busy_wide.as_ptr(),
                    PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                    1,
                    4096,
                    4096,
                    0,
                    &raw mut attrs,
                )
            };
            assert_ne!(raw, INVALID_HANDLE_VALUE);
            unsafe { OwnedHandle::from_raw_handle(raw) }
        };
        assert!(pipe_exists(&busy_path));
        let _holder = open_verified_pipe(&busy_path, Duration::from_secs(1)).unwrap();
        assert!(pipe_exists(&busy_path));
        let busy_start = Instant::now();
        let busy_err = open_verified_pipe(&busy_path, Duration::from_millis(80)).unwrap_err();
        assert_eq!(busy_err.kind(), io::ErrorKind::TimedOut);
        assert!(busy_start.elapsed() < Duration::from_secs(2));
        drop(_holder);
        drop(single_server);
    }

    #[test]
    fn pipe_transport_partial_write_and_expired_deadline_behave_cleanly() {
        let name = unique_pipe("write-loop");
        let mut server = BlockingPipeServer::bind(&name).unwrap();
        let payload_len = 256 * 1024;
        let expected: Vec<u8> = (0..payload_len).map(|i| (i % 199) as u8).collect();
        let server_thread = std::thread::spawn(move || {
            let mut c = server.accept().unwrap();
            let mut received = vec![0_u8; payload_len];
            c.read_exact(&mut received).unwrap();
            // Hold open without reading any further bytes so write timeout triggers.
            std::thread::sleep(Duration::from_millis(250));
            received
        });
        let handle = open_verified_pipe(&name, Duration::from_secs(2)).unwrap();
        let mut transport = PipeTransport::from_handle(handle, 4096, payload_len).unwrap();
        // Expired deadline returns immediate Timeout without calling GetOverlappedResultEx.
        let expired = NextTimeout {
            after: TransportDuration::Exact(Duration::ZERO),
            reason: ureq::Timeout::Global,
        };
        assert!(matches!(
            transport.await_input(expired),
            Err(Error::Timeout(_))
        ));
        transport.buffers.output()[..payload_len].copy_from_slice(&expected);
        let ok_timeout = NextTimeout {
            after: TransportDuration::Exact(Duration::from_secs(2)),
            reason: ureq::Timeout::SendBody,
        };
        transport.transmit_output(payload_len, ok_timeout).unwrap();
        assert!(matches!(
            transport.transmit_output(1, expired),
            Err(Error::Timeout(_))
        ));
        let received = server_thread.join().unwrap();
        assert_eq!(received, expected);
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod network_tests {
    use super::*;

    #[test]
    fn a_loopback_client_in_this_account_is_recognized_on_both_families() {
        for bind in ["127.0.0.1:0", "[::1]:0"] {
            let listener = std::net::TcpListener::bind(bind).unwrap();
            let server_address = listener.local_addr().unwrap();
            let client = std::net::TcpStream::connect(server_address).unwrap();
            let (accepted, peer) = listener.accept().unwrap();
            assert!(connection_is_owner(server_address, peer));
            // A tuple nobody holds is no.
            let stranger = SocketAddr::new(peer.ip(), peer.port().wrapping_add(1));
            assert!(!connection_is_owner(server_address, stranger));
            drop((client, accepted));
        }
    }
}
