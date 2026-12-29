// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Place names for Glow words, both when preparing them and when serving them.

use crate::places::{Alias, Place, PlaceStore};

pub fn clean_location_label(raw: &str) -> Option<String> {
    let label = raw.trim();
    let near = label
        .get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("near "));
    let body = if near { &label[5..] } else { label };
    if let Some((head, _)) = body.split_once(',') {
        let head = head.trim();
        if !head.is_empty() && head.split_whitespace().count() <= 3 {
            return Some(head.to_owned());
        }
    }
    (!near
        && !label.is_empty()
        && label.split_whitespace().count() <= 3
        && label.chars().count() <= 32)
        .then(|| label.to_owned())
}

pub fn excluded(place: &Place) -> bool {
    place.hidden || place.alias == Some(Alias::Work)
}

// Dormant places still exclude words. owner_name prefers the literal name,
// using the alias only when the owner hasn't given the place a name.
pub fn excluded_keys(store: &PlaceStore) -> impl Iterator<Item = String> {
    store
        .places
        .iter()
        .filter(|place| excluded(place))
        .filter_map(Place::owner_name)
        .flat_map(|name| {
            let raw = name.trim();
            [
                (!raw.is_empty()).then(|| raw.to_lowercase()),
                clean_location_label(raw).map(|short| short.to_lowercase()),
            ]
            .into_iter()
            .flatten()
        })
}
