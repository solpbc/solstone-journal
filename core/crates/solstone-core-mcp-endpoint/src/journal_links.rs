// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner links attached only after a tool has admitted a row. These are
//! pointers, never credentials or tool references.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;
use solstone_core_journal_link::{Place, seal};
use solstone_core_transcripts_web::{day_segment_list, day_segment_ref};

pub(crate) fn attach(journal: &Path, row: &mut Value, place: Place) {
    if let Some(sealed) = seal(journal, &place) {
        row["link"] = Value::String(format!("https://go.solstone.app/j#{sealed}"));
    }
}

pub(crate) fn activity(journal: &Path, row: &mut Value, facet: &str, day: &str, id: &str) {
    attach(
        journal,
        row,
        Place::Activity {
            facet: facet.to_owned(),
            day: day.to_owned(),
            id: id.to_owned(),
        },
    );
}

enum DayLinkCache {
    /// No named `_default` directory was present on this day; each `(stream, segment)`
    /// is checked once via `day_segment_ref` without scanning sibling segments or
    /// reading `health/*.jsonl`. A single-segment error caches `false` only for that
    /// `(stream, segment)` so valid sibling segments on the same day keep their links.
    Direct(BTreeMap<(String, String), bool>),
    /// A named `_default` directory existed on this day, so visibility came from
    /// `day_segment_list` to preserve whole-day `AmbiguousNamedDefault` refusal.
    /// An empty set is cached if the listing failed.
    FullDay(BTreeSet<(String, String)>),
}

/// One response's cache of recording-link visibility.
///
/// On days without a named `_default` directory, each recording is verified via
/// [`day_segment_ref`] (skipping sibling-segment scans and `health/*.jsonl` reads,
/// and excluding owner-deleted segments). That deliberately diverges from the
/// full-day check used when opening a link: on a day with an unreadable unrelated
/// `health/*.jsonl`, unreadable unrelated stream directory, or non-UTF-8 unrelated
/// sibling segment, an optional link may still be emitted and refused only if opened.
/// Failed checks omit optional recording links without losing rows and warn at most
/// once per day.
#[derive(Default)]
pub(crate) struct Recordings {
    days: BTreeMap<String, DayLinkCache>,
    logged_failed_days: BTreeSet<String>,
}

impl Recordings {
    fn warn_failed_day(&mut self, day: &str) {
        if self.logged_failed_days.insert(day.to_owned()) {
            log::warn!("journal link recording list unavailable; optional recording links omitted");
        }
    }

    pub(crate) fn attach(
        &mut self,
        journal: &Path,
        row: &mut Value,
        day: &str,
        stream: &str,
        segment: &str,
    ) {
        if !self.days.contains_key(day) {
            let has_named_default = solstone_core_journal_io::day_path(journal, day, false)
                .and_then(|day_path| {
                    solstone_core_journal_io::path_lexists(
                        &day_path.join(solstone_core_journal_io::paths::DEFAULT_STREAM),
                    )
                });
            match has_named_default {
                Ok(true) => match day_segment_list(journal, day, jiff::Timestamp::now()) {
                    Ok(listed) => {
                        let visible = listed
                            .into_iter()
                            .map(|item| (item.stream, item.key))
                            .collect();
                        self.days
                            .insert(day.to_owned(), DayLinkCache::FullDay(visible));
                    }
                    Err(_) => {
                        self.warn_failed_day(day);
                        self.days
                            .insert(day.to_owned(), DayLinkCache::FullDay(BTreeSet::new()));
                    }
                },
                Ok(false) => {
                    self.days
                        .insert(day.to_owned(), DayLinkCache::Direct(BTreeMap::new()));
                }
                Err(_) => {
                    self.warn_failed_day(day);
                    self.days
                        .insert(day.to_owned(), DayLinkCache::FullDay(BTreeSet::new()));
                }
            }
        }
        let key = (stream.to_owned(), segment.to_owned());
        let mut failed = false;
        let visible = match self.days.get_mut(day).expect("inserted above") {
            DayLinkCache::FullDay(listed) => listed.contains(&key),
            DayLinkCache::Direct(entries) => {
                if let Some(&cached) = entries.get(&key) {
                    cached
                } else {
                    let ok = match day_segment_ref(
                        journal,
                        day,
                        stream,
                        segment,
                        jiff::Timestamp::now(),
                    ) {
                        Ok(Some(_)) => true,
                        Ok(None) => false,
                        Err(_) => {
                            failed = true;
                            false
                        }
                    };
                    entries.insert(key, ok);
                    ok
                }
            }
        };
        if failed {
            self.warn_failed_day(day);
        }
        if visible {
            attach(
                journal,
                row,
                Place::Recording {
                    day: day.to_owned(),
                    stream: stream.to_owned(),
                    segment: segment.to_owned(),
                },
            );
        }
    }

    /// A search hit's admitted activity identity, or the recording its path
    /// names. Day documents and memory notes are not recording places.
    pub(crate) fn entry(
        &mut self,
        journal: &Path,
        row: &mut Value,
        path: &str,
        activity_id: Option<&str>,
    ) {
        let parts: Vec<_> = path
            .strip_prefix("chronicle/")
            .unwrap_or(path)
            .split('/')
            .collect();
        match parts.as_slice() {
            ["facets", facet, "activities", day_file] => {
                if let (Some(day), Some(id)) = (day_file.strip_suffix(".jsonl"), activity_id) {
                    activity(journal, row, facet, day, id);
                }
            }
            [day, stream, segment, ..]
                if solstone_core_journal_io::is_day_key(day)
                    && solstone_core_transcripts::segment_clock(segment).is_some()
                    && !stream.starts_with("agent-memory-") =>
            {
                self.attach(journal, row, day, stream, segment);
            }
            [day, segment, ..]
                if solstone_core_journal_io::is_day_key(day)
                    && solstone_core_transcripts::segment_clock(segment).is_some() =>
            {
                self.attach(
                    journal,
                    row,
                    day,
                    solstone_core_journal_io::paths::DEFAULT_STREAM,
                    segment,
                );
            }
            _ => {}
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    #[test]
    fn journal_links_failed_day_preserves_rows_and_other_days_links() {
        let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
        let root = journal.path();
        // A named _default cannot be represented as a recording identity.
        // The page's scan refuses the day, even though one row is readable.
        for (day, stream) in [
            ("20260304", "desk"),
            ("20260304", "_default"),
            ("20260305", "desk"),
        ] {
            let dir = root
                .join("chronicle")
                .join(day)
                .join(stream)
                .join("090000_300");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("meeting_transcript.md"), "a readable line").unwrap();
        }
        assert!(day_segment_list(root, "20260304", jiff::Timestamp::now()).is_err());
        let mut links = Recordings::default();
        let original = json!({"reference":"kept", "entries":["a readable line"]});
        let mut failed = original.clone();
        links.attach(root, &mut failed, "20260304", "desk", "090000_300");
        assert_eq!(failed, original);
        let mut good = original;
        links.attach(root, &mut good, "20260305", "desk", "090000_300");
        let sealed = good["link"].as_str().unwrap().split_once('#').unwrap().1;
        assert_eq!(
            solstone_core_journal_link::open(root, sealed),
            Ok(Place::Recording {
                day: "20260305".into(),
                stream: "desk".into(),
                segment: "090000_300".into(),
            })
        );
    }

    #[test]
    fn journal_links_only_listed_recordings_get_urls_beside_body_windows_and_workouts() {
        let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
        let root = journal.path();
        for (stream, file) in [
            ("desk", "meeting_transcript.md"),
            ("import.apple_health", "body.jsonl"),
            ("import.strava", "workout.json"),
        ] {
            let dir = root
                .join("chronicle/20260304")
                .join(stream)
                .join("090000_300");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(file), "{}\n").unwrap();
        }
        let mut links = Recordings::default();
        let original = json!({"reference":"kept"});
        for stream in ["import.apple_health", "import.strava", "absent"] {
            let mut row = original.clone();
            links.attach(root, &mut row, "20260304", stream, "090000_300");
            assert_eq!(row, original, "{stream}");
        }
        let mut good = original;
        links.attach(root, &mut good, "20260304", "desk", "090000_300");
        assert!(good["link"].is_string());
    }

    #[test]
    fn journal_links_damaged_root_does_not_replace_key_or_drop_row() {
        let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
        fs::create_dir(journal.path().join("link")).unwrap();
        fs::write(journal.path().join("link/root.key"), "damaged").unwrap();
        let original = json!({"reference":"kept", "title":"an activity"});
        let mut row = original.clone();
        activity(journal.path(), &mut row, "work", "20260304", "meeting");
        assert_eq!(row, original);
        assert_eq!(
            fs::read_to_string(journal.path().join("link/root.key")).unwrap(),
            "damaged"
        );
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    #[test]
    fn single_segment_error_keeps_sibling_links_and_records_day_once() {
        let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
        let root = journal.path();
        let good_dir = root.join("chronicle/20260304/desk/090000_300");
        fs::create_dir_all(&good_dir).unwrap();
        fs::write(good_dir.join("meeting_transcript.md"), "a line\n").unwrap();
        // A regular file where a segment directory is expected returns an ExactLookupError::WrongKind.
        let bad_dir = root.join("chronicle/20260304/desk/100000_300");
        fs::write(&bad_dir, b"not a directory").unwrap();

        let mut links = Recordings::default();
        let original = json!({"reference": "kept"});
        let mut bad_row = original.clone();
        links.attach(root, &mut bad_row, "20260304", "desk", "100000_300");
        assert_eq!(bad_row, original);
        assert_eq!(links.logged_failed_days.len(), 1);
        assert!(links.logged_failed_days.contains("20260304"));

        // A second error on the same day does not add a duplicate warning entry.
        let bad_dir_two = root.join("chronicle/20260304/desk/110000_300");
        fs::write(&bad_dir_two, b"not a directory").unwrap();
        let mut bad_row_two = original.clone();
        links.attach(root, &mut bad_row_two, "20260304", "desk", "110000_300");
        assert_eq!(bad_row_two, original);
        assert_eq!(links.logged_failed_days.len(), 1);

        // The valid sibling segment on the same day still receives its link.
        let mut good_row = original;
        links.attach(root, &mut good_row, "20260304", "desk", "090000_300");
        assert!(good_row["link"].is_string());
    }
}
