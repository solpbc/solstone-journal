// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{Entry, invalid};
use crate::takeout::plan::ProductPlan;
use jiff::{
    Timestamp,
    civil::{Date, DateTime},
    tz::TimeZone,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::io;
pub(super) type Selection = BTreeMap<String, String>;

pub(super) fn copy(key: &str) -> String {
    solstone_core_cli_copy::text(&format!("journal.cli.importer.blog.{key}"))
}
pub(super) fn detail(key: &str, value: &str) -> String {
    solstone_core_cli_copy::strings(
        &format!("journal.cli.importer.blog.{key}"),
        [("value", value)],
    )
}
pub(super) fn option(
    plan: &mut ProductPlan,
    selection: &Selection,
    key: &str,
    label: String,
    names: &[&str],
) -> io::Result<String> {
    let value = selection.get(key).map(String::as_str).unwrap_or(names[0]);
    if !names.contains(&value) {
        return Err(invalid("unknown blog import choice"));
    }
    let options: Vec<_> = names
        .iter()
        .map(|n| json!({"value":n,"label":copy(n)}))
        .collect();
    plan.choices
        .push(json!({"key":key,"label":label,"options":options,"selected":value}));
    Ok(value.to_owned())
}
pub(super) fn input(
    plan: &mut ProductPlan,
    selection: &Selection,
    key: &str,
    label: String,
    default: &str,
) -> String {
    let value = selection
        .get(key)
        .map(String::as_str)
        .unwrap_or(default)
        .trim();
    plan.choices
        .push(json!({"key":key,"label":label,"type":"text","selected":value}));
    value.to_owned()
}
pub(super) fn absolute(value: &str) -> Option<Timestamp> {
    value
        .parse::<Timestamp>()
        .ok()
        .or_else(|| jiff::fmt::rfc2822::parse(value).ok().map(|z| z.timestamp()))
}
pub(super) enum Placement {
    Known(Timestamp),
    Fold(Timestamp, Timestamp),
    Missing,
}
pub(super) fn time(e: &Entry, source_zone: &TimeZone, journal_zone: &TimeZone) -> Placement {
    if let Some(t) = absolute(&e.date) {
        return Placement::Known(t);
    }
    let value = if e.local_date.is_empty() {
        &e.date
    } else {
        &e.local_date
    };
    let (civil, zone) = if value.len() == 10 {
        let Ok(day) = value.parse::<Date>() else {
            return Placement::Missing;
        };
        // Use the center of this journal date for the storage coordinate only.
        // The source record and manifest retain day precision.
        (day.at(12, 0, 0, 0), journal_zone)
    } else {
        let Ok(dt) = value.parse::<DateTime>() else {
            return Placement::Missing;
        };
        (dt, source_zone)
    };
    match solstone_core_time::from_local(zone, civil) {
        solstone_core_time::LocalResult::Single(t) => Placement::Known(t.timestamp()),
        solstone_core_time::LocalResult::Ambiguous(a, b) => {
            Placement::Fold(a.timestamp(), b.timestamp())
        }
        solstone_core_time::LocalResult::None => Placement::Missing,
    }
}
