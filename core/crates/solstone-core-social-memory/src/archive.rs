// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Verified writer snapshots. A page or archive is staged in memory until
//! the MAC and set hash both match, including collections we never display.

use crate::{mac::Challenge, record_content::record_cid, space::SpaceError};
use base64::{Engine, engine::general_purpose::STANDARD_NO_PAD};
use ipld_core::ipld::Ipld;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_oauth::ssrf::HttpResponse;
use std::collections::BTreeMap;

pub(crate) use crate::record_content::check_value;

const BAD: SpaceError = SpaceError::Malformed("space repository");
pub const MAX_RECORDS: usize = 16_000;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Writer {
    pub rev: String,
    pub pds: String,
    pub checked: i64,
    pub entries: BTreeMap<String, Entry>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub cid: String,
    pub value: Option<Value>,
}

fn lex(v: Ipld) -> Result<Value, SpaceError> {
    Ok(match v {
        Ipld::Null => Value::Null,
        Ipld::Bool(b) => b.into(),
        Ipld::Integer(i) => i64::try_from(i).map_err(|_| BAD)?.into(),
        Ipld::Float(_) => return Err(BAD),
        Ipld::String(s) => s.into(),
        Ipld::Bytes(b) => json!({"$bytes":STANDARD_NO_PAD.encode(b)}),
        Ipld::Link(c) => json!({"$link":c.to_string()}),
        Ipld::List(a) => Value::Array(a.into_iter().map(lex).collect::<Result<_, _>>()?),
        Ipld::Map(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| Ok((k, lex(v)?)))
                .collect::<Result<_, SpaceError>>()?,
        ),
    })
}
fn valid_path(path: &str) -> bool {
    let Some((ns, key)) = path.split_once('/') else {
        return false;
    };
    crate::space::valid_nsid(ns) && crate::space::valid_rkey(key)
}

pub fn supported(path: &str) -> bool {
    let Some((collection, key)) = path.split_once('/') else {
        return false;
    };
    matches!(
        collection,
        crate::ATGRP_ROLE_COLLECTION
            | crate::ATGRP_MEMBERSHIP_COLLECTION
            | crate::ATGRP_SPACE_COLLECTION
            | crate::ATGRP_INVITE_COLLECTION
            | crate::LABEL_COLLECTION
    ) || (key == "self"
        && matches!(
            collection,
            crate::ATGRP_ABOUT_COLLECTION
                | crate::ATGRP_CONFIG_COLLECTION
                | crate::ATGRP_CONFIRMATION_COLLECTION
        ))
        || path.starts_with("app.solstone.memory.experience/")
        || path == "app.solstone.memory.about/self"
        || path == "com.atproto.space.policy/self"
        || path.starts_with("com.atproto.memberspace.member/")
}

impl Writer {
    pub fn check_hash(&self, data: &[u8; 32]) -> Result<(), SpaceError> {
        let mut lanes = [0u8; 2048];
        for (path, entry) in &self.entries {
            let mut contribution = [0u8; 2048];
            blake3::Hasher::new()
                .update(path.as_bytes())
                .update(b"/")
                .update(entry.cid.as_bytes())
                .finalize_xof()
                .fill(&mut contribution);
            for (lane, add) in lanes.chunks_exact_mut(2).zip(contribution.chunks_exact(2)) {
                let sum = u16::from_le_bytes([lane[0], lane[1]])
                    .wrapping_add(u16::from_le_bytes([add[0], add[1]]));
                lane.copy_from_slice(&sum.to_le_bytes());
            }
        }
        if <[u8; 32]>::from(Sha256::digest(lanes)) != *data {
            return Err(BAD);
        }
        Ok(())
    }

    pub fn apply(&mut self, op: &Value) -> Result<(), SpaceError> {
        let path = format!(
            "{}/{}",
            op["collection"].as_str().ok_or(BAD)?,
            op["rkey"].as_str().ok_or(BAD)?
        );
        if !valid_path(&path)
            || !op
                .as_object()
                .is_some_and(|o| o.contains_key("prev") && o.contains_key("cid"))
        {
            return Err(BAD);
        }
        let prev = &op["prev"];
        if self
            .entries
            .get(&path)
            .map(|e| Value::from(e.cid.as_str()))
            .unwrap_or(Value::Null)
            != *prev
        {
            return Err(BAD);
        }
        if op["cid"].is_null() {
            self.entries.remove(&path);
            return Ok(());
        }
        let cid = op["cid"].as_str().ok_or(BAD)?;
        let _: cid::Cid = cid.parse().map_err(|_| BAD)?;
        let mut value = None;
        if let Some(v) = op.get("value").filter(|v| !v.is_null()) {
            check_value(cid, v)?;
            if supported(&path) {
                value = Some(v.clone());
            }
        }
        self.entries.insert(
            path,
            Entry {
                cid: cid.into(),
                value,
            },
        );
        if self.entries.len() > MAX_RECORDS {
            return Err(BAD);
        }
        Ok(())
    }
}

fn frame<'a>(input: &mut &'a [u8], limit: usize) -> Result<&'a [u8], SpaceError> {
    let mut n = 0u64;
    for i in 0..10 {
        let (&b, rest) = input.split_first().ok_or(BAD)?;
        *input = rest;
        let part = u64::from(b & 127).checked_shl(i * 7).ok_or(BAD)?;
        n |= part;
        if n > limit as u64 {
            return Err(BAD);
        }
        if b < 128 {
            if i > 0 && b == 0 {
                return Err(BAD);
            }
            let len = usize::try_from(n).map_err(|_| BAD)?;
            let (value, rest) = input.split_at_checked(len).ok_or(BAD)?;
            *input = rest;
            return Ok(value);
        }
    }
    Err(BAD)
}

fn canonical(bytes: &[u8]) -> Result<Value, SpaceError> {
    let v: Ipld = serde_ipld_dagcbor::from_slice(bytes).map_err(|_| BAD)?;
    if serde_ipld_dagcbor::to_vec(&v).map_err(|_| BAD)? != bytes {
        return Err(BAD);
    }
    let v = lex(v)?;
    if !v.is_object() {
        return Err(BAD);
    }
    Ok(v)
}

pub fn star(
    response: &HttpResponse,
    challenge: &Challenge,
    space: &str,
    repo: &str,
) -> Result<Writer, SpaceError> {
    let mut b = response.body.strip_prefix(&[0x2a, 0x6c, 1, 0]).ok_or(BAD)?;
    let meta = canonical(frame(&mut b, 64 * 1024)?)?;
    if meta["$type"] != "atproto-space-repo" {
        return Err(BAD);
    }
    let hash = challenge.verify_commit(response, &meta, space, repo)?;
    let mut out = Writer {
        rev: meta["rev"].as_str().ok_or(BAD)?.into(),
        ..Default::default()
    };
    while let Some((&1, rest)) = b.split_first() {
        b = rest;
        let path = std::str::from_utf8(frame(&mut b, 4096)?).map_err(|_| BAD)?;
        if !valid_path(path)
            || out.entries.len() >= MAX_RECORDS
            || out
                .entries
                .last_key_value()
                .is_some_and(|(last, _)| last.as_str() >= path)
        {
            return Err(BAD);
        }
        let bytes = frame(&mut b, 1024 * 1024)?;
        let v = canonical(bytes)?;
        out.entries.insert(
            path.into(),
            Entry {
                cid: record_cid(bytes),
                value: supported(path).then_some(v),
            },
        );
    }
    if b != [0] {
        return Err(BAD);
    }
    out.check_hash(&hash)?;
    Ok(out)
}
