// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Account identity from Windows access tokens and security descriptors.
#![cfg(windows)]

use std::io;
use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::ptr::null_mut;
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, LocalFree};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{
    GetLengthSid, GetTokenInformation, PSID, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Format the supplied principal as a canonical Windows SID.
///
/// # Safety
/// `sid` must point to a complete, valid Windows SID that remains live during this call.
///
/// # Errors
/// Returns the Windows conversion error or an invalid string error.
pub unsafe fn sid_text(sid: PSID) -> io::Result<String> {
    let mut text = null_mut();
    // SAFETY: the caller supplies a valid SID, and text is writable.
    if unsafe { ConvertSidToStringSidW(sid, &mut text) } == 0 {
        return Err(io::Error::last_os_error());
    }
    if text.is_null() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "null SID string",
        ));
    }
    // SAFETY: Windows allocated a NUL-terminated string; the longest textual
    // SID has 15 subauthorities. Stop at the terminator before taking a slice.
    let result = unsafe {
        (0..184)
            .find(|&i| *text.add(i) == 0)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "unterminated SID"))
            .and_then(|n| {
                String::from_utf16(std::slice::from_raw_parts(text, n))
                    .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "SID is not UTF-16"))
            })
    };
    // SAFETY: the conversion returned a LocalAlloc buffer. Release it after the copy.
    unsafe { LocalFree(text.cast()) };
    result
}

/// Read the account SID of this particular process.
///
/// # Errors
/// Returns the Windows error when its token cannot be opened or queried.
pub fn process_sid(process: BorrowedHandle<'_>) -> io::Result<Vec<u8>> {
    read_process_sid(process.as_raw_handle())
}

fn read_process_sid(process: RawHandle) -> io::Result<Vec<u8>> {
    let mut token = null_mut();
    // SAFETY: process is a live process handle or the current process pseudo-handle.
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: OpenProcessToken returned an owned token.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut required = 0;
    // SAFETY: documented sizing call.
    let sized = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            null_mut(),
            0,
            &mut required,
        )
    };
    if sized != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "empty token information",
        ));
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32) {
        return Err(error);
    }
    if (required as usize) < size_of::<TOKEN_USER>() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "short token information",
        ));
    }
    let mut buffer = vec![0_usize; (required as usize).div_ceil(size_of::<usize>())];
    // SAFETY: the buffer has the required size and alignment.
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
    // SAFETY: Windows initialized TOKEN_USER and its SID in this live buffer.
    let sid = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    if sid.is_null() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "null token SID"));
    }
    // SAFETY: GetLengthSid gives the size of the valid Windows SID.
    Ok(
        unsafe { std::slice::from_raw_parts(sid.cast::<u8>(), GetLengthSid(sid) as usize) }
            .to_vec(),
    )
}

fn cached<T>(cell: &OnceLock<T>, read: impl FnOnce() -> io::Result<T>) -> io::Result<&T> {
    if let Some(value) = cell.get() {
        return Ok(value);
    }
    let value = read()?;
    Ok(cell.get_or_init(|| value))
}

/// The current process account in binary form.
///
/// # Errors
/// Returns the account lookup error. A later call retries.
pub fn owner_sid_bytes() -> io::Result<&'static [u8]> {
    static OWNER: OnceLock<Vec<u8>> = OnceLock::new();
    // SAFETY: GetCurrentProcess returns this process's pseudo-handle.
    cached(&OWNER, || read_process_sid(unsafe { GetCurrentProcess() })).map(Vec::as_slice)
}

/// The current process account as text.
///
/// # Errors
/// Returns the lookup or conversion error. A later call retries.
pub fn owner_sid() -> io::Result<&'static str> {
    static TEXT: OnceLock<String> = OnceLock::new();
    cached(&TEXT, || {
        let sid = owner_sid_bytes()?;
        // SAFETY: the cache owns the complete SID returned by Windows.
        unsafe { sid_text(sid.as_ptr().cast_mut().cast()) }
    })
    .map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_lookup_can_recover() {
        let cache = OnceLock::new();
        assert_eq!(
            cached(&cache, || Err(io::Error::from_raw_os_error(5)))
                .unwrap_err()
                .raw_os_error(),
            Some(5)
        );
        assert_eq!(cached(&cache, || Ok(42)).unwrap(), &42);
        assert_eq!(cached(&cache, || panic!("already cached")).unwrap(), &42);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn individual_principals_keep_their_identity() {
        use windows_sys::Win32::Security::{
            CreateWellKnownSid, SECURITY_MAX_SID_SIZE, WinLocalSystemSid, WinWorldSid,
        };
        let account = std::process::Command::new("whoami.exe")
            .args(["/user", "/fo", "csv", "/nh"])
            .output()
            .unwrap();
        assert!(account.status.success());
        // SID text is ASCII even when the account name uses the active code page.
        let account = String::from_utf8_lossy(&account.stdout);
        let (_, sid) = account.trim().rsplit_once(',').unwrap();
        assert_eq!(owner_sid().unwrap(), sid.trim_matches('"'));
        for (kind, expected) in [
            (WinWorldSid, "S-1-1-0"),
            (WinLocalSystemSid, "S-1-5-18"),
            (WinWorldSid, "S-1-1-0"),
        ] {
            let mut storage = [0_u32; (SECURITY_MAX_SID_SIZE as usize).div_ceil(4)];
            let sid = storage.as_mut_ptr().cast();
            let mut size = std::mem::size_of_val(&storage) as u32;
            // SAFETY: this buffer can hold any SID. Neither principal takes a domain.
            assert_ne!(
                unsafe { CreateWellKnownSid(kind, null_mut(), sid, &mut size) },
                0
            );
            // SAFETY: Windows just initialized the SID in storage.
            assert_eq!(unsafe { sid_text(sid) }.unwrap(), expected);
        }
    }
}
