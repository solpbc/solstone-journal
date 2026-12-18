// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::PathBuf;

use crate::HealthError;

pub trait SegmentSource {
    fn segments(
        &self,
        journal: &std::path::Path,
        day: &str,
    ) -> Result<Vec<solstone_core_journal_io::Segment>, HealthError>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FilesystemSegmentSource;

impl SegmentSource for FilesystemSegmentSource {
    fn segments(
        &self,
        journal: &std::path::Path,
        day: &str,
    ) -> Result<Vec<solstone_core_journal_io::Segment>, HealthError> {
        Ok(solstone_core_journal_io::iter_segments(
            journal,
            solstone_core_journal_io::PathOrDay::Day(day),
        )?)
    }
}

/// Discovery scans ordinary streams and only the selected archive coordinates.
/// The selection comes from the durable bounded import frontier.
pub struct ArchiveFrontierSegmentSource<'a> {
    pub selected: &'a [(String, String)],
}

impl SegmentSource for ArchiveFrontierSegmentSource<'_> {
    fn segments(
        &self,
        journal: &std::path::Path,
        day: &str,
    ) -> Result<Vec<solstone_core_journal_io::Segment>, HealthError> {
        let mut segments = solstone_core_journal_io::iter_segments_with_stream_filter(
            journal,
            solstone_core_journal_io::PathOrDay::Day(day),
            |stream| stream != std::ffi::OsStr::new("import.archive"),
        )?;
        for (stream, key) in self.selected {
            if let Some(segment) =
                solstone_core_journal_io::Segment::resolve_exact(journal, day, stream, key)
                    .map_err(|error| HealthError::Source(error.to_string()))?
            {
                segments.push(segment);
            }
        }
        Ok(segments)
    }
}

pub trait HealthLogSource {
    /// Whether the returned rows are exactly the journal's routing log. A
    /// caller supplying external records still uses the journal's own routing
    /// verdict, independently of those records' availability.
    fn is_journal_log(&self, _journal: &std::path::Path) -> bool {
        false
    }

    fn health_log_paths(&self, day: &str) -> Result<Vec<PathBuf>, HealthError>;
}

#[derive(Debug, Clone)]
pub struct FilesystemHealthLogSource {
    journal_root: PathBuf,
}

impl FilesystemHealthLogSource {
    pub fn new(journal_root: impl Into<PathBuf>) -> Self {
        Self {
            journal_root: journal_root.into(),
        }
    }

    fn health_dir(&self, day: &str) -> Result<PathBuf, HealthError> {
        solstone_core_time::parse_day(day)
            .ok_or_else(|| HealthError::InvalidDay(day.to_owned()))?;
        Ok(self.journal_root.join("chronicle").join(day).join("health"))
    }
}

impl HealthLogSource for FilesystemHealthLogSource {
    fn is_journal_log(&self, journal: &std::path::Path) -> bool {
        self.journal_root == journal
    }

    fn health_log_paths(&self, day: &str) -> Result<Vec<PathBuf>, HealthError> {
        let directory = self.health_dir(day)?;
        if !directory.is_dir() {
            return Ok(Vec::new());
        }
        let entries = fs::read_dir(&directory).map_err(|error| HealthError::Directory {
            path: directory.clone(),
            message: error.to_string(),
        })?;
        let mut paths = entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| HealthError::Directory {
                path: directory.clone(),
                message: error.to_string(),
            })?
            .into_iter()
            .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl") && path.is_file())
            .collect::<Vec<_>>();
        paths.sort();
        Ok(paths)
    }
}

pub fn day_is_complete(journal: &std::path::Path, day: &str) -> Result<bool, HealthError> {
    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(journal, day);
    day_is_complete_with(journal, day, coverage.as_ref())
}

/// [`day_is_complete`] over coverage the caller already computed.
///
/// Reading a day's coverage is the most expensive operation in this module —
/// it resolves every daily talent against every active facet and digests the
/// evidence each one declares.  A caller that needs the coverage anyway passes
/// it here rather than paying for it twice behind a boolean-sounding name.
pub fn day_is_complete_with(
    journal: &std::path::Path,
    day: &str,
    coverage: Result<&solstone_core_system::daily_coverage::DailyCoverage, &String>,
) -> Result<bool, HealthError> {
    day_is_complete_with_routing(journal, day, coverage, || {
        let routing =
            crate::read_pending_facet_routing(&FilesystemHealthLogSource::new(journal), day)?;
        Ok(routing.value.is_empty() && routing.malformed_line_count == 0)
    })
}

pub(crate) fn day_is_complete_with_routing(
    journal: &std::path::Path,
    day: &str,
    coverage: Result<&solstone_core_system::daily_coverage::DailyCoverage, &String>,
    routing_clear: impl FnOnce() -> Result<bool, HealthError>,
) -> Result<bool, HealthError> {
    let _ = solstone_core_journal_io::day_path(journal, day, false)?;
    // ⛔ The marker check comes first and returns early.  It replaces an
    // `&&` whose short-circuit was load-bearing: a day whose raw markers
    // are not both published is incomplete whatever its coverage says, and
    // consulting coverage anyway turns an unreadable day into a hard error
    // for callers -- `journal reprocess` among them -- that previously
    // never reached the coverage read at all.
    if !solstone_core_journal_io::day_marker_pair_status(journal, day)?.is_complete() {
        return Ok(false);
    }
    let coverage = coverage.map_err(|error| HealthError::Source(error.clone()))?;
    // ⚠ `is_current()`, deliberately.  "Complete" here means CERTIFIED, and
    // the complete path reports a day with hardcoded zeros without consulting
    // the health source at all -- only defensible for a day that has accepted
    // unit records.  Admitting unverified history here makes an unreadable
    // health log read as a clean day.  Keeping unverified history out of the
    // BACKLOG COUNTS is a different question, answered where those are taken.
    if !coverage.state.is_current() {
        return Ok(false);
    }
    routing_clear()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::day_is_complete;
    use crate::HealthError;

    #[test]
    fn marker_read_errors_propagate() {
        let temporary = tempdir().unwrap();
        let health = temporary.path().join("chronicle/20990202/health");
        fs::create_dir_all(&health).unwrap();
        fs::create_dir(health.join("stream.updated")).unwrap();

        let error = day_is_complete(temporary.path(), "20990202").unwrap_err();
        assert!(matches!(error, HealthError::HealthMarker(_)));
    }

    #[test]
    fn health_log_paths_returns_only_sorted_jsonl_files() {
        use super::{FilesystemHealthLogSource, HealthLogSource};

        let temporary = tempdir().unwrap();
        let health = temporary.path().join("chronicle/20260304/health");
        fs::create_dir_all(&health).unwrap();
        fs::write(health.join("b.jsonl"), b"{}\n").unwrap();
        fs::write(health.join("a.jsonl"), b"{}\n").unwrap();
        fs::write(health.join("service.log"), b"line\n").unwrap();
        fs::write(health.join("notes.txt"), b"note\n").unwrap();
        fs::create_dir(health.join("dir.jsonl")).unwrap();

        let paths = FilesystemHealthLogSource::new(temporary.path())
            .health_log_paths("20260304")
            .unwrap();
        let names: Vec<_> = paths
            .iter()
            .map(|p| p.file_name().unwrap().to_str().unwrap())
            .collect();
        assert_eq!(names, vec!["a.jsonl", "b.jsonl"]);
    }
}
