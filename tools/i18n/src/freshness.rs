// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::admit::ParsedMessage;
use crate::fault::Fault;
use crate::hexutil::sha256_hex;
use crate::metadata::MessageMetadata;
use crate::publish::atomic_write_file;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocaleAck {
    pub locale: String,
    pub source: String,
    pub contract: String,
    pub protected: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceLockMessage {
    pub id: String,
    pub source: String,
    pub contract: String,
    pub protected: String,
    pub locales: Vec<LocaleAck>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceLock {
    pub lock_version: u32,
    pub messages: Vec<SourceLockMessage>,
}

fn put_str(buf: &mut Vec<u8>, s: &str) {
    let len = s.len() as u64;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(s.as_bytes());
}

pub fn compute_source_hash(msg: &ParsedMessage) -> String {
    fn write_branches(bytes: &mut Vec<u8>, branches: &[crate::model::Branch]) {
        for branch in branches {
            put_str(bytes, branch.key.as_deref().unwrap_or(""));
            bytes.push(u8::from(branch.default));
            bytes.extend_from_slice(&(branch.pattern.len() as u64).to_be_bytes());
            for element in &branch.pattern {
                put_str(bytes, element.kind.as_str());
                put_str(bytes, &element.value);
                if let crate::model::ElementKind::Select(variants) = &element.kind {
                    bytes.extend_from_slice(&(variants.len() as u64).to_be_bytes());
                    write_branches(bytes, variants);
                }
            }
        }
    }

    let mut bytes = Vec::new();
    write_branches(&mut bytes, &msg.branches);
    sha256_hex(&bytes)
}

pub fn compute_contract_hash(meta: &MessageMetadata) -> String {
    let mut args = meta.arguments.clone();
    args.sort_by(|a, b| a.name.cmp(&b.name));
    let mut bytes = Vec::new();
    put_str(&mut bytes, meta.format_intent.as_str());
    let args_len = args.len() as u64;
    bytes.extend_from_slice(&args_len.to_be_bytes());
    for a in args {
        put_str(&mut bytes, &a.name);
        put_str(&mut bytes, a.arg_type.as_str());
        let num_style_str = a.numeric_style.map(|s| s.as_str()).unwrap_or("");
        put_str(&mut bytes, num_style_str);
        let min_str = a.min.map(|n| (n as i64).to_string()).unwrap_or_default();
        put_str(&mut bytes, &min_str);
        let max_str = a.max.map(|n| (n as i64).to_string()).unwrap_or_default();
        put_str(&mut bytes, &max_str);
    }
    if let Some(sel) = &meta.selector {
        bytes.push(1);
        put_str(&mut bytes, &sel.name);
        put_str(&mut bytes, &sel.selector_type);
        let ev_len = sel.enum_values.len() as u64;
        bytes.extend_from_slice(&ev_len.to_be_bytes());
        for v in &sel.enum_values {
            put_str(&mut bytes, v);
        }
        let def_str = sel.enum_default.as_deref().unwrap_or("");
        put_str(&mut bytes, def_str);
    } else {
        bytes.push(0);
    }
    sha256_hex(&bytes)
}

pub fn compute_protected_hash(meta: &MessageMetadata) -> String {
    let mut slots = meta.protected_slots.clone();
    slots.sort_by(|a, b| a.name.cmp(&b.name));
    let mut bytes = Vec::new();
    let slots_len = slots.len() as u64;
    bytes.extend_from_slice(&slots_len.to_be_bytes());
    for s in slots {
        put_str(&mut bytes, &s.name);
        put_str(&mut bytes, s.kind.as_str());
        put_str(&mut bytes, &s.value);
    }
    sha256_hex(&bytes)
}

struct LockFormatter;

impl serde_json::ser::Formatter for LockFormatter {
    fn begin_array_value<W: std::io::Write + ?Sized>(
        &mut self,
        writer: &mut W,
        first: bool,
    ) -> std::io::Result<()> {
        writer.write_all(if first { b"\n" } else { b",\n" })
    }
}

impl SourceLock {
    pub fn load_from_file(path: &Path) -> Result<Self, Fault> {
        Ok(Self::load_with_members(path)?.0)
    }

    pub(crate) fn load_with_members(path: &Path) -> Result<(Self, Vec<String>), Fault> {
        let content = std::fs::read(path).map_err(|_| Fault::catalog("lock-missing"))?;
        let (lock, members) = crate::split_lock::load(path, &content)?;
        let mut messages = HashSet::new();
        for message in &lock.messages {
            if !messages.insert(message.id.as_str()) {
                return Err(Fault::catalog("lock-syntax"));
            }
            let mut locales = HashSet::new();
            for ack in &message.locales {
                if !locales.insert(ack.locale.as_str()) {
                    return Err(Fault::catalog("lock-syntax"));
                }
            }
        }
        Ok((lock, members))
    }

    pub fn save_to_file(&mut self, path: &Path) -> Result<(), Fault> {
        self.messages.sort_by(|a, b| a.id.cmp(&b.id));
        for m in &mut self.messages {
            m.locales.sort_by(|a, b| a.locale.cmp(&b.locale));
        }
        if self.lock_version == 2 {
            return crate::split_lock::save(self, path);
        }
        let mut content = Vec::new();
        self.serialize(&mut serde_json::Serializer::with_formatter(
            &mut content,
            LockFormatter,
        ))
        .map_err(|_| Fault::catalog("lock-syntax"))?;
        content.push(b'\n');
        atomic_write_file(path, &content)
    }

    pub fn check_translation(
        &self,
        id: &str,
        locale: &str,
        current_source: &str,
        current_contract: &str,
        current_protected: &str,
    ) -> Result<(), Fault> {
        let msg = match self.messages.iter().find(|m| m.id == id) {
            Some(m) => m,
            None => return Err(Fault::new("stale", locale, id)),
        };
        let ack = match msg.locales.iter().find(|a| a.locale == locale) {
            Some(a) => a,
            None => return Err(Fault::new("stale", locale, id)),
        };
        if ack.source != current_source
            || ack.contract != current_contract
            || ack.protected != current_protected
        {
            return Err(Fault::new("stale", locale, id));
        }
        Ok(())
    }
}
