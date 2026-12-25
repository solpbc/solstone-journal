// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! YouTube's part of a Takeout review. Deliberately absent from discovery and
//! dispatch until the source has a read permission and a verified export.

mod activity;
mod comments;
mod place;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::Serialize;
use serde_json::json;

use super::{Archive, invalid, plan::ProductPlan};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Count {
    Opened,
    Comments,
    Music,
    Posts,
    Ads,
    Searches,
    SearchFiles,
    UndatedSubscriptions,
    OutsideDates,
    UnknownRows,
    UnknownFiles,
    Already,
    Changed,
    Refined,
}

#[derive(Debug)]
struct Entry {
    at: Timestamp,
    id: String,
    kind: Kind,
    words: String,
    context: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Html,
    Json,
    Comment,
}

#[derive(Default)]
struct Export {
    limit: usize,
    exhausted: bool,
    rows: Vec<Entry>,
    counts: BTreeMap<Count, usize>,
}

impl Export {
    fn count(&mut self, reason: Count) {
        *self.counts.entry(reason).or_default() += 1;
    }

    fn push(&mut self, entry: Entry) -> io::Result<()> {
        if self.rows.len() >= self.limit {
            self.exhausted = true;
            return Err(invalid("too many YouTube entries"));
        }
        self.rows.push(entry);
        Ok(())
    }

    fn read(archive: &mut Archive, limit: usize) -> io::Result<Self> {
        const MEMBER: u64 = 128 * 1024 * 1024;
        let mut budget = 2 * MEMBER;
        let mut export = Self::default();
        for product in archive.products().map(str::to_owned).collect::<Vec<_>>() {
            let activity = product == "My Activity";
            if !activity
                && !matches!(
                    product.as_str(),
                    "YouTube" | "YouTube and YouTube Music" | "YouTube och YouTube Music"
                )
            {
                continue;
            }
            for (name, member) in archive.members(&product).cloned().unwrap_or_default() {
                let leaf = if activity {
                    let Some(leaf) = name.strip_prefix("YouTube/") else {
                        continue;
                    };
                    leaf
                } else {
                    &name
                };
                let relative = leaf.to_ascii_lowercase();
                let decoder: fn(&[u8], &mut Export) -> io::Result<()> =
                    match (activity, relative.as_str()) {
                        (true, "myactivity.json")
                        | (
                            false,
                            "history/watch-history.json" | "historik/visningshistorik.json",
                        ) => activity::json,
                        (true, "myactivity.html")
                        | (
                            false,
                            "history/watch-history.html" | "historik/visningshistorik.html",
                        ) => activity::html,
                        (
                            false,
                            "subscriptions/subscriptions.csv"
                            | "prenumerationer/prenumerationer.csv",
                        ) => comments::subscriptions,
                        (false, path)
                            if path.starts_with("comments/comments")
                                && path.ends_with(".csv")
                                && path.matches('/').count() == 1 =>
                        {
                            comments::read
                        }
                        (
                            false,
                            "history/search-history.json"
                            | "history/search-history.html"
                            | "historik/sökhistorik.html"
                            | "historik/sökhistorik.json",
                        ) => {
                            export.count(Count::SearchFiles);
                            continue;
                        }
                        _ => {
                            export.count(Count::UnknownFiles);
                            continue;
                        }
                    };
                let bytes = archive.read(&member, MEMBER.min(budget))?;
                budget -= bytes.len() as u64;
                let mut part = Self {
                    limit: limit - export.rows.len(),
                    ..Self::default()
                };
                let decoded = decoder(&bytes, &mut part);
                if part.exhausted {
                    return Err(invalid("too many YouTube entries"));
                }
                if decoded.is_err() {
                    export.count(Count::UnknownFiles);
                    continue;
                }
                export.rows.append(&mut part.rows);
                for (key, n) in part.counts {
                    *export.counts.entry(key).or_default() += n;
                }
            }
        }
        Ok(export)
    }
}

/// The caller supplies localized count lines. No service lookup or write is
/// needed to preview placement or compare against earlier confirmed imports.
pub fn plan(
    archive: &mut Archive,
    journal: &Path,
    selection: &BTreeMap<String, String>,
    zone: &TimeZone,
    today: Date,
    render: impl Fn(Count, usize) -> String,
) -> io::Result<ProductPlan> {
    let mut plan = ProductPlan::new("youtube");
    let mut date = |key: &str, label: &str| -> io::Result<Option<Date>> {
        let value = selection.get(key).map_or("", String::as_str);
        plan.choices.push(json!({"key":key, "type":"date",
            "label": solstone_core_window_catalog::text(solstone_core_cli_copy::cli_locale(),label),
            "selected":value}));
        if value.is_empty() {
            Ok(None)
        } else {
            value.parse().map(Some).map_err(|_| invalid("invalid date"))
        }
    };
    let from = date("from", "journal.window.search.date.from")?.unwrap_or(Date::MIN);
    let through = date("through", "journal.window.search.date.through")?.unwrap_or(Date::MAX);
    if through < from {
        return Err(invalid("reversed dates"));
    }
    let mut export = Export::read(archive, 500_000)?;
    place::fill(
        &mut plan,
        &mut export,
        journal,
        zone,
        from..=through.min(today),
    )?;
    plan.metadata = serde_json::to_value(&export.counts)?;
    for (key, n) in export.counts {
        plan.lines.push(render(key, n));
        if !matches!(key, Count::Opened | Count::Comments | Count::Refined) {
            plan.skipped += n;
        }
    }
    Ok(plan)
}
