// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! macOS: Secure Enclave key agreement.
//!
//! Each wrap creates a P-256 key agreement key in the Secure Enclave, usable
//! after the first unlock, on this device only, with no user presence, so it
//! works unattended once the owner has logged in, including with the screen
//! locked. A fresh software P-256 key agrees with it (ECDH); HKDF-SHA256 over
//! the shared secret, bound to the label, gives an AES-256-GCM key that seals
//! the data key.
//!
//! The enclave key is never stored in the Keychain, so nothing ever asks the
//! owner for a Keychain password. Its wrapped representation, which only this
//! Mac's Secure Enclave can turn back into a usable key, travels inside the
//! blob. A blob copied to another Mac does not open there.
//!
//! Blob, version 1:
//!
//! | bytes | content |
//! |---|---|
//! | 1 | version (1) |
//! | 2 | big-endian length `n` of the enclave key representation |
//! | `n` | enclave key representation |
//! | 65 | software public key, X9.63 uncompressed |
//! | 32 | SHA-256 of all the bytes above |
//! | 12 | AES-GCM nonce |
//! | 48 | sealed data key and tag |
//!
//! Everything before the nonce is the AES-GCM associated data. The digest is
//! checked before the enclave sees the key representation: CryptoKit stops the
//! process (a Swift runtime trap, not a thrown error) on some malformed
//! representations, so a damaged file must be refused before it gets there.
//! The digest catches damage, not forgery; anyone able to write the file can
//! already delete it.

mod ffi;

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::agreement::{ECDH_P256, EphemeralPrivateKey, UnparsedPublicKey, agree_ephemeral};
use ring::digest::{SHA256, SHA256_OUTPUT_LEN, digest};
use ring::hkdf::{HKDF_SHA256, Salt};
use ring::rand::SystemRandom;

use crate::guard::{GuardError, KeyGuard, Tier};
use ffi::{Failure, PUBLIC_KEY_LEN};

pub(super) const MECHANISM: &str = "secure-enclave";

const VERSION: u8 = 1;
const INFO: &[u8] = b"solstone sign-in custody secure-enclave v1";
const TAG_LEN: usize = 16;
const SEALED_LEN: usize = 32 + TAG_LEN;
/// Longest wait for one enclave call. The calls are synchronous messages to
/// the system's token service, which have no timeout of their own; after that
/// service crashes, launchd can hold its restart back for minutes.
const TIMEOUT: Duration = Duration::from_secs(20);

pub(super) fn candidates() -> Vec<Box<dyn KeyGuard>> {
    if ffi::is_available() {
        vec![Box::new(SecureEnclave)]
    } else {
        Vec::new()
    }
}

pub(super) fn by_name(name: &str) -> Option<Box<dyn KeyGuard>> {
    (name == MECHANISM).then(|| Box::new(SecureEnclave) as Box<dyn KeyGuard>)
}

pub(super) struct SecureEnclave;

impl KeyGuard for SecureEnclave {
    fn mechanism(&self) -> &'static str {
        MECHANISM
    }

    fn tier(&self) -> Tier {
        Tier::Hardware
    }

    fn wrap(&self, label: &str, key: &[u8; 32]) -> Result<Vec<u8>, GuardError> {
        let enclave = bounded(ffi::create).map_err(|failure| match failure {
            Failure::NoEnclave => GuardError::Unavailable("no Secure Enclave on this Mac".into()),
            Failure::Refused(detail) | Failure::Failed(detail) => {
                GuardError::Unavailable(format!("Secure Enclave key: {detail}"))
            }
        })?;
        let key_len = u16::try_from(enclave.key.len()).map_err(|_| {
            GuardError::Unavailable("Secure Enclave key representation too long".into())
        })?;
        let rng = SystemRandom::new();
        let software = EphemeralPrivateKey::generate(&ECDH_P256, &rng)
            .map_err(|_| GuardError::Unavailable("software key generation failed".into()))?;
        let software_public = software
            .compute_public_key()
            .map_err(|_| GuardError::Unavailable("software public key failed".into()))?;
        let software_public: [u8; PUBLIC_KEY_LEN] = software_public
            .as_ref()
            .try_into()
            .map_err(|_| GuardError::Unavailable("unexpected software public key length".into()))?;
        let sealing = agree_ephemeral(
            software,
            &UnparsedPublicKey::new(&ECDH_P256, enclave.public),
            |secret| derive(secret, &software_public, label),
        )
        .map_err(|_| GuardError::Unavailable("key agreement failed".into()))??;

        let mut blob = Vec::with_capacity(
            3 + enclave.key.len() + PUBLIC_KEY_LEN + SHA256_OUTPUT_LEN + NONCE_LEN + SEALED_LEN,
        );
        blob.push(VERSION);
        blob.extend_from_slice(&key_len.to_be_bytes());
        blob.extend_from_slice(&enclave.key);
        blob.extend_from_slice(&software_public);
        let check = digest(&SHA256, &blob);
        blob.extend_from_slice(check.as_ref());
        let aad = blob.clone();
        let mut nonce = [0u8; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|err| GuardError::Unavailable(err.to_string()))?;
        let mut sealed = key.to_vec();
        sealing
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(aad),
                &mut sealed,
            )
            .map_err(|_| GuardError::Unavailable("seal failed".into()))?;
        blob.extend_from_slice(&nonce);
        blob.extend_from_slice(&sealed);
        Ok(blob)
    }

    fn unwrap(&self, label: &str, blob: &[u8]) -> Result<[u8; 32], GuardError> {
        let parts = Parts::parse(blob)
            .ok_or_else(|| GuardError::Refused("not a Secure Enclave key blob".into()))?;
        let enclave_key = parts.enclave_key.to_vec();
        let software_public = *parts.software_public;
        let mut secret =
            bounded(move || ffi::agree(&enclave_key, &software_public)).map_err(|failure| {
                match failure {
                    Failure::NoEnclave => {
                        GuardError::Refused("no Secure Enclave on this Mac".into())
                    }
                    Failure::Refused(detail) => {
                        GuardError::Refused(format!("Secure Enclave: {detail}"))
                    }
                    Failure::Failed(detail) => {
                        GuardError::Unavailable(format!("Secure Enclave: {detail}"))
                    }
                }
            })?;
        let opening = derive(&secret, parts.software_public, label);
        secret.fill(0);
        let opening = opening?;
        let mut buf = parts.sealed.to_vec();
        let opened = opening
            .open_in_place(
                Nonce::assume_unique_for_key(parts.nonce),
                Aad::from(parts.aad),
                &mut buf,
            )
            .map_err(|_| GuardError::Refused("sealed key does not open under this label".into()))?;
        crate::guard::key_from_slice(opened)
    }
}

/// Run one enclave call on its own thread and wait at most [`TIMEOUT`]. A call
/// that does not return in time is left behind on its thread, holding only
/// its own copies, and reported as a failure that may pass.
fn bounded<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    let (tx, rx) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("secure-enclave".into())
        .spawn(move || {
            let _ = tx.send(call());
        })
        .map_err(|err| Failure::Failed(format!("enclave thread: {err}")))?;
    rx.recv_timeout(TIMEOUT).unwrap_or_else(|_| {
        Err(Failure::Failed(format!(
            "no answer within {} s",
            TIMEOUT.as_secs()
        )))
    })
}

/// AES-256-GCM key from the shared secret, salted with the software public
/// key and bound to `label`.
fn derive(
    secret: &[u8],
    software_public: &[u8; PUBLIC_KEY_LEN],
    label: &str,
) -> Result<LessSafeKey, GuardError> {
    let info = [INFO, b"\0", label.as_bytes()];
    let prk = Salt::new(HKDF_SHA256, software_public).extract(secret);
    let okm = prk
        .expand(&info, &AES_256_GCM)
        .map_err(|_| GuardError::Unavailable("key derivation failed".into()))?;
    Ok(LessSafeKey::new(UnboundKey::from(okm)))
}

struct Parts<'a> {
    aad: &'a [u8],
    enclave_key: &'a [u8],
    software_public: &'a [u8; PUBLIC_KEY_LEN],
    nonce: [u8; NONCE_LEN],
    sealed: &'a [u8],
}

impl<'a> Parts<'a> {
    fn parse(blob: &'a [u8]) -> Option<Self> {
        let (&version, rest) = blob.split_first()?;
        if version != VERSION {
            return None;
        }
        let (len, rest) = rest.split_first_chunk::<2>()?;
        let len = usize::from(u16::from_be_bytes(*len));
        if len == 0
            || rest.len() != len + PUBLIC_KEY_LEN + SHA256_OUTPUT_LEN + NONCE_LEN + SEALED_LEN
        {
            return None;
        }
        let (enclave_key, rest) = rest.split_at(len);
        let (software_public, rest) = rest.split_first_chunk::<PUBLIC_KEY_LEN>()?;
        let (check, rest) = rest.split_first_chunk::<SHA256_OUTPUT_LEN>()?;
        let checked = &blob[..3 + len + PUBLIC_KEY_LEN];
        if digest(&SHA256, checked).as_ref() != check {
            return None;
        }
        let (nonce, sealed) = rest.split_first_chunk::<NONCE_LEN>()?;
        Some(Self {
            aad: &blob[..blob.len() - NONCE_LEN - SEALED_LEN],
            enclave_key,
            software_public,
            nonce: *nonce,
            sealed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(len: usize) -> Vec<u8> {
        let mut blob = vec![VERSION];
        blob.extend_from_slice(&u16::try_from(len).unwrap().to_be_bytes());
        blob.extend(std::iter::repeat_n(7u8, len + PUBLIC_KEY_LEN));
        let check = digest(&SHA256, &blob);
        blob.extend_from_slice(check.as_ref());
        blob.extend(std::iter::repeat_n(7u8, NONCE_LEN + SEALED_LEN));
        blob
    }

    #[test]
    fn parse_takes_the_blob_apart_at_its_stated_lengths() {
        let blob = sample(300);
        let parts = Parts::parse(&blob).unwrap();
        assert_eq!(parts.enclave_key.len(), 300);
        assert_eq!(
            parts.aad.len(),
            3 + 300 + PUBLIC_KEY_LEN + SHA256_OUTPUT_LEN
        );
        assert_eq!(parts.sealed.len(), SEALED_LEN);
    }

    #[test]
    fn a_malformed_blob_is_refused_without_asking_the_enclave() {
        let good = sample(300);
        let mut wrong_version = good.clone();
        wrong_version[0] = 2;
        let mut damaged = good.clone();
        damaged[3 + 100] ^= 0x01;
        for bad in [
            &b""[..],
            &good[..good.len() - 1],
            &wrong_version[..],
            &sample(0)[..],
            &damaged[..],
        ] {
            assert!(matches!(
                SecureEnclave.unwrap("label", bad),
                Err(GuardError::Refused(_))
            ));
        }
    }

    /// Uses this Mac's Secure Enclave. Skips where there is none (a virtual
    /// machine), after checking the host offers no hardware tier there.
    #[cfg(feature = "full-tests")]
    #[test]
    fn the_secure_enclave_wraps_and_opens_only_under_its_label() {
        let found = crate::guard::probe_host();
        if !ffi::is_available() {
            assert!(found.is_empty(), "no enclave, yet a guard was offered");
            eprintln!("skipped: no Secure Enclave available to this process");
            return;
        }
        let best = found
            .first()
            .expect("the Secure Enclave guard passes its probe");
        assert_eq!(best.mechanism(), MECHANISM);
        assert_eq!(best.tier(), Tier::Hardware);

        let mut key = [0u8; 32];
        getrandom::fill(&mut key).unwrap();
        let blob = SecureEnclave.wrap("solstone-sign-in-a", &key).unwrap();
        assert_eq!(SecureEnclave.unwrap("solstone-sign-in-a", &blob), Ok(key));
        assert!(matches!(
            SecureEnclave.unwrap("solstone-sign-in-b", &blob),
            Err(GuardError::Refused(_))
        ));
        // A by-name guard (how a saved key is opened) reads the same blob.
        let named = by_name(MECHANISM).unwrap();
        assert_eq!(named.unwrap("solstone-sign-in-a", &blob), Ok(key));

        // Sealed key, nonce, digest, software public key, enclave key.
        let sealed_at = blob.len() - SEALED_LEN;
        let enclave_key_at = 3 + 100;
        for at in [
            sealed_at,
            sealed_at - 1,
            sealed_at - NONCE_LEN - 1,
            sealed_at - NONCE_LEN - SHA256_OUTPUT_LEN - 1,
            enclave_key_at,
        ] {
            let mut tampered = blob.clone();
            tampered[at] ^= 0x01;
            assert!(
                matches!(
                    SecureEnclave.unwrap("solstone-sign-in-a", &tampered),
                    Err(GuardError::Refused(_))
                ),
                "byte {at} changed, blob still opened or was not refused"
            );
        }

        // Another enclave key, with a valid digest: the enclave agrees, but
        // the derived key does not open the sealed key.
        let other = SecureEnclave.wrap("solstone-sign-in-a", &key).unwrap();
        let other = Parts::parse(&other).unwrap();
        let mine = Parts::parse(&blob).unwrap();
        let mut swapped = vec![VERSION];
        swapped.extend_from_slice(
            &u16::try_from(other.enclave_key.len())
                .unwrap()
                .to_be_bytes(),
        );
        swapped.extend_from_slice(other.enclave_key);
        swapped.extend_from_slice(mine.software_public);
        let check = digest(&SHA256, &swapped);
        swapped.extend_from_slice(check.as_ref());
        swapped.extend_from_slice(&mine.nonce);
        swapped.extend_from_slice(mine.sealed);
        assert!(matches!(
            SecureEnclave.unwrap("solstone-sign-in-a", &swapped),
            Err(GuardError::Refused(_))
        ));
    }
}
