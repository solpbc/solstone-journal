// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A receipt for saved-file publication, never evidence of model completion.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_indexer_store::{SavedPublicationOutcome, attempt_saved_publication};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Publication {
    version: u32,
    source_mtime_ms: Option<i64>,
    files: BTreeMap<String, String>,
}

fn receipt_path(segment: &Path) -> PathBuf {
    segment.join("talents").join("publication.json")
}

fn normalized_journal_relative(journal: &Path, path: &Path) -> Result<String, String> {
    let stripped = path
        .strip_prefix(journal)
        .map_err(|error| error.to_string())?;
    let mut parts = Vec::new();
    for component in stripped.components() {
        match component {
            std::path::Component::Normal(part) => {
                parts.push(part.to_str().ok_or("publication path is not UTF-8")?);
            }
            _ => return Err("publication path is not journal-relative".to_owned()),
        }
    }
    if parts.is_empty() {
        return Err("publication path is empty".to_owned());
    }
    Ok(parts.join("/"))
}

fn snapshot(
    journal: &Path,
    segment: &Path,
    source_mtime_ms: Option<i64>,
) -> Result<Publication, String> {
    let mut files = BTreeMap::new();
    for directory in [segment.to_path_buf(), segment.join("talents")] {
        let entries = match std::fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.to_string()),
        };
        for entry in entries {
            let entry = entry.map_err(|error| error.to_string())?;
            if !entry
                .file_type()
                .map_err(|error| error.to_string())?
                .is_file()
            {
                continue;
            }
            let path = entry.path();
            let rel = solstone_core_format::paths::relative_to_journal(journal, &path)
                .ok_or("publication outside journal")?;
            if solstone_core_format::content::resolve_spec(&rel).is_none()
                && solstone_core_indexer::edges::registry::edge_source_for_rel(&rel)
                    .map_err(|error| error.to_string())?
                    .is_none()
            {
                continue;
            }
            let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
            let physical = normalized_journal_relative(journal, &path)?;
            files.insert(physical, format!("{:x}", Sha256::digest(bytes)));
        }
    }
    Ok(Publication {
        version: 1,
        source_mtime_ms,
        files,
    })
}

fn saved(journal: &Path, segment: &Path) -> Result<Option<Publication>, String> {
    let root = solstone_core_journal_io::JournalRoot::open(journal).map_err(|e| e.to_string())?;
    let relative: PathBuf = receipt_path(segment)
        .strip_prefix(journal)
        .map_err(|e| e.to_string())?
        .components()
        .collect();
    let observed =
        solstone_core_journal_io::read_relative_file_bounded(&root, &relative, 4 * 1024 * 1024)
            .map_err(|e| e.to_string())?;
    Ok(observed.and_then(|observed| serde_json::from_slice(&observed.bytes).ok()))
}

pub fn is_current(
    journal: &Path,
    segment: &Path,
    source_mtime_ms: Option<i64>,
) -> Result<bool, String> {
    match saved(journal, segment)? {
        Some(saved) => Ok(saved == snapshot(journal, segment, source_mtime_ms)?),
        None => Ok(false),
    }
}

/// Carry a receipt across a rewrite of one saved file, so derived text made
/// again from the same record doesn't reopen a finished segment. The caller has
/// already queued the new bytes for the index.
///
/// A receipt that didn't cover `before` is left as it is, along with whatever
/// else it says is unpublished.
pub fn carry_rewrite(
    journal: &Path,
    segment: &Path,
    path: &Path,
    before: &[u8],
    after: &[u8],
) -> Result<(), String> {
    let Some(mut receipt) = saved(journal, segment)? else {
        return Ok(());
    };
    let covered = receipt
        .files
        .get_mut(&normalized_journal_relative(journal, path)?);
    match covered {
        Some(digest) if *digest == format!("{:x}", Sha256::digest(before)) => {
            *digest = format!("{:x}", Sha256::digest(after));
        }
        _ => return Ok(()),
    }
    solstone_core_journal_io::write_json(
        receipt_path(segment),
        &receipt,
        solstone_core_journal_io::JsonWriteOptions::default(),
    )
    .map_err(|error| error.to_string())
}

/// Publish existing outputs without calling a model or rewriting those outputs.
/// A changed source/output or any failed/declined publication remains owed.
pub fn publish(
    journal: &Path,
    segment: &Path,
    source_mtime_ms: Option<i64>,
    rescan: impl FnMut(&Path, &Path) -> Result<(), String>,
) -> Result<(), String> {
    publish_checked(journal, segment, source_mtime_ms, rescan, &|| Ok(()))
}

pub fn publish_checked(
    journal: &Path,
    segment: &Path,
    source_mtime_ms: Option<i64>,
    mut rescan: impl FnMut(&Path, &Path) -> Result<(), String>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    checkpoint()?;
    let before = snapshot(journal, segment, source_mtime_ms)?;
    for relative in before.files.keys() {
        checkpoint()?;
        let target = relative
            .split('/')
            .fold(journal.to_path_buf(), |path, part| path.join(part));
        let attempt =
            attempt_saved_publication(journal, &target, |journal, path| rescan(journal, path));
        if !matches!(
            attempt.outcome,
            SavedPublicationOutcome::Queued | SavedPublicationOutcome::Excluded
        ) {
            return Err(format!(
                "saved publication {}: {}",
                attempt.path,
                attempt.cause.as_deref().unwrap_or(attempt.outcome.as_str())
            ));
        }
    }
    if before != snapshot(journal, segment, source_mtime_ms)? {
        return Err("saved outputs changed during publication".into());
    }
    checkpoint()?;
    solstone_core_journal_io::write_json(
        receipt_path(segment),
        &before,
        solstone_core_journal_io::JsonWriteOptions::default(),
    )
    .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn publication_receipt_refuses_aliases_fifos_and_oversized_files() {
        use std::os::unix::fs::symlink;
        for case in ["alias", "fifo", "oversized"] {
            let journal = tempfile::tempdir().unwrap();
            let segment = journal.path().join("chronicle/20260101/notes/090000_300");
            std::fs::create_dir_all(segment.join("talents")).unwrap();
            let receipt = receipt_path(&segment);
            match case {
                "alias" => {
                    let other = journal.path().join("outside.json");
                    std::fs::write(&other, "{}").unwrap();
                    symlink(other, &receipt).unwrap();
                }
                "fifo" => nix::unistd::mkfifo(&receipt, nix::sys::stat::Mode::S_IRUSR).unwrap(),
                "oversized" => std::fs::write(&receipt, vec![b'x'; 4 * 1024 * 1024 + 1]).unwrap(),
                _ => unreachable!(),
            }
            assert!(
                is_current(journal.path(), &segment, None).is_err(),
                "{case}"
            );
        }
    }

    #[test]
    fn an_unwritable_work_list_leaves_the_saved_publication_owed() {
        let journal = tempfile::tempdir().unwrap();
        let segment = journal.path().join("chronicle/20260101/desktop/120000_300");
        std::fs::create_dir_all(segment.join("talents")).unwrap();
        std::fs::write(segment.join("talents/activity.md"), "saved summary").unwrap();
        std::fs::create_dir(journal.path().join("indexer")).unwrap();
        std::fs::write(journal.path().join("indexer/todo"), "blocked directory").unwrap();
        assert!(
            publish(journal.path(), &segment, Some(1), |journal, path| {
                solstone_core_indexer_store::todo::enqueue_path(journal, path)
                    .map_err(|error| error.to_string())
            })
            .is_err()
        );
        assert!(!receipt_path(&segment).exists());
        assert!(!is_current(journal.path(), &segment, Some(1)).unwrap());
    }

    #[test]
    fn failed_publication_retries_saved_text_and_receipt_is_bound_to_input_and_output() {
        let journal = tempfile::tempdir().unwrap();
        let segment = journal.path().join("chronicle/20260101/desktop/120000_300");
        std::fs::create_dir_all(segment.join("talents")).unwrap();
        let output = segment.join("talents/activity.md");
        std::fs::write(&output, "a saved summary").unwrap();
        assert!(
            publish(journal.path(), &segment, Some(1), |_, _| Err(
                "index unavailable".into()
            ))
            .is_err()
        );
        assert!(!is_current(journal.path(), &segment, Some(1)).unwrap());
        let mut calls = 0;
        publish(journal.path(), &segment, Some(1), |_, path| {
            calls += 1;
            assert_eq!(std::fs::read_to_string(path).unwrap(), "a saved summary");
            Ok(())
        })
        .unwrap();
        assert_eq!(calls, 1);
        assert!(is_current(journal.path(), &segment, Some(1)).unwrap());
        assert!(!is_current(journal.path(), &segment, Some(2)).unwrap());
        std::fs::write(&output, "the owner's edit").unwrap();
        assert!(!is_current(journal.path(), &segment, Some(1)).unwrap());
        publish(journal.path(), &segment, Some(1), |_, _| Ok(())).unwrap();
        assert_eq!(std::fs::read_to_string(output).unwrap(), "the owner's edit");
    }

    #[test]
    fn cancellation_during_the_final_rescan_leaves_the_receipt_owed() {
        use std::cell::Cell;
        for cancel in [false, true] {
            let journal = tempfile::tempdir().unwrap();
            let segment = journal.path().join("chronicle/20260101/desktop/120000_300");
            std::fs::create_dir_all(segment.join("talents")).unwrap();
            let output = segment.join("talents/activity.md");
            std::fs::write(&output, "saved summary").unwrap();
            let cancelled = Cell::new(false);
            let result = publish_checked(
                journal.path(),
                &segment,
                Some(1),
                |_, _| {
                    cancelled.set(cancel);
                    Ok(())
                },
                &|| {
                    if cancelled.get() {
                        Err("cancelled".into())
                    } else {
                        Ok(())
                    }
                },
            );
            if cancel {
                assert_eq!(result.unwrap_err(), "cancelled");
            } else {
                result.unwrap();
            }
            assert_eq!(
                is_current(journal.path(), &segment, Some(1)).unwrap(),
                !cancel
            );
            assert_eq!(std::fs::read_to_string(output).unwrap(), "saved summary");
        }
    }

    /// This value is saved in owners' journals. If this test fails you have
    /// changed what every existing journal owes: restore the old value, or make
    /// the change deliberately and say so in the changelog.
    #[test]
    fn golden_publication_snapshot() {
        let journal = tempfile::tempdir().unwrap();
        let segment = journal.path().join("chronicle/20260101/notes/120000_60");
        std::fs::create_dir_all(segment.join("talents")).unwrap();
        std::fs::write(
            segment.join("audio.jsonl"),
            "{\"start\":\"00:00:01\",\"text\":\"A meeting about a garden.\"}\n",
        )
        .unwrap();
        std::fs::write(segment.join("talents/activity.md"), "summary").unwrap();
        std::fs::write(segment.join("unlisted.bin"), "never published").unwrap();
        let snapshot = snapshot(journal.path(), &segment, Some(1)).unwrap();
        assert_eq!(
            serde_json::to_string(&snapshot).unwrap(),
            "{\"version\":1,\"source_mtime_ms\":1,\"files\":{\"chronicle/20260101/notes/120000_60/audio.jsonl\":\"d8d7584f106656e0db3792afd96da84c0a9663808166f873da7aa91bf96d86c6\",\"chronicle/20260101/notes/120000_60/talents/activity.md\":\"761b7ad8ad439b2855fcbb611331c646ef0870b0631247bba3f3025cb6df5a53\"}}"
        );
    }

    #[test]
    fn publication_receipt_normalizes_mixed_separators() {
        let journal = tempfile::tempdir().unwrap();
        let native_segment = journal
            .path()
            .join("chronicle")
            .join("20260101")
            .join("notes")
            .join("120000_60");
        std::fs::create_dir_all(native_segment.join("talents")).unwrap();
        std::fs::write(
            native_segment.join("audio.jsonl"),
            "{\"start\":\"00:00:01\",\"text\":\"A meeting about a garden.\"}\n",
        )
        .unwrap();
        std::fs::write(
            native_segment.join("talents").join("activity.md"),
            "summary",
        )
        .unwrap();

        let mixed_segment = journal
            .path()
            .join("chronicle")
            .join("20260101")
            .join("notes/120000_60");
        publish(journal.path(), &mixed_segment, Some(1), |_, _| Ok(())).unwrap();
        assert!(is_current(journal.path(), &native_segment, Some(1)).unwrap());
        assert!(is_current(journal.path(), &mixed_segment, Some(1)).unwrap());

        let saved: Publication =
            serde_json::from_slice(&std::fs::read(receipt_path(&native_segment)).unwrap()).unwrap();
        assert!(
            saved
                .files
                .contains_key("chronicle/20260101/notes/120000_60/audio.jsonl"),
            "{:?}",
            saved.files
        );
        assert!(
            saved
                .files
                .contains_key("chronicle/20260101/notes/120000_60/talents/activity.md"),
            "{:?}",
            saved.files
        );
    }
}
