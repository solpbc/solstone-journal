// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Windows: a per-user RSA key held by the TPM through the Microsoft Platform
//! Crypto Provider, then current-user DPAPI.
//!
//! The TPM key is named from the label, created on first wrap, never
//! exportable and never given a PIN or UI policy. The data key is encrypted
//! to it (OAEP with SHA-256 where the TPM decrypts that, else PKCS #1 v1.5);
//! the first byte of the blob records which. DPAPI is the signed-in user's own
//! store, with the label as entropy. Every call is silent: a store that would
//! need to ask the owner anything fails instead.
//!
//! Failures that can pass (TPM busy or in lockout, its service starting,
//! a store that wants UI) are `Unavailable`; everything else, once the store
//! has answered, is `Refused`. A wrong `Refused` costs one new sign-in; a
//! wrong `Unavailable` would leave sign-ins unreadable with nothing to replace
//! them, so only failures known to pass are `Unavailable`.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::fmt;
use std::ptr;

use windows_sys::Win32::Foundation::{
    E_OUTOFMEMORY, LocalFree, NTE_DEVICE_NOT_READY, NTE_EXISTS, NTE_NO_MEMORY, NTE_SILENT_CONTEXT,
    TBS_E_TPM_NOT_FOUND, TPM_E_PCP_DEVICE_NOT_READY,
};
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_OAEP_PADDING_INFO, BCRYPT_RSA_ALGORITHM, BCRYPT_SHA256_ALGORITHM, CRYPT_INTEGER_BLOB,
    CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData, MS_PLATFORM_CRYPTO_PROVIDER,
    NCRYPT_ALLOW_DECRYPT_FLAG, NCRYPT_KEY_USAGE_PROPERTY, NCRYPT_LENGTH_PROPERTY,
    NCRYPT_PAD_OAEP_FLAG, NCRYPT_PAD_PKCS1_FLAG, NCRYPT_SILENT_FLAG, NCryptCreatePersistedKey,
    NCryptDecrypt, NCryptDeleteKey, NCryptEncrypt, NCryptFinalizeKey, NCryptFreeObject,
    NCryptOpenKey, NCryptOpenStorageProvider, NCryptSetProperty,
};
use windows_sys::core::{HRESULT, PCWSTR};

use crate::guard::{GuardError, KeyGuard, Tier, key_from_slice};

pub(super) const TPM_MECHANISM: &str = "windows-tpm";
pub(super) const DPAPI_MECHANISM: &str = "windows-dpapi";

pub(super) fn candidates() -> Vec<Box<dyn KeyGuard>> {
    vec![Box::new(TpmKey), Box::new(Dpapi)]
}

pub(super) fn by_name(name: &str) -> Option<Box<dyn KeyGuard>> {
    match name {
        TPM_MECHANISM => Some(Box::new(TpmKey)),
        DPAPI_MECHANISM => Some(Box::new(Dpapi)),
        _ => None,
    }
}

/// A failed Windows call: which one, and its status.
#[derive(Debug, Clone, Copy)]
struct Fail {
    step: &'static str,
    code: u32,
}

impl Fail {
    /// Known to pass on its own: the TPM is busy, rate-limited or in lockout,
    /// its service is starting, memory is short, or the store wants UI.
    fn passes(self) -> bool {
        const TPM_WARNINGS: std::ops::RangeInclusive<u32> = 0x8028_0800..=0x8028_09FF;
        const TBS_FACILITY: std::ops::RangeInclusive<u32> = 0x8028_4000..=0x8028_40FF;
        let code = self.code;
        TPM_WARNINGS.contains(&code)
            || (TBS_FACILITY.contains(&code) && code != hr(TBS_E_TPM_NOT_FOUND))
            || [
                hr(TPM_E_PCP_DEVICE_NOT_READY),
                hr(NTE_DEVICE_NOT_READY),
                hr(NTE_SILENT_CONTEXT),
                hr(NTE_NO_MEMORY),
                hr(E_OUTOFMEMORY),
                0x8007_00AA, // ERROR_BUSY
                0x8007_0015, // ERROR_NOT_READY
                0x8007_06BA, // RPC_S_SERVER_UNAVAILABLE
                0x8007_06BE, // RPC_S_CALL_FAILED
                0x8007_06BF, // RPC_S_CALL_FAILED_DNE
            ]
            .contains(&code)
    }

    fn into_guard(self) -> GuardError {
        if self.passes() {
            GuardError::Unavailable(self.to_string())
        } else {
            GuardError::Refused(self.to_string())
        }
    }
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} failed: 0x{:08X}", self.step, self.code)
    }
}

#[allow(clippy::cast_sign_loss)]
const fn hr(status: HRESULT) -> u32 {
    status as u32
}

fn check(step: &'static str, status: HRESULT) -> Result<(), Fail> {
    if status >= 0 {
        Ok(())
    } else {
        Err(Fail {
            step,
            code: hr(status),
        })
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Overwrite secret bytes before their memory is released.
fn wipe(bytes: &mut [u8]) {
    for byte in bytes.iter_mut() {
        // SAFETY: `byte` is a valid, exclusive reference into the slice.
        unsafe { ptr::write_volatile(byte, 0) };
    }
}

// ---------------------------------------------------------------- TPM

const KEY_BITS: u32 = 2048;
/// Room for the output of an RSA operation with a key up to 4096 bits.
const RSA_OUT: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Padding {
    OaepSha256,
    Pkcs1,
}

impl Padding {
    const ORDER: [Self; 2] = [Self::OaepSha256, Self::Pkcs1];

    fn tag(self) -> u8 {
        match self {
            Self::OaepSha256 => 1,
            Self::Pkcs1 => 2,
        }
    }

    fn from_tag(tag: u8) -> Option<Self> {
        Self::ORDER.into_iter().find(|padding| padding.tag() == tag)
    }
}

/// An open CNG provider or key handle, freed on drop.
struct Handle(usize);

impl Drop for Handle {
    fn drop(&mut self) {
        if self.0 != 0 {
            // SAFETY: a nonzero value was set by a successful NCrypt open or
            // create call and has not been freed (a deleted key's handle is
            // zeroed before drop).
            unsafe { NCryptFreeObject(self.0) };
        }
    }
}

fn open_provider() -> Result<Handle, Fail> {
    let mut provider = Handle(0);
    // SAFETY: the out-pointer is a live local; the name is a static,
    // NUL-terminated wide string. This call takes no flags.
    let status =
        unsafe { NCryptOpenStorageProvider(&mut provider.0, MS_PLATFORM_CRYPTO_PROVIDER, 0) };
    check("NCryptOpenStorageProvider", status)?;
    Ok(provider)
}

fn key_name(label: &str) -> Vec<u16> {
    wide(&format!("solstone-journal-{label}"))
}

fn open_key(provider: &Handle, name: &[u16]) -> Result<Handle, Fail> {
    let mut key = Handle(0);
    // SAFETY: `provider` is open, `name` is NUL-terminated and outlives the
    // call, the out-pointer is a live local. No machine flag: per-user key.
    let status =
        unsafe { NCryptOpenKey(provider.0, &mut key.0, name.as_ptr(), 0, NCRYPT_SILENT_FLAG) };
    check("NCryptOpenKey", status)?;
    Ok(key)
}

fn create_key(provider: &Handle, name: &[u16]) -> Result<Handle, Fail> {
    let mut key = Handle(0);
    // SAFETY: as in `open_key`; the algorithm id is a static wide string.
    // Nothing is persisted until `NCryptFinalizeKey` succeeds.
    let status = unsafe {
        NCryptCreatePersistedKey(
            provider.0,
            &mut key.0,
            BCRYPT_RSA_ALGORITHM,
            name.as_ptr(),
            0,
            0,
        )
    };
    check("NCryptCreatePersistedKey", status)?;
    set_u32(&key, NCRYPT_LENGTH_PROPERTY, KEY_BITS)?;
    set_u32(&key, NCRYPT_KEY_USAGE_PROPERTY, NCRYPT_ALLOW_DECRYPT_FLAG)?;
    // SAFETY: `key` is an open, not yet finalized key handle.
    check("NCryptFinalizeKey", unsafe {
        NCryptFinalizeKey(key.0, NCRYPT_SILENT_FLAG)
    })?;
    Ok(key)
}

fn set_u32(key: &Handle, property: PCWSTR, value: u32) -> Result<(), Fail> {
    let bytes = value.to_ne_bytes();
    // SAFETY: `key` is open, `property` is a static wide string, and the
    // input pointer and length describe `bytes`, which outlives the call.
    let status =
        unsafe { NCryptSetProperty(key.0, property, bytes.as_ptr(), 4, NCRYPT_SILENT_FLAG) };
    check("NCryptSetProperty", status)
}

fn open_or_create(provider: &Handle, name: &[u16]) -> Result<Handle, Fail> {
    match open_key(provider, name) {
        Ok(key) => Ok(key),
        Err(_) => match create_key(provider, name) {
            Ok(key) => Ok(key),
            // Another process made it first.
            Err(fail) if fail.code == hr(NTE_EXISTS) => open_key(provider, name),
            Err(fail) => Err(fail),
        },
    }
}

#[derive(Clone, Copy)]
enum Op {
    Encrypt,
    Decrypt,
}

fn rsa(op: Op, key: &Handle, padding: Padding, input: &[u8]) -> Result<Vec<u8>, Fail> {
    let oaep = BCRYPT_OAEP_PADDING_INFO {
        pszAlgId: BCRYPT_SHA256_ALGORITHM,
        pbLabel: ptr::null_mut(),
        cbLabel: 0,
    };
    let (info, pad_flag): (*const c_void, u32) = match padding {
        Padding::OaepSha256 => (ptr::from_ref(&oaep).cast(), NCRYPT_PAD_OAEP_FLAG),
        Padding::Pkcs1 => (ptr::null(), NCRYPT_PAD_PKCS1_FLAG),
    };
    let step = match op {
        Op::Encrypt => "NCryptEncrypt",
        Op::Decrypt => "NCryptDecrypt",
    };
    let Ok(in_len) = u32::try_from(input.len()) else {
        return Err(Fail {
            step,
            code: hr(windows_sys::Win32::Foundation::NTE_BAD_LEN),
        });
    };
    let mut out = vec![0u8; RSA_OUT];
    let mut written = 0u32;
    #[allow(clippy::cast_possible_truncation)]
    let cap = RSA_OUT as u32;
    let flags = pad_flag | NCRYPT_SILENT_FLAG;
    // SAFETY: `key` is open; input and output pointers with their lengths
    // describe live buffers; `info` is null or points at `oaep`, which
    // outlives the call; `written` is a live local.
    let status = unsafe {
        match op {
            Op::Encrypt => NCryptEncrypt(
                key.0,
                input.as_ptr(),
                in_len,
                info,
                out.as_mut_ptr(),
                cap,
                &mut written,
                flags,
            ),
            Op::Decrypt => NCryptDecrypt(
                key.0,
                input.as_ptr(),
                in_len,
                info,
                out.as_mut_ptr(),
                cap,
                &mut written,
                flags,
            ),
        }
    };
    if let Err(fail) = check(step, status) {
        wipe(&mut out);
        return Err(fail);
    }
    out.truncate(written as usize);
    Ok(out)
}

/// Encrypt `key` and decrypt it back, so a blob is only returned when this
/// TPM opens it with this padding.
fn seal_checked(handle: &Handle, padding: Padding, key: &[u8; 32]) -> Result<Vec<u8>, Fail> {
    let sealed = rsa(Op::Encrypt, handle, padding, key)?;
    let mut opened = rsa(Op::Decrypt, handle, padding, &sealed)?;
    let same = opened.as_slice() == key.as_slice();
    wipe(&mut opened);
    if !same {
        return Err(Fail {
            step: "TPM round trip",
            code: 0,
        });
    }
    let mut blob = Vec::with_capacity(1 + sealed.len());
    blob.push(padding.tag());
    blob.extend_from_slice(&sealed);
    Ok(blob)
}

/// The data key encrypted to a TPM-resident RSA key of the signed-in user.
pub(super) struct TpmKey;

impl KeyGuard for TpmKey {
    fn keeps_probe_key(&self) -> bool {
        // Making a TPM key takes seconds; the probe's key is kept and reused.
        true
    }

    fn mechanism(&self) -> &'static str {
        TPM_MECHANISM
    }

    fn tier(&self) -> Tier {
        Tier::Hardware
    }

    fn wrap(&self, label: &str, key: &[u8; 32]) -> Result<Vec<u8>, GuardError> {
        let provider = open_provider().map_err(Fail::into_guard)?;
        let handle = open_or_create(&provider, &key_name(label)).map_err(Fail::into_guard)?;
        let mut last = None;
        for padding in Padding::ORDER {
            match seal_checked(&handle, padding, key) {
                Ok(blob) => return Ok(blob),
                Err(fail) if fail.passes() => return Err(fail.into_guard()),
                Err(fail) => {
                    log::info!("TPM key {padding:?} not usable: {fail}");
                    last = Some(fail);
                }
            }
        }
        Err(last.map_or_else(
            || GuardError::Refused("no padding".into()),
            Fail::into_guard,
        ))
    }

    fn unwrap(&self, label: &str, blob: &[u8]) -> Result<[u8; 32], GuardError> {
        let Some((&tag, sealed)) = blob.split_first() else {
            return Err(GuardError::Refused("empty TPM blob".into()));
        };
        let Some(padding) = Padding::from_tag(tag) else {
            return Err(GuardError::Refused(format!(
                "unknown TPM blob format {tag}"
            )));
        };
        let provider = open_provider().map_err(Fail::into_guard)?;
        let handle = open_key(&provider, &key_name(label)).map_err(Fail::into_guard)?;
        let mut opened = rsa(Op::Decrypt, &handle, padding, sealed).map_err(Fail::into_guard)?;
        let key = key_from_slice(&opened);
        wipe(&mut opened);
        key
    }

    fn forget(&self, label: &str) {
        let Ok(provider) = open_provider() else {
            return;
        };
        let Ok(mut handle) = open_key(&provider, &key_name(label)) else {
            return;
        };
        let raw = std::mem::replace(&mut handle.0, 0);
        // SAFETY: `raw` is an open key handle. On success the call frees it;
        // on failure it is handed back to `handle` to be freed on drop. The
        // platform provider refuses NCRYPT_SILENT_FLAG here (NTE_BAD_FLAGS);
        // a key with no UI policy deletes without asking.
        let status = unsafe { NCryptDeleteKey(raw, 0) };
        if let Err(fail) = check("NCryptDeleteKey", status) {
            handle.0 = raw;
            log::info!("TPM key for {label} not removed: {fail}");
        }
    }
}

// ---------------------------------------------------------------- DPAPI

/// Output of `CryptProtectData` / `CryptUnprotectData`, wiped and freed on drop.
struct LocalBlob(CRYPT_INTEGER_BLOB);

impl LocalBlob {
    fn bytes(&self) -> &[u8] {
        if self.0.pbData.is_null() {
            return &[];
        }
        // SAFETY: the system allocated `cbData` bytes at `pbData`, owned by
        // this value until drop.
        unsafe { std::slice::from_raw_parts(self.0.pbData, self.0.cbData as usize) }
    }
}

impl Drop for LocalBlob {
    fn drop(&mut self) {
        if self.0.pbData.is_null() {
            return;
        }
        // SAFETY: as in `bytes`; the buffer came from `LocalAlloc` inside
        // DPAPI and is released exactly once, here.
        unsafe {
            wipe(std::slice::from_raw_parts_mut(
                self.0.pbData,
                self.0.cbData as usize,
            ));
            LocalFree(self.0.pbData.cast());
        }
    }
}

fn blob_in(bytes: &[u8]) -> Result<CRYPT_INTEGER_BLOB, Fail> {
    let len = u32::try_from(bytes.len()).map_err(|_| Fail {
        step: "DPAPI input",
        code: hr(windows_sys::Win32::Foundation::NTE_BAD_LEN),
    })?;
    // DPAPI reads input blobs only; the pointer is `*mut` in the signature.
    Ok(CRYPT_INTEGER_BLOB {
        cbData: len,
        pbData: bytes.as_ptr().cast_mut(),
    })
}

fn last_error(step: &'static str) -> Fail {
    let code = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
    #[allow(clippy::cast_sign_loss)]
    let code = code as u32;
    Fail { step, code }
}

fn protect(entropy: &[u8], data: &[u8]) -> Result<Vec<u8>, Fail> {
    let input = blob_in(data)?;
    let entropy = blob_in(entropy)?;
    let mut out = LocalBlob(CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    });
    // SAFETY: the input blobs point at live slices; description, reserved and
    // prompt are null; `out.0` is a live local the call fills on success.
    let ok = unsafe {
        CryptProtectData(
            &input,
            ptr::null(),
            &entropy,
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out.0,
        )
    };
    if ok == 0 {
        return Err(last_error("CryptProtectData"));
    }
    Ok(out.bytes().to_vec())
}

fn unprotect(entropy: &[u8], blob: &[u8]) -> Result<LocalBlob, Fail> {
    let input = blob_in(blob)?;
    let entropy = blob_in(entropy)?;
    let mut out = LocalBlob(CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    });
    // SAFETY: as in `protect`; no description is requested back.
    let ok = unsafe {
        CryptUnprotectData(
            &input,
            ptr::null_mut(),
            &entropy,
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out.0,
        )
    };
    if ok == 0 {
        return Err(last_error("CryptUnprotectData"));
    }
    Ok(out)
}

/// Whether DPAPI works for this user in this logon right now.
fn dpapi_answers() -> Result<(), Fail> {
    let sample = *b"solstone-dpapi-self-check";
    let blob = protect(b"self-check", &sample)?;
    let opened = unprotect(b"self-check", &blob)?;
    if opened.bytes() == sample {
        Ok(())
    } else {
        Err(Fail {
            step: "DPAPI self-check",
            code: 0,
        })
    }
}

/// The data key in the signed-in user's DPAPI store.
pub(super) struct Dpapi;

impl KeyGuard for Dpapi {
    fn mechanism(&self) -> &'static str {
        DPAPI_MECHANISM
    }

    fn tier(&self) -> Tier {
        Tier::OsStore
    }

    fn wrap(&self, label: &str, key: &[u8; 32]) -> Result<Vec<u8>, GuardError> {
        protect(label.as_bytes(), key).map_err(|fail| GuardError::Unavailable(fail.to_string()))
    }

    fn unwrap(&self, label: &str, blob: &[u8]) -> Result<[u8; 32], GuardError> {
        match unprotect(label.as_bytes(), blob) {
            Ok(opened) => key_from_slice(opened.bytes()),
            // DPAPI uses one status for "not this user's blob" and "this
            // logon has no user secrets" (a key-only network logon): ask it
            // to round-trip a sample to tell which.
            Err(fail) => match dpapi_answers() {
                Ok(()) => Err(GuardError::Refused(fail.to_string())),
                Err(check) => Err(GuardError::Unavailable(format!(
                    "{fail}; self-check: {check}"
                ))),
            },
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod host_tests {
    //! Touch this account's real TPM key store and DPAPI.

    use super::*;

    fn random_key() -> [u8; 32] {
        let mut key = [0u8; 32];
        getrandom::fill(&mut key).expect("random key");
        key
    }

    fn label(tag: &str) -> String {
        let mut id = [0u8; 8];
        getrandom::fill(&mut id).expect("random label");
        format!("test-{tag}-{}", crate::seal::hex_encode(&id))
    }

    fn exercise(guard: &dyn KeyGuard) {
        let name = guard.mechanism();
        let (mine, other) = (label("mine"), label("other"));
        let key = random_key();
        let blob = guard
            .wrap(&mine, &key)
            .unwrap_or_else(|err| panic!("{name} wrap: {err}"));
        assert_eq!(guard.unwrap(&mine, &blob), Ok(key), "{name} round trip");
        // Another label's key: make it exist, so the refusal is the key's.
        guard
            .wrap(&other, &random_key())
            .unwrap_or_else(|err| panic!("{name} wrap: {err}"));
        assert!(
            matches!(guard.unwrap(&other, &blob), Err(GuardError::Refused(_))),
            "{name}: blob opened under another label: {:?}",
            guard.unwrap(&other, &blob)
        );
        let mut tampered = blob.clone();
        if let Some(last) = tampered.last_mut() {
            *last ^= 0x5a;
        }
        assert!(
            matches!(guard.unwrap(&mine, &tampered), Err(GuardError::Refused(_))),
            "{name}: tampered blob"
        );
        guard.forget(&mine);
        guard.forget(&other);
        if name == TPM_MECHANISM {
            assert!(
                matches!(guard.unwrap(&mine, &blob), Err(GuardError::Refused(_))),
                "{name}: opened after forget"
            );
            eprintln!("{name}: padding {:?}", Padding::from_tag(blob[0]));
        }
    }

    #[test]
    fn both_windows_guards_probe_round_trip_and_refuse_another_label() {
        let found: Vec<_> = crate::guard::probe_host()
            .iter()
            .map(|guard| guard.mechanism())
            .collect();
        eprintln!("probed: {found:?}");
        assert_eq!(found, [TPM_MECHANISM, DPAPI_MECHANISM]);
        exercise(&TpmKey);
        exercise(&Dpapi);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_mechanisms_are_offered_strongest_first_and_named() {
        let names: Vec<_> = candidates().iter().map(|guard| guard.mechanism()).collect();
        assert_eq!(names, [TPM_MECHANISM, DPAPI_MECHANISM]);
        assert_eq!(
            by_name(TPM_MECHANISM).map(|guard| guard.tier()),
            Some(Tier::Hardware)
        );
        assert_eq!(
            by_name(DPAPI_MECHANISM).map(|guard| guard.tier()),
            Some(Tier::OsStore)
        );
        assert!(by_name("systemd-creds").is_none());
    }

    #[test]
    fn only_passing_failures_are_unavailable() {
        let fail = |code| Fail { step: "x", code };
        assert!(fail(0x8028_0921).passes()); // TPM lockout
        assert!(fail(0x8028_4008).passes()); // TPM service not running
        assert!(fail(hr(NTE_SILENT_CONTEXT)).passes());
        assert!(!fail(0x8028_400F).passes()); // no TPM on this computer
        assert!(!fail(0x8009_0016).passes()); // key not found
        assert!(!fail(0x8009_0005).passes()); // bad data
        assert!(matches!(
            fail(0x8009_0016).into_guard(),
            GuardError::Refused(_)
        ));
    }

    #[test]
    fn a_blob_names_its_padding() {
        for padding in Padding::ORDER {
            assert_eq!(Padding::from_tag(padding.tag()), Some(padding));
        }
        assert_eq!(Padding::from_tag(0), None);
        assert!(matches!(
            TpmKey.unwrap("x", &[]),
            Err(GuardError::Refused(_))
        ));
        assert!(matches!(
            TpmKey.unwrap("x", &[9, 1, 2]),
            Err(GuardError::Refused(_))
        ));
    }
}
