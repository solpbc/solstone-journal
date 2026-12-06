// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `solpbc-update-auth/1`: strict COSE_Sign1 ML-DSA-65 verification.
//!
//! Pure FIPS 204 ML-DSA-65 (`alg = -49`), empty external AAD, empty ML-DSA
//! context, raw 1,952-byte public keys (no SPKI), `kid = SHA-256(public_key)`.
//! Signing helpers are compiled only in test or debug `full-tests` builds.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use aws_lc_rs::digest;
#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
use aws_lc_rs::signature::{KeyPair, ML_DSA_65_SIGNING, PqdsaKeyPair};
use aws_lc_rs::signature::{ML_DSA_65, UnparsedPublicKey};

use super::cbor::{Value, decode, encode};

pub const COSE_SIGN1_TAG: u64 = 18;
/// COSE alg -49 (ML-DSA-65) as a CBOR negative integer argument (-1 - 48).
pub const ALG_ML_DSA_65_NINT: u64 = 48;
pub const PUBLIC_KEY_LEN: usize = 1952;
pub const SIGNATURE_LEN: usize = 3309;
#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
pub const SEED_LEN: usize = 32;

pub const TYP_OFFER: &str = "application/vnd.solpbc.update-offer.v1+cbor";
pub const TYP_POLICY: &str = "application/vnd.solpbc.update-policy.v1+cbor";
pub const TYP_TRANSITION: &str = "application/vnd.solpbc.update-root-transition.v1+cbor";
#[cfg(test)]
pub const TYP_PROOF: &str = "application/vnd.solpbc.update-ceremony-proof.v1+text";

pub const PRODUCT_LINUX_TREE: &str = "solstone-linux-tree";
pub const PRODUCT_WINDOWS_JOURNAL_X86_64: &str = "solstone-journal-windows-x86_64";
pub const PRODUCT_WINDOWS_JOURNAL_AARCH64: &str = "solstone-journal-windows-aarch64";
pub const LANE_RELEASE: &str = "release";
pub const KIND_FULL_PACKAGE: &str = "full-package";
pub const TRUST_BUNDLE_PATH: &str = "/solstone/update-auth/v1/trust.cbor";
pub const ADVISORY_IMMUTABLE_PREFIX: &str = "security/advisories/";

/// Compiled generation-1 production root public key (raw 1,952-byte ML-DSA-65).
const PRODUCTION_ROOT_PUB: &[u8; PUBLIC_KEY_LEN] = include_bytes!("../../pins/update-pq-root.pub");
/// Expected SHA-256 key identifier of [`PRODUCTION_ROOT_PUB`].
pub const PRODUCTION_ROOT_KID_HEX: &str =
    "fb5e780adab5e79a9afabc56b3cb83410f97ae0f4adf431170b382e935cc22bd";

/// Byte bounds, checked before decoding.
pub const MAX_OFFER_BYTES: usize = 128 * 1024;
pub const MAX_POLICY_BYTES: usize = 64 * 1024;
pub const MAX_TRANSITION_BYTES: usize = 16 * 1024;
pub const MAX_BUNDLE_BYTES: usize = 1024 * 1024;
#[cfg(test)]
pub const MAX_PROOF_BYTES: usize = 16 * 1024;
pub const MAX_TRANSITIONS: usize = 64;
pub const MAX_SIGNERS: usize = 16;
pub const MAX_SCOPES: usize = 16;
pub const MAX_LANES: usize = 8;
pub const MAX_REVOKED: usize = 256;
pub const MAX_TARGETS: usize = 256;
pub const MAX_PATH_BYTES: usize = 255;

pub const DAY: u64 = 86_400;
/// Hard validity maxima enforced by the verifier.
pub const POLICY_MAX_VALIDITY: u64 = 90 * DAY;
pub const OFFER_MAX_VALIDITY: u64 = 30 * DAY;
pub const CLOCK_SKEW: u64 = 300;

pub const ARCHES: [&str; 2] = ["aarch64", "x86_64"];

pub type Kid = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub detail: String,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for Refusal {}

pub fn refuse<T>(code: &'static str, detail: impl Into<String>) -> Result<T, Refusal> {
    Err(Refusal {
        code,
        detail: detail.into(),
    })
}

pub type R<T> = Result<T, Refusal>;

#[must_use]
pub fn offer_origin_path_for(product: &str, lane: &str) -> String {
    format!("/solstone/update-auth/v1/{product}/{lane}/offer.cose")
}

#[must_use]
pub fn offer_origin_path(lane: &str) -> String {
    offer_origin_path_for(PRODUCT_LINUX_TREE, lane)
}

#[must_use]
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    digest::digest(&digest::SHA256, bytes)
        .as_ref()
        .try_into()
        .expect("sha256 is 32 bytes")
}

#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[must_use]
pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2)
        || !s
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

#[must_use]
pub fn kid_of(public_key: &[u8]) -> Kid {
    sha256(public_key)
}

/// The compiled generation-1 production root anchor.
pub fn compiled_production_root() -> R<Root> {
    let root = Root::new(1, PRODUCTION_ROOT_PUB.to_vec())?;
    if hex(&root.kid) != PRODUCTION_ROOT_KID_HEX {
        return refuse(
            "pin-invalid",
            "compiled update root public key does not match its expected key identifier",
        );
    }
    Ok(root)
}

/// Active generation-1 root anchor: the compiled production root in all
/// production builds, or an override path/hex from
/// `SOLSTONE_UPDATE_TEST_PQ_ROOT_PUB` strictly under debug-only
/// `update-test-origin`.
pub fn active_root_pin() -> R<Root> {
    #[cfg(feature = "update-test-origin")]
    {
        let raw = std::env::var("SOLSTONE_UPDATE_TEST_PQ_ROOT_PUB").ok();
        active_root_pin_from(raw.as_deref())
    }
    #[cfg(not(feature = "update-test-origin"))]
    {
        active_root_pin_from(None)
    }
}

fn active_root_pin_from(override_val: Option<&str>) -> R<Root> {
    #[cfg(feature = "update-test-origin")]
    if let Some(raw) = override_val {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let bytes = if trimmed.len() == PUBLIC_KEY_LEN * 2 {
                unhex(trimmed).ok_or_else(|| Refusal {
                    code: "pin-invalid",
                    detail: "test root public key hex is malformed".to_owned(),
                })?
            } else {
                fs::read(trimmed).map_err(|_| Refusal {
                    code: "pin-invalid",
                    detail: "could not read test root public key file".to_owned(),
                })?
            };
            return Root::new(1, bytes);
        }
    }
    #[cfg(not(feature = "update-test-origin"))]
    let _ = override_val;
    compiled_production_root()
}

/// Current Unix seconds (or `SOLSTONE_UPDATE_TEST_NOW_UNIX` strictly under
/// debug-only `update-test-origin`).
#[must_use]
pub fn current_now_unix() -> u64 {
    #[cfg(feature = "update-test-origin")]
    {
        let raw = std::env::var("SOLSTONE_UPDATE_TEST_NOW_UNIX").ok();
        current_now_unix_from(raw.as_deref())
    }
    #[cfg(not(feature = "update-test-origin"))]
    {
        current_now_unix_from(None)
    }
}

#[must_use]
fn current_now_unix_from(override_val: Option<&str>) -> u64 {
    #[cfg(feature = "update-test-origin")]
    if let Some(raw) = override_val
        && let Ok(ts) = raw.trim().parse::<u64>()
    {
        return ts;
    }
    #[cfg(not(feature = "update-test-origin"))]
    let _ = override_val;
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[must_use]
pub const fn compiled_linux_arch() -> Option<&'static str> {
    #[cfg(target_arch = "x86_64")]
    {
        Some("x86_64")
    }
    #[cfg(target_arch = "aarch64")]
    {
        Some("aarch64")
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        None
    }
}

#[cfg(windows)]
pub(crate) const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
#[cfg(windows)]
pub(crate) const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
#[cfg(windows)]
pub(crate) const FILE_SHARE_READ_DELETE: u32 = 1 | 4;

pub(crate) fn metadata_is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return true;
        }
    }
    false
}

/// Open an existing regular file without following symlinks or Windows reparse points.
///
/// On Windows, opens with `FILE_FLAG_OPEN_REPARSE_POINT` and
/// `FILE_SHARE_READ | FILE_SHARE_DELETE`, rejecting `FILE_ATTRIBUTE_REPARSE_POINT`
/// on both `symlink_metadata` and the opened handle's metadata.
pub fn open_regular_no_follow(
    path: &Path,
    unreadable_code: &'static str,
    not_regular_code: &'static str,
    what: &str,
) -> R<(File, fs::Metadata)> {
    let sym = fs::symlink_metadata(path).map_err(|_| Refusal {
        code: unreadable_code,
        detail: format!("cannot inspect {what}: {}", path.display()),
    })?;
    if metadata_is_symlink_or_reparse(&sym) || !sym.file_type().is_file() {
        return refuse(
            not_regular_code,
            format!("{what} is not a regular non-symlink file"),
        );
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .share_mode(FILE_SHARE_READ_DELETE);
    }
    let file = opts.open(path).map_err(|_| Refusal {
        code: unreadable_code,
        detail: format!("cannot open {what}: {}", path.display()),
    })?;
    let opened = file.metadata().map_err(|_| Refusal {
        code: unreadable_code,
        detail: format!("cannot stat opened {what}: {}", path.display()),
    })?;
    if metadata_is_symlink_or_reparse(&opened) || !opened.file_type().is_file() {
        return refuse(
            not_regular_code,
            format!("{what} changed to a non-regular or reparse file"),
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if sym.dev() != opened.dev() || sym.ino() != opened.ino() {
            return refuse(
                not_regular_code,
                format!("{what} changed identity while opening"),
            );
        }
    }
    Ok((file, opened))
}

/// Stream SHA-256 and exact byte length from a reader, aborting on the first
/// chunk that crosses `max_bytes`.
pub fn stream_reader_sha256<Rdr: Read>(
    reader: &mut Rdr,
    max_bytes: Option<u64>,
    what: &str,
) -> R<(u64, [u8; 32])> {
    let mut ctx = digest::Context::new(&digest::SHA256);
    let mut buf = [0u8; 64 * 1024];
    let mut total: u64 = 0;
    loop {
        let n = reader.read(&mut buf).map_err(|_| Refusal {
            code: "target-unreadable",
            detail: format!("read error on {what}"),
        })?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if let Some(limit) = max_bytes
            && total > limit
        {
            return refuse(
                "target-mismatch",
                format!("{what} exceeds authorized byte length"),
            );
        }
        ctx.update(&buf[..n]);
    }
    let digest_bytes: [u8; 32] = ctx
        .finish()
        .as_ref()
        .try_into()
        .expect("sha256 is 32 bytes");
    Ok((total, digest_bytes))
}

/// Rewind and stream SHA-256 and exact byte length from an already-open file handle.
pub fn stream_open_file_sha256(file: &mut File, max_bytes: Option<u64>) -> R<(u64, [u8; 32])> {
    let opened = file.metadata().map_err(|_| Refusal {
        code: "target-unreadable",
        detail: "cannot stat opened file".to_owned(),
    })?;
    if metadata_is_symlink_or_reparse(&opened) || !opened.file_type().is_file() {
        return refuse("target-not-regular", "opened handle is not a regular file");
    }
    if let Some(limit) = max_bytes
        && opened.len() > limit
    {
        return refuse("target-mismatch", "file exceeds authorized byte length");
    }
    file.rewind().map_err(|_| Refusal {
        code: "target-unreadable",
        detail: "cannot rewind opened file".to_owned(),
    })?;
    stream_reader_sha256(file, max_bytes, "opened file")
}

/// Stream SHA-256 and exact byte length of a regular, non-symlink file.
pub fn stream_regular_file_sha256(path: &Path, max_bytes: Option<u64>) -> R<(u64, [u8; 32])> {
    let what = path.display().to_string();
    let (mut file, opened) =
        open_regular_no_follow(path, "target-unreadable", "target-not-regular", &what)?;
    if let Some(limit) = max_bytes
        && opened.len() > limit
    {
        return refuse(
            "target-mismatch",
            format!("{what} exceeds authorized byte length"),
        );
    }
    stream_reader_sha256(&mut file, max_bytes, &what)
}

/// Read a bounded regular non-symlink file into memory.
pub fn read_bounded_regular_file(path: &Path, max_bytes: usize, what: &str) -> R<Vec<u8>> {
    let (file, opened) = open_regular_no_follow(path, "file-unreadable", "file-not-regular", what)?;
    if opened.len() > max_bytes as u64 {
        return refuse(
            "too-large",
            format!("{what} is {} bytes, limit {max_bytes}", opened.len()),
        );
    }
    let mut out = Vec::with_capacity(opened.len().min(max_bytes as u64) as usize);
    file.take(max_bytes as u64 + 1)
        .read_to_end(&mut out)
        .map_err(|_| Refusal {
            code: "file-unreadable",
            detail: format!("cannot read {what}"),
        })?;
    if out.len() > max_bytes {
        return refuse(
            "too-large",
            format!("{what} exceeds limit of {max_bytes} bytes"),
        );
    }
    Ok(out)
}

// ---------------------------------------------------------------- keys (test-only signing)

#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
pub struct SigningKey {
    pair: PqdsaKeyPair,
    pub public_key: Vec<u8>,
    pub kid: Kid,
}

#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
impl SigningKey {
    pub fn from_seed(seed: &[u8]) -> R<SigningKey> {
        if seed.len() != SEED_LEN {
            return refuse(
                "seed-length",
                format!("seed is {} bytes, want {SEED_LEN}", seed.len()),
            );
        }
        let pair = PqdsaKeyPair::from_seed(&ML_DSA_65_SIGNING, seed).map_err(|_| Refusal {
            code: "seed-invalid",
            detail: "seed rejected".into(),
        })?;
        let public_key = pair.public_key().as_ref().to_vec();
        if public_key.len() != PUBLIC_KEY_LEN {
            return refuse(
                "public-key-length",
                "derived public key has the wrong length",
            );
        }
        let kid = kid_of(&public_key);
        Ok(SigningKey {
            pair,
            public_key,
            kid,
        })
    }

    pub fn from_label(label: &str) -> SigningKey {
        let seed = sha256(label.as_bytes());
        Self::from_seed(&seed).expect("valid deterministic test seed")
    }

    pub fn sign_raw(&self, msg: &[u8]) -> R<Vec<u8>> {
        let mut sig = vec![0u8; SIGNATURE_LEN];
        let n = self.pair.sign(msg, &mut sig).map_err(|_| Refusal {
            code: "sign-failed",
            detail: "ML-DSA-65 signing failed".into(),
        })?;
        if n != SIGNATURE_LEN {
            return refuse("sign-failed", "unexpected signature length");
        }
        Ok(sig)
    }
}

#[must_use]
pub fn verify_raw(public_key: &[u8], msg: &[u8], sig: &[u8]) -> bool {
    public_key.len() == PUBLIC_KEY_LEN
        && sig.len() == SIGNATURE_LEN
        && UnparsedPublicKey::new(&ML_DSA_65, public_key)
            .verify(msg, sig)
            .is_ok()
}

// ---------------------------------------------------------------- COSE_Sign1

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sign1 {
    pub protected: Vec<u8>,
    pub kid: Kid,
    pub typ: String,
    pub payload: Vec<u8>,
    pub signature: Vec<u8>,
}

#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
fn protected_header(kid: &Kid, typ: &str) -> Vec<u8> {
    encode(&Value::Map(vec![
        (Value::Uint(1), Value::Nint(ALG_ML_DSA_65_NINT)),
        (Value::Uint(4), Value::Bytes(kid.to_vec())),
        (Value::Uint(16), Value::text(typ)),
    ]))
}

#[must_use]
pub fn sig_structure(protected: &[u8], payload: &[u8]) -> Vec<u8> {
    encode(&Value::Array(vec![
        Value::text("Signature1"),
        Value::Bytes(protected.to_vec()),
        Value::Bytes(Vec::new()),
        Value::Bytes(payload.to_vec()),
    ]))
}

#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
fn sign1_value(key: &SigningKey, typ: &str, payload: &[u8]) -> R<Value> {
    let protected = protected_header(&key.kid, typ);
    let signature = key.sign_raw(&sig_structure(&protected, payload))?;
    Ok(Value::Tag(
        COSE_SIGN1_TAG,
        Box::new(Value::Array(vec![
            Value::Bytes(protected),
            Value::Map(Vec::new()),
            Value::Bytes(payload.to_vec()),
            Value::Bytes(signature),
        ])),
    ))
}

#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
pub fn sign1(key: &SigningKey, typ: &str, payload: &[u8]) -> R<Vec<u8>> {
    Ok(encode(&sign1_value(key, typ, payload)?))
}

fn cbor(bytes: &[u8], max: usize, what: &str) -> R<Value> {
    if bytes.len() > max {
        return refuse(
            "too-large",
            format!("{what} is {} bytes, limit {max}", bytes.len()),
        );
    }
    decode(bytes).map_err(|e| Refusal {
        code: "cbor",
        detail: format!("{what}: {}", e.0),
    })
}

fn parse_sign1_value(v: &Value) -> R<Sign1> {
    let Value::Tag(COSE_SIGN1_TAG, inner) = v else {
        return refuse("cose-shape", "not a tagged COSE_Sign1");
    };
    let Value::Array(items) = inner.as_ref() else {
        return refuse("cose-shape", "COSE_Sign1 is not an array");
    };
    let [
        Value::Bytes(protected),
        Value::Map(unprotected),
        Value::Bytes(payload),
        Value::Bytes(signature),
    ] = items.as_slice()
    else {
        return refuse("cose-shape", "COSE_Sign1 must be [bstr, map, bstr, bstr]");
    };
    if !unprotected.is_empty() {
        return refuse("cose-unprotected", "the unprotected header must be empty");
    }
    if signature.len() != SIGNATURE_LEN {
        return refuse("cose-signature-length", "signature is not 3309 bytes");
    }
    let header = decode(protected).map_err(|e| Refusal {
        code: "cose-protected",
        detail: e.0.into(),
    })?;
    let Value::Map(entries) = header else {
        return refuse("cose-protected", "protected header is not a map");
    };
    let [
        (Value::Uint(1), Value::Nint(alg)),
        (Value::Uint(4), Value::Bytes(kid)),
        (Value::Uint(16), Value::Text(typ)),
    ] = entries.as_slice()
    else {
        return refuse(
            "cose-protected",
            "protected header must be exactly {1: alg, 4: kid, 16: typ}",
        );
    };
    if *alg != ALG_ML_DSA_65_NINT {
        return refuse("cose-alg", "algorithm is not ML-DSA-65 (-49)");
    }
    let kid: Kid = kid.as_slice().try_into().map_err(|_| Refusal {
        code: "cose-kid",
        detail: "kid is not 32 bytes".into(),
    })?;
    Ok(Sign1 {
        protected: protected.clone(),
        kid,
        typ: typ.clone(),
        payload: payload.clone(),
        signature: signature.clone(),
    })
}

pub fn parse_sign1(bytes: &[u8], max: usize, typ: &str) -> R<Sign1> {
    let s = parse_sign1_value(&cbor(bytes, max, "COSE_Sign1")?)?;
    if s.typ != typ {
        return refuse(
            "cose-typ",
            format!("document type is {:?}, want {typ:?}", s.typ),
        );
    }
    Ok(s)
}

/// The signature over this object verifies under `public_key`, whose kid equals the header kid.
pub fn verify_sign1(s: &Sign1, public_key: &[u8]) -> R<()> {
    if kid_of(public_key) != s.kid {
        return refuse("kid-mismatch", "header kid does not name this key");
    }
    if !verify_raw(
        public_key,
        &sig_structure(&s.protected, &s.payload),
        &s.signature,
    ) {
        return refuse("signature-invalid", "ML-DSA-65 signature does not verify");
    }
    Ok(())
}

// ---------------------------------------------------------------- field helpers

struct Fields(Vec<(String, Value)>);

impl Fields {
    fn exact(v: Value, keys: &[&str], what: &str) -> R<Fields> {
        let Value::Map(entries) = v else {
            return refuse("payload-shape", format!("{what} is not a map"));
        };
        let mut out = Vec::with_capacity(entries.len());
        for (k, v) in entries {
            let Value::Text(k) = k else {
                return refuse("payload-shape", format!("{what} has a non-text key"));
            };
            out.push((k, v));
        }
        let mut have: Vec<&str> = out.iter().map(|(k, _)| k.as_str()).collect();
        have.sort_unstable();
        let mut want = keys.to_vec();
        want.sort_unstable();
        if have != want {
            return refuse(
                "payload-fields",
                format!("{what} has keys {have:?}, want exactly {want:?}"),
            );
        }
        Ok(Fields(out))
    }

    fn take(&mut self, key: &str) -> Value {
        let i = self
            .0
            .iter()
            .position(|(k, _)| k == key)
            .expect("checked by exact");
        self.0.swap_remove(i).1
    }

    fn uint(&mut self, key: &str) -> R<u64> {
        match self.take(key) {
            Value::Uint(n) => Ok(n),
            _ => refuse("payload-type", format!("{key} is not an unsigned integer")),
        }
    }

    fn text(&mut self, key: &str) -> R<String> {
        match self.take(key) {
            Value::Text(s) => Ok(s),
            _ => refuse("payload-type", format!("{key} is not text")),
        }
    }

    fn bytes(&mut self, key: &str, len: usize) -> R<Vec<u8>> {
        match self.take(key) {
            Value::Bytes(b) if b.len() == len => Ok(b),
            _ => refuse("payload-type", format!("{key} is not a {len}-byte string")),
        }
    }

    fn kid(&mut self, key: &str) -> R<Kid> {
        Ok(self.bytes(key, 32)?.try_into().expect("32 bytes"))
    }

    fn array(&mut self, key: &str, min: usize, max: usize) -> R<Vec<Value>> {
        match self.take(key) {
            Value::Array(a) if a.len() >= min && a.len() <= max => Ok(a),
            Value::Array(a) => refuse(
                "payload-count",
                format!("{key} has {} items, allowed {min}..={max}", a.len()),
            ),
            _ => refuse("payload-type", format!("{key} is not an array")),
        }
    }
}

#[must_use]
pub fn is_token(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-".contains(c))
}

#[must_use]
pub fn is_target_path(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_PATH_BYTES
        && s.split('/').all(|seg| {
            !seg.is_empty()
                && seg != "."
                && seg != ".."
                && seg
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._+-".contains(&c))
        })
}

fn token(s: String, what: &str) -> R<String> {
    if is_token(&s) {
        Ok(s)
    } else {
        refuse("payload-token", format!("{what} {s:?} is not a token"))
    }
}

fn texts(items: Vec<Value>, what: &str) -> R<Vec<String>> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Value::Text(s) = item else {
            return refuse("payload-type", format!("{what} item is not text"));
        };
        out.push(token(s, what)?);
    }
    strictly_sorted(&out, what)?;
    Ok(out)
}

fn strictly_sorted<T: Ord>(items: &[T], what: &str) -> R<()> {
    if items.windows(2).all(|w| w[0] < w[1]) {
        Ok(())
    } else {
        refuse("payload-order", format!("{what} must be sorted and unique"))
    }
}

#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
fn texts_value(items: &[String]) -> Value {
    Value::Array(items.iter().map(|s| Value::text(s)).collect())
}

// ---------------------------------------------------------------- policy

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    pub product: String,
    pub lanes: Vec<String>,
    pub arches: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicySigner {
    pub kid: Kid,
    pub public_key: Vec<u8>,
    pub role: String,
    pub scopes: Vec<Scope>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    pub root_generation: u64,
    pub root_kid: Kid,
    pub generation: u64,
    pub issued: u64,
    pub expires: u64,
    pub signers: Vec<PolicySigner>,
    pub revoked: Vec<Kid>,
}

impl Policy {
    #[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
    pub fn to_payload(&self) -> Vec<u8> {
        let signers = self
            .signers
            .iter()
            .map(|s| {
                Value::map(vec![
                    ("kid", Value::Bytes(s.kid.to_vec())),
                    ("public_key", Value::Bytes(s.public_key.clone())),
                    ("role", Value::text(&s.role)),
                    (
                        "scopes",
                        Value::Array(
                            s.scopes
                                .iter()
                                .map(|sc| {
                                    Value::map(vec![
                                        ("arches", texts_value(&sc.arches)),
                                        ("lanes", texts_value(&sc.lanes)),
                                        ("product", Value::text(&sc.product)),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                ])
            })
            .collect();
        encode(&Value::map(vec![
            ("v", Value::Uint(1)),
            ("root_generation", Value::Uint(self.root_generation)),
            ("root_kid", Value::Bytes(self.root_kid.to_vec())),
            ("generation", Value::Uint(self.generation)),
            ("issued", Value::Uint(self.issued)),
            ("expires", Value::Uint(self.expires)),
            ("signers", Value::Array(signers)),
            (
                "revoked",
                Value::Array(
                    self.revoked
                        .iter()
                        .map(|k| Value::Bytes(k.to_vec()))
                        .collect(),
                ),
            ),
        ]))
    }

    pub fn from_payload(payload: &[u8]) -> R<Policy> {
        let v = cbor(payload, MAX_POLICY_BYTES, "policy payload")?;
        let mut f = Fields::exact(
            v,
            &[
                "v",
                "root_generation",
                "root_kid",
                "generation",
                "issued",
                "expires",
                "signers",
                "revoked",
            ],
            "policy",
        )?;
        if f.uint("v")? != 1 {
            return refuse("payload-version", "policy v is not 1");
        }
        let root_generation = f.uint("root_generation")?;
        let root_kid = f.kid("root_kid")?;
        let generation = f.uint("generation")?;
        let issued = f.uint("issued")?;
        let expires = f.uint("expires")?;
        if root_generation == 0 || generation == 0 {
            return refuse("payload-range", "generations start at 1");
        }
        if expires <= issued || expires - issued > POLICY_MAX_VALIDITY {
            return refuse(
                "policy-validity",
                "policy validity must be positive and at most 90 days",
            );
        }
        let mut signers = Vec::new();
        for s in f.array("signers", 1, MAX_SIGNERS)? {
            let mut sf = Fields::exact(s, &["kid", "public_key", "role", "scopes"], "signer")?;
            let kid = sf.kid("kid")?;
            let public_key = sf.bytes("public_key", PUBLIC_KEY_LEN)?;
            if kid_of(&public_key) != kid {
                return refuse("signer-kid", "signer kid is not SHA-256 of its public key");
            }
            if kid == root_kid {
                return refuse("signer-is-root", "the root cannot be a policy signer");
            }
            let role = sf.text("role")?;
            if role != "release" {
                return refuse("signer-role", format!("unknown role {role:?}"));
            }
            let mut scopes = Vec::new();
            for sc in sf.array("scopes", 1, MAX_SCOPES)? {
                let mut cf = Fields::exact(sc, &["arches", "lanes", "product"], "scope")?;
                let product = token(cf.text("product")?, "product")?;
                let lanes = texts(cf.array("lanes", 1, MAX_LANES)?, "lanes")?;
                let arches = texts(cf.array("arches", 1, ARCHES.len())?, "arches")?;
                if arches.iter().any(|a| !ARCHES.contains(&a.as_str())) {
                    return refuse("scope-arch", "scope arches must be aarch64 and/or x86_64");
                }
                scopes.push(Scope {
                    product,
                    lanes,
                    arches,
                });
            }
            let products: Vec<&String> = scopes.iter().map(|s| &s.product).collect();
            strictly_sorted(&products, "scopes by product")?;
            signers.push(PolicySigner {
                kid,
                public_key,
                role,
                scopes,
            });
        }
        let kids: Vec<Kid> = signers.iter().map(|s| s.kid).collect();
        strictly_sorted(&kids, "signers by kid")?;
        let mut revoked = Vec::new();
        for r in f.array("revoked", 0, MAX_REVOKED)? {
            let Value::Bytes(b) = r else {
                return refuse("payload-type", "revoked item is not bytes");
            };
            let k: Kid = b.try_into().map_err(|_| Refusal {
                code: "payload-type",
                detail: "revoked kid is not 32 bytes".into(),
            })?;
            if kids.contains(&k) || k == root_kid {
                return refuse(
                    "revoked-overlap",
                    "a revoked kid is also a signer or the root",
                );
            }
            revoked.push(k);
        }
        strictly_sorted(&revoked, "revoked")?;
        Ok(Policy {
            root_generation,
            root_kid,
            generation,
            issued,
            expires,
            signers,
            revoked,
        })
    }

    #[must_use]
    pub fn signer(&self, kid: &Kid) -> Option<&PolicySigner> {
        self.signers.iter().find(|s| &s.kid == kid)
    }
}

// ---------------------------------------------------------------- root and transitions

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    pub generation: u64,
    pub public_key: Vec<u8>,
    pub kid: Kid,
}

impl Root {
    pub fn new(generation: u64, public_key: Vec<u8>) -> R<Root> {
        if generation == 0 {
            return refuse("payload-range", "root generation starts at 1");
        }
        if public_key.len() != PUBLIC_KEY_LEN {
            return refuse("root-length", "root public key is not 1952 bytes");
        }
        let kid = kid_of(&public_key);
        Ok(Root {
            generation,
            public_key,
            kid,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    pub from_generation: u64,
    pub to_generation: u64,
    pub from_kid: Kid,
    pub to_kid: Kid,
    pub to_public_key: Vec<u8>,
    pub issued: u64,
}

impl Transition {
    #[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
    pub fn to_payload(&self) -> Vec<u8> {
        encode(&Value::map(vec![
            ("v", Value::Uint(1)),
            ("from_generation", Value::Uint(self.from_generation)),
            ("to_generation", Value::Uint(self.to_generation)),
            ("from_kid", Value::Bytes(self.from_kid.to_vec())),
            ("to_kid", Value::Bytes(self.to_kid.to_vec())),
            ("to_public_key", Value::Bytes(self.to_public_key.clone())),
            ("issued", Value::Uint(self.issued)),
        ]))
    }

    pub fn from_payload(payload: &[u8]) -> R<Transition> {
        let v = cbor(payload, MAX_TRANSITION_BYTES, "transition payload")?;
        let mut f = Fields::exact(
            v,
            &[
                "v",
                "from_generation",
                "to_generation",
                "from_kid",
                "to_kid",
                "to_public_key",
                "issued",
            ],
            "transition",
        )?;
        if f.uint("v")? != 1 {
            return refuse("payload-version", "transition v is not 1");
        }
        let t = Transition {
            from_generation: f.uint("from_generation")?,
            to_generation: f.uint("to_generation")?,
            from_kid: f.kid("from_kid")?,
            to_kid: f.kid("to_kid")?,
            to_public_key: f.bytes("to_public_key", PUBLIC_KEY_LEN)?,
            issued: f.uint("issued")?,
        };
        if t.from_generation == 0 || t.from_generation.checked_add(1) != Some(t.to_generation) {
            return refuse(
                "transition-generation",
                "to_generation must be from_generation + 1",
            );
        }
        if kid_of(&t.to_public_key) != t.to_kid || t.to_kid == t.from_kid {
            return refuse(
                "transition-kid",
                "to_kid must hash to_public_key and differ from from_kid",
            );
        }
        Ok(t)
    }
}

#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
pub fn sign_transition(old: &SigningKey, new: &SigningKey, t: &Transition) -> R<Vec<u8>> {
    if t.from_kid != old.kid || t.to_kid != new.kid || t.to_public_key != new.public_key {
        return refuse(
            "transition-keys",
            "transition does not name these two roots",
        );
    }
    let payload = t.to_payload();
    Ok(encode(&Value::Array(vec![
        sign1_value(old, TYP_TRANSITION, &payload)?,
        sign1_value(new, TYP_TRANSITION, &payload)?,
    ])))
}

/// Verify one dual-signed sequential transition from `current`, returning the next root.
pub fn verify_transition(bytes: &[u8], current: &Root) -> R<Root> {
    let v = cbor(bytes, MAX_TRANSITION_BYTES, "transition")?;
    let Value::Array(items) = v else {
        return refuse("transition-shape", "transition is not an array");
    };
    let [a, b] = items.as_slice() else {
        return refuse(
            "transition-shape",
            "transition must hold exactly two signatures",
        );
    };
    let (old, new) = (parse_sign1_value(a)?, parse_sign1_value(b)?);
    if old.typ != TYP_TRANSITION || new.typ != TYP_TRANSITION {
        return refuse(
            "cose-typ",
            "transition signatures must carry the transition type",
        );
    }
    if old.payload != new.payload {
        return refuse(
            "transition-payload",
            "the two signatures cover different payloads",
        );
    }
    let t = Transition::from_payload(&old.payload)?;
    if t.from_generation != current.generation || t.from_kid != current.kid {
        return refuse(
            "transition-chain",
            "transition does not start at the trusted root",
        );
    }
    if old.kid != t.from_kid || new.kid != t.to_kid {
        return refuse(
            "transition-signers",
            "signatures are not by from_kid then to_kid",
        );
    }
    verify_sign1(&old, &current.public_key)?;
    verify_sign1(&new, &t.to_public_key)?;
    Root::new(t.to_generation, t.to_public_key)
}

/// Walk `transitions` (complete chain from generation 1, in order) from `start`,
/// skipping entries already below `start.generation` after verifying their shape.
pub fn apply_transitions(start: &Root, transitions: &[Vec<u8>]) -> R<Root> {
    if transitions.len() > MAX_TRANSITIONS {
        return refuse("too-many-transitions", "more than 64 transitions");
    }
    let mut root = start.clone();
    for (expected_from, bytes) in (1u64..).zip(transitions.iter()) {
        let (s, second) = {
            let v = cbor(bytes, MAX_TRANSITION_BYTES, "transition")?;
            let Value::Array(items) = v else {
                return refuse("transition-shape", "transition is not an array");
            };
            let [a, b] = items.as_slice() else {
                return refuse(
                    "transition-shape",
                    "transition must hold exactly two signatures",
                );
            };
            (parse_sign1_value(a)?, parse_sign1_value(b)?)
        };
        if s.typ != TYP_TRANSITION || second.typ != TYP_TRANSITION || s.payload != second.payload {
            return refuse(
                "transition-shape",
                "transition signatures must share type and payload",
            );
        }
        let from = Transition::from_payload(&s.payload)?.from_generation;
        if from != expected_from {
            return refuse(
                "transition-gap",
                format!("transition from {from} where {expected_from} was expected"),
            );
        }
        if from < root.generation {
            continue;
        }
        root = verify_transition(bytes, &root)?;
    }
    Ok(root)
}

/// Authenticate a policy's signature, structure, and root binding without
/// checking `issued` or `expires`.
pub fn authenticate_policy(bytes: &[u8], root: &Root) -> R<Policy> {
    let s = parse_sign1(bytes, MAX_POLICY_BYTES, TYP_POLICY)?;
    if s.kid != root.kid {
        return refuse("policy-root", "policy is not signed by the trusted root");
    }
    verify_sign1(&s, &root.public_key)?;
    let p = Policy::from_payload(&s.payload)?;
    if p.root_kid != root.kid || p.root_generation != root.generation {
        return refuse(
            "policy-root",
            "policy names a different root or root generation",
        );
    }
    Ok(p)
}

pub fn verify_policy(bytes: &[u8], root: &Root, now: u64) -> R<Policy> {
    let p = authenticate_policy(bytes, root)?;
    if p.issued > now.saturating_add(CLOCK_SKEW) {
        return refuse("policy-future", "policy issued in the future");
    }
    if now >= p.expires {
        return refuse("policy-expired", "policy has expired");
    }
    Ok(p)
}

// ---------------------------------------------------------------- offer

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Release {
    pub version: [u64; 3],
    pub revision: u64,
    pub coordinate: String,
}

impl Release {
    #[must_use]
    pub fn new(version: [u64; 3], revision: u64) -> Release {
        let [a, b, c] = version;
        let coordinate = if revision == 0 {
            format!("{a}.{b}.{c}")
        } else {
            format!("{a}.{b}.{c}-r{revision}")
        };
        Release {
            version,
            revision,
            coordinate,
        }
    }

    #[must_use]
    pub fn key(&self) -> ([u64; 3], u64) {
        (self.version, self.revision)
    }

    #[must_use]
    pub fn version_string(&self) -> String {
        let [a, b, c] = self.version;
        format!("{a}.{b}.{c}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub path: String,
    pub kind: String,
    pub arch: String,
    pub length: u64,
    pub sha256: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvisoryRef {
    pub path: String,
    pub length: u64,
    pub sha256: [u8; 32],
    pub sequence: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub product: String,
    pub lane: String,
    pub policy_generation: u64,
    pub sequence: u64,
    pub issued: u64,
    pub expires: u64,
    pub release: Release,
    pub targets: Vec<Target>,
    pub advisories: Vec<AdvisoryRef>,
}

#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
pub fn targets_value(targets: &[Target]) -> Value {
    Value::Array(
        targets
            .iter()
            .map(|t| {
                Value::map(vec![
                    ("path", Value::text(&t.path)),
                    ("kind", Value::text(&t.kind)),
                    ("arch", Value::text(&t.arch)),
                    ("length", Value::Uint(t.length)),
                    ("sha256", Value::Bytes(t.sha256.to_vec())),
                ])
            })
            .collect(),
    )
}

impl Offer {
    #[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
    pub fn to_payload(&self) -> Vec<u8> {
        let [a, b, c] = self.release.version;
        encode(&Value::map(vec![
            ("v", Value::Uint(1)),
            ("product", Value::text(&self.product)),
            ("lane", Value::text(&self.lane)),
            ("policy_generation", Value::Uint(self.policy_generation)),
            ("sequence", Value::Uint(self.sequence)),
            ("issued", Value::Uint(self.issued)),
            ("expires", Value::Uint(self.expires)),
            (
                "release",
                Value::map(vec![
                    ("coordinate", Value::text(&self.release.coordinate)),
                    (
                        "version",
                        Value::Array(vec![Value::Uint(a), Value::Uint(b), Value::Uint(c)]),
                    ),
                    ("revision", Value::Uint(self.release.revision)),
                ]),
            ),
            ("targets", targets_value(&self.targets)),
            (
                "advisories",
                Value::Array(
                    self.advisories
                        .iter()
                        .map(|a| {
                            Value::map(vec![
                                ("path", Value::text(&a.path)),
                                ("length", Value::Uint(a.length)),
                                ("sha256", Value::Bytes(a.sha256.to_vec())),
                                ("sequence", Value::Uint(a.sequence)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]))
    }

    pub fn from_payload(payload: &[u8]) -> R<Offer> {
        let v = cbor(payload, MAX_OFFER_BYTES, "offer payload")?;
        let mut f = Fields::exact(
            v,
            &[
                "v",
                "product",
                "lane",
                "policy_generation",
                "sequence",
                "issued",
                "expires",
                "release",
                "targets",
                "advisories",
            ],
            "offer",
        )?;
        if f.uint("v")? != 1 {
            return refuse("payload-version", "offer v is not 1");
        }
        let product = token(f.text("product")?, "product")?;
        let lane = token(f.text("lane")?, "lane")?;
        let policy_generation = f.uint("policy_generation")?;
        let sequence = f.uint("sequence")?;
        let issued = f.uint("issued")?;
        let expires = f.uint("expires")?;
        if policy_generation == 0 || sequence == 0 {
            return refuse("payload-range", "policy_generation and sequence start at 1");
        }
        if expires <= issued || expires - issued > OFFER_MAX_VALIDITY {
            return refuse(
                "offer-validity",
                "offer validity must be positive and at most 30 days",
            );
        }
        let mut rf = Fields::exact(
            f.take("release"),
            &["coordinate", "version", "revision"],
            "release",
        )?;
        let coordinate = rf.text("coordinate")?;
        let revision = rf.uint("revision")?;
        let version = rf.array("version", 3, 3)?;
        let mut nums = [0u64; 3];
        for (i, n) in version.into_iter().enumerate() {
            let Value::Uint(n) = n else {
                return refuse(
                    "payload-type",
                    "release version item is not an unsigned integer",
                );
            };
            nums[i] = n;
        }
        let release = Release::new(nums, revision);
        if release.coordinate != coordinate {
            return refuse(
                "release-coordinate",
                format!("coordinate {coordinate:?} does not match its numeric tuple"),
            );
        }
        let mut targets = Vec::new();
        for t in f.array("targets", 1, MAX_TARGETS)? {
            let mut tf = Fields::exact(t, &["path", "kind", "arch", "length", "sha256"], "target")?;
            let path = tf.text("path")?;
            if !is_target_path(&path) {
                return refuse(
                    "target-path",
                    format!("target path {path:?} is not a safe relative path"),
                );
            }
            let kind = token(tf.text("kind")?, "kind")?;
            let arch = tf.text("arch")?;
            if arch != "any" && !ARCHES.contains(&arch.as_str()) {
                return refuse("target-arch", format!("unknown arch {arch:?}"));
            }
            let length = tf.uint("length")?;
            let sha256 = tf.bytes("sha256", 32)?.try_into().expect("32 bytes");
            targets.push(Target {
                path,
                kind,
                arch,
                length,
                sha256,
            });
        }
        let paths: Vec<&String> = targets.iter().map(|t| &t.path).collect();
        strictly_sorted(&paths, "targets by path")?;
        let mut advisories = Vec::new();
        for a in f.array("advisories", 0, 1)? {
            let mut af = Fields::exact(a, &["path", "length", "sha256", "sequence"], "advisory")?;
            let path = af.text("path")?;
            if !is_target_path(&path) || paths.contains(&&path) {
                return refuse(
                    "advisory-path",
                    "advisory path is unsafe or repeats a target",
                );
            }
            let length = af.uint("length")?;
            let sha256 = af.bytes("sha256", 32)?.try_into().expect("32 bytes");
            let sequence = af.uint("sequence")?;
            if sequence == 0 {
                return refuse("payload-range", "advisory sequence starts at 1");
            }
            advisories.push(AdvisoryRef {
                path,
                length,
                sha256,
                sequence,
            });
        }
        Ok(Offer {
            product,
            lane,
            policy_generation,
            sequence,
            issued,
            expires,
            release,
            targets,
            advisories,
        })
    }

    #[must_use]
    pub fn find_target(&self, path: &str) -> Option<&Target> {
        self.targets.iter().find(|t| t.path == path)
    }
}

#[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
pub fn sign_offer(leaf: &SigningKey, offer: &Offer) -> R<Vec<u8>> {
    sign1(leaf, TYP_OFFER, &offer.to_payload())
}

/// Authenticate an offer's signature and structure under `policy`, for `(product, lane)`,
/// without the freshness check.
pub fn authenticate_offer(bytes: &[u8], policy: &Policy, product: &str, lane: &str) -> R<Offer> {
    let s = parse_sign1(bytes, MAX_OFFER_BYTES, TYP_OFFER)?;
    if s.kid == policy.root_kid {
        return refuse("offer-signed-by-root", "the root never signs an offer");
    }
    if policy.revoked.contains(&s.kid) {
        return refuse("signer-revoked", "offer signer is revoked");
    }
    let Some(signer) = policy.signer(&s.kid) else {
        return refuse("signer-unknown", "offer signer is not in the policy");
    };
    verify_sign1(&s, &signer.public_key)?;
    let o = Offer::from_payload(&s.payload)?;
    if o.product != product || o.lane != lane {
        return refuse(
            "offer-scope",
            format!(
                "offer is for {}/{}, wanted {product}/{lane}",
                o.product, o.lane
            ),
        );
    }
    let Some(scope) = signer.scopes.iter().find(|sc| sc.product == product) else {
        return refuse("signer-scope", "signer is not authorized for this product");
    };
    if !scope.lanes.iter().any(|l| l == lane) {
        return refuse("signer-scope", "signer is not authorized for this lane");
    }
    for t in &o.targets {
        if t.arch != "any" && !scope.arches.contains(&t.arch) {
            return refuse(
                "signer-scope",
                format!("signer is not authorized for arch {}", t.arch),
            );
        }
    }
    if o.product == PRODUCT_LINUX_TREE && o.release.revision == 0 {
        return refuse(
            "release-coordinate",
            "solstone-linux-tree coordinates carry a recut revision of at least 1",
        );
    }
    if o.policy_generation > policy.generation {
        return refuse(
            "offer-policy-generation",
            "offer names a newer policy than the one verified",
        );
    }
    Ok(o)
}

/// Full offer check: authentic, in scope, and current.
pub fn verify_offer(
    bytes: &[u8],
    policy: &Policy,
    product: &str,
    lane: &str,
    now: u64,
) -> R<Offer> {
    let o = authenticate_offer(bytes, policy, product, lane)?;
    if o.issued > now.saturating_add(CLOCK_SKEW) {
        return refuse("offer-future", "offer issued in the future");
    }
    if now >= o.expires {
        return refuse("offer-expired", "offer has expired");
    }
    Ok(o)
}

/// As [`verify_offer`], for a client on `host_arch`: the signer's grant for the
/// product must include the host. A universal (`any`) target is otherwise exempt
/// from the arch grant, so this is what keeps a grant narrowed to one arch from
/// authorizing the universal file on the other.
pub fn verify_offer_for_host(
    bytes: &[u8],
    policy: &Policy,
    product: &str,
    lane: &str,
    now: u64,
    host_arch: &str,
) -> R<Offer> {
    if !ARCHES.contains(&host_arch) {
        return refuse("host-arch", format!("unknown host arch {host_arch}"));
    }
    let o = verify_offer(bytes, policy, product, lane, now)?;
    let s = parse_sign1(bytes, MAX_OFFER_BYTES, TYP_OFFER)?;
    let granted = policy
        .signer(&s.kid)
        .and_then(|sg| sg.scopes.iter().find(|sc| sc.product == product))
        .is_some_and(|sc| sc.arches.iter().any(|a| a == host_arch));
    if !granted {
        return refuse(
            "signer-scope",
            format!("signer is not authorized for host arch {host_arch}"),
        );
    }
    Ok(o)
}

/// Enforce canonical immutable advisory path: `security/advisories/<sha256>.json`.
pub fn check_advisory_ref_canonical(a: &AdvisoryRef) -> R<()> {
    if a.sequence == 0 {
        return refuse("payload-range", "advisory sequence starts at 1");
    }
    let expected = format!("{ADVISORY_IMMUTABLE_PREFIX}{}.json", hex(&a.sha256));
    if a.path != expected {
        return refuse(
            "advisory-path",
            format!(
                "advisory path {:?} does not match its SHA-256 digest",
                a.path
            ),
        );
    }
    Ok(())
}

/// The exact bytes at `path` match what the offer authorizes.
pub fn check_target_bytes(o: &Offer, path: &str, bytes: &[u8]) -> R<()> {
    check_target_digest(o, path, bytes.len() as u64, &sha256(bytes))
}

/// As [`check_target_bytes`], for a length and SHA-256 computed by streaming.
pub fn check_target_digest(o: &Offer, path: &str, len: u64, sha: &[u8; 32]) -> R<()> {
    let (length, digest) = if let Some(t) = o.targets.iter().find(|t| t.path == path) {
        (t.length, t.sha256)
    } else if let Some(a) = o.advisories.iter().find(|a| a.path == path) {
        (a.length, a.sha256)
    } else {
        return refuse(
            "target-unknown",
            format!("{path} is not authorized by this offer"),
        );
    };
    if len != length || *sha != digest {
        return refuse(
            "target-mismatch",
            format!("{path} does not match its authorized length and SHA-256"),
        );
    }
    Ok(())
}

/// As [`check_target_bytes`], and the target arch is `any` or `host_arch`.
pub fn check_target_bytes_for_arch(o: &Offer, path: &str, host_arch: &str, bytes: &[u8]) -> R<()> {
    if let Some(t) = o.targets.iter().find(|t| t.path == path)
        && t.arch != "any"
        && t.arch != host_arch
    {
        return refuse(
            "target-arch",
            format!("{path} is authorized for {}, not {host_arch}", t.arch),
        );
    }
    check_target_bytes(o, path, bytes)
}

/// Streaming version of [`check_target_bytes_for_arch`] for large archive files.
pub fn check_target_file_for_arch(
    o: &Offer,
    path: &str,
    host_arch: &str,
    file_path: &Path,
) -> R<()> {
    let (length, digest) = if let Some(t) = o.targets.iter().find(|t| t.path == path) {
        if t.arch != "any" && t.arch != host_arch {
            return refuse(
                "target-arch",
                format!("{path} is authorized for {}, not {host_arch}", t.arch),
            );
        }
        (t.length, t.sha256)
    } else if let Some(a) = o.advisories.iter().find(|a| a.path == path) {
        (a.length, a.sha256)
    } else {
        return refuse(
            "target-unknown",
            format!("{path} is not authorized by this offer"),
        );
    };
    let (actual_len, actual_digest) = stream_regular_file_sha256(file_path, Some(length))?;
    let _ = digest;
    check_target_digest(o, path, actual_len, &actual_digest)
}

// ---------------------------------------------------------------- trust bundle

pub struct Bundle {
    pub policy: Vec<u8>,
    pub transitions: Vec<Vec<u8>>,
}

impl Bundle {
    #[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
    pub fn encode(&self) -> Vec<u8> {
        encode(&Value::map(vec![
            ("v", Value::Uint(1)),
            ("policy", Value::Bytes(self.policy.clone())),
            (
                "transitions",
                Value::Array(
                    self.transitions
                        .iter()
                        .map(|t| Value::Bytes(t.clone()))
                        .collect(),
                ),
            ),
        ]))
    }

    pub fn parse(bytes: &[u8]) -> R<Bundle> {
        let v = cbor(bytes, MAX_BUNDLE_BYTES, "trust bundle")?;
        let mut f = Fields::exact(v, &["v", "policy", "transitions"], "bundle")?;
        if f.uint("v")? != 1 {
            return refuse("payload-version", "bundle v is not 1");
        }
        let Value::Bytes(policy) = f.take("policy") else {
            return refuse("payload-type", "bundle policy is not bytes");
        };
        let mut transitions = Vec::new();
        for t in f.array("transitions", 0, MAX_TRANSITIONS)? {
            let Value::Bytes(t) = t else {
                return refuse("payload-type", "bundle transition is not bytes");
            };
            transitions.push(t);
        }
        Ok(Bundle {
            policy,
            transitions,
        })
    }
}

/// Authenticate a trust bundle (root pin -> sequential transitions -> policy
/// signature/structure) without checking policy `issued` or `expires`,
/// returning the raw authenticated policy COSE bytes.
pub fn authenticate_bundle_with_policy_bytes(
    bytes: &[u8],
    pinned: &Root,
) -> R<(Root, Policy, Vec<u8>)> {
    let b = Bundle::parse(bytes)?;
    let root = apply_transitions(pinned, &b.transitions)?;
    let policy = authenticate_policy(&b.policy, &root)?;
    Ok((root, policy, b.policy))
}

/// Root pin -> sequential transitions -> current policy, also returning the raw
/// authenticated policy COSE bytes for exact-byte equality checks.
pub fn verify_bundle_with_policy_bytes(
    bytes: &[u8],
    pinned: &Root,
    now: u64,
) -> R<(Root, Policy, Vec<u8>)> {
    let (root, policy, policy_bytes) = authenticate_bundle_with_policy_bytes(bytes, pinned)?;
    if policy.issued > now.saturating_add(CLOCK_SKEW) {
        return refuse("policy-future", "policy issued in the future");
    }
    if now >= policy.expires {
        return refuse("policy-expired", "policy has expired");
    }
    Ok((root, policy, policy_bytes))
}

#[cfg(test)]
pub fn verify_bundle(bytes: &[u8], pinned: &Root, now: u64) -> R<(Root, Policy)> {
    let (root, policy, _) = verify_bundle_with_policy_bytes(bytes, pinned, now)?;
    Ok((root, policy))
}

#[cfg(test)]
pub fn sign_proof(key: &SigningKey, text: &[u8]) -> R<Vec<u8>> {
    sign1(key, TYP_PROOF, text)
}

#[cfg(test)]
pub fn verify_proof(bytes: &[u8], public_key: &[u8]) -> R<Vec<u8>> {
    let s = parse_sign1(bytes, MAX_PROOF_BYTES, TYP_PROOF)?;
    verify_sign1(&s, public_key)?;
    Ok(s.payload)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn fixture_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/update-auth/vectors")
    }

    fn test_policy(
        root: &SigningKey,
        leaf: &SigningKey,
        generation: u64,
        issued: u64,
        ttl: u64,
    ) -> Policy {
        Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation,
            issued,
            expires: issued + ttl,
            signers: vec![PolicySigner {
                kid: leaf.kid,
                public_key: leaf.public_key.clone(),
                role: "release".to_owned(),
                scopes: vec![Scope {
                    product: PRODUCT_LINUX_TREE.to_owned(),
                    lanes: vec!["release".to_owned()],
                    arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
                }],
            }],
            revoked: Vec::new(),
        }
    }

    fn test_offer(policy_gen: u64, seq: u64, issued: u64, ttl: u64) -> Offer {
        let payload = b"sample-catalogue";
        let adv_bytes = b"sample-advisory";
        let adv_sha = sha256(adv_bytes);
        Offer {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lane: "release".to_owned(),
            policy_generation: policy_gen,
            sequence: seq,
            issued,
            expires: issued + ttl,
            release: Release::new([2, 0, 101], 1),
            targets: vec![Target {
                path: "solstone/release/2.0.101-r1/platform.json".to_owned(),
                kind: "catalogue".to_owned(),
                arch: "any".to_owned(),
                length: payload.len() as u64,
                sha256: sha256(payload),
            }],
            advisories: vec![AdvisoryRef {
                path: format!("security/advisories/{}.json", hex(&adv_sha)),
                length: adv_bytes.len() as u64,
                sha256: adv_sha,
                sequence: 1,
            }],
        }
    }

    #[test]
    fn compiled_production_root_matches_pinned_key_id() {
        let root = compiled_production_root().expect("valid production root pin");
        assert_eq!(root.generation, 1);
        assert_eq!(root.public_key.len(), PUBLIC_KEY_LEN);
        assert_eq!(hex(&root.kid), PRODUCTION_ROOT_KID_HEX);
    }

    fn replay_conformance_fixture(root_dir: &Path) -> (usize, usize) {
        let raw = fs::read(root_dir.join("vectors.json")).expect("read vectors.json");
        let doc: serde_json::Value = serde_json::from_slice(&raw).expect("parse vectors.json");

        let cases = doc["cases"].as_array().expect("cases array");
        assert!(!cases.is_empty());
        for case in cases {
            let name = case["name"].as_str().expect("case name");
            let root_pub = fs::read(root_dir.join(case["root_pub"].as_str().unwrap())).unwrap();
            let root_gen = case["root_generation"].as_u64().unwrap_or(1);
            let root = Root::new(root_gen, root_pub).unwrap();
            let bundle = fs::read(root_dir.join(case["bundle"].as_str().unwrap())).unwrap();
            let now = case["now"].as_u64().unwrap();
            let expect = case["expect"].as_str().unwrap();

            let res: R<()> = (|| {
                let (_r, policy) = verify_bundle(&bundle, &root, now)?;
                if let Some(offer_rel) = case["offer"].as_str() {
                    let offer = fs::read(root_dir.join(offer_rel)).unwrap();
                    let product = case["product"].as_str().unwrap();
                    let lane = case["lane"].as_str().unwrap();
                    verify_offer(&offer, &policy, product, lane, now)?;
                }
                Ok(())
            })();

            if expect == "accept" {
                assert!(res.is_ok(), "case {name} expected accept, got {res:?}");
            } else if let Some(code) = expect.strip_prefix("refuse:") {
                let err = res.expect_err(&format!("case {name} expected refuse:{code}"));
                assert_eq!(err.code, code, "case {name}: {err}");
            } else if expect == "refuse" {
                assert!(res.is_err(), "case {name} expected refuse");
            } else {
                panic!("unknown expect {expect:?} in case {name}");
            }
        }

        let byte_cases = doc["byte_cases"].as_array().expect("byte_cases array");
        assert!(!byte_cases.is_empty());
        for case in byte_cases {
            let name = case["name"].as_str().expect("byte case name");
            let offer_bytes = fs::read(root_dir.join(case["offer"].as_str().unwrap())).unwrap();
            let s = parse_sign1(&offer_bytes, MAX_OFFER_BYTES, TYP_OFFER).unwrap();
            let offer = Offer::from_payload(&s.payload).unwrap();
            let path = case["path"].as_str().unwrap();
            let staged_path = root_dir.join(case["staged"].as_str().unwrap());
            let staged = fs::read(&staged_path).unwrap();
            let expect = case["expect"].as_str().unwrap();
            let res = if let Some(arch) = case["arch"].as_str() {
                check_target_bytes_for_arch(&offer, path, arch, &staged)
                    .and_then(|()| check_target_file_for_arch(&offer, path, arch, &staged_path))
            } else {
                let target_arch = offer
                    .find_target(path)
                    .map(|t| {
                        if t.arch == "any" {
                            "x86_64"
                        } else {
                            t.arch.as_str()
                        }
                    })
                    .unwrap_or("x86_64");
                check_target_bytes(&offer, path, &staged).and_then(|()| {
                    check_target_file_for_arch(&offer, path, target_arch, &staged_path)
                })
            };
            if expect == "accept" {
                assert!(res.is_ok(), "byte case {name} expected accept, got {res:?}");
            } else if let Some(code) = expect.strip_prefix("refuse:") {
                let err = res.expect_err(&format!("byte case {name} expected refuse:{code}"));
                assert_eq!(err.code, code, "byte case {name}: {err}");
            } else {
                assert!(res.is_err(), "byte case {name} expected refuse");
            }
        }

        (cases.len(), byte_cases.len())
    }

    #[test]
    fn public_conformance_fixture_matches_every_case() {
        let (cases, byte_cases) = replay_conformance_fixture(&fixture_dir());
        assert!(cases > 0 && byte_cases > 0);
    }

    #[test]
    fn windows_conformance_fixture_matches_every_case() {
        let windows_dir =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/update-auth/windows");
        let (cases, byte_cases) = replay_conformance_fixture(&windows_dir);
        assert_eq!(cases, 20);
        assert_eq!(byte_cases, 9);
    }

    #[test]
    fn shared_linux_target_requires_the_signing_leaf_to_cover_the_host() {
        let root = SigningKey::from_label("host-root");
        let leaf = SigningKey::from_label("host-leaf");
        let offer = sign_offer(&leaf, &test_offer(1, 1, 100, DAY)).unwrap();
        let mut policy = test_policy(&root, &leaf, 1, 100, DAY);

        for arches in [&ARCHES[..], &ARCHES[..1], &ARCHES[1..]] {
            policy.signers[0].scopes[0].arches = arches.iter().map(|s| (*s).to_owned()).collect();
            verify_offer(&offer, &policy, PRODUCT_LINUX_TREE, "release", 101).unwrap();
            for host in ARCHES {
                let result = verify_offer_for_host(
                    &offer,
                    &policy,
                    PRODUCT_LINUX_TREE,
                    "release",
                    101,
                    host,
                );
                if arches.contains(&host) {
                    result.unwrap();
                } else {
                    assert_eq!(result.unwrap_err().code, "signer-scope");
                }
            }
        }
    }

    #[test]
    fn hard_validity_caps_and_arithmetic_bounds_hold() {
        let root = SigningKey::from_label("cap-root");
        let leaf = SigningKey::from_label("cap-leaf");
        let anchor = Root::new(1, root.public_key.clone()).unwrap();

        // Exact 90d policy and 30d offer accepted, skew == 300 accepted, now == 0 accepted.
        let p_ok = sign1(
            &root,
            TYP_POLICY,
            &test_policy(&root, &leaf, 1, 300, POLICY_MAX_VALIDITY).to_payload(),
        )
        .unwrap();
        let pol = verify_policy(&p_ok, &anchor, 0).expect("skew 300 at now=0 accepted");
        assert_eq!(
            verify_policy(&p_ok, &anchor, 300 + POLICY_MAX_VALIDITY)
                .unwrap_err()
                .code,
            "policy-expired"
        );
        // u64::MAX must not panic on now.saturating_add(CLOCK_SKEW).
        assert_eq!(
            verify_policy(&p_ok, &anchor, u64::MAX).unwrap_err().code,
            "policy-expired"
        );
        // skew == 301 rejected.
        let p_future = sign1(
            &root,
            TYP_POLICY,
            &test_policy(&root, &leaf, 1, 301, POLICY_MAX_VALIDITY).to_payload(),
        )
        .unwrap();
        assert_eq!(
            verify_policy(&p_future, &anchor, 0).unwrap_err().code,
            "policy-future"
        );
        // 90d + 1, zero validity, inverted validity rejected.
        for (issued, expires) in [
            (1000, 1000 + POLICY_MAX_VALIDITY + 1),
            (1000, 1000),
            (1000, 999),
        ] {
            let mut p = test_policy(&root, &leaf, 1, issued, 1);
            p.expires = expires;
            let bytes = sign1(&root, TYP_POLICY, &p.to_payload()).unwrap();
            assert_eq!(
                verify_policy(&bytes, &anchor, issued).unwrap_err().code,
                "policy-validity"
            );
        }

        // Exact 30d offer accepted, 30d + 1 / zero / inverted rejected, now == u64::MAX safe.
        let o_ok = sign_offer(&leaf, &test_offer(1, 1, 300, OFFER_MAX_VALIDITY)).unwrap();
        verify_offer(&o_ok, &pol, PRODUCT_LINUX_TREE, "release", 0).unwrap();
        assert_eq!(
            verify_offer(
                &o_ok,
                &pol,
                PRODUCT_LINUX_TREE,
                "release",
                300 + OFFER_MAX_VALIDITY
            )
            .unwrap_err()
            .code,
            "offer-expired"
        );
        assert_eq!(
            verify_offer(&o_ok, &pol, PRODUCT_LINUX_TREE, "release", u64::MAX)
                .unwrap_err()
                .code,
            "offer-expired"
        );
        let o_future = sign_offer(&leaf, &test_offer(1, 1, 301, OFFER_MAX_VALIDITY)).unwrap();
        assert_eq!(
            verify_offer(&o_future, &pol, PRODUCT_LINUX_TREE, "release", 0)
                .unwrap_err()
                .code,
            "offer-future"
        );
        for (issued, expires) in [
            (1000, 1000 + OFFER_MAX_VALIDITY + 1),
            (1000, 1000),
            (1000, 999),
        ] {
            let mut o = test_offer(1, 1, issued, 1);
            o.expires = expires;
            let bytes = sign_offer(&leaf, &o).unwrap();
            assert_eq!(
                verify_offer(&bytes, &pol, PRODUCT_LINUX_TREE, "release", issued)
                    .unwrap_err()
                    .code,
                "offer-validity"
            );
        }
        // Transition from_generation = u64::MAX must refuse cleanly without overflow.
        let root2 = SigningKey::from_label("cap-root-2");
        let t_max = Transition {
            from_generation: u64::MAX,
            to_generation: 0,
            from_kid: root.kid,
            to_kid: root2.kid,
            to_public_key: root2.public_key.clone(),
            issued: 1000,
        };
        assert_eq!(
            Transition::from_payload(&t_max.to_payload())
                .unwrap_err()
                .code,
            "transition-generation"
        );
    }

    #[test]
    fn root_rotation_chain_and_rollback_and_swapped_sigs() {
        let r1 = SigningKey::from_label("rot-r1");
        let r2 = SigningKey::from_label("rot-r2");
        let r3 = SigningKey::from_label("rot-r3");
        let leaf = SigningKey::from_label("rot-leaf");
        let a1 = Root::new(1, r1.public_key.clone()).unwrap();

        let t12 = sign_transition(
            &r1,
            &r2,
            &Transition {
                from_generation: 1,
                to_generation: 2,
                from_kid: r1.kid,
                to_kid: r2.kid,
                to_public_key: r2.public_key.clone(),
                issued: 100,
            },
        )
        .unwrap();
        let t23 = sign_transition(
            &r2,
            &r3,
            &Transition {
                from_generation: 2,
                to_generation: 3,
                from_kid: r2.kid,
                to_kid: r3.kid,
                to_public_key: r3.public_key.clone(),
                issued: 200,
            },
        )
        .unwrap();
        let mut p3 = test_policy(&r3, &leaf, 3, 300, DAY);
        p3.root_generation = 3;
        let p3_bytes = sign1(&r3, TYP_POLICY, &p3.to_payload()).unwrap();
        let b3 = Bundle {
            policy: p3_bytes.clone(),
            transitions: vec![t12.clone(), t23.clone()],
        }
        .encode();
        let (final_root, pol) = verify_bundle(&b3, &a1, 350).unwrap();
        assert_eq!(final_root.generation, 3);
        assert_eq!(final_root.kid, r3.kid);
        assert_eq!(pol.generation, 3);

        // Superseded intermediate root2 cannot sign a policy when transitions reach gen 3.
        let mut p2 = test_policy(&r2, &leaf, 4, 300, DAY);
        p2.root_generation = 2;
        let p2_bytes = sign1(&r2, TYP_POLICY, &p2.to_payload()).unwrap();
        let bad_intermediate = Bundle {
            policy: p2_bytes,
            transitions: vec![t12.clone(), t23],
        }
        .encode();
        assert_eq!(
            verify_bundle(&bad_intermediate, &a1, 350).unwrap_err().code,
            "policy-root"
        );

        // Starting from persisted gen-2 root refuses rollback to gen-1 root policy.
        let a2 = Root::new(2, r2.public_key.clone()).unwrap();
        let p1_bytes = sign1(
            &r1,
            TYP_POLICY,
            &test_policy(&r1, &leaf, 1, 300, DAY).to_payload(),
        )
        .unwrap();
        let rollback = Bundle {
            policy: p1_bytes,
            transitions: vec![],
        }
        .encode();
        assert_eq!(
            verify_bundle(&rollback, &a2, 350).unwrap_err().code,
            "policy-root"
        );

        // Swapped signature order [new, old] is refused.
        let t_payload = Transition {
            from_generation: 1,
            to_generation: 2,
            from_kid: r1.kid,
            to_kid: r2.kid,
            to_public_key: r2.public_key.clone(),
            issued: 100,
        }
        .to_payload();
        let swapped = encode(&Value::Array(vec![
            sign1_value(&r2, TYP_TRANSITION, &t_payload).unwrap(),
            sign1_value(&r1, TYP_TRANSITION, &t_payload).unwrap(),
        ]));
        assert_eq!(
            verify_transition(&swapped, &a1).unwrap_err().code,
            "transition-signers"
        );

        // Skipped generation 1 -> 3 is refused.
        let skip = sign_transition(
            &r1,
            &r3,
            &Transition {
                from_generation: 1,
                to_generation: 3,
                from_kid: r1.kid,
                to_kid: r3.kid,
                to_public_key: r3.public_key.clone(),
                issued: 100,
            },
        )
        .unwrap();
        assert_eq!(
            verify_transition(&skip, &a1).unwrap_err().code,
            "transition-generation"
        );

        // Malformed skipped historical entry (single sig) is refused even from gen 2.
        let bad_hist = encode(&Value::Array(vec![
            sign1_value(&r1, TYP_TRANSITION, &t_payload).unwrap(),
        ]));
        assert_eq!(
            apply_transitions(&a2, &[bad_hist]).unwrap_err().code,
            "transition-shape"
        );

        // Ceremony proof does not verify as policy/offer/transition.
        let proof = sign_proof(&r1, b"ceremony").unwrap();
        assert_eq!(verify_proof(&proof, &r1.public_key).unwrap(), b"ceremony");
        assert_eq!(
            verify_policy(&proof, &a1, 350).unwrap_err().code,
            "cose-typ"
        );
    }

    #[test]
    fn revoked_overlap_quiet_removal_arch_check_and_tag_errors() {
        let root = SigningKey::from_label("pol-root");
        let leaf1 = SigningKey::from_label("pol-leaf1");
        let leaf2 = SigningKey::from_label("pol-leaf2");
        let anchor = Root::new(1, root.public_key.clone()).unwrap();

        // Revoked overlapping active signer or root is refused.
        let mut overlap = test_policy(&root, &leaf1, 1, 100, DAY);
        overlap.revoked = vec![leaf1.kid];
        assert_eq!(
            Policy::from_payload(&overlap.to_payload())
                .unwrap_err()
                .code,
            "revoked-overlap"
        );
        overlap.revoked = vec![root.kid];
        assert_eq!(
            Policy::from_payload(&overlap.to_payload())
                .unwrap_err()
                .code,
            "revoked-overlap"
        );

        // Quiet removal (removed from signers without revoked entry) -> signer-unknown.
        let p2_bytes = sign1(
            &root,
            TYP_POLICY,
            &test_policy(&root, &leaf2, 2, 100, DAY).to_payload(),
        )
        .unwrap();
        let p2 = verify_policy(&p2_bytes, &anchor, 150).unwrap();
        let o1 = sign_offer(&leaf1, &test_offer(1, 1, 100, DAY)).unwrap();
        assert_eq!(
            verify_offer(&o1, &p2, PRODUCT_LINUX_TREE, "release", 150)
                .unwrap_err()
                .code,
            "signer-unknown"
        );

        // Wrong arch rejected by check_target_bytes_for_arch and single-arch scope rejected.
        let mut o_arch = test_offer(2, 2, 100, DAY);
        o_arch.targets.push(Target {
            path: "solstone/release/2.0.101-r1/pkg-x86.tar.gz".to_owned(),
            kind: "archive".to_owned(),
            arch: "x86_64".to_owned(),
            length: 3,
            sha256: sha256(b"abc"),
        });
        o_arch.targets.sort_by(|a, b| a.path.cmp(&b.path));
        assert_eq!(
            check_target_bytes_for_arch(
                &o_arch,
                "solstone/release/2.0.101-r1/pkg-x86.tar.gz",
                "aarch64",
                b"abc"
            )
            .unwrap_err()
            .code,
            "target-arch"
        );

        // Non-18 outer tag rejected.
        let bad_tag = encode(&Value::Tag(99, Box::new(Value::Uint(1))));
        assert_eq!(
            parse_sign1(&bad_tag, 1024, TYP_OFFER).unwrap_err().code,
            "cose-shape"
        );

        // Canonical advisory path check refuses mismatched digest filename.
        let bad_adv = AdvisoryRef {
            path: "security/advisories/0000000000000000000000000000000000000000000000000000000000000000.json"
                .to_owned(),
            length: 3,
            sha256: sha256(b"xyz"),
            sequence: 1,
        };
        assert_eq!(
            check_advisory_ref_canonical(&bad_adv).unwrap_err().code,
            "advisory-path"
        );
    }

    #[cfg(not(feature = "update-test-origin"))]
    #[test]
    fn default_build_ignores_test_override_env_vars() {
        // Without update-test-origin, active_root_pin, current_now_unix, and
        // update_origin stay pinned even when override values are supplied.
        let fake_root = SigningKey::from_label("ignored-override-root");
        let fake_hex = hex(&fake_root.public_key);
        let root_from_override = active_root_pin_from(Some(&fake_hex)).unwrap();
        assert_eq!(hex(&root_from_override.kid), PRODUCTION_ROOT_KID_HEX);
        let root = active_root_pin().unwrap();
        assert_eq!(hex(&root.kid), PRODUCTION_ROOT_KID_HEX);
        assert_eq!(
            crate::fetch::update_origin(),
            (
                crate::fetch::UPDATE_ORIGIN.to_owned(),
                crate::fetch::NATIVE_HOST
            )
        );
        assert!(current_now_unix_from(Some("12345")) > 1_700_000_000);
        assert!(current_now_unix() > 1_700_000_000);
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod full_tests {
    #[cfg(not(feature = "update-test-origin"))]
    use super::{
        PRODUCTION_ROOT_KID_HEX, PUBLIC_KEY_LEN, SigningKey, active_root_pin, current_now_unix, hex,
    };

    #[cfg(not(feature = "update-test-origin"))]
    #[test]
    fn default_build_subprocess_ignores_process_override_env_vars() {
        const CHILD_GUARD: &str = "SOLSTONE_UPDATE_ENV_IGNORE_CHILD";
        if std::env::var_os(CHILD_GUARD).is_some() {
            assert_eq!(
                std::env::var("SOLSTONE_UPDATE_TEST_NOW_UNIX").as_deref(),
                Ok("12345")
            );
            assert_eq!(
                std::env::var("SOLSTONE_UPDATE_TEST_PQ_ROOT_PUB")
                    .map(|v| v.len())
                    .unwrap_or(0),
                PUBLIC_KEY_LEN * 2
            );
            let root = active_root_pin().unwrap();
            assert_eq!(hex(&root.kid), PRODUCTION_ROOT_KID_HEX);
            assert!(current_now_unix() > 1_700_000_000);
            return;
        }
        let fake_root = SigningKey::from_label("ignored-subprocess-root");
        let exe = std::env::current_exe().expect("current test binary");
        let status = std::process::Command::new(exe)
            .arg("--exact")
            .arg("auth::profile::full_tests::default_build_subprocess_ignores_process_override_env_vars")
            .arg("--nocapture")
            .env(CHILD_GUARD, "1")
            .env(
                "SOLSTONE_UPDATE_TEST_PQ_ROOT_PUB",
                hex(&fake_root.public_key),
            )
            .env("SOLSTONE_UPDATE_TEST_NOW_UNIX", "12345")
            .status()
            .expect("spawn child test");
        assert!(status.success(), "child assertion failed: {status}");
    }
}
