// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    collections::{BTreeMap, BTreeSet},
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};

use jiff::Timestamp;
use solstone_core_journal_io::JournalRoot;
use solstone_core_system::daily_coverage::DailyCoveragePass;

use crate::{
    DayScan, HomeDayRevision, JournalStatsError, cache, home_day,
    model::{COUNTING_VERSION, InputRevision},
};

pub(crate) const SWEEP_DAYS: usize = 32;
const EVIDENCE_AGE_SECS: i64 = 24 * 3_600;

/// Age of the oldest actual source read, independent of the charts and recent backlog.
pub fn historical_evidence_due(root: &Path, now: Timestamp) -> bool {
    if !root.join("stats.json").is_file() {
        return false;
    }
    solstone_core_system_health::evidence_checked_at(root).is_none_or(|observed| {
        let age = now.as_second() - observed.as_second();
        !(-300..EVIDENCE_AGE_SECS).contains(&age)
    })
}

/// Resume with the least recently checked contributions. Day cache publications
/// carry the source-check time, so even an interrupted pass makes progress.
pub(crate) fn oldest(
    caches: &BTreeMap<String, DayScan>,
    now: Timestamp,
) -> (BTreeSet<String>, bool) {
    let mut order = caches
        .iter()
        .filter_map(|(day, scan)| Some((scan.daily_coverage.as_ref()?.as_of_ms, day)))
        .filter(|(observed, _)| {
            now.as_millisecond().saturating_sub(*observed) >= EVIDENCE_AGE_SECS * 1000
        })
        .collect::<Vec<_>>();
    order.sort_unstable();
    // Spread a day of evidence work over at most twelve batches on a typical
    // large journal; bound each batch on exceptionally long histories.
    let size = caches.len().div_ceil(12).clamp(SWEEP_DAYS, 128);
    let more = order.len() > size;
    (
        order
            .into_iter()
            .take(size)
            .map(|(_, day)| day.clone())
            .collect(),
        more,
    )
}

/// Load journal-wide inputs once. Dated facet inputs are shared across the
/// overlapping entity-review windows; a stream marker alone cannot certify them.
pub(crate) struct SourcePass {
    pub coverage: DailyCoveragePass,
    pub configuration: u64,
    root_id: u64,
    today: jiff::civil::Date,
    facets: Vec<PathBuf>,
    dated_entities: BTreeMap<String, u64>,
}

impl SourcePass {
    pub fn load(
        root: &Path,
        definitions: &Path,
        apps: &Path,
        day: &str,
    ) -> Result<Self, JournalStatsError> {
        let coverage = DailyCoveragePass::load_with_roots(root, definitions, apps, day)
            .map_err(JournalStatsError::Validation)?;
        let mut digest = DefaultHasher::new();
        JournalRoot::open(root)
            .map_err(|e| JournalStatsError::io(root, std::io::Error::other(e)))?
            .identity()
            .hash(&mut digest);
        let root_id = digest.finish();
        // Ordinary product releases preserve both, and with them every stored day.
        (crate::SCHEMA_VERSION, COUNTING_VERSION).hash(&mut digest);
        coverage
            .configuration_revision(root)
            .map_err(JournalStatsError::Validation)?
            .hash(&mut digest);
        let mut entries = vec![];
        let facets = crate::activities::facet_names(root)?
            .into_iter()
            .map(|name| root.join("facets").join(name))
            .collect::<Vec<_>>();
        for path in &facets {
            path.hash(&mut digest);
            for kind in ["activities", "entities", "events"] {
                cache::stat_one(root, &path.join(kind).join("shape.json"), &mut entries)?;
            }
        }
        entries.hash(&mut digest);
        Ok(Self {
            coverage,
            root_id,
            today: solstone_core_time::parse_day(day)
                .ok_or_else(|| JournalStatsError::InvalidDay(day.to_owned()))?,
            configuration: digest.finish(),
            facets,
            dated_entities: BTreeMap::new(),
        })
    }

    pub fn revision(
        &mut self,
        root: &Path,
        day: &str,
    ) -> Result<(InputRevision, HomeDayRevision), JournalStatsError> {
        let mut digest = DefaultHasher::new();
        self.configuration.hash(&mut digest);
        let home = home_day::home_day_revision_with_facets(root, day, &self.facets)?;
        home.hash(&mut digest);
        let dir = root.join("chronicle").join(day);
        let mut entries = Vec::new();
        for path in [
            "health/daily.updated",
            "health/daily-units",
            "health/experience-candidates",
            "talents",
        ] {
            cache::stat_one(&dir, &dir.join(path), &mut entries)?;
        }
        for facet in &self.facets {
            cache::stat_one(
                root,
                &facet
                    .join("entities")
                    .join(format!("{day}_observer_suggestions.json")),
                &mut entries,
            )?;
            cache::stat_tree(root, &facet.join("activities").join(day), &mut entries)?;
            cache::stat_one(
                root,
                &facet.join("events").join(format!("{day}.jsonl")),
                &mut entries,
            )?;
        }
        entries.hash(&mut digest);
        let date = solstone_core_time::parse_day(day)
            .ok_or_else(|| JournalStatsError::InvalidDay(day.to_owned()))?;
        // Day-sensitive coverage changes as a day leaves the recent window.
        // After day eight the same evidence is independent of today's date.
        (self.today.duration_since(date).as_hours() / 24)
            .clamp(-1, 8)
            .hash(&mut digest);
        // Only entity review depends on the preceding seven days.
        for offset in 0..=7 {
            let Ok(date) = date.checked_sub(jiff::Span::new().days(offset)) else {
                break;
            };
            let key = solstone_core_time::day_key(date);
            self.entity_revision(root, key)?.hash(&mut digest);
        }
        Ok((
            InputRevision {
                root: self.root_id,
                configuration: self.configuration,
                day: digest.finish(),
            },
            home,
        ))
    }

    fn entity_revision(&mut self, root: &Path, key: String) -> Result<u64, JournalStatsError> {
        use std::collections::btree_map::Entry;
        match self.dated_entities.entry(key) {
            Entry::Occupied(entry) => Ok(*entry.get()),
            Entry::Vacant(entry) => {
                let mut entries = Vec::new();
                let filename = format!("{}.jsonl", entry.key());
                for facet in &self.facets {
                    cache::stat_one(root, &facet.join("entities").join(&filename), &mut entries)?;
                }
                let mut digest = DefaultHasher::new();
                entries.hash(&mut digest);
                Ok(*entry.insert(digest.finish()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn entity_change_revisits_the_next_seven_days_but_an_activity_edit_stays_local() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let definitions = root.join("definitions");
        let apps = root.join("apps");
        let facet = root.join("facets/work");
        fs::create_dir_all(facet.join("entities")).unwrap();
        fs::create_dir_all(facet.join("activities")).unwrap();
        let revisions = || {
            let mut pass = SourcePass::load(root, &definitions, &apps, "20261128").unwrap();
            ["20260101", "20260102", "20260108", "20260109"]
                .map(|day| pass.revision(root, day).unwrap())
        };
        let initial = revisions();
        fs::write(facet.join("activities/20260101.jsonl"), "{}\n").unwrap();
        let activity = revisions();
        assert_ne!(activity[0], initial[0]);
        assert_eq!(activity[1..], initial[1..]);
        fs::write(facet.join("entities/20260101.jsonl"), "{}\n").unwrap();
        let entities = revisions();
        assert_ne!(entities[0], activity[0]);
        assert_ne!(entities[1], activity[1]);
        assert_ne!(entities[2], activity[2]);
        assert_eq!(entities[3], activity[3]);
    }
}
