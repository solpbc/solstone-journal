// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Strict deterministic CBOR subset for `solpbc-update-auth/1`.
//!
//! `decode` accepts only input that is byte-identical to its own RFC 8949
//! §4.2.1 deterministic re-encoding, with definite lengths, no duplicate map
//! keys, bounded nesting depth and decoded item count, and no trailing bytes.

const MAX_DEPTH: usize = 16;
/// Bound on decoded items so a large input cannot allocate an unbounded tree.
pub const MAX_ITEMS: usize = 16_384;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Uint(u64),
    /// Negative integer `-1 - n`.
    Nint(u64),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Value>),
    Map(Vec<(Value, Value)>),
    Tag(u64, Box<Value>),
}

impl Value {
    pub fn text(s: &str) -> Value {
        Value::Text(s.to_owned())
    }

    /// A map with text keys; entries are sorted bytewise on encode.
    #[cfg(any(test, all(feature = "full-tests", debug_assertions)))]
    pub fn map(entries: Vec<(&str, Value)>) -> Value {
        Value::Map(
            entries
                .into_iter()
                .map(|(k, v)| (Value::text(k), v))
                .collect(),
        )
    }
}

fn head(out: &mut Vec<u8>, major: u8, n: u64) {
    let m = major << 5;
    if n < 24 {
        out.push(m | n as u8);
    } else if n <= 0xff {
        out.push(m | 24);
        out.push(n as u8);
    } else if n <= 0xffff {
        out.push(m | 25);
        out.extend_from_slice(&(n as u16).to_be_bytes());
    } else if n <= 0xffff_ffff {
        out.push(m | 26);
        out.extend_from_slice(&(n as u32).to_be_bytes());
    } else {
        out.push(m | 27);
        out.extend_from_slice(&n.to_be_bytes());
    }
}

fn encode_into(v: &Value, out: &mut Vec<u8>) {
    match v {
        Value::Uint(n) => head(out, 0, *n),
        Value::Nint(n) => head(out, 1, *n),
        Value::Bytes(b) => {
            head(out, 2, b.len() as u64);
            out.extend_from_slice(b);
        }
        Value::Text(s) => {
            head(out, 3, s.len() as u64);
            out.extend_from_slice(s.as_bytes());
        }
        Value::Array(items) => {
            head(out, 4, items.len() as u64);
            for item in items {
                encode_into(item, out);
            }
        }
        Value::Map(entries) => {
            let mut encoded: Vec<(Vec<u8>, Vec<u8>)> = entries
                .iter()
                .map(|(k, v)| (encode(k), encode(v)))
                .collect();
            encoded.sort_by(|a, b| a.0.cmp(&b.0));
            head(out, 5, encoded.len() as u64);
            for (k, v) in encoded {
                out.extend_from_slice(&k);
                out.extend_from_slice(&v);
            }
        }
        Value::Tag(t, inner) => {
            head(out, 6, *t);
            encode_into(inner, out);
        }
    }
}

/// Deterministic encoding (RFC 8949 §4.2.1).
pub fn encode(v: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    encode_into(v, &mut out);
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError(pub &'static str);

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
    items: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8, DecodeError> {
        let b = *self.buf.get(self.pos).ok_or(DecodeError("truncated"))?;
        self.pos += 1;
        Ok(b)
    }

    fn take(&mut self, n: u64) -> Result<&[u8], DecodeError> {
        let remaining = (self.buf.len() - self.pos) as u64;
        if n > remaining {
            return Err(DecodeError("truncated"));
        }
        let start = self.pos;
        self.pos += n as usize;
        Ok(&self.buf[start..self.pos])
    }

    fn arg(&mut self, info: u8) -> Result<u64, DecodeError> {
        Ok(match info {
            0..=23 => info as u64,
            24 => self.byte()? as u64,
            25 => u16::from_be_bytes(self.take(2)?.try_into().expect("2 bytes")) as u64,
            26 => u32::from_be_bytes(self.take(4)?.try_into().expect("4 bytes")) as u64,
            27 => u64::from_be_bytes(self.take(8)?.try_into().expect("8 bytes")),
            31 => return Err(DecodeError("indefinite-length")),
            _ => return Err(DecodeError("reserved-additional-info")),
        })
    }

    /// Pre-allocation never exceeds the items still allowed under `MAX_ITEMS`.
    fn capacity(&self, n: u64) -> usize {
        (n as usize).min(MAX_ITEMS.saturating_sub(self.items))
    }

    fn value(&mut self, depth: usize) -> Result<Value, DecodeError> {
        if depth > MAX_DEPTH {
            return Err(DecodeError("too-deep"));
        }
        self.items += 1;
        if self.items > MAX_ITEMS {
            return Err(DecodeError("too-many-items"));
        }
        let initial = self.byte()?;
        let major = initial >> 5;
        let info = initial & 0x1f;
        if major == 7 {
            return Err(DecodeError("float-or-simple"));
        }
        let n = self.arg(info)?;
        Ok(match major {
            0 => Value::Uint(n),
            1 => Value::Nint(n),
            2 => Value::Bytes(self.take(n)?.to_vec()),
            3 => Value::Text(
                String::from_utf8(self.take(n)?.to_vec()).map_err(|_| DecodeError("bad-utf8"))?,
            ),
            4 => {
                if n > (self.buf.len() - self.pos) as u64 {
                    return Err(DecodeError("truncated"));
                }
                let mut items = Vec::with_capacity(self.capacity(n));
                for _ in 0..n {
                    items.push(self.value(depth + 1)?);
                }
                Value::Array(items)
            }
            5 => {
                if n.saturating_mul(2) > (self.buf.len() - self.pos) as u64 {
                    return Err(DecodeError("truncated"));
                }
                let mut entries: Vec<(Value, Value)> = Vec::with_capacity(self.capacity(n));
                for _ in 0..n {
                    let k = self.value(depth + 1)?;
                    if entries.iter().any(|(existing, _)| *existing == k) {
                        return Err(DecodeError("duplicate-key"));
                    }
                    let v = self.value(depth + 1)?;
                    entries.push((k, v));
                }
                Value::Map(entries)
            }
            6 => Value::Tag(n, Box::new(self.value(depth + 1)?)),
            _ => unreachable!(),
        })
    }
}

/// Strict decode: one item, nothing trailing, and byte-identical to its
/// deterministic re-encoding.
pub fn decode(bytes: &[u8]) -> Result<Value, DecodeError> {
    let mut r = Reader {
        buf: bytes,
        pos: 0,
        items: 0,
    };
    let v = r.value(0)?;
    if r.pos != bytes.len() {
        return Err(DecodeError("trailing-bytes"));
    }
    if encode(&v) != bytes {
        return Err(DecodeError("not-deterministic"));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_sorts_bytewise_length_first() {
        let v = Value::map(vec![
            ("aa", Value::Uint(2)),
            ("z", Value::Uint(1)),
            ("bb", Value::Array(vec![Value::Nint(48), Value::text("x")])),
        ]);
        let bytes = encode(&v);
        // RFC 8949 §4.2.1: "z" (0x61 0x7a) sorts before "aa" (0x62 0x61 0x61).
        assert_eq!(bytes[1], 0x61);
        assert_eq!(bytes[2], b'z');
        let back = decode(&bytes).unwrap();
        assert_eq!(encode(&back), bytes);
    }

    #[test]
    fn refuses_non_canonical_and_overlong_headers_before_allocating() {
        // uint 1 encoded in two bytes
        assert_eq!(decode(&[0x18, 0x01]), Err(DecodeError("not-deterministic")));
        // indefinite array
        assert_eq!(decode(&[0x9f, 0xff]), Err(DecodeError("indefinite-length")));
        // unsorted map {"aa":0,"z":0} (naive lexicographic order, wrong in CBOR)
        assert_eq!(
            decode(&[0xa2, 0x62, b'a', b'a', 0x00, 0x61, b'z', 0x00]),
            Err(DecodeError("not-deterministic"))
        );
        // duplicate key {"a":0,"a":0}
        assert_eq!(
            decode(&[0xa2, 0x61, b'a', 0x00, 0x61, b'a', 0x00]),
            Err(DecodeError("duplicate-key"))
        );
        assert_eq!(decode(&[0x00, 0x00]), Err(DecodeError("trailing-bytes")));
        assert_eq!(decode(&[0xf5]), Err(DecodeError("float-or-simple")));
        assert_eq!(
            decode(&[0x5a, 0xff, 0xff, 0xff, 0xff]),
            Err(DecodeError("truncated"))
        );
        assert_eq!(decode(&[0x62, 0xff, 0xfe]), Err(DecodeError("bad-utf8")));
        // Array header claiming MAX_ITEMS elements (fails on item cap before unbounded alloc)
        let mut big_arr = vec![0x99, 0x40, 0x00]; // array(16384)
        big_arr.resize(3 + 16_384, 0x00);
        assert_eq!(decode(&big_arr), Err(DecodeError("too-many-items")));
        // Exact boundary: array(16383) + array node itself = MAX_ITEMS succeeds.
        let mut ok_arr = vec![0x99, 0x3f, 0xff];
        ok_arr.extend(std::iter::repeat_n(0u8, 16_383));
        assert!(decode(&ok_arr).is_ok());
        // Map header claiming MAX_ITEMS / 2 distinct entries (2 items per entry + map itself > MAX_ITEMS)
        let mut big_map = vec![0xb9, 0x20, 0x00]; // map(8192)
        for k in 0u64..8192 {
            big_map.extend_from_slice(&encode(&Value::Uint(k)));
            big_map.push(0x00);
        }
        assert_eq!(decode(&big_map), Err(DecodeError("too-many-items")));
        // Depth > MAX_DEPTH
        let deep = vec![0x81; MAX_DEPTH + 2];
        assert_eq!(decode(&deep), Err(DecodeError("too-deep")));
    }
}
