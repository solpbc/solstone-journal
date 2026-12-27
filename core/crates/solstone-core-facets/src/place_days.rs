// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The places that came up on a day, whether or not the daily log kept them.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;
use solstone_core_entity_matching::{PLACE_TYPE, entity_id_for};
use solstone_core_journal_io::side_by_side::side_by_side;
use solstone_core_journal_io::{PathError, PathOrDay, Segment, iter_segments};

/// How long after a place came up it can come up again and be saved.
pub const PLACE_WINDOW_DAYS: i64 = 7;
/// The days in that window it has to come up on. The daily log has to have
/// kept it on one of them.
pub const PLACE_MIN_DAYS: usize = 2;

/// Every name read as a place in a moment of `day`, in any facet, as the id a
/// place of that name is saved under. A business with an address is read as a
/// company on some days, so a company's name is here too. `counts` leaves
/// moments out.
///
/// A moment with nothing readable names nothing. A day that can't be listed is
/// an error.
pub fn places_that_came_up(
    journal_root: &Path,
    day: &str,
    counts: impl Fn(&Segment) -> bool,
) -> Result<BTreeSet<String>, PathError> {
    let moments: Vec<_> = iter_segments(journal_root, PathOrDay::Day(day))?
        .into_iter()
        .filter(counts)
        .map(|segment| segment.path().join("talents/sense.json"))
        .collect();
    let named = side_by_side(&moments, |path| {
        let moment = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        moment
            .as_ref()
            .and_then(|moment| moment["entities"].as_array())
            .into_iter()
            .flatten()
            .filter(|row| {
                row["type"].as_str().is_some_and(|kind| {
                    let kind = kind.trim();
                    kind.eq_ignore_ascii_case(PLACE_TYPE) || kind.eq_ignore_ascii_case("Company")
                })
            })
            .filter_map(|row| row["name"].as_str())
            .map(|name| entity_id_for(name.trim(), Some(PLACE_TYPE)))
            .collect::<Vec<_>>()
    });
    Ok(named.into_iter().flatten().collect())
}
