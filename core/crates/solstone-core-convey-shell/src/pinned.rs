// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One resolver for the views pinned to the side rail and one-time pin offers.
//!
//! Stored values live in `config/journal.json` → `convey.pinned_views` and
//! `convey.pin_offers_seen`. Reads use [`read_journal_config`] and never
//! materialize a missing file.
//!
//! Memories took the place of Transcripts. A saved `transcripts` reads as
//! `memories`, and a list saved before the change that holds neither shows
//! Memories last. The first pin the owner changes afterwards saves the list as
//! they see it, with `convey.pins_hold_memories`, and nothing is added again.

use std::collections::HashSet;
use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_journal_config::{ConfigLoadError, read_journal_config};

use crate::registry::served_apps;
use crate::session_gate::hidden_app;

pub(crate) const PINNED_VIEWS_KEY: &str = "pinned_views";
pub(crate) const PIN_OFFERS_SEEN_KEY: &str = "pin_offers_seen";

const PINS_HOLD_MEMORIES_KEY: &str = "pins_hold_memories";
const MEMORIES: &str = "memories";

pub const DEFAULT_PINNED_VIEWS: &[&str] = &[MEMORIES, "entities", "activities", "curation"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellPinState {
    pub pinned: Vec<String>,
    pub pin_offers_seen: Vec<String>,
}

/// The view that answers to `name` now. A page opened before Transcripts went
/// still names it.
pub(crate) fn current_view(name: &str) -> &str {
    if name == "transcripts" {
        MEMORIES
    } else {
        name
    }
}

pub fn is_pinnable(name: &str) -> bool {
    served_apps(true).any(|app| app.name == name && app.pinnable)
}

pub(crate) fn known_view(name: &str) -> bool {
    served_apps(true).any(|app| app.name == name)
}

fn default_pinned_views() -> Vec<String> {
    DEFAULT_PINNED_VIEWS
        .iter()
        .map(|name| (*name).to_owned())
        .collect()
}

/// Resolve a stored `pinned_views` value.
///
/// `None` is a missing key. An array of strings keeps the first pinnable
/// name of each view, and shows Memories last if it was saved before Memories
/// could be refused. Any other JSON value resolves to the defaults.
pub fn resolve(stored: Option<&Value>, holds_memories: bool) -> Vec<String> {
    let Some(value) = stored else {
        return default_pinned_views();
    };
    let Some(items) = value.as_array() else {
        return default_pinned_views();
    };
    if items.iter().any(|item| !item.is_string()) {
        return default_pinned_views();
    }
    let mut seen = HashSet::new();
    let mut resolved = Vec::new();
    for item in items {
        let Some(name) = item.as_str().map(current_view) else {
            continue;
        };
        if is_pinnable(name) && seen.insert(name) {
            resolved.push(name.to_owned());
        }
    }
    if !holds_memories && !seen.contains(MEMORIES) {
        resolved.push(MEMORIES.to_owned());
    }
    resolved
}

fn resolve_convey(convey: Option<&Value>) -> Vec<String> {
    let field = |key| convey.and_then(|convey| convey.get(key));
    let holds_memories = field(PINS_HOLD_MEMORIES_KEY).and_then(Value::as_bool) == Some(true);
    resolve(field(PINNED_VIEWS_KEY), holds_memories)
}

/// Resolve a stored `pin_offers_seen` value.
///
/// `None` or a malformed shape resolves to an empty list; valid string arrays
/// keep the first pinnable name of each view.
pub fn resolve_pin_offers_seen(stored: Option<&Value>) -> Vec<String> {
    let Some(value) = stored else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    if items.iter().any(|item| !item.is_string()) {
        return Vec::new();
    }
    let mut seen = HashSet::new();
    let mut resolved = Vec::new();
    for item in items {
        let Some(name) = item.as_str() else {
            continue;
        };
        if is_pinnable(name) && seen.insert(name) {
            resolved.push(name.to_owned());
        }
    }
    resolved
}

/// Read both `pinned` and `pin_offers_seen` from a single `read_journal_config` call.
pub fn read_shell_pin_state(journal_root: &Path) -> Result<ShellPinState, ConfigLoadError> {
    let read = read_journal_config(journal_root)?;
    let config = read.config.as_ref();
    Ok(ShellPinState {
        pinned: shown(pinned_from_config(config), journal_root),
        pin_offers_seen: shown(pin_offers_seen_from_config(config), journal_root),
    })
}

/// What an answer may name. The saved list keeps a hidden view's pin, because
/// the next change writes the list back, and the view can return.
pub(crate) fn shown(mut views: Vec<String>, journal_root: &Path) -> Vec<String> {
    views.retain(|view| !hidden_app(view, journal_root));
    views
}

pub(crate) fn pinned_from_config(config: Option<&Map<String, Value>>) -> Vec<String> {
    let Some(config) = config else {
        return default_pinned_views();
    };
    match config.get("convey") {
        None => default_pinned_views(),
        Some(convey) if convey.is_object() => resolve_convey(Some(convey)),
        Some(_) => default_pinned_views(),
    }
}

pub(crate) fn pin_offers_seen_from_config(config: Option<&Map<String, Value>>) -> Vec<String> {
    let Some(config) = config else {
        return Vec::new();
    };
    match config.get("convey") {
        Some(convey) if convey.is_object() => {
            resolve_pin_offers_seen(convey.get(PIN_OFFERS_SEEN_KEY))
        }
        _ => Vec::new(),
    }
}

/// Apply a pin or unpin to the in-memory config map.
///
/// The caller holds the journal config lock. A non-object `convey` is refused
/// and the map is left untouched. `changed` is true only when the resolved
/// membership changes; a no-op leaves a dirty stored value in place.
pub(crate) fn toggle(
    config: &mut Map<String, Value>,
    view: &str,
    pin: bool,
) -> Result<(Vec<String>, bool), String> {
    if let Some(convey) = config.get("convey")
        && !convey.is_object()
    {
        return Err("convey must be an object".to_owned());
    }
    let current = resolve_convey(config.get("convey"));
    let mut next = current.clone();
    if pin {
        if !next.iter().any(|name| name == view) {
            next.push(view.to_owned());
        }
    } else {
        next.retain(|name| name != view);
    }
    let changed = next != current;
    if changed {
        let convey = config
            .entry("convey".to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        let convey = convey
            .as_object_mut()
            .expect("convey is an object when a pin changes");
        convey.insert(
            PINNED_VIEWS_KEY.to_owned(),
            Value::Array(next.iter().cloned().map(Value::String).collect()),
        );
        convey.insert(PINS_HOLD_MEMORIES_KEY.to_owned(), Value::Bool(true));
    }
    Ok((next, changed))
}

/// Record a one-time pin offer as seen in the in-memory config map.
///
/// Idempotent: if `view` is already in the resolved `pin_offers_seen` list,
/// `changed` is false and the map is left untouched.
pub(crate) fn mark_offer_seen(
    config: &mut Map<String, Value>,
    view: &str,
) -> Result<(Vec<String>, bool), String> {
    if let Some(convey) = config.get("convey")
        && !convey.is_object()
    {
        return Err("convey must be an object".to_owned());
    }
    let stored = config
        .get("convey")
        .and_then(|convey| convey.get(PIN_OFFERS_SEEN_KEY))
        .cloned();
    let current = resolve_pin_offers_seen(stored.as_ref());
    let mut next = current.clone();
    if !next.iter().any(|name| name == view) {
        next.push(view.to_owned());
    }
    let changed = next != current;
    if changed {
        let convey = config
            .entry("convey".to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        let convey = convey
            .as_object_mut()
            .expect("convey is an object when pin_offers_seen changes");
        convey.insert(
            PIN_OFFERS_SEEN_KEY.to_owned(),
            Value::Array(next.iter().cloned().map(Value::String).collect()),
        );
    }
    Ok((next, changed))
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_PINNED_VIEWS, mark_offer_seen, pin_offers_seen_from_config, resolve,
        resolve_pin_offers_seen, toggle,
    };
    use serde_json::json;

    #[test]
    fn pinned_views_resolve_table_handles_absent_empty_unknown_dirty_and_corrupt_shapes() {
        for (stored, held, shown) in [
            (
                json!(["transcripts", "map"]),
                false,
                vec!["memories", "map"],
            ),
            (
                json!(["map", "transcripts"]),
                false,
                vec!["map", "memories"],
            ),
            (
                json!(["map", "memories", "search", "transcripts"]),
                false,
                vec!["map", "memories", "search"],
            ),
            (
                json!(["transcripts", "map", "memories"]),
                false,
                vec!["memories", "map"],
            ),
            (json!(["map"]), false, vec!["map", "memories"]),
            (json!(["map"]), true, vec!["map"]),
            (json!([]), false, vec!["memories"]),
            (json!([]), true, vec![]),
            (json!(["news"]), true, vec![]),
            (
                json!(["news", "entities", "home", "entities", "search"]),
                true,
                vec!["entities", "search"],
            ),
            (json!("oops"), false, DEFAULT_PINNED_VIEWS.to_vec()),
            (json!([1]), true, DEFAULT_PINNED_VIEWS.to_vec()),
        ] {
            assert_eq!(resolve(Some(&stored), held), shown, "{stored} {held}");
        }
        assert_eq!(resolve(None, false), DEFAULT_PINNED_VIEWS);
    }

    #[test]
    fn a_changed_pin_saves_the_list_as_shown_and_nothing_is_added_again() {
        for (before, view, pin, saved) in [
            (
                json!({}),
                "map",
                true,
                json!(["memories", "entities", "activities", "curation", "map"]),
            ),
            (
                json!({}),
                "memories",
                false,
                json!(["entities", "activities", "curation"]),
            ),
            (json!({"pinned_views": []}), "memories", false, json!([])),
            (
                json!({"pinned_views": ["map"]}),
                "memories",
                false,
                json!(["map"]),
            ),
            (
                json!({"pinned_views": ["transcripts", "map"]}),
                "map",
                false,
                json!(["memories"]),
            ),
            (
                json!({"pinned_views": ["entities"], "pins_hold_memories": true}),
                "memories",
                true,
                json!(["entities", "memories"]),
            ),
        ] {
            let mut config = json!({"convey": before, "setup": {"completed_at": 1}});
            config["convey"]["secret"] = json!("s");
            let map = config.as_object_mut().unwrap();
            let (list, changed) = toggle(map, view, pin).unwrap();
            assert!(changed, "{view} {pin}");
            assert_eq!(json!(list), saved);
            assert_eq!(
                config,
                json!({
                    "convey": {"pinned_views": saved, "pins_hold_memories": true, "secret": "s"},
                    "setup": {"completed_at": 1},
                })
            );
            assert_eq!(json!(super::pinned_from_config(config.as_object())), saved);
        }
    }

    #[test]
    fn a_press_that_changes_nothing_and_a_refused_one_leave_the_config_alone() {
        for (convey, view, pin) in [
            (
                json!({"pinned_views": ["entities", "entities", "news"]}),
                "entities",
                true,
            ),
            (json!({"pinned_views": ["map"]}), "memories", true),
            (json!({"pinned_views": ["transcripts"]}), "memories", true),
            (json!({"pinned_views": ["map"]}), "search", false),
        ] {
            let mut config = json!({"convey": convey});
            let before = config.clone();
            let (_, changed) = toggle(config.as_object_mut().unwrap(), view, pin).unwrap();
            assert!(!changed);
            assert_eq!(config, before);
        }
        let mut blocked = json!({"convey": ["not", "an", "object"], "setup": {"completed_at": 1}});
        let before = blocked.clone();
        let error = toggle(blocked.as_object_mut().unwrap(), "map", true).unwrap_err();
        assert!(error.contains("object"));
        assert_eq!(blocked, before);
    }

    #[test]
    fn non_object_convey_reads_as_defaults() {
        let config = json!({"convey": "nope"});
        assert_eq!(
            super::pinned_from_config(config.as_object()),
            DEFAULT_PINNED_VIEWS
        );
        assert_eq!(super::pinned_from_config(None), DEFAULT_PINNED_VIEWS);
    }

    #[test]
    fn pin_offers_seen_resolves_and_marks_idempotently_preserving_siblings() {
        assert_eq!(resolve_pin_offers_seen(None), Vec::<String>::new());
        assert_eq!(
            resolve_pin_offers_seen(Some(&json!("oops"))),
            Vec::<String>::new()
        );
        assert_eq!(
            resolve_pin_offers_seen(Some(&json!([1]))),
            Vec::<String>::new()
        );
        assert_eq!(
            resolve_pin_offers_seen(Some(&json!(["body", "home", "body", "map", "unknown"]))),
            ["body", "map"]
        );

        let mut doc = json!({"convey": {"secret": "s", "pinned_views": ["search"]}});
        let (seen, changed) = mark_offer_seen(doc.as_object_mut().unwrap(), "body").unwrap();
        assert!(changed);
        assert_eq!(seen, ["body"]);
        assert_eq!(doc["convey"]["pin_offers_seen"], json!(["body"]));
        assert_eq!(doc["convey"]["secret"], "s");
        assert_eq!(doc["convey"]["pinned_views"], json!(["search"]));

        let before = doc.clone();
        let (seen_again, changed_again) =
            mark_offer_seen(doc.as_object_mut().unwrap(), "body").unwrap();
        assert!(!changed_again);
        assert_eq!(seen_again, ["body"]);
        assert_eq!(doc, before);

        let non_obj = json!({"convey": "nope"});
        assert_eq!(
            pin_offers_seen_from_config(non_obj.as_object()),
            Vec::<String>::new()
        );
    }
}
