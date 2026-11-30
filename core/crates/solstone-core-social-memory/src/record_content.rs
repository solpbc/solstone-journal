// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Content identifiers for AT Protocol records, independent of their transport.

use crate::space::SpaceError;
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
};
use ipld_core::ipld::Ipld;
use serde_json::Value;
use sha2::{Digest, Sha256};

const BAD: SpaceError = SpaceError::Malformed("space repository");

fn cbor(v: &Value) -> Result<Ipld, SpaceError> {
    Ok(match v {
        Value::Null => Ipld::Null,
        Value::Bool(b) => Ipld::Bool(*b),
        Value::Number(n) => Ipld::Integer(n.as_i64().ok_or(BAD)?.into()),
        Value::String(s) => Ipld::String(s.clone()),
        Value::Array(a) => Ipld::List(a.iter().map(cbor).collect::<Result<_, _>>()?),
        Value::Object(o) if o.len() == 1 && o.contains_key("$link") => {
            Ipld::Link(o["$link"].as_str().ok_or(BAD)?.parse().map_err(|_| BAD)?)
        }
        Value::Object(o) if o.len() == 1 && o.contains_key("$bytes") => {
            Ipld::Bytes(decode_bytes(v)?)
        }
        Value::Object(o) => Ipld::Map(
            o.iter()
                .map(|(k, v)| Ok((k.clone(), cbor(v)?)))
                .collect::<Result<_, SpaceError>>()?,
        ),
    })
}
pub(crate) fn decode_bytes(v: &Value) -> Result<Vec<u8>, SpaceError> {
    let s = v["$bytes"].as_str().ok_or(BAD)?;
    STANDARD_NO_PAD
        .decode(s)
        .or_else(|_| STANDARD.decode(s))
        .map_err(|_| BAD)
}

pub(crate) fn record_cid(b: &[u8]) -> String {
    let hash =
        cid::multihash::Multihash::<64>::wrap(0x12, &Sha256::digest(b)).expect("32-byte digest");
    cid::Cid::new_v1(0x71, hash).to_string()
}
pub(crate) fn value_cid(v: &Value) -> Result<String, SpaceError> {
    if !v.is_object() {
        return Err(BAD);
    }
    let bytes = serde_ipld_dagcbor::to_vec(&cbor(v)?).map_err(|_| BAD)?;
    if bytes.len() > 1024 * 1024 {
        return Err(BAD);
    }
    Ok(record_cid(&bytes))
}

pub(crate) fn check_value(cid: &str, v: &Value) -> Result<(), SpaceError> {
    if value_cid(v)? != cid {
        return Err(BAD);
    }
    Ok(())
}

pub(crate) fn tid(s: &str) -> bool {
    s.len() == 13
        && b"234567abcdefghij".contains(&s.as_bytes()[0])
        && s.bytes()
            .all(|c| b"234567abcdefghijklmnopqrstuvwxyz".contains(&c))
}
