// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Strict DASL CIDv1, deterministic CBOR (DRISL), ATProto JSON-to-IPLD
//! conversion, and CAR v1 (`.tile`) parsing and encoding.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine as _;
use cid::Cid;
use data_encoding::BASE32_NOPAD;
use ipld_core::ipld::Ipld;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::error::{TileError, TileReasonCode};
use crate::{MAX_ASSET_BYTES, MAX_DRISL_DEPTH, MAX_MANIFEST_BYTES};

/// Exact byte length of every DASL CIDv1 (`[0x01, codec, 0x12, 0x20, sha256[32]]`).
pub const DASL_CID_BYTES: usize = 36;
/// Exact string length of a base32-lower-nopad DASL CIDv1 (`'b'` + 58 chars).
pub const DASL_CID_STR_LEN: usize = 59;

/// Supported DASL multicodec identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CidCodec {
    Raw = 0x55,
    Drisl = 0x71,
}

impl CidCodec {
    fn from_byte(b: u8) -> Option<Self> {
        match b {
            0x55 => Some(Self::Raw),
            0x71 => Some(Self::Drisl),
            _ => None,
        }
    }
}

/// A strictly validated 36-byte DASL CIDv1 (`sha2-256`, raw `0x55` or DRISL `0x71`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DaslCid {
    bytes: [u8; DASL_CID_BYTES],
}

impl DaslCid {
    /// Parse and strictly validate a 36-byte binary DASL CIDv1.
    pub fn from_bytes(raw: &[u8]) -> Result<Self, TileError> {
        if raw.len() != DASL_CID_BYTES {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                format!("CID must be {DASL_CID_BYTES} bytes, got {}", raw.len()),
            ));
        }
        if raw[0] != 0x01
            || CidCodec::from_byte(raw[1]).is_none()
            || raw[2] != 0x12
            || raw[3] != 0x20
        {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "CID is not a DASL CIDv1 (raw 0x55 or drisl 0x71, sha2-256)",
            ));
        }
        let mut bytes = [0u8; DASL_CID_BYTES];
        bytes.copy_from_slice(raw);
        Ok(Self { bytes })
    }

    /// Parse and strictly validate a 59-char lowercase base32-nopad DASL CIDv1 string.
    pub fn parse_str(text: &str) -> Result<Self, TileError> {
        if text.len() != DASL_CID_STR_LEN || !text.starts_with('b') {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "invalid DASL CID string length or multibase prefix",
            ));
        }
        let rest = &text.as_bytes()[1..];
        if !rest.iter().all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7')) {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "DASL CID string must be lowercase RFC 4648 base32 without padding",
            ));
        }
        let upper: Vec<u8> = rest.iter().map(u8::to_ascii_uppercase).collect();
        let decoded = BASE32_NOPAD.decode(&upper).map_err(|_| {
            TileError::new(TileReasonCode::InvalidDrisl, "invalid base32 CID encoding")
        })?;
        Self::from_bytes(&decoded)
    }

    /// Compute a DASL CIDv1 for `data` under `codec`.
    #[must_use]
    pub fn compute(codec: CidCodec, data: &[u8]) -> Self {
        let digest = Sha256::digest(data);
        let mut bytes = [0u8; DASL_CID_BYTES];
        bytes[0] = 0x01;
        bytes[1] = codec as u8;
        bytes[2] = 0x12;
        bytes[3] = 0x20;
        bytes[4..].copy_from_slice(&digest);
        Self { bytes }
    }

    /// Convert from an `ipld_core::cid::Cid` while enforcing DASL constraints.
    pub fn from_ipld_cid(cid: &Cid) -> Result<Self, TileError> {
        Self::from_bytes(&cid.to_bytes())
    }

    /// Convert into an `ipld_core::cid::Cid` for DAG-CBOR serialization.
    #[must_use]
    pub fn to_ipld_cid(self) -> Cid {
        Cid::try_from(self.bytes.as_slice()).expect("validated 36-byte CIDv1")
    }

    #[must_use]
    pub const fn codec(self) -> CidCodec {
        match self.bytes[1] {
            0x55 => CidCodec::Raw,
            _ => CidCodec::Drisl,
        }
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; DASL_CID_BYTES] {
        &self.bytes
    }

    /// Canonical lowercase `'b' + base32nopad` string (always 59 ASCII bytes).
    #[must_use]
    pub fn to_canonical_string(self) -> String {
        let mut out = String::with_capacity(DASL_CID_STR_LEN);
        out.push('b');
        let encoded = BASE32_NOPAD.encode(&self.bytes);
        out.push_str(&encoded.to_ascii_lowercase());
        out
    }
}

/// Compute canonical `0x55` raw DASL CIDv1 for raw asset bytes.
#[must_use]
pub fn raw_cid(data: &[u8]) -> DaslCid {
    DaslCid::compute(CidCodec::Raw, data)
}

/// Compute canonical `0x71` DRISL DASL CIDv1 for canonical DAG-CBOR bytes.
#[must_use]
pub fn drisl_cid(canonical_drisl: &[u8]) -> DaslCid {
    DaslCid::compute(CidCodec::Drisl, canonical_drisl)
}

/// Validate a string is a canonical DASL CIDv1 with the required codec.
pub fn parse_cid_with_codec(text: &str, expected: CidCodec) -> Result<DaslCid, TileError> {
    let cid = DaslCid::parse_str(text)?;
    if cid.codec() != expected {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "unexpected CID codec",
        ));
    }
    Ok(cid)
}

/// Encode an `Ipld` value to canonical DRISL bytes and verify strict DRISL compliance.
pub fn encode_drisl(value: &Ipld) -> Result<Vec<u8>, TileError> {
    check_ipld_constraints(value, 0, true)?;
    let bytes = serde_ipld_dagcbor::to_vec(value)
        .map_err(|e| TileError::new(TileReasonCode::InvalidDrisl, format!("DRISL encode: {e}")))?;
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(TileError::new(
            TileReasonCode::PackageTooLarge,
            format!("manifest exceeds {MAX_MANIFEST_BYTES} bytes"),
        ));
    }
    validate_drisl_wire(&bytes)?;
    Ok(bytes)
}

/// Strictly validate canonical DRISL bytes (RFC 8949 core deterministic CBOR +
/// DASL Tag 42 CIDv1 rules) and decode into `Ipld`, confirming byte-exact
/// round-trip equality.
pub fn validate_and_decode_drisl(bytes: &[u8]) -> Result<Ipld, TileError> {
    if bytes.is_empty() {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "empty DRISL payload",
        ));
    }
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(TileError::new(
            TileReasonCode::PackageTooLarge,
            format!("manifest exceeds {MAX_MANIFEST_BYTES} bytes"),
        ));
    }
    validate_drisl_wire(bytes)?;
    let decoded: Ipld = serde_ipld_dagcbor::from_slice(bytes)
        .map_err(|e| TileError::new(TileReasonCode::InvalidDrisl, format!("DRISL decode: {e}")))?;
    check_ipld_constraints(&decoded, 0, true)?;
    let reencoded = serde_ipld_dagcbor::to_vec(&decoded).map_err(|e| {
        TileError::new(
            TileReasonCode::InvalidDrisl,
            format!("DRISL re-encode: {e}"),
        )
    })?;
    if reencoded != bytes {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "DRISL bytes are not in canonical deterministic order",
        ));
    }
    Ok(decoded)
}

fn check_ipld_constraints(value: &Ipld, depth: usize, allow_f64: bool) -> Result<(), TileError> {
    if depth > MAX_DRISL_DEPTH {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "DRISL nesting depth exceeded",
        ));
    }
    match value {
        Ipld::Null | Ipld::Bool(_) | Ipld::Integer(_) | Ipld::Bytes(_) | Ipld::String(_) => Ok(()),
        Ipld::Float(f) => {
            if !allow_f64 || !f.is_finite() || (*f == 0.0 && f.is_sign_negative()) {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "forbidden floating-point value in DRISL",
                ));
            }
            Ok(())
        }
        Ipld::Link(cid) => {
            DaslCid::from_ipld_cid(cid)?;
            Ok(())
        }
        Ipld::List(items) => {
            for item in items {
                check_ipld_constraints(item, depth + 1, allow_f64)?;
            }
            Ok(())
        }
        Ipld::Map(map) => {
            for v in map.values() {
                check_ipld_constraints(v, depth + 1, allow_f64)?;
            }
            Ok(())
        }
    }
}

/// Convert an ATProto JSON record value (with `{"$link": cid}` and
/// `{"$bytes": b64}`) into `Ipld`, preserving `{"$type": "blob", ...}` maps
/// intact and rejecting all floating-point numbers.
pub fn atproto_json_to_ipld(value: &Value) -> Result<Ipld, TileError> {
    atproto_json_to_ipld_depth(value, 0)
}

fn atproto_json_to_ipld_depth(value: &Value, depth: usize) -> Result<Ipld, TileError> {
    if depth > MAX_DRISL_DEPTH {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "ATProto record nesting depth exceeded",
        ));
    }
    match value {
        Value::Null => Ok(Ipld::Null),
        Value::Bool(b) => Ok(Ipld::Bool(*b)),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(Ipld::Integer(i128::from(i)))
            } else if let Some(u) = n.as_u64() {
                Ok(Ipld::Integer(i128::from(u)))
            } else {
                Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "floating-point numbers are forbidden in ATProto records",
                ))
            }
        }
        Value::String(s) => Ok(Ipld::String(s.clone())),
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(atproto_json_to_ipld_depth(item, depth + 1)?);
            }
            Ok(Ipld::List(out))
        }
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(link) = map.get("$link").and_then(Value::as_str) {
                    let cid = DaslCid::parse_str(link)?;
                    return Ok(Ipld::Link(cid.to_ipld_cid()));
                }
                if let Some(b64) = map.get("$bytes").and_then(Value::as_str) {
                    let raw = base64::engine::general_purpose::STANDARD_NO_PAD
                        .decode(b64)
                        .or_else(|_| base64::engine::general_purpose::STANDARD.decode(b64))
                        .map_err(|_| {
                            TileError::new(TileReasonCode::InvalidDrisl, "invalid base64 in $bytes")
                        })?;
                    return Ok(Ipld::Bytes(raw));
                }
            }
            let mut out = BTreeMap::new();
            for (k, v) in map {
                out.insert(k.clone(), atproto_json_to_ipld_depth(v, depth + 1)?);
            }
            Ok(Ipld::Map(out))
        }
    }
}

/// Wire-level strict RFC 8949 core deterministic CBOR + DRISL validator.
fn validate_drisl_wire(bytes: &[u8]) -> Result<(), TileError> {
    let mut pos = 0usize;
    validate_cbor_item(bytes, &mut pos, 0)?;
    if pos != bytes.len() {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "trailing bytes after DRISL value",
        ));
    }
    Ok(())
}

fn read_byte(bytes: &[u8], pos: &mut usize) -> Result<u8, TileError> {
    let b = *bytes
        .get(*pos)
        .ok_or_else(|| TileError::new(TileReasonCode::InvalidDrisl, "truncated CBOR input"))?;
    *pos += 1;
    Ok(b)
}

fn read_exact_slice<'a>(
    bytes: &'a [u8],
    pos: &mut usize,
    len: usize,
) -> Result<&'a [u8], TileError> {
    let end = pos
        .checked_add(len)
        .ok_or_else(|| TileError::new(TileReasonCode::InvalidDrisl, "CBOR length overflow"))?;
    if end > bytes.len() {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "truncated CBOR slice",
        ));
    }
    let slice = &bytes[*pos..end];
    *pos = end;
    Ok(slice)
}

fn read_canonical_arg(bytes: &[u8], pos: &mut usize, addl: u8) -> Result<u64, TileError> {
    match addl {
        0..=23 => Ok(u64::from(addl)),
        24 => {
            let v = u64::from(read_byte(bytes, pos)?);
            if v < 24 {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "non-minimal 1-byte CBOR integer",
                ));
            }
            Ok(v)
        }
        25 => {
            let s = read_exact_slice(bytes, pos, 2)?;
            let v = u64::from(u16::from_be_bytes([s[0], s[1]]));
            if v <= u64::from(u8::MAX) {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "non-minimal 2-byte CBOR integer",
                ));
            }
            Ok(v)
        }
        26 => {
            let s = read_exact_slice(bytes, pos, 4)?;
            let v = u64::from(u32::from_be_bytes([s[0], s[1], s[2], s[3]]));
            if v <= u64::from(u16::MAX) {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "non-minimal 4-byte CBOR integer",
                ));
            }
            Ok(v)
        }
        27 => {
            let s = read_exact_slice(bytes, pos, 8)?;
            let v = u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]);
            if v <= u64::from(u32::MAX) {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "non-minimal 8-byte CBOR integer",
                ));
            }
            Ok(v)
        }
        _ => Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "indefinite or reserved CBOR additional info",
        )),
    }
}

fn validate_cbor_item(bytes: &[u8], pos: &mut usize, depth: usize) -> Result<(), TileError> {
    if depth > MAX_DRISL_DEPTH {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "CBOR nesting depth exceeded",
        ));
    }
    let head = read_byte(bytes, pos)?;
    let major = head >> 5;
    let addl = head & 0x1f;
    match major {
        0 | 1 => {
            let _ = read_canonical_arg(bytes, pos, addl)?;
            Ok(())
        }
        2 => {
            let len = usize::try_from(read_canonical_arg(bytes, pos, addl)?).map_err(|_| {
                TileError::new(TileReasonCode::InvalidDrisl, "byte string too long")
            })?;
            let _ = read_exact_slice(bytes, pos, len)?;
            Ok(())
        }
        3 => {
            let len = usize::try_from(read_canonical_arg(bytes, pos, addl)?).map_err(|_| {
                TileError::new(TileReasonCode::InvalidDrisl, "text string too long")
            })?;
            let slice = read_exact_slice(bytes, pos, len)?;
            std::str::from_utf8(slice).map_err(|_| {
                TileError::new(TileReasonCode::InvalidDrisl, "invalid UTF-8 in CBOR text")
            })?;
            Ok(())
        }
        4 => {
            let count = usize::try_from(read_canonical_arg(bytes, pos, addl)?)
                .map_err(|_| TileError::new(TileReasonCode::InvalidDrisl, "array too long"))?;
            for _ in 0..count {
                validate_cbor_item(bytes, pos, depth + 1)?;
            }
            Ok(())
        }
        5 => {
            let count = usize::try_from(read_canonical_arg(bytes, pos, addl)?)
                .map_err(|_| TileError::new(TileReasonCode::InvalidDrisl, "map too long"))?;
            let mut prev_key: Option<&[u8]> = None;
            for _ in 0..count {
                let kh = read_byte(bytes, pos)?;
                if (kh >> 5) != 3 {
                    return Err(TileError::new(
                        TileReasonCode::InvalidDrisl,
                        "DRISL map keys must be text strings",
                    ));
                }
                let klen =
                    usize::try_from(read_canonical_arg(bytes, pos, kh & 0x1f)?).map_err(|_| {
                        TileError::new(TileReasonCode::InvalidDrisl, "map key too long")
                    })?;
                let key = read_exact_slice(bytes, pos, klen)?;
                std::str::from_utf8(key).map_err(|_| {
                    TileError::new(TileReasonCode::InvalidDrisl, "invalid UTF-8 map key")
                })?;
                if let Some(prev) = prev_key {
                    // RFC 8949 / DAG-CBOR key order: byte length first, then raw bytes.
                    let ord = (prev.len(), prev).cmp(&(key.len(), key));
                    if ord != std::cmp::Ordering::Less {
                        return Err(TileError::new(
                            TileReasonCode::InvalidDrisl,
                            "DRISL map keys must be unique and sorted in deterministic order",
                        ));
                    }
                }
                prev_key = Some(key);
                validate_cbor_item(bytes, pos, depth + 1)?;
            }
            Ok(())
        }
        6 => {
            let tag = read_canonical_arg(bytes, pos, addl)?;
            if tag != 42 {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    format!("forbidden CBOR tag {tag}; only tag 42 is allowed"),
                ));
            }
            let bh = read_byte(bytes, pos)?;
            if (bh >> 5) != 2 {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "CBOR tag 42 payload must be a byte string",
                ));
            }
            let blen =
                usize::try_from(read_canonical_arg(bytes, pos, bh & 0x1f)?).map_err(|_| {
                    TileError::new(TileReasonCode::InvalidDrisl, "tag 42 length invalid")
                })?;
            if blen != DASL_CID_BYTES + 1 {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "CBOR tag 42 CID must be 37 bytes (0x00 + 36-byte DASL CIDv1)",
                ));
            }
            let payload = read_exact_slice(bytes, pos, blen)?;
            if payload[0] != 0x00 {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "CBOR tag 42 payload must start with multibase 0x00 byte",
                ));
            }
            DaslCid::from_bytes(&payload[1..])?;
            Ok(())
        }
        7 => match addl {
            20..=22 => Ok(()), // false, true, null
            27 => {
                let s = read_exact_slice(bytes, pos, 8)?;
                let bits = u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]);
                let val = f64::from_bits(bits);
                if !val.is_finite() || (val == 0.0 && val.is_sign_negative()) {
                    return Err(TileError::new(
                        TileReasonCode::InvalidDrisl,
                        "forbidden float64 (NaN, Inf, or -0.0) in DRISL",
                    ));
                }
                Ok(())
            }
            _ => Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "forbidden CBOR simple value or non-float64 float in DRISL",
            )),
        },
        _ => unreachable!(),
    }
}

/// Read a minimal unsigned LEB128 varint (at most 9 bytes, rejecting overlong
/// encodings such as `[0x80, 0x00]`).
pub fn read_minimal_uvarint(bytes: &[u8], pos: &mut usize) -> Result<u64, TileError> {
    let mut value: u64 = 0;
    for i in 0..9usize {
        let b = *bytes
            .get(*pos)
            .ok_or_else(|| TileError::new(TileReasonCode::InvalidCar, "truncated varint"))?;
        *pos += 1;
        let low = u64::from(b & 0x7f);
        if i > 0 && b == 0 {
            return Err(TileError::new(
                TileReasonCode::InvalidCar,
                "overlong non-minimal varint",
            ));
        }
        value |= low
            .checked_shl((i * 7) as u32)
            .ok_or_else(|| TileError::new(TileReasonCode::InvalidCar, "varint shift overflow"))?;
        if (b & 0x80) == 0 {
            return Ok(value);
        }
    }
    Err(TileError::new(
        TileReasonCode::InvalidCar,
        "varint exceeds 9 bytes",
    ))
}

/// Encode a `u64` as minimal unsigned LEB128 into `out`.
pub fn write_uvarint(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Decoded and hash-verified CAR v1 `.tile` container before manifest field validation.
#[derive(Debug)]
pub struct ParsedCar {
    pub manifest_cid: DaslCid,
    pub manifest_bytes: Vec<u8>,
    pub manifest_ipld: Ipld,
    pub inline_header: bool,
    pub raw_blocks: BTreeMap<DaslCid, Vec<u8>>,
}

/// Parse and cryptographically verify a CAR v1 `.tile` byte slice under the
/// given `max_total_bytes` streaming unique-raw pre-check budget (full per-path
/// total accounting runs in `validate_ipld_manifest_with_blobs`).
pub fn parse_car_v1(bytes: &[u8], max_total_bytes: u64) -> Result<ParsedCar, TileError> {
    if bytes.is_empty() {
        return Err(TileError::new(
            TileReasonCode::InvalidCar,
            "empty .tile file",
        ));
    }
    let mut pos = 0usize;
    let header_len_u64 = read_minimal_uvarint(bytes, &mut pos)?;
    if header_len_u64 == 0 {
        return Err(TileError::new(
            TileReasonCode::InvalidCar,
            "zero-length CAR header",
        ));
    }
    let header_len = usize::try_from(header_len_u64).map_err(|_| {
        TileError::new(
            TileReasonCode::PackageTooLarge,
            "CAR header length overflow",
        )
    })?;
    if header_len > MAX_MANIFEST_BYTES {
        return Err(TileError::new(
            TileReasonCode::PackageTooLarge,
            format!("CAR header exceeds {MAX_MANIFEST_BYTES} bytes"),
        ));
    }
    let header_end = pos
        .checked_add(header_len)
        .filter(|&e| e <= bytes.len())
        .ok_or_else(|| TileError::new(TileReasonCode::InvalidCar, "truncated CAR header"))?;
    let header_bytes = &bytes[pos..header_end];
    pos = header_end;

    let header_ipld = validate_and_decode_drisl(header_bytes)?;
    let Ipld::Map(ref header_map) = header_ipld else {
        return Err(TileError::new(
            TileReasonCode::InvalidCar,
            "CAR header must be a DRISL map",
        ));
    };
    match header_map.get("version") {
        Some(Ipld::Integer(1)) => {}
        _ => {
            return Err(TileError::new(
                TileReasonCode::InvalidCar,
                "CAR header must declare version == 1",
            ));
        }
    }
    let Some(Ipld::List(roots)) = header_map.get("roots") else {
        return Err(TileError::new(
            TileReasonCode::InvalidCar,
            "CAR header must declare a roots array",
        ));
    };
    let root_manifest_cid = match roots.as_slice() {
        [] => None,
        [Ipld::Link(cid)] => {
            let dasl = DaslCid::from_ipld_cid(cid)?;
            if dasl.codec() != CidCodec::Drisl {
                return Err(TileError::new(
                    TileReasonCode::InvalidCar,
                    "CAR root manifest CID must use DRISL codec 0x71",
                ));
            }
            Some(dasl)
        }
        _ => {
            return Err(TileError::new(
                TileReasonCode::InvalidCar,
                "CAR roots must contain 0 or 1 DRISL CID",
            ));
        }
    };

    let mut seen_cids: BTreeSet<DaslCid> = BTreeSet::new();
    let mut raw_blocks: BTreeMap<DaslCid, Vec<u8>> = BTreeMap::new();
    let mut root_block_bytes: Option<Vec<u8>> = None;
    let mut running_raw_total: u64 = 0;

    while pos < bytes.len() {
        let section_len_u64 = read_minimal_uvarint(bytes, &mut pos)?;
        let data_len_u64 = section_len_u64
            .checked_sub(DASL_CID_BYTES as u64)
            .ok_or_else(|| {
                TileError::new(
                    TileReasonCode::InvalidCar,
                    "CAR block shorter than 36-byte DASL CID",
                )
            })?;
        let cid_end = pos
            .checked_add(DASL_CID_BYTES)
            .filter(|&e| e <= bytes.len())
            .ok_or_else(|| TileError::new(TileReasonCode::InvalidCar, "truncated CAR block"))?;
        let cid_slice = &bytes[pos..cid_end];
        let declared_cid = DaslCid::from_bytes(cid_slice)?;
        if !seen_cids.insert(declared_cid) {
            return Err(TileError::new(
                TileReasonCode::InvalidCar,
                "duplicate block CID in CAR file",
            ));
        }
        match declared_cid.codec() {
            CidCodec::Raw => {
                if data_len_u64 > MAX_ASSET_BYTES as u64 {
                    return Err(TileError::new(
                        TileReasonCode::AssetTooLarge,
                        format!("resource exceeds {MAX_ASSET_BYTES} bytes"),
                    ));
                }
                let data_len = data_len_u64 as usize;
                let section_end = cid_end
                    .checked_add(data_len)
                    .filter(|&e| e <= bytes.len())
                    .ok_or_else(|| {
                        TileError::new(TileReasonCode::InvalidCar, "truncated CAR block")
                    })?;
                let data_slice = &bytes[cid_end..section_end];
                pos = section_end;

                running_raw_total = running_raw_total.saturating_add(data_len_u64);
                if running_raw_total > max_total_bytes {
                    return Err(TileError::new(
                        TileReasonCode::PackageTooLarge,
                        format!("total resource bytes exceed {max_total_bytes}"),
                    ));
                }
                let actual = raw_cid(data_slice);
                if actual != declared_cid {
                    return Err(TileError::new(
                        TileReasonCode::CidMismatch,
                        format!(
                            "block checksum mismatch for {}",
                            declared_cid.to_canonical_string()
                        ),
                    ));
                }
                raw_blocks.insert(declared_cid, data_slice.to_vec());
            }
            CidCodec::Drisl => {
                if root_manifest_cid != Some(declared_cid) {
                    return Err(TileError::new(
                        TileReasonCode::UnreferencedBlock,
                        "unexpected DRISL block in CAR file",
                    ));
                }
                if data_len_u64 > MAX_MANIFEST_BYTES as u64 {
                    return Err(TileError::new(
                        TileReasonCode::PackageTooLarge,
                        format!("manifest block exceeds {MAX_MANIFEST_BYTES} bytes"),
                    ));
                }
                let data_len = data_len_u64 as usize;
                let section_end = cid_end
                    .checked_add(data_len)
                    .filter(|&e| e <= bytes.len())
                    .ok_or_else(|| {
                        TileError::new(TileReasonCode::InvalidCar, "truncated CAR block")
                    })?;
                let data_slice = &bytes[cid_end..section_end];
                pos = section_end;

                let actual = drisl_cid(data_slice);
                if actual != declared_cid {
                    return Err(TileError::new(
                        TileReasonCode::ManifestCidMismatch,
                        "manifest block checksum mismatch",
                    ));
                }
                root_block_bytes = Some(data_slice.to_vec());
            }
        }
    }

    match root_manifest_cid {
        None => {
            let manifest_bytes = header_bytes.to_vec();
            let manifest_cid = drisl_cid(&manifest_bytes);
            Ok(ParsedCar {
                manifest_cid,
                manifest_bytes,
                manifest_ipld: header_ipld,
                inline_header: true,
                raw_blocks,
            })
        }
        Some(expected_cid) => {
            let manifest_bytes = root_block_bytes.ok_or_else(|| {
                TileError::new(
                    TileReasonCode::InvalidCar,
                    "CAR header references a missing root manifest block",
                )
            })?;
            let manifest_ipld = validate_and_decode_drisl(&manifest_bytes)?;
            Ok(ParsedCar {
                manifest_cid: expected_cid,
                manifest_bytes,
                manifest_ipld,
                inline_header: false,
                raw_blocks,
            })
        }
    }
}

/// Build a canonical CAR v1 `.tile` file from an inline DRISL header and raw blocks.
pub fn encode_car_v1_inline(
    header_drisl: &[u8],
    raw_blocks: &BTreeMap<DaslCid, Vec<u8>>,
) -> Vec<u8> {
    let mut out = Vec::new();
    write_uvarint(header_drisl.len() as u64, &mut out);
    out.extend_from_slice(header_drisl);
    for (cid, data) in raw_blocks {
        write_uvarint((DASL_CID_BYTES + data.len()) as u64, &mut out);
        out.extend_from_slice(cid.as_bytes());
        out.extend_from_slice(data);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minesweeper_live_metadata_drisl_cids_match_bit_exact() {
        // Exact public ing.dasl.masl record metadata from at://did:plc:izttpdp3l6vss5crelt5kcux/ing.dasl.masl/3mcjwwoqjqs2v
        let record_json: Value = serde_json::json!({
            "$type": "ing.dasl.masl",
            "cid": "bafyreiei43iqqdbyvllk4uwt72k3lippamhgodlnlxuyapttkouvx4umq4",
            "createdAt": "2026-02-05T13:43:51.044Z",
            "tile": {
                "name": "Minesweeper",
                "description": "So much fun you might just explode.",
                "icons": [{"src": "/icon.png"}],
                "screenshots": [{"src": "/banner.png"}],
                "sizing": {"width": 600, "height": 700},
                "resources": {
                    "/": {
                        "src": {"ref": {"$link": "bafkreie2grvv6epokcwlxyj3dexqf2hkhuwxop2pg4p7koagzmg3frn4xi"}, "size": 424, "$type": "blob", "mimeType": "application/octet-stream"},
                        "content-type": "text/html; charset=utf-8"
                    },
                    "/icon.png": {
                        "src": {"ref": {"$link": "bafkreieol4z2ojeevtiqkmbr4kqpvrca44ghon6x6d6q2k2e7wzjlv2f2u"}, "size": 17913, "$type": "blob", "mimeType": "image/png"},
                        "content-type": "image/png"
                    },
                    "/script.js": {
                        "src": {"ref": {"$link": "bafkreidlp7lrqz67tyzlcsxaj6w5emgrjfdtuqwivy5dgnbf25lrczq6mq"}, "size": 4057, "$type": "blob", "mimeType": "application/octet-stream"},
                        "content-type": "text/javascript; charset=utf-8"
                    },
                    "/style.css": {
                        "src": {"ref": {"$link": "bafkreiaawqr5g5huk7mhztnyafqva5z7g3xuunmpz5tqqgg6usbkjfbpba"}, "size": 798, "$type": "blob", "mimeType": "application/octet-stream"},
                        "content-type": "text/css; charset=us-ascii"
                    },
                    "/banner.png": {
                        "src": {"ref": {"$link": "bafkreidqapoq4ygijcn4u7xqqvel54ijw2xlnfufrnpzjqnygr3vkq4mde"}, "size": 22597, "$type": "blob", "mimeType": "image/png"},
                        "content-type": "image/png"
                    }
                }
            }
        });
        let value_ipld = atproto_json_to_ipld(&record_json).expect("value ipld");
        let value_bytes = encode_drisl(&value_ipld).expect("value drisl");
        assert_eq!(
            drisl_cid(&value_bytes).to_canonical_string(),
            "bafyreifgp34h3kkv5mohjovxkhj5di2pii3ldmqc6xdw7spsa2wbstybwi"
        );
        let tile_ipld = atproto_json_to_ipld(&record_json["tile"]).expect("tile ipld");
        let tile_bytes = encode_drisl(&tile_ipld).expect("tile drisl");
        assert_eq!(
            drisl_cid(&tile_bytes).to_canonical_string(),
            "bafyreiei43iqqdbyvllk4uwt72k3lippamhgodlnlxuyapttkouvx4umq4"
        );
    }

    #[test]
    fn drisl_rejects_non_canonical_floats_tags_order_and_indefinite_lengths() {
        // Indefinite array
        assert_eq!(
            validate_and_decode_drisl(&[0x9f, 0xff]).unwrap_err().code,
            TileReasonCode::InvalidDrisl
        );
        // Non-minimal int (1 encoded as 24 0x01)
        assert_eq!(
            validate_and_decode_drisl(&[0x18, 0x01]).unwrap_err().code,
            TileReasonCode::InvalidDrisl
        );
        // Unsorted map keys: {"bb": 1, "a": 2}
        assert_eq!(
            validate_and_decode_drisl(&[0xa2, 0x62, b'b', b'b', 0x01, 0x61, b'a', 0x02])
                .unwrap_err()
                .code,
            TileReasonCode::InvalidDrisl
        );
        // Duplicate map keys: {"a": 1, "a": 2}
        assert_eq!(
            validate_and_decode_drisl(&[0xa2, 0x61, b'a', 0x01, 0x61, b'a', 0x02])
                .unwrap_err()
                .code,
            TileReasonCode::InvalidDrisl
        );
        // Forbidden tag 0
        assert_eq!(
            validate_and_decode_drisl(&[0xc0, 0x61, b'x'])
                .unwrap_err()
                .code,
            TileReasonCode::InvalidDrisl
        );
        // f16 / f32 / NaN / -Inf / -0.0
        assert_eq!(
            validate_and_decode_drisl(&[0xf9, 0x3c, 0x00])
                .unwrap_err()
                .code,
            TileReasonCode::InvalidDrisl
        );
        assert_eq!(
            validate_and_decode_drisl(&[0xfa, 0x3f, 0x80, 0x00, 0x00])
                .unwrap_err()
                .code,
            TileReasonCode::InvalidDrisl
        );
        for bad_f64 in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0_f64] {
            let mut raw = vec![0xfb];
            raw.extend_from_slice(&bad_f64.to_bits().to_be_bytes());
            assert_eq!(
                validate_and_decode_drisl(&raw).unwrap_err().code,
                TileReasonCode::InvalidDrisl
            );
        }
        // ATProto JSON rejects even finite float
        let float_json = serde_json::json!({"x": 1.5});
        assert_eq!(
            atproto_json_to_ipld(&float_json).unwrap_err().code,
            TileReasonCode::InvalidDrisl
        );
    }

    #[test]
    fn varint_rejects_overlong_and_car_checks_corruption_and_framing() {
        let mut pos = 0;
        assert_eq!(
            read_minimal_uvarint(&[0x80, 0x00], &mut pos)
                .unwrap_err()
                .code,
            TileReasonCode::InvalidCar
        );
        pos = 0;
        assert_eq!(
            read_minimal_uvarint(&[0x81; 9], &mut pos).unwrap_err().code,
            TileReasonCode::InvalidCar
        );

        let html = b"<!doctype html><h1>ok</h1>".to_vec();
        let html_cid = raw_cid(&html);
        let mut header = BTreeMap::new();
        header.insert("version".into(), Ipld::Integer(1));
        header.insert("roots".into(), Ipld::List(Vec::new()));
        header.insert("name".into(), Ipld::String("demo".into()));
        let mut root_res = BTreeMap::new();
        root_res.insert("src".into(), Ipld::Link(html_cid.to_ipld_cid()));
        root_res.insert("content-type".into(), Ipld::String("text/html".into()));
        let mut resources = BTreeMap::new();
        resources.insert("/".into(), Ipld::Map(root_res));
        header.insert("resources".into(), Ipld::Map(resources));
        let header_bytes = encode_drisl(&Ipld::Map(header)).unwrap();
        let mut blocks = BTreeMap::new();
        blocks.insert(html_cid, html.clone());
        let car = encode_car_v1_inline(&header_bytes, &blocks);

        // Valid parse
        let parsed = parse_car_v1(&car, 1024 * 1024).unwrap();
        assert_eq!(parsed.raw_blocks.get(&html_cid).unwrap(), &html);

        // 1-bit flip in blob -> CidMismatch
        let mut bad_blob = car.clone();
        *bad_blob.last_mut().unwrap() ^= 0x01;
        assert_eq!(
            parse_car_v1(&bad_blob, 1024 * 1024).unwrap_err().code,
            TileReasonCode::CidMismatch
        );

        // Trailing garbage -> InvalidCar
        let mut trailing = car.clone();
        trailing.push(0x00);
        assert_eq!(
            parse_car_v1(&trailing, 1024 * 1024).unwrap_err().code,
            TileReasonCode::InvalidCar
        );

        // Duplicate block -> InvalidCar
        let mut dup = car.clone();
        write_uvarint((DASL_CID_BYTES + html.len()) as u64, &mut dup);
        dup.extend_from_slice(html_cid.as_bytes());
        dup.extend_from_slice(&html);
        assert_eq!(
            parse_car_v1(&dup, 1024 * 1024).unwrap_err().code,
            TileReasonCode::InvalidCar
        );

        // Section shorter than 36 bytes -> InvalidCar
        let mut short_sec = Vec::new();
        write_uvarint(header_bytes.len() as u64, &mut short_sec);
        short_sec.extend_from_slice(&header_bytes);
        write_uvarint(10, &mut short_sec);
        short_sec.extend_from_slice(&[0u8; 10]);
        assert_eq!(
            parse_car_v1(&short_sec, 1024 * 1024).unwrap_err().code,
            TileReasonCode::InvalidCar
        );
    }

    #[test]
    fn parse_car_distinguishes_manifest_block_limit_from_raw_asset_limit() {
        const ONE_MIB: usize = 1024 * 1024;
        const FOUR_MIB: u64 = 4 * 1024 * 1024;

        let html = b"<!doctype html><h1>ok</h1>".to_vec();
        let html_cid = raw_cid(&html);

        // Build a non-inline DRISL manifest block strictly larger than 1 MiB.
        let mut big_manifest = BTreeMap::new();
        big_manifest.insert("name".into(), Ipld::String("demo".into()));
        big_manifest.insert("pad".into(), Ipld::Bytes(vec![b'p'; ONE_MIB + 1]));
        let big_manifest_bytes = serde_ipld_dagcbor::to_vec(&Ipld::Map(big_manifest)).unwrap();
        assert!(big_manifest_bytes.len() > ONE_MIB);
        let big_manifest_cid = drisl_cid(&big_manifest_bytes);

        let mut car_hdr = BTreeMap::new();
        car_hdr.insert("version".into(), Ipld::Integer(1));
        car_hdr.insert(
            "roots".into(),
            Ipld::List(vec![Ipld::Link(big_manifest_cid.to_ipld_cid())]),
        );
        let car_hdr_bytes = encode_drisl(&Ipld::Map(car_hdr)).unwrap();
        let mut big_manifest_car = Vec::new();
        write_uvarint(car_hdr_bytes.len() as u64, &mut big_manifest_car);
        big_manifest_car.extend_from_slice(&car_hdr_bytes);
        write_uvarint(
            (DASL_CID_BYTES + big_manifest_bytes.len()) as u64,
            &mut big_manifest_car,
        );
        big_manifest_car.extend_from_slice(big_manifest_cid.as_bytes());
        big_manifest_car.extend_from_slice(&big_manifest_bytes);
        let err = parse_car_v1(&big_manifest_car, FOUR_MIB).unwrap_err();
        assert_eq!(err.code, TileReasonCode::PackageTooLarge);
        assert!(
            err.detail.contains("manifest block"),
            "detail={}",
            err.detail
        );

        // Raw asset block at exact 1 MiB passes; 1 MiB + 1 returns AssetTooLarge.
        let exact = vec![b'a'; ONE_MIB];
        let exact_cid = raw_cid(&exact);
        let mut header = BTreeMap::new();
        header.insert("version".into(), Ipld::Integer(1));
        header.insert("roots".into(), Ipld::List(Vec::new()));
        header.insert("name".into(), Ipld::String("demo".into()));
        let mut root_res = BTreeMap::new();
        root_res.insert("src".into(), Ipld::Link(exact_cid.to_ipld_cid()));
        root_res.insert("content-type".into(), Ipld::String("text/html".into()));
        let mut resources = BTreeMap::new();
        resources.insert("/".into(), Ipld::Map(root_res));
        header.insert("resources".into(), Ipld::Map(resources));
        let header_bytes = encode_drisl(&Ipld::Map(header)).unwrap();
        let ok_car = encode_car_v1_inline(&header_bytes, &BTreeMap::from([(exact_cid, exact)]));
        assert!(parse_car_v1(&ok_car, FOUR_MIB).is_ok());

        let over = vec![b'a'; ONE_MIB + 1];
        let over_cid = raw_cid(&over);
        let mut bad_car = Vec::new();
        write_uvarint(header_bytes.len() as u64, &mut bad_car);
        bad_car.extend_from_slice(&header_bytes);
        write_uvarint((DASL_CID_BYTES + over.len()) as u64, &mut bad_car);
        bad_car.extend_from_slice(over_cid.as_bytes());
        bad_car.extend_from_slice(&over);
        let raw_err = parse_car_v1(&bad_car, FOUR_MIB).unwrap_err();
        assert_eq!(raw_err.code, TileReasonCode::AssetTooLarge);

        // Non-inline DRISL manifest block at exact 1 MiB passes parse_car_v1.
        let mut exact_manifest = BTreeMap::new();
        exact_manifest.insert("name".into(), Ipld::String("demo".into()));
        let mut exact_res = BTreeMap::new();
        let mut root_entry = BTreeMap::new();
        root_entry.insert("src".into(), Ipld::Link(html_cid.to_ipld_cid()));
        root_entry.insert("content-type".into(), Ipld::String("text/html".into()));
        exact_res.insert("/".into(), Ipld::Map(root_entry));
        exact_manifest.insert("resources".into(), Ipld::Map(exact_res));
        exact_manifest.insert("pad".into(), Ipld::Bytes(vec![b'p'; ONE_MIB - 512]));
        let exact_manifest_bytes = encode_drisl(&Ipld::Map(exact_manifest.clone())).unwrap();
        assert!(exact_manifest_bytes.len() <= ONE_MIB);
        let pad_extra = ONE_MIB - exact_manifest_bytes.len();
        exact_manifest.insert(
            "pad".into(),
            Ipld::Bytes(vec![b'p'; ONE_MIB - 512 + pad_extra]),
        );
        let exact_manifest_bytes = encode_drisl(&Ipld::Map(exact_manifest)).unwrap();
        assert_eq!(exact_manifest_bytes.len(), ONE_MIB);
        let exact_manifest_cid = drisl_cid(&exact_manifest_bytes);
        let mut ok_hdr = BTreeMap::new();
        ok_hdr.insert("version".into(), Ipld::Integer(1));
        ok_hdr.insert(
            "roots".into(),
            Ipld::List(vec![Ipld::Link(exact_manifest_cid.to_ipld_cid())]),
        );
        let ok_hdr_bytes = encode_drisl(&Ipld::Map(ok_hdr)).unwrap();
        let mut ok_noninline = Vec::new();
        write_uvarint(ok_hdr_bytes.len() as u64, &mut ok_noninline);
        ok_noninline.extend_from_slice(&ok_hdr_bytes);
        write_uvarint(
            (DASL_CID_BYTES + exact_manifest_bytes.len()) as u64,
            &mut ok_noninline,
        );
        ok_noninline.extend_from_slice(exact_manifest_cid.as_bytes());
        ok_noninline.extend_from_slice(&exact_manifest_bytes);
        write_uvarint((DASL_CID_BYTES + html.len()) as u64, &mut ok_noninline);
        ok_noninline.extend_from_slice(html_cid.as_bytes());
        ok_noninline.extend_from_slice(&html);
        let parsed_exact = parse_car_v1(&ok_noninline, FOUR_MIB).unwrap();
        assert_eq!(parsed_exact.manifest_bytes.len(), ONE_MIB);
    }
}
