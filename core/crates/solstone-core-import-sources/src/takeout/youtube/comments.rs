// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Comment columns have moved between exports. The text field can contain
//! an older wrapper or a comma-separated sequence of JSON fragments.

use super::{Count, Entry, Export, Kind, invalid};
use csv::StringRecord;
use serde_json::Value;
use std::io;

fn words(raw: &str) -> Option<String> {
    if !raw.trim_start().starts_with(['{', '[']) {
        return Some(raw.to_owned());
    }
    let encoded = raw
        .replace('\r', "\\r")
        .replace('\n', "\\n")
        .replace('\t', "\\t");
    let value: Value = serde_json::from_str(&format!("[{encoded}]")).ok()?;
    let first = &value[0];
    let parts = first
        .get("takeoutSegments")
        .or_else(|| first.is_array().then_some(first))
        .unwrap_or(&value);
    parts
        .as_array()?
        .iter()
        .map(|p| p["text"].as_str().or_else(|| p.as_str()))
        .collect()
}

fn field(headers: &StringRecord, key: &str) -> Option<usize> {
    headers
        .iter()
        .position(|h| h.trim().eq_ignore_ascii_case(key))
}

pub(super) fn read(bytes: &[u8], out: &mut Export) -> io::Result<()> {
    let mut reader = csv::Reader::from_reader(bytes);
    let h = reader.headers()?;
    let cols = (
        field(h, "Comment ID"),
        field(h, "Comment Create Timestamp").or_else(|| field(h, "Comment Create Timestamp (UTC)")),
        field(h, "Comment Text"),
    );
    let target = ["Video ID", "Post ID", "Playlist ID", "Parent Comment ID"]
        .map(|name| (name, field(h, name)));
    if !matches!(cols, (Some(_), Some(_), Some(_))) {
        return Err(invalid("unknown comment columns"));
    }
    let parse = |row: StringRecord| -> Option<Entry> {
        let id = row.get(cols.0?)?.trim();
        let at = row.get(cols.1?)?.trim().parse().ok()?;
        let words = words(row.get(cols.2?)?)?;
        if id.is_empty() || words.trim().is_empty() {
            return None;
        }
        let context = target
            .iter()
            .filter_map(|(key, i)| {
                let value = row.get((*i)?)?.trim();
                (!value.is_empty()).then(|| format!("{key} {value}"))
            })
            .collect::<Vec<_>>()
            .join(", ");
        Some(Entry {
            at,
            id: id.to_owned(),
            kind: Kind::Comment,
            words,
            context,
        })
    };
    for row in reader.records() {
        match row.ok().and_then(parse) {
            Some(e) => out.push(e)?,
            None => out.count(Count::UnknownRows),
        }
    }
    Ok(())
}

pub(super) fn subscriptions(bytes: &[u8], out: &mut Export) -> io::Result<()> {
    let mut reader = csv::Reader::from_reader(bytes);
    let h = reader.headers()?;
    let id = field(h, "Channel ID")
        .or_else(|| field(h, "Kanal-id"))
        .ok_or_else(|| invalid("unknown subscriptions"))?;
    for row in reader.records() {
        if row.is_ok_and(|r| r.get(id).is_some_and(|v| !v.trim().is_empty())) {
            out.count(Count::UndatedSubscriptions)
        } else {
            out.count(Count::UnknownRows)
        }
    }
    Ok(())
}
