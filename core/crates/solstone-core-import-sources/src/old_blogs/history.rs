// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::invalid;
use crate::takeout::plan::live_records;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_format::obsidian::NOTE_TRANSCRIPT_FILE;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
pub(super) const SOURCE: &str = "old_blogs";
pub(super) const STREAM: &str = "import.old_blogs";

pub(super) fn hash<T: Serialize>(input: &T) -> io::Result<String> {
    Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(input)?)))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Record {
    pub identity: String,
    pub revision: String,
    pub modified: Option<i64>,
    #[serde(default)]
    pub placement_us: Option<i64>,
    pub day: String,
    pub segment: String,
    pub assets: BTreeSet<String>,
    pub originals: BTreeSet<String>,
}
pub(super) type History = BTreeMap<String, Vec<Record>>;
pub(super) fn history(journal: &Path) -> io::Result<History> {
    let mut out = History::new();
    for row in live_records(journal, SOURCE)? {
        let record: Record = serde_json::from_value(row)?;
        if !solstone_core_format::segment::is_date_key(&record.day)
            || solstone_core_format::segment::segment_key(&record.segment).as_ref()
                != Some(&record.segment)
        {
            return Err(invalid("invalid recorded blog coordinate"));
        }
        let dir = journal
            .join("chronicle")
            .join(&record.day)
            .join(STREAM)
            .join(&record.segment);
        if dir.join(NOTE_TRANSCRIPT_FILE).try_exists()?
            && !solstone_core_segment::owner_deleted(&dir).map_err(io::Error::other)?
        {
            out.entry(record.identity.clone()).or_default().push(record);
        }
    }
    Ok(out)
}

pub(super) fn coordinate(
    journal: &Path,
    day: &str,
    proposed: &str,
    reserved: &mut BTreeSet<(String, String)>,
) -> io::Result<String> {
    let (clock, duration) = proposed
        .split_once('_')
        .ok_or_else(|| invalid("invalid segment coordinate"))?;
    let duration: u32 = duration.parse().map_err(invalid)?;
    let dir = journal.join("chronicle").join(day).join(STREAM);
    for n in duration..u32::MAX {
        let key = format!("{clock}_{n}");
        if !dir.join(&key).try_exists()?
            && !dir.join(format!(".removing_{key}")).try_exists()?
            && reserved.insert((day.to_string(), key.clone()))
        {
            return Ok(key);
        }
    }
    Err(invalid("no available blog segment"))
}
