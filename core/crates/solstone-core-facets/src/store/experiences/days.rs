// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which days an Experience file names.
//!
//! An Experience is filed under one day and can hold activities of any other,
//! before it or after, so its file's own day doesn't say which recordings it was
//! made from.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use solstone_core_journal_io::ReadError;

use super::{ExperienceStoreError, experience_day_path, list_experience_day_stems};

/// A file written this lately can be written again without its time changing.
const SETTLED: Duration = Duration::from_secs(2);

/// The days each Experience file names, kept once the file has settled and read
/// again when it has changed. A delete of many recordings shares one.
#[derive(Debug, Default)]
pub struct ExperienceDays {
    files: BTreeMap<PathBuf, (Stamp, BTreeSet<String>)>,
}

type Stamp = (SystemTime, u64);

impl ExperienceDays {
    /// Read every file now, so that a delete doesn't while others wait for it. Once is
    /// enough for all the deletes that share this. One that can't be read is told of by
    /// the delete.
    pub fn read_ahead(&mut self, root: &Path) {
        if !self.files.is_empty() {
            return;
        }
        for facet in crate::list_declared_facet_names(root).unwrap_or_default() {
            for day in list_experience_day_stems(root, &facet).unwrap_or_default() {
                if let Ok(path) = experience_day_path(root, &facet, &day) {
                    let _ = self.name(&path, &BTreeSet::new());
                }
            }
        }
    }

    /// Whether the file at `path` names any of `days`.
    pub(super) fn name(
        &mut self,
        path: &Path,
        days: &BTreeSet<String>,
    ) -> Result<bool, ExperienceStoreError> {
        let unread = |source| ReadError::Io {
            path: path.to_owned(),
            source,
        };
        let file = match std::fs::metadata(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            file => file.map_err(unread)?,
        };
        let stamp = (file.modified().map_err(unread)?, file.len());
        let settled = stamp.0.elapsed().is_ok_and(|age| age > SETTLED);
        match self.files.get(path) {
            Some((read, named)) if *read == stamp => Ok(!named.is_disjoint(days)),
            _ => {
                let named = named_days(&std::fs::read(path).map_err(unread)?);
                let found = !named.is_disjoint(days);
                if settled {
                    self.files.insert(path.to_owned(), (stamp, named));
                }
                Ok(found)
            }
        }
    }
}

/// The days `text` names. A reference starts with its day: an activity's is
/// `"20260304"`, and a recording's `"20260304/watch/..."`.
pub(super) fn named_days(text: &[u8]) -> BTreeSet<String> {
    text.split(|byte| *byte == b'"')
        .filter_map(|text| text.split_at_checked(8))
        .filter(|(day, rest)| {
            day.iter().all(u8::is_ascii_digit) && !rest.first().is_some_and(u8::is_ascii_digit)
        })
        .map(|(day, _)| String::from_utf8_lossy(day).into_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn days(named: &[&str]) -> BTreeSet<String> {
        named.iter().map(|day| (*day).to_owned()).collect()
    }

    #[test]
    fn a_day_is_named_by_a_reference_and_not_by_words_or_numbers() {
        let text = r#"{"day":"20260304","segment_refs":["20260305/watch/090000_300"],
            "id":"202603061","summary":"on 20260307","revision":20260308}"#;
        assert_eq!(named_days(text.as_bytes()), days(&["20260304", "20260305"]));
    }

    #[test]
    fn a_file_is_read_again_once_it_has_changed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("20260301.jsonl");
        let mut read = ExperienceDays::default();
        assert!(!read.name(&path, &days(&["20260304"])).unwrap());
        for day in ["20260304", "20260305"] {
            std::fs::write(&path, format!("{{\"day\":\"{day}\"}}")).unwrap();
            for asked in ["20260304", "20260305"] {
                assert_eq!(read.name(&path, &days(&[asked])).unwrap(), asked == day);
            }
        }
        // One just written can change under the same time, so what it named isn't kept.
        assert!(read.files.is_empty());
        let file = std::fs::File::options().append(true).open(&path).unwrap();
        file.set_modified(SystemTime::now() - 30 * SETTLED).unwrap();
        assert!(read.name(&path, &days(&["20260305"])).unwrap());
        assert_eq!(read.files.len(), 1);
        std::fs::write(&path, "{\"day\":\"20260304\"}").unwrap();
        assert!(!read.name(&path, &days(&["20260305"])).unwrap());
    }
}
