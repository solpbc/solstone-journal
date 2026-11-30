// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Safe wrappers over the Swift Secure Enclave bridge
//! (`swift/secure_enclave.swift`, compiled and linked by `build.rs`).
//!
//! The bridge writes only into buffers this module owns and passes with their
//! capacities; it keeps no pointer past the call and holds no global state.

#![allow(unsafe_code)]

/// Length of an uncompressed (X9.63) P-256 public key.
pub(super) const PUBLIC_KEY_LEN: usize = 65;
/// Length of a P-256 ECDH shared secret.
pub(super) const SECRET_LEN: usize = 32;
/// Room for an enclave key's wrapped representation (about 320 bytes today).
const KEY_CAP: usize = 2048;
const DETAIL_CAP: usize = 512;

// Status codes returned by every bridge call.
const OK: i32 = 0;
const NO_ENCLAVE: i32 = 1;
const REFUSED: i32 = 2;
const FAILED: i32 = 3;
const BAD_ARGUMENT: i32 = 4;

unsafe extern "C" {
    fn solstone_se_is_available() -> i32;
    fn solstone_se_create(
        key_out: *mut u8,
        key_cap: isize,
        key_len: *mut isize,
        public_out: *mut u8,
        public_cap: isize,
        detail_out: *mut u8,
        detail_cap: isize,
        detail_len: *mut isize,
    ) -> i32;
    fn solstone_se_agree(
        key_data: *const u8,
        key_data_len: isize,
        peer: *const u8,
        peer_len: isize,
        secret_out: *mut u8,
        secret_cap: isize,
        detail_out: *mut u8,
        detail_cap: isize,
        detail_len: *mut isize,
    ) -> i32;
}

/// Why a bridge call did not succeed.
#[derive(Debug)]
pub(super) enum Failure {
    /// This process has no usable Secure Enclave.
    NoEnclave,
    /// The enclave refused the key blob or the peer key; it will not open here.
    Refused(String),
    /// The enclave could not be reached or failed in a way that may pass.
    Failed(String),
}

/// A new enclave key: its wrapped representation and its public key.
pub(super) struct Created {
    pub(super) key: Vec<u8>,
    pub(super) public: [u8; PUBLIC_KEY_LEN],
}

pub(super) fn is_available() -> bool {
    // SAFETY: takes no arguments and only reads a system capability.
    unsafe { solstone_se_is_available() == 1 }
}

pub(super) fn create() -> Result<Created, Failure> {
    let mut key = vec![0u8; KEY_CAP];
    let mut key_len: isize = 0;
    let mut public = [0u8; PUBLIC_KEY_LEN];
    let mut detail = [0u8; DETAIL_CAP];
    let mut detail_len: isize = 0;
    // SAFETY: every pointer is to a live local buffer or integer, and each
    // capacity passed is that buffer's length. The bridge writes at most the
    // stated capacity and keeps no pointer after returning.
    let status = unsafe {
        solstone_se_create(
            key.as_mut_ptr(),
            cap(KEY_CAP),
            &raw mut key_len,
            public.as_mut_ptr(),
            cap(PUBLIC_KEY_LEN),
            detail.as_mut_ptr(),
            cap(DETAIL_CAP),
            &raw mut detail_len,
        )
    };
    match status {
        OK => {
            let len = usize::try_from(key_len)
                .ok()
                .filter(|&len| len > 0 && len <= KEY_CAP)
                .ok_or_else(|| Failure::Failed(format!("bridge reported key length {key_len}")))?;
            key.truncate(len);
            Ok(Created { key, public })
        }
        other => Err(failure(other, &detail, detail_len)),
    }
}

/// Restore the enclave key from `key` and agree with `peer` (X9.63).
pub(super) fn agree(key: &[u8], peer: &[u8; PUBLIC_KEY_LEN]) -> Result<[u8; SECRET_LEN], Failure> {
    let mut secret = [0u8; SECRET_LEN];
    let mut detail = [0u8; DETAIL_CAP];
    let mut detail_len: isize = 0;
    // SAFETY: `key` and `peer` are live slices read for exactly their lengths;
    // `secret` and `detail` are live local buffers written for at most their
    // stated capacities. The bridge keeps no pointer after returning.
    let status = unsafe {
        solstone_se_agree(
            key.as_ptr(),
            cap(key.len()),
            peer.as_ptr(),
            cap(PUBLIC_KEY_LEN),
            secret.as_mut_ptr(),
            cap(SECRET_LEN),
            detail.as_mut_ptr(),
            cap(DETAIL_CAP),
            &raw mut detail_len,
        )
    };
    match status {
        OK => Ok(secret),
        other => Err(failure(other, &detail, detail_len)),
    }
}

/// Buffer lengths here are far below `isize::MAX`; saturate rather than wrap.
fn cap(len: usize) -> isize {
    isize::try_from(len).unwrap_or(isize::MAX)
}

fn failure(status: i32, detail: &[u8], len: isize) -> Failure {
    let len = usize::try_from(len).unwrap_or(0).min(detail.len());
    let text = String::from_utf8_lossy(&detail[..len]).into_owned();
    match status {
        NO_ENCLAVE => Failure::NoEnclave,
        REFUSED => Failure::Refused(text),
        FAILED => Failure::Failed(text),
        BAD_ARGUMENT => Failure::Failed(format!("bridge rejected its arguments: {text}")),
        other => Failure::Failed(format!("bridge status {other}: {text}")),
    }
}
