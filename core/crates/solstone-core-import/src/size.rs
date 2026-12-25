// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Source-derived import size. Coordinates are plans, never reservations or consent.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Project work after the importer has applied the owner's choices and removed duplicates.
/// Text uses the same rounded backfill allowance as email. Attachment work is supplied by
/// the reader because only it knows which descriptions or other talent runs are needed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BulkReviewWork {
    pub changed_segments: usize,
    pub attachment_thoughts: usize,
}

impl BulkReviewWork {
    pub fn estimated_thoughts(self) -> usize {
        let allowance = self.changed_segments / 10 + usize::from(self.changed_segments % 10 >= 5);
        self.changed_segments
            .saturating_add(allowance)
            .saturating_add(self.attachment_thoughts)
    }
}

/// Sources whose saved imports require an owner-reviewed plan.
pub const BULK_REVIEW_SOURCES: &[&str] = &[
    "day_one",
    "daylio",
    "facebook",
    "instagram",
    "google_takeout",
    "linkedin",
    "mem",
    "old_blogs",
];

pub fn is_bulk_review_source(source: Option<&str>) -> bool {
    source.is_some_and(|s| BULK_REVIEW_SOURCES.contains(&s))
}

pub struct ThinkingSettings {
    pub digest: String,
    pub backfill_paused: bool,
}

pub fn thinking_settings(root: &std::path::Path) -> Result<ThinkingSettings, String> {
    use sha2::{Digest, Sha256};
    let config = solstone_core_journal_config::read_journal_config(root)
        .map_err(|e| e.to_string())?
        .config
        .unwrap_or_default();
    let policy = solstone_core_system::work_policy::WorkPolicy::from_config(&config)?;
    let settings = serde_json::json!([
        config.get("thinking"),
        config.get("talents"),
        config.get("setup"),
        config.get("providers"),
        config.get("processing"),
        config.get("services").and_then(|s| s.get("confidential"))
    ]);
    Ok(ThinkingSettings {
        digest: format!("{:x}", Sha256::digest(settings.to_string().as_bytes())),
        backfill_paused: policy.backfill_paused,
    })
}

pub type BulkSelection = std::collections::BTreeMap<String, String>;

/// Selection keys and values are opaque to the shared UI. The source verifies each
/// value against its own plan before it can change a placement.
pub fn bulk_selection(value: &serde_json::Value) -> Option<BulkSelection> {
    let fields = value.as_object()?;
    if fields.len() > 256 || value.to_string().len() > 16 * 1024 {
        return None;
    }
    fields
        .iter()
        .map(|(key, value)| {
            if key.is_empty() || key.len() > 128 {
                return None;
            }
            Some((key.clone(), value.as_str()?.to_owned()))
        })
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct Recording {
    pub day: String,
    pub stream: String,
    pub segment: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImportSize {
    pub recordings: BTreeSet<Recording>,
    pub skipped: usize,
    /// Sources without chronicle recordings (for example body data) name their own unit.
    pub other_units: Option<(String, usize)>,
    /// Workouts already listed that this import's facet would move, and the
    /// facets they'd move from.
    pub listed_moves: Option<(usize, Vec<String>)>,
}

impl ImportSize {
    pub fn days(&self) -> BTreeSet<&str> {
        self.recordings
            .iter()
            .map(|recording| recording.day.as_str())
            .collect()
    }

    pub fn announces_work(&self) -> bool {
        !self.recordings.is_empty() || self.other_units.is_some() || self.listed_moves.is_some()
    }

    pub fn render(&self, json: bool) -> String {
        self.render_for(solstone_core_cli_copy::cli_locale(), json)
    }

    pub fn render_for(&self, locale: &str, json: bool) -> String {
        if json {
            let mut size = serde_json::json!({
                "schema": "solstone.import.size.v1",
                "recordings": self.recordings.len(),
                "days": self.days().len(),
                "skipped": self.skipped,
                "other_units": self.other_units,
            });
            if let Some((count, from)) = &self.listed_moves {
                size["listed_moves"] = serde_json::json!({"count": count, "from": from});
            }
            format!("{size}\n")
        } else {
            let recordings_len = self.recordings.len();
            let recordings_str = recordings_len.to_string();
            let recordings = solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.importer.count.segment",
                &[
                    (
                        "quantity",
                        solstone_core_cli_copy::Value::Cardinal(
                            i64::try_from(recordings_len).unwrap_or(i64::MAX),
                        ),
                    ),
                    (
                        "count",
                        solstone_core_cli_copy::Value::String(&recordings_str),
                    ),
                ],
            );
            let days_len = self.days().len();
            let days_str = days_len.to_string();
            let days = solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.importer.count.day",
                &[
                    (
                        "quantity",
                        solstone_core_cli_copy::Value::Cardinal(
                            i64::try_from(days_len).unwrap_or(i64::MAX),
                        ),
                    ),
                    ("count", solstone_core_cli_copy::Value::String(&days_str)),
                ],
            );
            let mut result = format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.importer.size.recordings.across",
                    [("recordings", &recordings), ("days", &days)],
                )
            );
            if let Some((unit, count)) = &self.other_units {
                result.push_str(&format!("{count} {unit}\n"));
            }
            if self.skipped > 0 {
                result.push_str(&format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.importer.size.skipped",
                        [("count", &self.skipped)],
                    )
                ));
            }
            if let Some((count, from)) = &self.listed_moves {
                let count_str = count.to_string();
                let from_joined = from.join(", ");
                result.push_str(&format!(
                    "{}\n",
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.importer.size.listed.moves",
                        &[
                            (
                                "quantity",
                                solstone_core_cli_copy::Value::Cardinal(
                                    i64::try_from(*count).unwrap_or(i64::MAX),
                                ),
                            ),
                            ("count", solstone_core_cli_copy::Value::String(&count_str)),
                            ("from", solstone_core_cli_copy::Value::String(&from_joined)),
                        ],
                    )
                ));
            }
            result
        }
    }

    /// Whether a size notice rendered by [`ImportSize::render`] names anything to
    /// add or update. A preview that finds nothing (an already imported file,
    /// archive content already present) has nothing to announce before the import,
    /// so the import's own outcome line stays the first line owners and scripts read.
    /// Output this renderer did not produce is treated as an announcement.
    pub fn rendered_announces_work(rendered: &str) -> bool {
        Self::rendered_announces_work_for(solstone_core_cli_copy::cli_locale(), rendered)
    }

    pub fn rendered_announces_work_for(locale: &str, rendered: &str) -> bool {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(rendered.trim_end()) {
            return !(value["schema"] == "solstone.import.size.v1"
                && value["recordings"] == 0
                && value["other_units"].is_null()
                && value["listed_moves"].is_null());
        }
        let empty_first_line = Self::default().render_for(locale, false);
        let empty_first_line = empty_first_line.trim_end();
        let skipped_template = solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.importer.size.skipped",
            &[("count", solstone_core_cli_copy::Value::String("\x1f"))],
        );
        let (skip_prefix, skip_suffix) = skipped_template
            .split_once('\x1f')
            .unwrap_or(("", " skipped"));
        let mut lines = rendered.lines();
        !(lines.next() == Some(empty_first_line)
            && lines.all(|line| {
                line.strip_prefix(skip_prefix)
                    .and_then(|rest| rest.strip_suffix(skip_suffix))
                    .is_some_and(|count| count.parse::<usize>().is_ok())
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sized(recordings: usize, skipped: usize, other_units: Option<(&str, usize)>) -> ImportSize {
        ImportSize {
            recordings: (0..recordings)
                .map(|index| Recording {
                    day: format!("2026031{index}"),
                    stream: "import.audio".to_owned(),
                    segment: "120000_60".to_owned(),
                })
                .collect(),
            skipped,
            other_units: other_units.map(|(unit, count)| (unit.to_owned(), count)),
            listed_moves: None,
        }
    }

    #[test]
    fn bulk_work_counts_placements_and_attachment_runs_after_selection() {
        use super::{BulkReviewWork, bulk_selection};
        for (changed_segments, attachment_thoughts, expected) in [
            (0, 0, 0),
            (0, 3, 3),
            (4, 0, 4),
            (5, 2, 8),
            (usize::MAX, 1, usize::MAX),
        ] {
            assert_eq!(
                BulkReviewWork {
                    changed_segments,
                    attachment_thoughts
                }
                .estimated_thoughts(),
                expected
            );
        }
        assert!(bulk_selection(&serde_json::json!({"range":"january"})).is_some());
        assert!(bulk_selection(&serde_json::json!({"range":5})).is_none());
    }

    #[test]
    fn only_a_size_with_nothing_to_add_is_quiet_in_both_renderings() {
        for json in [false, true] {
            for (size, announces) in [
                (sized(0, 0, None), false),
                (sized(0, 1, None), false),
                (sized(0, 12, None), false),
                (sized(1, 0, None), true),
                (sized(2, 1, None), true),
                (sized(0, 0, Some(("body rows", 3))), true),
                (sized(0, 1, Some(("body rows", 3))), true),
            ] {
                let locale = solstone_core_cli_copy::cli_locale();
                assert_eq!(
                    ImportSize::rendered_announces_work_for(locale, &size.render_for(locale, json)),
                    announces,
                    "{size:?} json={json} locale={locale}"
                );
            }
        }
        assert!(ImportSize::rendered_announces_work(
            "{\"source\":\"apple_health\"}\n"
        ));
        assert!(ImportSize::rendered_announces_work(
            "2 events, 1 unique attendee\n"
        ));
    }

    #[test]
    fn listed_moves_are_said_in_both_forms_and_absent_when_none() {
        let mut size = sized(1, 0, None);
        assert!(!size.render(true).contains("listed_moves"));
        assert!(!size.render(false).contains("already listed"));
        size.listed_moves = Some((2, vec!["Work".to_owned()]));
        assert!(
            size.render(true)
                .contains(r#""listed_moves":{"count":2,"from":["Work"]}"#)
        );
        assert!(size.render(false).contains("2 workouts already listed"));
    }
}
