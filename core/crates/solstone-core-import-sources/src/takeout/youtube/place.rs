// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One transcript per journal day. Receipts and the import manifest contain
//! neither the title, comment text nor the video address.

use super::super::plan::{free_segment, live_records};
use super::{Count, Entry, Export, Kind, ProductPlan};
use crate::save::SegmentFile;
use jiff::{civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    ops::RangeInclusive,
    path::Path,
};

#[derive(Serialize, Deserialize)]
struct Receipt {
    identity: String,
    content: String,
    fraction: Option<i32>,
    refinement: bool,
}

fn hash(parts: &[&str]) -> String {
    let mut digest = Sha256::new();
    for part in parts {
        digest.update((part.len() as u64).to_be_bytes());
        digest.update(part.as_bytes());
    }
    format!("{:x}", digest.finalize())
}

impl Entry {
    fn receipt(&self) -> Receipt {
        let identity = match self.kind {
            Kind::Comment => hash(&["comment", &self.id]),
            _ => hash(&["video", &self.id, &self.at.as_second().to_string()]),
        };
        Receipt {
            identity,
            content: hash(&[&self.words, &self.context]),
            fraction: (self.kind == Kind::Json).then(|| self.at.subsec_nanosecond()),
            refinement: false,
        }
    }
    fn line(&self, zone: &TimeZone) -> String {
        let at = self
            .at
            .to_zoned_datetime(zone.clone())
            .strftime("%H:%M:%S %:z")
            .to_string();
        let mut line = match self.kind {
            Kind::Comment => format!("{at} · YouTube comment"),
            _ => format!("{at} · opened on YouTube"),
        };
        if self.kind != Kind::Comment && !self.words.is_empty() {
            line.push_str(" · ");
            line.push_str(&self.words);
        }
        if !self.context.is_empty() {
            line.push_str(" · ");
            line.push_str(&self.context);
        }
        line.push('\n');
        if self.kind == Kind::Comment {
            line.push_str(&self.words);
        } else {
            line.push_str("https://www.youtube.com/watch?v=");
            line.push_str(&self.id);
        }
        line
    }
}

#[derive(Default)]
struct Seen {
    coarse: Option<String>,
    precise: BTreeMap<i32, String>,
    refined: Option<i32>,
}

impl Seen {
    fn remember(&mut self, row: &Receipt) {
        if row.refinement {
            self.refined = row.fraction;
        } else if let Some(f) = row.fraction {
            self.precise.insert(f, row.content.clone());
        } else {
            self.coarse = Some(row.content.clone());
        }
    }

    // A whole-second HTML card can stand for just one precise JSON opening.
    // Save the match even if it is the only change. Otherwise a later subset
    // of that second could consume the same card twice.
    fn compare(&self, row: &mut Receipt) -> Option<Count> {
        let content = if let Some(f) = row.fraction {
            if let Some(s) = self.precise.get(&f) {
                s
            } else if self.refined.is_none() || self.refined == Some(f) {
                let s = self.coarse.as_ref()?;
                row.refinement = self.refined.is_none();
                s
            } else {
                return None;
            }
        } else {
            self.coarse
                .as_ref()
                .or_else(|| self.precise.values().next())?
        };
        Some(if content == &row.content {
            Count::Already
        } else {
            Count::Changed
        })
    }
}

pub(super) fn fill(
    plan: &mut ProductPlan,
    export: &mut Export,
    journal: &Path,
    zone: &TimeZone,
    dates: RangeInclusive<Date>,
) -> io::Result<()> {
    let mut history = BTreeMap::<String, Seen>::new();
    for value in live_records(journal, plan.source)? {
        let row: Receipt = serde_json::from_value(value)?;
        history
            .entry(row.identity.clone())
            .or_default()
            .remember(&row);
    }
    let mut rows = std::mem::take(&mut export.rows);
    rows.sort_by_key(|e| (e.kind == Kind::Html, e.at));
    let mut days = BTreeMap::new();
    let mut saved = Vec::new();
    for entry in rows {
        let date = entry.at.to_zoned_datetime(zone.clone()).date();
        if !dates.contains(&date) {
            export.count(Count::OutsideDates);
            continue;
        }
        let mut row = entry.receipt();
        let seen = history.entry(row.identity.clone()).or_default();
        if let Some(reason) = seen.compare(&mut row) {
            export.count(reason);
            if !row.refinement {
                continue;
            }
            plan.settles = true;
            export.count(Count::Refined);
        } else {
            export.count(if entry.kind == Kind::Comment {
                Count::Comments
            } else {
                Count::Opened
            });
            days.entry(date).or_insert_with(Vec::new).push(entry);
            plan.entries += 1;
        }
        seen.remember(&row);
        saved.push(serde_json::to_value(row)?);
    }
    plan.records = serde_json::Value::Array(saved);
    let mut reserved = BTreeSet::new();
    for (date, mut events) in days {
        events.sort_by_key(|e| e.at);
        let day = solstone_core_time::day_key(date);
        let clock = events[0]
            .at
            .to_zoned_datetime(zone.clone())
            .strftime("%H%M%S")
            .to_string();
        let segment = free_segment(
            journal,
            &plan.stream,
            &day,
            &clock,
            crate::shared::WINDOW_SECONDS..i64::from(i32::MAX),
            &mut reserved,
        )?;
        let contents = events
            .iter()
            .map(|e| e.line(zone))
            .collect::<Vec<_>>()
            .join("\n\n");
        plan.items.push(json!({"id":hash(&[&plan.stream,&day,&segment]),"type":"youtube","date":day,
            "title":"YouTube","preview":"","segments":[{"day":day,"key":segment,"stream":plan.stream}]}));
        plan.files.push(SegmentFile {
            day,
            segment,
            name: "youtube_transcript.md".to_owned(),
            contents,
            units: events.len() as u64,
            calendar: false,
            display_receipt: None,
        });
    }
    Ok(())
}
