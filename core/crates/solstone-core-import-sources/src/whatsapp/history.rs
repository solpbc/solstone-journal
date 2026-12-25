// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An export has no message ids. Count occurrences in each live chat, never
//! borrowing a short reply from another conversation at the same minute.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_format::content::segment_items::whatsapp_stream;
use solstone_core_format::segment::{is_date_key, segment_key};
use solstone_core_import::{import_trash::is_import_id, triage::BIDI_MARKS};

use crate::chats::{says, short};
use crate::conversations::TRANSCRIPT_FILE;
use crate::nofollow_open::open_descendant_regular;
use crate::takeout::plan::live_records;

use super::{SOURCE, invalid, parse};

#[derive(Serialize, Deserialize)]
pub(super) struct Receipt {
    pub identity: String,
    pub import_id: String,
    pub day: String,
    pub segment: String,
    pub keys: Vec<String>,
}

#[derive(Default)]
pub(super) struct Prior {
    pub label: String,
    pub people: BTreeSet<String>,
    pub counts: HashMap<String, usize>,
}

impl Prior {
    pub fn take(&mut self, key: &str) -> bool {
        if let Some(n) = self.counts.get_mut(key)
            && *n > 0
        {
            *n -= 1;
            return true;
        }
        false
    }
}

pub(super) fn chats(journal: &Path) -> io::Result<BTreeMap<String, Prior>> {
    let mut chats = BTreeMap::<String, Prior>::new();
    for row in live_records(journal, SOURCE)? {
        let r: Receipt = serde_json::from_value(row)?;
        if !whatsapp_stream(&r.identity)
            || !is_date_key(&r.day)
            || segment_key(&r.segment).as_ref() != Some(&r.segment)
        {
            return Err(invalid());
        }
        let dir = format!("chronicle/{}/{}/{}", r.day, r.identity, r.segment);
        let Some(mut lines) = transcript(journal, &dir)? else {
            continue;
        };
        let header: Value = serde_json::from_str(&lines.next().ok_or_else(invalid)??)?;
        // Repair can reuse the coordinate of a missing segment. Its old
        // receipt must never claim the replacement as well.
        if header["imported"]["id"] != r.import_id || !is_import_id(&r.import_id) {
            continue;
        }
        let prior = chats.entry(r.identity).or_default();
        prior.people.extend(
            header["people"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned),
        );
        if prior.label.is_empty() {
            let title = header["title"].as_str().ok_or_else(invalid)?;
            let id = &r.import_id;
            prior.label = format!(
                "{title} · {} · {}-{}-{} {}:{}:{}",
                r.day,
                &id[..4],
                &id[4..6],
                &id[6..8],
                &id[9..11],
                &id[11..13],
                &id[13..]
            );
        }
        for key in r.keys {
            *prior.counts.entry(key).or_default() += 1;
        }
    }
    Ok(chats)
}

fn transcript(journal: &Path, dir: &str) -> io::Result<Option<io::Lines<BufReader<fs::File>>>> {
    let file = match open_descendant_regular(journal, &format!("{dir}/{TRANSCRIPT_FILE}")) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if solstone_core_segment::owner_deleted(&journal.join(dir)).map_err(io::Error::other)? {
        return Ok(None);
    }
    Ok(Some(BufReader::new(file).lines()))
}

pub(super) fn legacy_key(sender: &str, body: &str) -> String {
    let (_, words) = parse::media(body.trim_start_matches(BIDI_MARKS));
    String::from(says(&[sender.trim_matches(BIDI_MARKS), words]))
}

/// Find the full pattern anywhere, otherwise its prefix at the end of the
/// haystack. Linear even when every message is identical.
fn matched(haystack: &[String], pattern: &[String]) -> std::ops::Range<usize> {
    if pattern.is_empty() {
        return 0..0;
    }
    let mut prefix = vec![0; pattern.len()];
    let advance = |mut n: usize, key: &str, prefix: &[usize]| {
        while n > 0 && key != pattern[n] {
            n = prefix[n - 1];
        }
        n + usize::from(key == pattern[n])
    };
    for i in 1..pattern.len() {
        prefix[i] = advance(prefix[i - 1], &pattern[i], &prefix);
    }
    let mut n = 0;
    for (i, key) in haystack.iter().enumerate() {
        n = advance(n, key, &prefix);
        if n == pattern.len() {
            return i + 1 - n..i + 1;
        }
    }
    haystack.len() - n..haystack.len()
}

/// Either file can start earlier. Keep the interval in the incoming file.
fn overlap(old: &[String], new: &[String]) -> std::ops::Range<usize> {
    let forward = matched(new, old);
    let back = matched(old, new);
    if forward.len() >= back.len() {
        forward
    } else {
        0..back.len()
    }
}

type Matches = BTreeMap<String, (String, std::ops::Range<usize>)>;

/// The text importer keeps no send time. Only a confirmed, consecutive run
/// in a transcript identified as WhatsApp can stand in for incoming words.
pub(super) fn legacy(journal: &Path, new: &[String]) -> io::Result<Matches> {
    let mut found = BTreeMap::new();
    let root = journal.join("imports");
    if !root.try_exists()? || new.is_empty() {
        return Ok(found);
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let id = entry.file_name().to_string_lossy().into_owned();
        if !entry.file_type()?.is_dir() || !is_import_id(&id) {
            continue;
        }
        let file = match open_descendant_regular(journal, &format!("imports/{id}/imported.json")) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        let manifest: Value = serde_json::from_reader(file)?;
        for seg in manifest["segments"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|s| s["stream"] == "import.text")
        {
            let day = seg["day"]
                .as_str()
                .filter(|d| is_date_key(d))
                .ok_or_else(invalid)?;
            let segment = seg["segment"]
                .as_str()
                .and_then(segment_key)
                .ok_or_else(invalid)?;
            let dir = format!("chronicle/{day}/import.text/{segment}");
            let Some(mut lines) = transcript(journal, &dir)? else {
                continue;
            };
            let Some(line) = lines.next() else { continue };
            let header: Value = serde_json::from_str(&line?)?;
            let imported = &header["imported"];
            if imported["id"] != id
                || !imported["triage"]["reasons"].as_array().is_some_and(|rs| {
                    rs.iter()
                        .any(|r| r == "whatsapp_bracketed" || r == "whatsapp_dash")
                })
            {
                continue;
            }
            let mut old = Vec::new();
            for line in lines {
                let row: Value = serde_json::from_str(&line?)?;
                if let (Some(sender), Some(body)) = (row["speaker"].as_str(), row["text"].as_str())
                {
                    let body = body.trim_start_matches(BIDI_MARKS);
                    if !solstone_core_import::triage::whatsapp_notice(body)
                        && !parse::media(body).1.is_empty()
                    {
                        old.push(legacy_key(sender, body))
                    }
                }
            }
            let matched = overlap(&old, new);
            let count = matched.len();
            if count > 0 {
                let label = header["raw"]
                    .as_str()
                    .and_then(|p| p.rsplit('/').next())
                    .unwrap_or_default();
                found.insert(
                    short(&[&id, &dir]),
                    (format!("{label} · {id} · {count}"), matched),
                );
            }
        }
    }
    Ok(found)
}
