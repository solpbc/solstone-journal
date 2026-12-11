// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Opaque process-local sealed handles and pagination cursors for read-only
//! tile sessions.
//!
//! An ephemeral 32-byte CSPRNG master key is domain-separated via HKDF-SHA256
//! into two distinct `AES-256-GCM` keys — one for `host.openRecord` handles and
//! one for paging cursors — so a cursor token can never verify as a handle.
//! Every token binds `(version, domain_tag, tile_id, session_id, manifest_cid)` in AEAD AAD.

use base64::Engine as _;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use ring::hkdf::{HKDF_SHA256, KeyType, Salt};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};

const TOKEN_VERSION: u8 = 1;
const NONCE_LEN: usize = 12;
const MAX_TOKEN_LEN: usize = 4_096;
const HANDLE_INFO: &[u8] = b"solstone tile handle v1";
const REF_INFO: &[u8] = b"solstone tile ref v1";
const CURSOR_INFO: &[u8] = b"solstone tile cursor v1";

struct Aes256KeyLen;

impl KeyType for Aes256KeyLen {
    fn len(&self) -> usize {
        32
    }
}

/// Typed journal place carried inside an opaque `host.openRecord` handle.
/// Maps directly onto `solstone_core_journal_link::Place` in Convey's resolver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TileRecordTarget {
    Day {
        day: String,
    },
    Recording {
        day: String,
        stream: String,
        segment: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        moment: Option<String>,
    },
    Activity {
        facet: String,
        day: String,
        id: String,
    },
    Person {
        id: String,
    },
}

impl TileRecordTarget {
    #[must_use]
    pub const fn kind_token(&self) -> &'static str {
        match self {
            Self::Day { .. } => "day",
            Self::Recording { .. } => "recording",
            Self::Activity { .. } => "activity",
            Self::Person { .. } => "person",
        }
    }
}

/// Ephemeral HKDF-separated AEAD codec for one journal process lifetime.
pub struct TileHandleCodec {
    handle_key: LessSafeKey,
    ref_key: LessSafeKey,
    cursor_key: LessSafeKey,
    rng: SystemRandom,
}

impl std::fmt::Debug for TileHandleCodec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TileHandleCodec").finish_non_exhaustive()
    }
}

impl TileHandleCodec {
    /// Generate a fresh ephemeral codec backed by OS CSPRNG.
    pub fn ephemeral() -> Result<Self, String> {
        let rng = SystemRandom::new();
        let mut master = [0u8; 32];
        rng.fill(&mut master)
            .map_err(|_| "system randomness unavailable".to_owned())?;
        Ok(Self::from_master_key(&master, rng))
    }

    fn from_master_key(master: &[u8; 32], rng: SystemRandom) -> Self {
        let salt = Salt::new(HKDF_SHA256, b"solstone-core-tiles-v1");
        let prk = salt.extract(master);
        let handle_key = derive_key(&prk, HANDLE_INFO);
        let cursor_key = derive_key(&prk, CURSOR_INFO);
        Self {
            ref_key: derive_key(&prk, REF_INFO),
            handle_key,
            cursor_key,
            rng,
        }
    }

    /// Seal a [`TileRecordTarget`] strictly to `(tile_id, session_id, manifest_cid)`.
    pub fn seal_handle(
        &self,
        tile_id: &str,
        session_id: &str,
        manifest_cid: &str,
        target: &TileRecordTarget,
    ) -> Result<String, String> {
        let plaintext = serde_json::to_vec(target).map_err(|e| e.to_string())?;
        let aad = build_aad(b"handle", tile_id, session_id, manifest_cid, None);
        self.seal_raw(&self.handle_key, &aad, &plaintext)
    }

    /// Unseal and authenticate a handle against `(tile_id, session_id, manifest_cid)`.
    /// Returns `None` on tampering, wrong tile, stale post-update manifest CID,
    /// wrong key domain (such as a cursor token), or process restart.
    #[must_use]
    pub fn open_handle(
        &self,
        tile_id: &str,
        session_id: &str,
        manifest_cid: &str,
        token: &str,
    ) -> Option<TileRecordTarget> {
        let aad = build_aad(b"handle", tile_id, session_id, manifest_cid, None);
        let plaintext = self.open_raw(&self.handle_key, &aad, token)?;
        serde_json::from_slice(&plaintext).ok()
    }

    /// A read handler seals its own source proof in a separate handle format.
    pub fn seal_proof(
        &self,
        s: &crate::TileSession,
        proof: &impl Serialize,
    ) -> Result<String, String> {
        let aad = build_aad(b"proof", &s.tile_id, &s.session_id, &s.manifest_cid, None);
        self.seal_raw(
            &self.handle_key,
            &aad,
            &serde_json::to_vec(proof).map_err(|e| e.to_string())?,
        )
    }
    pub fn open_proof<T: for<'de> Deserialize<'de>>(
        &self,
        s: &crate::TileSession,
        token: &str,
    ) -> Option<T> {
        let aad = build_aad(b"proof", &s.tile_id, &s.session_id, &s.manifest_cid, None);
        serde_json::from_slice(&self.open_raw(&self.handle_key, &aad, token)?).ok()
    }

    /// Seal an opaque paging cursor bound to `(tile_id, session_id, manifest_cid, query_hash)`.
    pub fn seal_cursor<T: Serialize>(
        &self,
        tile_id: &str,
        session_id: &str,
        manifest_cid: &str,
        query_hash: &[u8; 32],
        cursor: &T,
    ) -> Result<String, String> {
        let plaintext = serde_json::to_vec(cursor).map_err(|e| e.to_string())?;
        let aad = build_aad(
            b"cursor",
            tile_id,
            session_id,
            manifest_cid,
            Some(query_hash),
        );
        self.seal_raw(&self.cursor_key, &aad, &plaintext)
    }

    /// Unseal and authenticate a paging cursor against `(tile_id, session_id, manifest_cid, query_hash)`.
    #[must_use]
    pub fn open_cursor<T: for<'de> Deserialize<'de>>(
        &self,
        tile_id: &str,
        session_id: &str,
        manifest_cid: &str,
        query_hash: &[u8; 32],
        token: &str,
    ) -> Option<T> {
        let aad = build_aad(
            b"cursor",
            tile_id,
            session_id,
            manifest_cid,
            Some(query_hash),
        );
        let plaintext = self.open_raw(&self.cursor_key, &aad, token)?;
        serde_json::from_slice(&plaintext).ok()
    }

    pub fn seal_reference<T: Serialize>(
        &self,
        s: &crate::TileSession,
        value: &T,
    ) -> Result<String, String> {
        let aad = build_aad(b"ref", &s.tile_id, &s.session_id, &s.manifest_cid, None);
        self.seal_raw(
            &self.ref_key,
            &aad,
            &serde_json::to_vec(value).map_err(|e| e.to_string())?,
        )
    }

    pub fn open_reference<T: serde::de::DeserializeOwned>(
        &self,
        s: &crate::TileSession,
        token: &str,
    ) -> Option<T> {
        let aad = build_aad(b"ref", &s.tile_id, &s.session_id, &s.manifest_cid, None);
        serde_json::from_slice(&self.open_raw(&self.ref_key, &aad, token)?).ok()
    }

    fn seal_raw(&self, key: &LessSafeKey, aad: &[u8], plaintext: &[u8]) -> Result<String, String> {
        let mut nonce_bytes = [0u8; NONCE_LEN];
        self.rng
            .fill(&mut nonce_bytes)
            .map_err(|_| "nonce randomness unavailable".to_owned())?;
        let nonce = Nonce::assume_unique_for_key(nonce_bytes);
        let mut in_out = plaintext.to_vec();
        key.seal_in_place_append_tag(nonce, Aad::from(aad), &mut in_out)
            .map_err(|_| "AEAD seal failed".to_owned())?;
        let mut packet = Vec::with_capacity(1 + NONCE_LEN + in_out.len());
        packet.push(TOKEN_VERSION);
        packet.extend_from_slice(&nonce_bytes);
        packet.extend_from_slice(&in_out);
        let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(packet);
        if token.len() > MAX_TOKEN_LEN {
            return Err("oversize token".into());
        }
        Ok(token)
    }

    fn open_raw(&self, key: &LessSafeKey, aad: &[u8], token: &str) -> Option<Vec<u8>> {
        if token.is_empty() || token.len() > MAX_TOKEN_LEN {
            return None;
        }
        let mut raw = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(token)
            .ok()?;
        if raw.len() < 1 + NONCE_LEN + AES_256_GCM.tag_len() || raw[0] != TOKEN_VERSION {
            return None;
        }
        let mut nonce_bytes = [0u8; NONCE_LEN];
        nonce_bytes.copy_from_slice(&raw[1..1 + NONCE_LEN]);
        let nonce = Nonce::assume_unique_for_key(nonce_bytes);
        let ciphertext = &mut raw[1 + NONCE_LEN..];
        let plain = key.open_in_place(nonce, Aad::from(aad), ciphertext).ok()?;
        Some(plain.to_vec())
    }
}

fn derive_key(prk: &ring::hkdf::Prk, info: &[u8]) -> LessSafeKey {
    let infos = [info];
    let okm = prk
        .expand(&infos, Aes256KeyLen)
        .expect("HKDF expand 32-byte key");
    let mut bytes = [0u8; 32];
    okm.fill(&mut bytes).expect("fill derived key");
    let unbound = UnboundKey::new(&AES_256_GCM, &bytes).expect("AES-256-GCM key");
    LessSafeKey::new(unbound)
}

fn build_aad(
    tag: &[u8],
    tile_id: &str,
    session_id: &str,
    manifest_cid: &str,
    query_hash: Option<&[u8; 32]>,
) -> Vec<u8> {
    let mut out =
        Vec::with_capacity(1 + 4 + tag.len() + 4 + tile_id.len() + 4 + manifest_cid.len() + 33);
    out.push(TOKEN_VERSION);
    push_lp(&mut out, tag);
    push_lp(&mut out, tile_id.as_bytes());
    push_lp(&mut out, session_id.as_bytes());
    push_lp(&mut out, manifest_cid.as_bytes());
    if let Some(qh) = query_hash {
        out.push(1);
        out.extend_from_slice(qh);
    } else {
        out.push(0);
    }
    out
}

fn push_lp(out: &mut Vec<u8>, slice: &[u8]) {
    let len = u32::try_from(slice.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(slice);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_reject_forgery_cross_tile_stale_manifest_and_cursor_domain_swap() {
        let codec = TileHandleCodec::ephemeral().unwrap();
        let other_codec = TileHandleCodec::ephemeral().unwrap();
        let target = TileRecordTarget::Person {
            id: "ent_123".to_owned(),
        };
        let cid_v1 = "bafyreiei43iqqdbyvllk4uwt72k3lippamhgodlnlxuyapttkouvx4umq4";
        let cid_v2 = "bafyreifgp34h3kkv5mohjovxkhj5di2pii3ldmqc6xdw7spsa2wbstybwi";
        let tile_a = "tl_000000000000000000000001";
        let tile_b = "tl_000000000000000000000002";

        let h = codec.seal_handle(tile_a, "one", cid_v1, &target).unwrap();
        assert_eq!(
            codec.open_handle(tile_a, "one", cid_v1, &h),
            Some(target.clone())
        );
        assert_eq!(codec.open_handle(tile_b, "one", cid_v1, &h), None);
        assert_eq!(codec.open_handle(tile_a, "one", cid_v2, &h), None);
        assert_eq!(other_codec.open_handle(tile_a, "one", cid_v1, &h), None);

        assert_eq!(codec.open_handle(tile_a, "two", cid_v1, &h), None);
        // Tamper 1 char
        let mut tampered = h.clone().into_bytes();
        tampered[10] = if tampered[10] == b'A' { b'B' } else { b'A' };
        let tampered = String::from_utf8(tampered).unwrap();
        assert_eq!(codec.open_handle(tile_a, "one", cid_v1, &tampered), None);

        // Cursor token sealed over identical JSON cannot open as a handle (HKDF + AAD separation).
        let qh = [7u8; 32];
        let cursor = codec
            .seal_cursor(tile_a, "one", cid_v1, &qh, &target)
            .unwrap();
        assert_eq!(codec.open_handle(tile_a, "one", cid_v1, &cursor), None);
        assert_eq!(
            codec.open_cursor::<TileRecordTarget>(tile_a, "two", cid_v1, &qh, &cursor),
            None
        );
        assert_eq!(
            codec.open_cursor::<TileRecordTarget>(tile_a, "one", cid_v1, &qh, &cursor),
            Some(target)
        );
        assert_eq!(
            codec.open_cursor::<TileRecordTarget>(tile_a, "one", cid_v1, &[8u8; 32], &cursor),
            None
        );
    }
}
