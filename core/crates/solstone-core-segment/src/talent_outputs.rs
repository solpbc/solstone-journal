// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether a segment's `talents` folder already holds a talent's output.
//!
//! A wrong "absent" would let a caller drop a retry record or certify a skip
//! beside real output. So every directory is opened from its held parent and
//! never through a link, and both the listed and the reopened directories must
//! still agree at the end. Unrelated files may come and go meanwhile.

use std::ffi::OsStr;
use std::path::PathBuf;

#[cfg(unix)]
use solstone_core_journal_io::{
    FlatDirectory as Directory, list_flat_directory_matching as list_matching,
    open_flat_directory_bound as open,
};
use solstone_core_journal_io::{
    FlatDirectoryEntry, JournalEntryKind, JournalRoot, ObjectIdentity, UnmatchedEntryPolicy,
};
#[cfg(windows)]
use solstone_core_journal_io::{
    WindowsFlatDirectory as Directory, list_windows_flat_directory_matching as list_matching,
    open_windows_flat_directory_bound as open,
};

const TALENTS: &str = "talents";
const TALENTS_BUDGET: usize = 1024;

/// What [`prior_talent_output`] found.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PriorTalentOutput {
    /// Part of the path to the segment was already missing at the first look.
    /// The caller decides what that means.
    SegmentMissing,
    /// The segment has no `talents` folder, or none of its entries match.
    Absent,
    /// At least one entry matches.
    Present,
}

/// The two moments between a first listing and its recheck, for a caller's
/// tests to change the folders at.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PriorTalentOutputStage {
    AfterSegmentList,
    AfterTalentsList,
}

/// Look for entries in the segment's `talents` folder that `is_prior` accepts.
///
/// `segment` holds the path parts below the journal, one name each. Names that
/// aren't UTF-8 are refused here and never reach `is_prior`. An error means
/// something could not be read or changed during the look, and is never proof
/// that output is absent. Its text can reach a recorded talent error.
pub fn prior_talent_output(
    root: &JournalRoot,
    segment: &[&OsStr],
    is_prior: impl Fn(&str) -> bool,
    mut reached: impl FnMut(PriorTalentOutputStage),
) -> Result<PriorTalentOutput, String> {
    let Some((directory, diagnostic)) = open_beneath(root, segment)? else {
        root.revalidate().map_err(|error| error.to_string())?;
        return Ok(PriorTalentOutput::SegmentMissing);
    };
    let talents_entry = scan_talents_entry(&directory)?;
    reached(PriorTalentOutputStage::AfterSegmentList);

    let talents = match talents_entry {
        Some(entry) => {
            if entry.kind != JournalEntryKind::Directory {
                return Err("conditional output parent is not a directory".into());
            }
            let child = open(&directory, &entry.name, &diagnostic)
                .map_err(|error| error.to_string())?
                .ok_or("conditional output parent disappeared")?;
            if !child.matches_entry(&entry) {
                return Err("conditional output parent changed".into());
            }
            let outputs = scan_outputs(&child, &is_prior)?;
            reached(PriorTalentOutputStage::AfterTalentsList);
            Some((child, outputs))
        }
        None => None,
    };

    let reopen = |parts: &[&OsStr]| {
        open_beneath(root, parts)?
            .map(|(directory, _)| directory)
            .ok_or_else(|| "conditional output directory disappeared".to_owned())
    };
    let rebound = reopen(segment)?;
    if identity(&directory) != identity(&rebound) {
        return Err("conditional output parent changed".into());
    }
    let held_entry = scan_talents_entry(&directory)?;
    let rebound_entry = scan_talents_entry(&rebound)?;
    let stable = match &talents {
        Some((child, _)) => [&held_entry, &rebound_entry].into_iter().all(|entry| {
            entry
                .as_ref()
                .is_some_and(|entry| child.matches_entry(entry))
        }),
        None => held_entry.is_none() && rebound_entry.is_none(),
    };
    if !stable {
        return Err("conditional output parent changed".into());
    }

    let mut found = PriorTalentOutput::Absent;
    if let Some((child, outputs)) = talents {
        let mut parts = segment.to_vec();
        parts.push(OsStr::new(TALENTS));
        let current = reopen(&parts)?;
        if identity(&child) != identity(&current) {
            return Err("conditional output inventory changed".into());
        }
        let held_outputs = scan_outputs(&child, &is_prior)?;
        let rebound_outputs = scan_outputs(&current, &is_prior)?;
        if held_outputs != outputs || rebound_outputs != outputs {
            return Err("conditional output inventory changed".into());
        }
        if !outputs.is_empty() {
            found = PriorTalentOutput::Present;
        }
    }
    root.revalidate().map_err(|error| error.to_string())?;
    Ok(found)
}

/// Open `parts` one name at a time from the root. `None` when any is missing.
fn open_beneath(
    root: &JournalRoot,
    parts: &[&OsStr],
) -> Result<Option<(Directory, PathBuf)>, String> {
    root.revalidate().map_err(|error| error.to_string())?;
    let mut current: Option<Directory> = None;
    let mut diagnostic = root.canonical_path().to_path_buf();
    for name in parts {
        let next = match &current {
            Some(parent) => open(parent, name, &diagnostic),
            None => open(root, name, &diagnostic),
        }
        .map_err(|error| error.to_string())?;
        let Some(next) = next else {
            return Ok(None);
        };
        current = Some(next);
        diagnostic.push(name);
    }
    Ok(current.map(|directory| (directory, diagnostic)))
}

fn identity(directory: &Directory) -> ObjectIdentity {
    #[cfg(unix)]
    {
        directory.identity()
    }
    #[cfg(windows)]
    {
        directory.object_identity()
    }
}

/// The segment's `talents` entry, whatever its kind.
fn scan_talents_entry(directory: &Directory) -> Result<Option<FlatDirectoryEntry>, String> {
    let entries = crate::list_segment_inventory(
        directory,
        |name| {
            name.to_str()
                .is_none_or(|name| name.to_uppercase() == "TALENTS")
        },
        UnmatchedEntryPolicy::Skip,
    )?;
    // Native case aliases must never become proof that the canonical owner
    // directory is absent. Refuse noncanonical spellings on every platform.
    let mut canonical = None;
    for entry in entries {
        let spelling = entry
            .name
            .to_str()
            .ok_or("conditional directory name is not UTF-8")?;
        if spelling != TALENTS {
            return Err("conditional output directory spelling needs reconciliation".into());
        }
        if canonical.replace(entry).is_some() {
            return Err("conditional output parent changed".into());
        }
    }
    Ok(canonical)
}

/// The matching entries. Every name counts toward the budget, but only these
/// are inspected and compared, so unrelated files can change freely.
fn scan_outputs(
    directory: &Directory,
    is_prior: impl Fn(&str) -> bool,
) -> Result<Vec<FlatDirectoryEntry>, String> {
    let entries = list_matching(directory, TALENTS_BUDGET, |name| {
        name.to_str().is_none_or(&is_prior)
    })
    .map_err(|error| error.to_string())?
    .ok_or("conditional output inventory exceeds budget")?;
    if entries.iter().any(|entry| entry.name.to_str().is_none()) {
        return Err("conditional output name is not UTF-8".into());
    }
    Ok(entries)
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)] // Synthetic files in a temporary directory.
mod tests {
    use super::*;
    use crate::test_support::TempDir;
    use std::fs;
    use std::path::Path;

    const PARTS: [&str; 4] = ["chronicle", "20260101", "notes", "090000_60"];

    fn segment(root: &Path) -> PathBuf {
        PARTS
            .iter()
            .fold(root.to_path_buf(), |path, part| path.join(part))
    }

    fn look(
        root: &Path,
        reached: impl FnMut(PriorTalentOutputStage),
    ) -> Result<PriorTalentOutput, String> {
        prior_talent_output(
            &JournalRoot::open(root).unwrap(),
            &PARTS.map(OsStr::new),
            |name| name == "documents.json",
            reached,
        )
    }

    #[test]
    fn answers_missing_absent_and_present_and_counts_every_name() {
        let root = TempDir::new();
        let answer = || look(root.path(), |_| {});
        assert_eq!(answer(), Ok(PriorTalentOutput::SegmentMissing));
        let segment = segment(root.path());
        fs::create_dir_all(&segment).unwrap();
        assert_eq!(answer(), Ok(PriorTalentOutput::Absent));
        let talents = segment.join("talents");
        fs::create_dir(&talents).unwrap();
        assert_eq!(answer(), Ok(PriorTalentOutput::Absent));
        for index in 0..1024 {
            fs::write(talents.join(format!("other-{index}")), "").unwrap();
        }
        assert_eq!(answer(), Ok(PriorTalentOutput::Absent));
        fs::write(talents.join("documents.json"), "{}").unwrap();
        assert!(answer().is_err(), "1,025 names");
        fs::remove_file(talents.join("other-0")).unwrap();
        assert_eq!(answer(), Ok(PriorTalentOutput::Present));
        for index in 0..1023 {
            fs::write(segment.join(format!("other-{index}")), "").unwrap();
        }
        assert_eq!(answer(), Ok(PriorTalentOutput::Present));
        fs::write(segment.join("other"), "").unwrap();
        assert!(answer().is_err(), "1,025 names beside the output");
    }

    #[test]
    fn refuses_folders_moved_away_or_replaced_after_a_listing() {
        use PriorTalentOutputStage::{AfterSegmentList, AfterTalentsList};
        for (stage, has_talents, moves_talents, replaces) in [
            (AfterSegmentList, true, true, false),
            (AfterSegmentList, true, false, false),
            (AfterSegmentList, false, false, false),
            (AfterSegmentList, false, false, true),
            (AfterTalentsList, true, true, false),
            (AfterTalentsList, true, false, false),
        ] {
            let case = format!("{stage:?} {has_talents} {moves_talents} {replaces}");
            let root = TempDir::new();
            let segment = segment(root.path());
            fs::create_dir_all(&segment).unwrap();
            if has_talents {
                fs::create_dir(segment.join("talents")).unwrap();
                fs::write(segment.join("talents/documents.json"), "{}").unwrap();
            }
            let moved = if moves_talents {
                segment.join("talents")
            } else {
                segment.clone()
            };
            let mut fired = false;
            let mut held_open = false;
            let result = look(root.path(), |at| {
                if at != stage {
                    return;
                }
                fired = true;
                match fs::rename(&moved, root.path().join("moved")) {
                    Ok(()) if replaces => fs::create_dir(&moved).unwrap(),
                    Ok(()) => {}
                    // Windows can't rename a folder while one inside it is open.
                    Err(error)
                        if cfg!(windows)
                            && at == AfterTalentsList
                            && !moves_talents
                            && error.kind() == std::io::ErrorKind::PermissionDenied =>
                    {
                        held_open = true;
                    }
                    Err(error) => panic!("{case}: {error}"),
                }
            });
            assert!(fired, "{case}");
            assert!(held_open || result.is_err(), "{case}: {result:?}");
        }
    }
}
