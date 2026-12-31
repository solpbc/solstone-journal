// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::fault::Fault;
use crate::freshness::{LocaleAck, SourceLock, SourceLockMessage};
use crate::hexutil::sha256_hex;
use crate::publish::atomic_write_file;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    id: String,
    source: String,
    contract: String,
    protected: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    locale: String,
    sha256: String,
}

impl Member {
    fn path(&self) -> String {
        format!("source-lock.d/{}.json", self.sha256)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    lock_version: u32,
    sources: Vec<Row>,
    parts: Vec<Member>,
    acknowledgments: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    locale: String,
    rows: Vec<Row>,
}

fn invalid() -> Fault {
    Fault::catalog("lock-syntax")
}

fn bytes(value: &impl Serialize) -> Result<Vec<u8>, Fault> {
    let mut out = serde_json::to_vec(value).map_err(|_| invalid())?;
    out.push(b'\n');
    Ok(out)
}

pub(crate) fn load(path: &Path, content: &[u8]) -> Result<(SourceLock, Vec<String>), Fault> {
    #[derive(Deserialize)]
    struct Version {
        lock_version: u32,
    }
    let version: Version = serde_json::from_slice(content).map_err(|_| invalid())?;
    match version.lock_version {
        1 => {
            return Ok((
                serde_json::from_slice(content).map_err(|_| invalid())?,
                vec![],
            ));
        }
        2 => (),
        _ => return Err(Fault::catalog("unsupported-version")),
    }
    let index: Index = serde_json::from_slice(content).map_err(|_| invalid())?;
    if !index.sources.windows(2).all(|w| w[0].id < w[1].id)
        || !index.parts.windows(2).all(|w| w[0].locale < w[1].locale)
    {
        return Err(invalid());
    }
    let mut messages: Vec<_> = index
        .sources
        .into_iter()
        .map(|r| SourceLockMessage {
            id: r.id,
            source: r.source,
            contract: r.contract,
            protected: r.protected,
            locales: vec![],
        })
        .collect();
    let mut paths = Vec::new();
    let mut count = 0;
    for member in index.parts {
        if member.sha256.len() != 64 || !member.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid());
        }
        let rel = member.path();
        let data = fs::read(path.with_file_name(&rel))
            .map_err(|_| Fault::new("lock-missing", &member.locale, "*"))?;
        if sha256_hex(&data) != member.sha256 {
            return Err(invalid());
        }
        let part: Part = serde_json::from_slice(&data).map_err(|_| invalid())?;
        if part.locale != member.locale
            || part.rows.is_empty()
            || !part.rows.windows(2).all(|w| w[0].id < w[1].id)
        {
            return Err(invalid());
        }
        count += part.rows.len();
        for row in part.rows {
            let pos = messages
                .binary_search_by(|m| m.id.cmp(&row.id))
                .map_err(|_| invalid())?;
            messages[pos].locales.push(LocaleAck {
                locale: part.locale.clone(),
                source: row.source,
                contract: row.contract,
                protected: row.protected,
            });
        }
        paths.push(rel);
    }
    if count != index.acknowledgments {
        return Err(invalid());
    }
    Ok((
        SourceLock {
            lock_version: 2,
            messages,
        },
        paths,
    ))
}

// Until the index rename, the old index and all of its parts remain intact.
pub(crate) fn stage(lock: &SourceLock, path: &Path) -> Result<(Vec<u8>, Vec<String>), Fault> {
    let mut parts: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    let mut index = Index {
        lock_version: 2,
        sources: vec![],
        parts: vec![],
        acknowledgments: 0,
    };
    for m in &lock.messages {
        index.sources.push(Row {
            id: m.id.clone(),
            source: m.source.clone(),
            contract: m.contract.clone(),
            protected: m.protected.clone(),
        });
        for a in &m.locales {
            index.acknowledgments += 1;
            parts.entry(a.locale.clone()).or_default().push(Row {
                id: m.id.clone(),
                source: a.source.clone(),
                contract: a.contract.clone(),
                protected: a.protected.clone(),
            });
        }
    }
    for (locale, rows) in parts {
        let data = bytes(&Part {
            locale: locale.clone(),
            rows,
        })?;
        let member = Member {
            locale,
            sha256: sha256_hex(&data),
        };
        let dest = path.with_file_name(member.path());
        if !dest.try_exists().map_err(|_| Fault::catalog("io-error"))? {
            atomic_write_file(&dest, &data)?;
        }
        index.parts.push(member);
    }
    let data = bytes(&index)?;
    let (actual, paths) = load(path, &data)?;
    if &actual != lock {
        return Err(invalid());
    }
    Ok((data, paths))
}

pub(crate) fn save(lock: &SourceLock, path: &Path) -> Result<(), Fault> {
    let (_, old) = SourceLock::load_with_members(path)?;
    let (data, current) = stage(lock, path)?;
    atomic_write_file(path, &data)?;
    for rel in old {
        if !current.contains(&rel) {
            fs::remove_file(path.with_file_name(rel)).map_err(|_| Fault::catalog("io-error"))?;
        }
    }
    Ok(())
}
