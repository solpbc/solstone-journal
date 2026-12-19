// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The sealed form of a sign-in file.

use std::io;

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use serde::{Deserialize, Serialize};

const MARKER: &str = "solstone_sealed";

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Envelope {
    solstone_sealed: u32,
    pub(crate) key_id: String,
    nonce: String,
    ciphertext: String,
}

fn aad(key_id: &str, rel: &str) -> Vec<u8> {
    format!("solstone sign-in v1\0{key_id}\0{rel}").into_bytes()
}

impl Envelope {
    pub(crate) fn seal(
        key: &[u8; 32],
        key_id: &str,
        rel: &str,
        plain: &[u8],
    ) -> io::Result<Vec<u8>> {
        let sealing = LessSafeKey::new(
            UnboundKey::new(&AES_256_GCM, key).map_err(|_| io::Error::other("bad key"))?,
        );
        let mut nonce = [0u8; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|err| io::Error::other(err.to_string()))?;
        let mut buf = plain.to_vec();
        sealing
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(aad(key_id, rel)),
                &mut buf,
            )
            .map_err(|_| io::Error::other("seal failed"))?;
        let envelope = Self {
            solstone_sealed: 1,
            key_id: key_id.to_owned(),
            nonce: hex_encode(&nonce),
            ciphertext: hex_encode(&buf),
        };
        serde_json::to_vec_pretty(&envelope).map_err(io::Error::other)
    }

    pub(crate) fn parse(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice::<Self>(bytes)
            .ok()
            .filter(|e| e.solstone_sealed == 1)
    }

    pub(crate) fn well_formed(&self) -> bool {
        hex_decode(&self.nonce).is_some_and(|n| n.len() == NONCE_LEN)
            && hex_decode(&self.ciphertext).is_some_and(|body| body.len() >= AES_256_GCM.tag_len())
    }

    pub(crate) fn open(&self, key: &[u8; 32], rel: &str) -> Option<Vec<u8>> {
        let opening = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, key).ok()?);
        let nonce: [u8; NONCE_LEN] = hex_decode(&self.nonce)?.try_into().ok()?;
        let mut buf = hex_decode(&self.ciphertext)?;
        let plain = opening
            .open_in_place(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(aad(&self.key_id, rel)),
                &mut buf,
            )
            .ok()?;
        Some(plain.to_vec())
    }
}

/// A sealed file is a JSON object carrying the marker; a sign-in document never does.
pub(crate) fn is_sealed(bytes: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(bytes)
        .ok()
        .is_some_and(|v| v.get(MARKER).is_some())
}

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    out
}

pub(crate) fn hex_decode(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}
