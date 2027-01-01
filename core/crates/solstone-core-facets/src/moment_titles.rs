// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The title of the activity a moment of the journal belongs to now.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;
use solstone_core_format::{reaction_display, talent_display};
use solstone_core_segment::{effective_activity_stream, segment_removed};

use crate::moment_copies::level;
use crate::{
    ActivityRecord, list_declared_facet_names, load_activity_records_readable,
    observe_facet_declaration,
};

/// Looks titles up as the owner's day view shows them, reading each day once.
pub struct MomentTitles {
    root: PathBuf,
    locale: String,
    facets: Vec<String>,
    days: HashMap<String, Vec<ActivityRecord>>,
}

impl MomentTitles {
    #[must_use]
    pub fn new(root: &Path, locale: &str) -> Self {
        let mut facets = list_declared_facet_names(root).unwrap_or_default();
        facets.retain(|facet| {
            observe_facet_declaration(root, facet)
                .ok()
                .flatten()
                .is_none_or(|declared| declared.muted != Some(true))
        });
        Self {
            root: root.to_owned(),
            locale: locale.to_owned(),
            facets,
            days: HashMap::new(),
        }
    }

    /// The title of the activity that holds the recording `key` of `stream` on
    /// `day`: of several, the one whose facet the moment belongs to most.
    /// `None` when no activity the owner is shown holds it, and when the owner
    /// removed the recording.
    pub fn of(&mut self, day: &str, stream: &str, key: &str) -> Option<String> {
        solstone_core_time::parse_day(day)?;
        if segment_removed(&self.root, day, stream, key) {
            return None;
        }
        let root = &self.root;
        let facets = &self.facets;
        let locale = &self.locale;
        self.days
            .entry(day.to_owned())
            .or_insert_with(|| {
                facets
                    .iter()
                    .flat_map(|facet| shown_records(root, facet, day, locale))
                    .collect()
            })
            .iter()
            .filter(|record| {
                record
                    .get("segments")
                    .and_then(Value::as_array)
                    .is_some_and(|keys| keys.iter().any(|own| own.as_str() == Some(key)))
                    && effective_activity_stream(root, day, record).is_none_or(|own| own == stream)
            })
            .min_by(|left, right| level(right).total_cmp(&level(left)))
            .and_then(|record| record.get("title")?.as_str())
            .map(str::to_owned)
    }
}

fn shown_records(root: &Path, facet: &str, day: &str, locale: &str) -> Vec<ActivityRecord> {
    let mut records = load_activity_records_readable(root, facet, day, false).unwrap_or_default();
    if locale != "en-US"
        && let Some(receipts) =
            talent_display::read(root, &talent_display::activity_path(root, facet, day))
    {
        for record in &mut records {
            talent_display::project_story(record, &receipts, locale);
        }
    }
    for record in &mut records {
        reaction_display::project(record, locale);
        talent_display::project_numbered_speech(record);
    }
    records
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;

    const DAY: &str = "20260510";
    const KEY: &str = "100000_300";

    fn journal() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        for facet in ["garden", "work"] {
            crate::create_facet(root.path(), facet, facet, "", "", "", None).unwrap();
        }
        root
    }

    fn put(root: &Path, facet: &str, records: &[Value]) {
        let path = root.join(format!("facets/{facet}/activities/{DAY}.jsonl"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let rows = records.iter().map(|record| format!("{record}\n"));
        fs::write(path, rows.collect::<String>()).unwrap();
    }

    fn activity(id: &str, more: Value) -> Value {
        let mut record = json!({"id": id, "activity": "meeting", "title": id,
            "stream": "desk", "segments": ["093000_300", KEY]});
        record
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        record
    }

    fn title(root: &Path) -> Option<String> {
        MomentTitles::new(root, "en-US").of(DAY, "desk", KEY)
    }

    #[test]
    fn a_moment_has_the_title_its_activity_has_now() {
        let root = journal();
        assert_eq!(title(root.path()), None);
        put(root.path(), "garden", &[activity("Planting", json!({}))]);
        assert_eq!(title(root.path()).as_deref(), Some("Planting"));
        // Moved to another facet and renamed.
        put(root.path(), "garden", &[]);
        put(
            root.path(),
            "work",
            &[activity("a", json!({"title": " Seed order "}))],
        );
        assert_eq!(title(root.path()).as_deref(), Some("Seed order"));
        // Of several, the one it belongs to most.
        put(
            root.path(),
            "garden",
            &[
                activity("Less", json!({"level_avg": 0.2})),
                activity("Most", json!({"level_avg": 0.6})),
            ],
        );
        assert_eq!(title(root.path()).as_deref(), Some("Most"));
    }

    #[test]
    fn a_reaction_stored_with_codes_is_titled_in_words() {
        let root = journal();
        let stream = format!("import.bluesky.{}", "a".repeat(64));
        let coded = "ada.example liked a post by did:plc:abc234.";
        put(
            root.path(),
            "garden",
            &[activity("a", json!({"title": coded, "stream": stream}))],
        );
        let file = root
            .path()
            .join(format!("facets/garden/activities/{DAY}.jsonl"));
        let stored = fs::read(&file).unwrap();
        for locale in ["en-US", "de"] {
            assert_eq!(
                MomentTitles::new(root.path(), locale).of(DAY, &stream, KEY),
                reaction_display::sentence(locale, "like", None)
            );
        }
        assert_eq!(
            fs::read(&file).unwrap(),
            stored,
            "showing it changes nothing"
        );
    }

    #[test]
    fn a_moment_of_nothing_the_owner_is_shown_has_no_title() {
        for record in [
            activity("Hidden", json!({"hidden": true})),
            activity("Other recording", json!({"stream": "phone"})),
            activity("Other time", json!({"segments": ["110000_300"]})),
            activity("Plan", json!({"source": "anticipated"})),
        ] {
            let root = journal();
            put(root.path(), "garden", std::slice::from_ref(&record));
            assert_eq!(title(root.path()), None, "{record}");
        }
        let root = journal();
        put(root.path(), "garden", &[activity("Planting", json!({}))]);
        // Its recording is in the trash.
        let dir = root.path().join(format!("chronicle/{DAY}/desk/{KEY}"));
        fs::create_dir_all(&dir).unwrap();
        assert!(title(root.path()).is_some());
        fs::write(dir.join("tombstone.json"), "{}").unwrap();
        assert_eq!(title(root.path()), None);
        fs::remove_file(dir.join("tombstone.json")).unwrap();
        // Its facet is muted.
        crate::set_facet_muted(root.path(), "garden", true).unwrap();
        assert_eq!(title(root.path()), None);
    }

    #[test]
    fn a_record_that_names_no_stream_is_of_the_one_its_recordings_are_in() {
        let root = journal();
        let mut record = activity("Planting", json!({}));
        record.as_object_mut().unwrap().remove("stream");
        put(root.path(), "garden", &[record]);
        fs::create_dir_all(root.path().join(format!("chronicle/{DAY}/{KEY}"))).unwrap();
        let mut titles = MomentTitles::new(root.path(), "en-US");
        assert_eq!(titles.of(DAY, "_default", KEY).as_deref(), Some("Planting"));
        assert_eq!(titles.of(DAY, "desk", KEY), None);
        assert_eq!(titles.of("../20260510", "_default", KEY), None);
    }
}
