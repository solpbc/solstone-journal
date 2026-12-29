// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use solstone_core_journal_io::media::{MediaDirectory, MediaEntry};

use solstone_core_journal_io::{
    DEFAULT_STREAM, JournalEntryKind, PathError, PathEscapeError, PathOrDay, Segment,
    contained_path, day_dirs, day_path, is_not_there, iter_segments, iter_stream_segments,
};

use crate::SegmentError;
use crate::calendar::EMAIL_SYNC_STREAM;

const TOMBSTONE_NAME: &str = "tombstone.json";
pub(crate) use solstone_core_format::segment::STAGED_REMOVAL_PREFIX as STAGED_PREFIX;

/// Non-mutating state of an owner-deleted segment path.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OwnerDeletionState {
    Live,
    Deleted,
    Staged,
    Occupied,
}

fn classify_owner_markers(
    tombstone: Option<JournalEntryKind>,
    staged: Option<JournalEntryKind>,
) -> OwnerDeletionState {
    match (tombstone, staged) {
        (Some(JournalEntryKind::Symlink), _) => OwnerDeletionState::Occupied,
        (Some(_), _) => OwnerDeletionState::Deleted,
        (None, Some(JournalEntryKind::Directory)) => OwnerDeletionState::Staged,
        (None, Some(_)) => OwnerDeletionState::Occupied,
        (None, None) => OwnerDeletionState::Live,
    }
}

/// Owner-deletion observations through an existing retained parent and child.
/// This does not acquire claims, exclude writers, or authorize publication.
pub struct RetainedOwnerDeletion {
    parent: Arc<MediaDirectory>,
    basename: OsString,
    staged_name: OsString,
    directory: Option<Arc<MediaDirectory>>,
    maximum_entries: usize,
}

impl RetainedOwnerDeletion {
    /// Admit the existing child through its actual parent. A supplied live
    /// directory must match the full identity of the parent-derived child.
    /// Without one, only initial child-open absence is admitted as absence.
    pub fn open(
        parent: Arc<MediaDirectory>,
        basename: &OsStr,
        expected_live: Option<&MediaDirectory>,
        maximum_entries: usize,
    ) -> Result<Self, SegmentError> {
        validate_component(
            basename.to_str().ok_or(SegmentError::StreamInput(
                "segment must be a UTF-8 path component",
            ))?,
            "segment",
        )?;
        let child_path = parent.diagnostic_path().join(basename);
        parent.revalidate().map_err(|source| SegmentError::Io {
            path: parent.diagnostic_path().to_path_buf(),
            source,
        })?;
        if let Some(expected) = expected_live {
            expected.revalidate().map_err(|source| SegmentError::Io {
                path: expected.diagnostic_path().to_path_buf(),
                source,
            })?;
        }
        let directory = parent
            .open_child(basename)
            .map_err(|source| SegmentError::Io {
                path: child_path.clone(),
                source,
            })?;
        if let Some(expected) = expected_live {
            if directory.as_ref().map(|child| child.identity()) != Some(expected.identity()) {
                return Err(SegmentError::Io {
                    path: child_path,
                    source: io::Error::other("retained segment identity does not match"),
                });
            }
            expected.revalidate().map_err(|source| SegmentError::Io {
                path: expected.diagnostic_path().to_path_buf(),
                source,
            })?;
        }
        let mut staged_name = OsString::from(STAGED_PREFIX);
        staged_name.push(basename);
        let admitted = Self {
            parent,
            basename: basename.to_os_string(),
            staged_name,
            directory,
            maximum_entries,
        };
        admitted.revalidate()?;
        Ok(admitted)
    }

    /// The actual parent-derived child, if initially present. Never creates one.
    pub fn directory(&self) -> Option<&Arc<MediaDirectory>> {
        self.directory.as_ref()
    }

    /// Read fresh marker state with complete bounded observations. Any later
    /// identity, chain, coverage or relevant entry change is an error.
    pub fn state(&self) -> Result<OwnerDeletionState, SegmentError> {
        self.revalidate()?;
        let before = self.parent_markers()?;
        match (&self.directory, &before.0) {
            (Some(child), Some(entry))
                if entry.kind == JournalEntryKind::Directory
                    && entry.identity == child.identity() => {}
            (None, None) => {}
            _ => return Err(self.changed()),
        }
        let tombstone = match &self.directory {
            Some(child) => self
                .entries(child)?
                .into_iter()
                .find(|entry| entry.name == TOMBSTONE_NAME)
                .map(|entry| entry.kind),
            None => None,
        };
        // Retain MediaEntry equality, including its private native stamp.
        if self.parent_markers()? != before {
            return Err(self.changed());
        }
        self.revalidate()?;
        Ok(classify_owner_markers(
            tombstone,
            before.1.map(|entry| entry.kind),
        ))
    }

    fn parent_markers(&self) -> Result<(Option<MediaEntry>, Option<MediaEntry>), SegmentError> {
        let mut segment = None;
        let mut staged = None;
        for entry in self.entries(&self.parent)? {
            if entry.name == self.basename {
                segment = Some(entry);
            } else if entry.name == self.staged_name {
                staged = Some(entry);
            }
        }
        Ok((segment, staged))
    }

    fn entries(&self, directory: &MediaDirectory) -> Result<Vec<MediaEntry>, SegmentError> {
        directory
            .entries(self.maximum_entries)
            .and_then(|entries| {
                entries.ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "owner-deletion entry limit exceeded",
                    )
                })
            })
            .map_err(|source| SegmentError::Io {
                path: directory.diagnostic_path().to_path_buf(),
                source,
            })
    }

    fn revalidate(&self) -> Result<(), SegmentError> {
        if let Some(child) = &self.directory {
            child.revalidate().map_err(|source| SegmentError::Io {
                path: child.diagnostic_path().to_path_buf(),
                source,
            })?;
        }
        self.parent.revalidate().map_err(|source| SegmentError::Io {
            path: self.parent.diagnostic_path().to_path_buf(),
            source,
        })
    }

    fn changed(&self) -> SegmentError {
        SegmentError::Io {
            path: self.parent.diagnostic_path().join(&self.basename),
            source: io::Error::other("retained owner-deletion observation changed"),
        }
    }
}

/// A resolved journal segment directory with no creation side effect.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentDir {
    pub(crate) journal: PathBuf,
    pub(crate) path: PathBuf,
    pub(crate) day: String,
    pub(crate) segment: String,
    pub(crate) stream: String,
}

impl SegmentDir {
    /// Resolve the Python-compatible on-disk location for a segment.
    pub fn resolve(
        journal: &Path,
        day: &str,
        segment: &str,
        stream: &str,
    ) -> Result<Self, SegmentError> {
        validate_component(segment, "segment")?;
        validate_component(stream, "stream")?;
        let _ = day_path(journal, day, false)?;
        let rel = if stream == DEFAULT_STREAM {
            format!("chronicle/{day}/{segment}")
        } else {
            format!("chronicle/{day}/{stream}/{segment}")
        };
        let chronicle = contained_path(journal, "chronicle")?;
        let path = contained_path(journal, &rel)?;
        if !path.starts_with(&chronicle) {
            return Err(SegmentError::Path(PathError::Escape(PathEscapeError {
                path,
                rel,
            })));
        }
        Ok(Self {
            journal: journal.to_path_buf(),
            path,
            day: day.to_owned(),
            segment: segment.to_owned(),
            stream: stream.to_owned(),
        })
    }

    /// Resolve an existing live segment directory by key, preferring the exact
    /// path and falling back to a live suffixed `<key>_*` folder in the same
    /// stream directory, with full chronicle containment checks.
    pub fn resolve_live(
        journal: &Path,
        day: &str,
        segment: &str,
        stream: &str,
    ) -> Result<Self, SegmentError> {
        let exact = Self::resolve(journal, day, segment, stream)?;
        if exact.path.exists() {
            return Ok(exact);
        }
        if let Some(found) = live_segment_dir(journal, day, stream, segment)
            && let Some(basename) = found.file_name().and_then(OsStr::to_str)
        {
            let rel = if stream == DEFAULT_STREAM {
                format!("chronicle/{day}/{basename}")
            } else {
                format!("chronicle/{day}/{stream}/{basename}")
            };
            let chronicle = contained_path(journal, "chronicle")?;
            let path = contained_path(journal, &rel)?;
            if !path.starts_with(&chronicle) {
                return Err(SegmentError::Path(PathError::Escape(PathEscapeError {
                    path,
                    rel,
                })));
            }
            return Ok(Self {
                journal: journal.to_path_buf(),
                path,
                day: day.to_owned(),
                segment: basename.to_owned(),
                stream: stream.to_owned(),
            });
        }
        Ok(exact)
    }

    /// Return the contained path resolved by this segment handle.
    ///
    /// Delete-owning crates may use this after resolving a `(day, stream,
    /// segment)` name triple; callers must not substitute walked directory paths.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Whether the owner has deleted the segment at `segment_dir`.
///
/// True when that path holds `tombstone.json`, its parent holds the staged
/// removal name, or either marker name is occupied by an unrecognized path.
/// The staged name is `STAGED_PREFIX` (`.removing_`) plus the segment's final
/// component. This function does not take the removal lock.
///
/// A tombstone or staged removal means deleted. An occupied marker path that
/// is not a recognized tombstone or staged directory still occupies the key.
///
/// A release tombstone is never written into and never claimed, by anyone. The
/// Strava probe steps past it to the next candidate. It records no owner intent
/// to keep the tile away. The probe stops at any other tombstone or staged removal.
/// Reading the reason is fail-closed: a `tombstone.json` that cannot be read fails
/// the run; one that does not parse, has no reason, or names any reason but the
/// exact release string stops the probe; only an exact match steps past.
/// Writers that place by a fixed key (chat, calendar, notes) do not probe, so a
/// release tombstone keeps their segment deleted. A general delete that treats an
/// import as a set needs its own rule. This contract does not claim one. This
/// function does not implement that step-past.
///
/// A caller that probes keys treats `Err` as stop, never as a free key.
pub fn owner_deleted(segment_dir: &Path) -> Result<bool, SegmentError> {
    Ok(owner_deletion_state(segment_dir)? != OwnerDeletionState::Live)
}

/// Single-stat live-directory metadata paired with owner-deletion state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentLiveStamp {
    pub is_real_dir: bool,
    pub modified: Option<std::time::SystemTime>,
    pub state: OwnerDeletionState,
}

/// Distinguish a live segment, a tombstoned segment, a staged removal, and an
/// occupied marker without acquiring the retention lock or creating state.
pub fn owner_deletion_state(segment_dir: &Path) -> Result<OwnerDeletionState, SegmentError> {
    owner_deletion_state_with_mtime(segment_dir).map(|stamp| stamp.state)
}

/// Same deletion classification as [`owner_deletion_state`], also returning
/// whether `segment_dir` is a non-symlink directory and its `modified` time
/// from the single `symlink_metadata` call on `segment_dir`.
pub fn owner_deletion_state_with_mtime(
    segment_dir: &Path,
) -> Result<SegmentLiveStamp, SegmentError> {
    let parent = segment_dir.parent().ok_or(SegmentError::StreamInput(
        "segment directory must have a parent",
    ))?;
    let file_name = segment_dir.file_name().ok_or(SegmentError::StreamInput(
        "segment directory must have a final component",
    ))?;

    let (is_real_dir, modified) = match std::fs::symlink_metadata(segment_dir) {
        Ok(metadata) => {
            let real_dir = metadata.is_dir() && !metadata.file_type().is_symlink();
            let modified = metadata.modified().ok();
            if metadata.is_dir() {
                let tombstone = segment_dir.join(TOMBSTONE_NAME);
                match std::fs::symlink_metadata(&tombstone) {
                    Ok(metadata) if metadata.file_type().is_symlink() => {
                        return Ok(SegmentLiveStamp {
                            is_real_dir: real_dir,
                            modified,
                            state: classify_owner_markers(Some(JournalEntryKind::Symlink), None),
                        });
                    }
                    Ok(_) => {
                        return Ok(SegmentLiveStamp {
                            is_real_dir: real_dir,
                            modified,
                            state: classify_owner_markers(Some(JournalEntryKind::Other), None),
                        });
                    }
                    Err(source) if source.kind() == std::io::ErrorKind::NotFound => {}
                    Err(source) => {
                        return Err(SegmentError::Io {
                            path: tombstone,
                            source,
                        });
                    }
                }
            }
            (real_dir, modified)
        }
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
            check_missing_segment_ancestors(segment_dir).map_err(|source| SegmentError::Io {
                path: segment_dir.to_path_buf(),
                source,
            })?;
            (false, None)
        }
        Err(source) => {
            return Err(SegmentError::Io {
                path: segment_dir.to_path_buf(),
                source,
            });
        }
    };

    let mut staged_name = OsString::from(STAGED_PREFIX);
    staged_name.push(file_name);
    let staged_path = parent.join(staged_name);
    let state = match std::fs::symlink_metadata(&staged_path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            classify_owner_markers(None, Some(JournalEntryKind::Symlink))
        }
        Ok(metadata) if metadata.is_dir() => {
            classify_owner_markers(None, Some(JournalEntryKind::Directory))
        }
        Ok(_) => classify_owner_markers(None, Some(JournalEntryKind::Other)),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
            classify_owner_markers(None, None)
        }
        Err(source) => {
            return Err(SegmentError::Io {
                path: staged_path,
                source,
            });
        }
    };
    Ok(SegmentLiveStamp {
        is_real_dir,
        modified,
        state,
    })
}

// Windows can report a missing path when an ancestor is a file. This only
// classifies absence; it does not admit a path or exclude namespace changes.
fn check_missing_segment_ancestors(segment_dir: &Path) -> io::Result<()> {
    for parent in segment_dir.ancestors().skip(1) {
        let parent = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        match std::fs::metadata(parent) {
            Ok(metadata) if metadata.is_dir() => return Ok(()),
            Ok(_) => return Err(io::ErrorKind::NotADirectory.into()),
            Err(source) if source.kind() == io::ErrorKind::NotFound => continue,
            Err(source) => return Err(source),
        }
    }
    Err(io::ErrorKind::Other.into())
}

fn validate_component(value: &str, kind: &'static str) -> Result<(), SegmentError> {
    if !is_safe_stream_component(value) {
        return Err(SegmentError::StreamInput(match kind {
            "segment" => "segment must be a plain path component",
            _ => "stream must be a plain path component",
        }));
    }
    Ok(())
}

/// True when a stream name is safe to use as one journal path component.
pub fn is_safe_stream_component(value: &str) -> bool {
    !value.is_empty()
        && !value.contains('/')
        && !value.contains('\\')
        && !matches!(value, "." | "..")
        && !value.starts_with('.')
        && !value.chars().any(|ch| ch.is_ascii_uppercase())
}

/// Every `YYYYMMDD` chronicle day directory present in the journal, sorted.
///
/// Segment enumeration belongs to the crate that owns segments. A caller that
/// merely lists is otherwise pushed into depending on `journal-io` directly,
/// which routes it around the single write door *and* around the reviewed
/// write-owner allowlist that keeps that door narrow. Listing is a read, so
/// nothing here writes -- but the dependency edge is the thing being kept
/// narrow, not the operation.
pub fn list_days(journal: &Path) -> Result<Vec<(String, PathBuf)>, SegmentError> {
    let mut days: Vec<(String, PathBuf)> = day_dirs(journal)?.into_iter().collect();
    days.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(days)
}

/// Discovered segments under one chronicle day.
///
/// Each row is the exact on-disk location (`StreamLocation` plus basename),
/// not a `(stream, key)` pair. Ask `record_identity()` when a UTF-8 spelling
/// is required.
pub fn list_segments(journal: &Path, day: &str) -> Result<Vec<Segment>, SegmentError> {
    Ok(iter_segments(journal, PathOrDay::Day(day))?)
}

/// Discovered segments of one stream under one chronicle day, reading no
/// other stream's directory.
pub fn list_stream_segments(
    journal: &Path,
    day: &str,
    stream: &str,
) -> Result<Vec<Segment>, SegmentError> {
    Ok(iter_stream_segments(journal, day, stream)?)
}

/// Discovered segments under an already-resolved day directory.
pub fn list_segments_in(journal: &Path, day_dir: &Path) -> Result<Vec<Segment>, SegmentError> {
    Ok(iter_segments(journal, PathOrDay::Directory(day_dir))?)
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    #[cfg(unix)]
    use solstone_core_journal_io::PathError;

    use crate::test_support::TempDir;

    use super::*;

    /// A page may repeat what a deleted recording held, so a day that can't be
    /// read whole counts as one that lost something.
    #[cfg(unix)]
    #[test]
    fn a_day_that_cant_be_read_may_have_lost_a_recording() {
        use std::os::unix::fs::PermissionsExt;
        let root = TempDir::new();
        let segment = root.path().join("chronicle/20260304/desk/090000_300");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.with_file_name("stray"), "a file").unwrap();
        let lost = || day_has_tombstone(root.path(), "20260304");
        assert!(!lost() && !day_has_tombstone(root.path(), "20260305"));
        for shut in segment.ancestors().take(4) {
            fs::set_permissions(shut, fs::Permissions::from_mode(0o000)).unwrap();
            assert!(fs::read_dir(shut).is_err(), "run without root");
            let said = lost();
            fs::set_permissions(shut, fs::Permissions::from_mode(0o755)).unwrap();
            assert!(said, "{shut:?}");
        }
        assert!(!lost());
        // A source kept behind a link into a folder that can't be opened.
        let shut = root.path().join("shut");
        fs::create_dir_all(shut.join("watch")).unwrap();
        std::os::unix::fs::symlink(shut.join("watch"), segment.with_file_name("120000_300"))
            .unwrap();
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
        let said = lost();
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(said && !lost());
    }

    #[test]
    fn owner_marker_classification() {
        use JournalEntryKind::{Directory, Other, RegularFile, Symlink};
        use OwnerDeletionState::{Deleted, Live, Occupied, Staged};

        let cases = [
            (None, None, Live),
            (None, Some(Directory), Staged),
            (None, Some(RegularFile), Occupied),
            (None, Some(Symlink), Occupied),
            (Some(RegularFile), None, Deleted),
            (Some(Directory), Some(Symlink), Deleted),
            (Some(Other), Some(Directory), Deleted),
            (Some(Symlink), Some(Directory), Occupied),
        ];
        for (tombstone, staged, expected) in cases {
            assert_eq!(classify_owner_markers(tombstone, staged), expected);
        }
    }

    #[test]
    fn resolves_default_stream_directly_under_day() {
        let temporary = TempDir::new();
        let root = temporary.path();
        let day = root.join("chronicle").join("20260804");
        fs::create_dir_all(&day).unwrap();
        let canonical_day = fs::canonicalize(&day).unwrap();
        let resolved = SegmentDir::resolve(root, "20260804", "120000_60", DEFAULT_STREAM).unwrap();
        assert_eq!(resolved.path, canonical_day.join("120000_60"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_named_stream_symlink_escape() {
        let temporary = TempDir::new();
        let root = temporary.path();
        let day_dir = root.join("chronicle/20260804");
        let outside = root.join("outside");
        fs::create_dir_all(&day_dir).unwrap();
        fs::create_dir(&outside).unwrap();
        symlink(&outside, day_dir.join("workstation")).unwrap();

        assert!(matches!(
            SegmentDir::resolve(root, "20260804", "120000_60", "workstation"),
            Err(SegmentError::Path(PathError::Escape(_)))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_day_symlink_escape() {
        let temporary = TempDir::new();
        let root = temporary.path();
        let chronicle = root.join("chronicle");
        let outside = root.join("outside");
        fs::create_dir(&chronicle).unwrap();
        fs::create_dir(&outside).unwrap();
        symlink(&outside, chronicle.join("20260804")).unwrap();

        assert!(matches!(
            SegmentDir::resolve(root, "20260804", "120000_60", DEFAULT_STREAM),
            Err(SegmentError::Path(PathError::Escape(_)))
        ));
    }

    #[test]
    fn owner_deleted_predicate_states() {
        let temporary = TempDir::new();
        let root = temporary.path();

        // 1. Tombstone directory -> true
        let tombstoned_dir = root.join("tombstoned_seg");
        fs::create_dir_all(&tombstoned_dir).unwrap();
        fs::write(tombstoned_dir.join("tombstone.json"), b"{}").unwrap();
        assert!(owner_deleted(&tombstoned_dir).unwrap());

        // 2. Parent holds .removing_<key> and <key> is absent -> true
        let parent = root.join("day_dir");
        fs::create_dir_all(&parent).unwrap();
        let removing_seg = parent.join("staged_key");
        fs::create_dir_all(parent.join(".removing_staged_key")).unwrap();
        assert!(owner_deleted(&removing_seg).unwrap());

        // 3. Live directory -> false
        let live_dir = root.join("live_seg");
        fs::create_dir_all(&live_dir).unwrap();
        assert!(!owner_deleted(&live_dir).unwrap());

        // 4. Nothing at the path -> false
        let missing_path = root.join("missing_seg");
        assert!(!owner_deleted(&missing_path).unwrap());

        // 5. A path whose parent is a file -> Err
        let file_parent = root.join("parent_file");
        fs::write(&file_parent, b"not a dir").unwrap();
        let bad_child = file_parent.join("child");
        let assert_obstruction = |requested: &Path| match owner_deleted(requested).unwrap_err() {
            SegmentError::Io { path, source } => {
                assert_eq!(path, requested);
                assert_eq!(source.kind(), io::ErrorKind::NotADirectory);
            }
            other => panic!("unexpected obstruction error: {other:?}"),
        };
        assert_obstruction(&bad_child);
        assert_obstruction(&file_parent.join("missing_parent").join("child"));
        assert!(!owner_deleted(&root.join("missing_parent").join("child")).unwrap());

        // 6. A non-directory staged marker still occupies the key.
        let occupied_seg = parent.join("occupied_key");
        fs::write(parent.join(".removing_occupied_key"), b"occupied").unwrap();
        assert!(owner_deleted(&occupied_seg).unwrap());
        assert_eq!(
            owner_deletion_state(&occupied_seg).unwrap(),
            OwnerDeletionState::Occupied
        );
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn tombstone_symlink_occupies_key_without_mutation() {
        use std::os::unix::fs::MetadataExt;

        let temporary = TempDir::new();
        let segment = temporary.path().join("segment");
        fs::create_dir_all(&segment).unwrap();
        let target = temporary.path().join("target");
        fs::write(&target, b"target").unwrap();
        let tombstone = segment.join("tombstone.json");
        symlink(&target, &tombstone).unwrap();
        let inode = fs::symlink_metadata(&tombstone).unwrap().ino();

        assert!(owner_deleted(&segment).unwrap());
        assert_eq!(
            owner_deletion_state(&segment).unwrap(),
            OwnerDeletionState::Occupied
        );
        let metadata = fs::symlink_metadata(&tombstone).unwrap();
        assert!(metadata.file_type().is_symlink());
        assert_eq!(metadata.ino(), inode);
    }

    #[cfg(feature = "full-tests")]
    mod retained_owner_deletion {
        use solstone_core_journal_io::JournalRoot;
        use solstone_core_journal_io::media::{MediaPrimitive, run_with_media_hook};

        use super::*;

        struct Fixture {
            // Keeps the scratch tree alive on every platform; only the unix
            // tests also read its path.
            #[cfg_attr(
                not(unix),
                expect(dead_code, reason = "drop guard only where no test reads its path")
            )]
            temporary: TempDir,
            parent: Arc<MediaDirectory>,
            parent_path: PathBuf,
            segment: PathBuf,
        }

        impl Fixture {
            fn new(present: bool) -> Self {
                let temporary = TempDir::new();
                let journal = temporary.path().join("journal");
                let parent_path = journal.join("chronicle/20261010");
                fs::create_dir_all(&parent_path).unwrap();
                let segment = parent_path.join("120000_60");
                if present {
                    fs::create_dir(&segment).unwrap();
                }
                let root = Arc::new(JournalRoot::open(&journal).unwrap());
                let parent = MediaDirectory::open(root, Path::new("chronicle/20261010")).unwrap();
                Self {
                    temporary,
                    parent,
                    parent_path,
                    segment,
                }
            }

            fn open(&self, maximum: usize) -> RetainedOwnerDeletion {
                RetainedOwnerDeletion::open(
                    self.parent.clone(),
                    OsStr::new("120000_60"),
                    None,
                    maximum,
                )
                .unwrap()
            }

            fn staged(&self) -> PathBuf {
                self.parent_path.join(".removing_120000_60")
            }
        }

        #[test]
        fn live_absent_markers_and_fresh_state() {
            for present in [false, true] {
                let fixture = Fixture::new(present);
                let observed = fixture.open(16);
                assert_eq!(observed.directory().is_some(), present);
                assert_eq!(observed.state().unwrap(), OwnerDeletionState::Live);
                fs::create_dir(fixture.staged()).unwrap();
                assert_eq!(observed.state().unwrap(), OwnerDeletionState::Staged);
                fs::remove_dir(fixture.staged()).unwrap();
                fs::write(fixture.staged(), b"occupied").unwrap();
                assert_eq!(observed.state().unwrap(), OwnerDeletionState::Occupied);
                if present {
                    fs::write(fixture.segment.join(TOMBSTONE_NAME), b"malformed JSON").unwrap();
                    assert_eq!(observed.state().unwrap(), OwnerDeletionState::Deleted);
                    fs::remove_file(fixture.segment.join(TOMBSTONE_NAME)).unwrap();
                    fs::create_dir(fixture.segment.join(TOMBSTONE_NAME)).unwrap();
                    assert_eq!(observed.state().unwrap(), OwnerDeletionState::Deleted);
                }
            }
        }

        #[test]
        fn supplied_child_identity_and_missing_refusal() {
            let fixture = Fixture::new(true);
            let live = fixture
                .parent
                .open_child(OsStr::new("120000_60"))
                .unwrap()
                .unwrap();
            let observed = RetainedOwnerDeletion::open(
                fixture.parent.clone(),
                OsStr::new("120000_60"),
                Some(&live),
                16,
            )
            .unwrap();
            assert_eq!(observed.directory().unwrap().identity(), live.identity());
            assert_eq!(observed.state().unwrap(), OwnerDeletionState::Live);
            fs::create_dir(fixture.parent_path.join("other")).unwrap();
            let other = fixture
                .parent
                .open_child(OsStr::new("other"))
                .unwrap()
                .unwrap();
            assert!(
                RetainedOwnerDeletion::open(
                    fixture.parent.clone(),
                    OsStr::new("120000_60"),
                    Some(&other),
                    16
                )
                .is_err()
            );
            assert!(
                RetainedOwnerDeletion::open(
                    fixture.parent.clone(),
                    OsStr::new("missing"),
                    Some(&live),
                    16
                )
                .is_err()
            );
        }

        #[test]
        fn coverage_and_name_refusals() {
            let fixture = Fixture::new(true);
            assert_eq!(fixture.open(1).state().unwrap(), OwnerDeletionState::Live);
            assert!(fixture.open(0).state().is_err());
            fs::write(fixture.segment.join("one"), b"one").unwrap();
            assert_eq!(fixture.open(1).state().unwrap(), OwnerDeletionState::Live);
            fs::write(fixture.segment.join("two"), b"two").unwrap();
            assert!(fixture.open(1).state().is_err());
            fs::write(fixture.parent_path.join("extra"), b"extra").unwrap();
            assert!(fixture.open(1).state().is_err());
            for name in ["", ".", "..", ".hidden", "Upper", "a/b", "a\\b"] {
                assert!(
                    RetainedOwnerDeletion::open(fixture.parent.clone(), OsStr::new(name), None, 16)
                        .is_err()
                );
            }
            #[cfg(unix)]
            {
                use std::os::unix::ffi::OsStrExt;
                assert!(
                    RetainedOwnerDeletion::open(
                        fixture.parent.clone(),
                        OsStr::from_bytes(b"\xff"),
                        None,
                        16
                    )
                    .is_err()
                );
            }
        }

        #[test]
        fn initial_absence_then_appearance_and_late_loss_refuse() {
            let fixture = Fixture::new(false);
            let observed = fixture.open(16);
            fs::create_dir(&fixture.segment).unwrap();
            assert!(observed.state().is_err());
            let observed = fixture.open(16);
            #[cfg(windows)]
            {
                // Windows refuses removal while the retained child is open.
                assert!(fs::remove_dir(&fixture.segment).is_err());
                assert_eq!(observed.state().unwrap(), OwnerDeletionState::Live);
                drop(observed);
                fs::remove_dir(&fixture.segment).unwrap();
            }
            #[cfg(not(windows))]
            {
                fs::remove_dir(&fixture.segment).unwrap();
                assert!(observed.state().is_err());
                drop(observed);
            }
            fs::write(&fixture.segment, b"not directory").unwrap();
            assert!(
                RetainedOwnerDeletion::open(
                    fixture.parent.clone(),
                    OsStr::new("120000_60"),
                    None,
                    16
                )
                .is_err()
            );
            assert_eq!(
                owner_deletion_state(&fixture.segment).unwrap(),
                OwnerDeletionState::Live
            );
        }

        #[cfg(unix)]
        #[test]
        fn symlinks_are_occupied_or_refused_without_touching_targets() {
            let fixture = Fixture::new(true);
            let target = fixture.temporary.path().join("target");
            fs::write(&target, b"untouched").unwrap();
            let observed = fixture.open(16);
            symlink(&target, fixture.segment.join(TOMBSTONE_NAME)).unwrap();
            assert_eq!(observed.state().unwrap(), OwnerDeletionState::Occupied);
            fs::remove_file(fixture.segment.join(TOMBSTONE_NAME)).unwrap();
            symlink(&target, fixture.staged()).unwrap();
            assert_eq!(observed.state().unwrap(), OwnerDeletionState::Occupied);
            fs::remove_file(fixture.staged()).unwrap();
            fs::remove_dir(&fixture.segment).unwrap();
            symlink(&target, &fixture.segment).unwrap();
            assert!(
                RetainedOwnerDeletion::open(
                    fixture.parent.clone(),
                    OsStr::new("120000_60"),
                    None,
                    16
                )
                .is_err()
            );
            assert_eq!(
                owner_deletion_state(&fixture.segment).unwrap(),
                OwnerDeletionState::Live
            );
            assert!(
                fs::symlink_metadata(&fixture.segment)
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
            assert_eq!(fs::read(&target).unwrap(), b"untouched");
        }

        #[cfg(unix)]
        #[test]
        fn root_ancestor_parent_and_segment_rebinding_refuse() {
            for relative in [
                "journal",
                "journal/chronicle",
                "journal/chronicle/20261010",
                "journal/chronicle/20261010/120000_60",
            ] {
                let fixture = Fixture::new(true);
                fs::write(fixture.segment.join("original"), b"original").unwrap();
                let observed = fixture.open(16);
                let cut = fixture.temporary.path().join(relative);
                let parked = fixture.temporary.path().join("parked");
                let suffix = fixture.segment.strip_prefix(&cut).unwrap();
                let original = parked.join(suffix).join("original");
                fs::rename(&cut, &parked).unwrap();
                fs::create_dir_all(&fixture.segment).unwrap();
                fs::write(fixture.segment.join("replacement"), b"replacement").unwrap();
                assert!(observed.state().is_err(), "{relative}");
                assert_eq!(fs::read(original).unwrap(), b"original");
                assert_eq!(
                    fs::read(fixture.segment.join("replacement")).unwrap(),
                    b"replacement"
                );
            }
        }

        #[cfg(unix)]
        #[test]
        fn child_admission_substitution_is_not_initial_absence() {
            for primitive in [
                MediaPrimitive::AfterChildOpen,
                MediaPrimitive::AfterChildObservation,
            ] {
                let fixture = Fixture::new(true);
                let segment = fixture.segment.clone();
                let parked = fixture.parent_path.join("parked");
                let (result, fired) = run_with_media_hook(
                    primitive,
                    move || {
                        fs::rename(&segment, &parked)?;
                        fs::create_dir(&segment)
                    },
                    || {
                        RetainedOwnerDeletion::open(
                            fixture.parent.clone(),
                            OsStr::new("120000_60"),
                            None,
                            16,
                        )
                    },
                );
                assert!(fired, "{primitive:?}");
                assert!(result.is_err(), "{primitive:?}");
                assert!(fixture.parent_path.join("parked").is_dir());
                assert!(fixture.segment.is_dir());
            }
        }

        #[test]
        fn first_parent_guard_refuses_staged_insert_remove_replace() {
            for action in ["insert", "remove", "replace"] {
                let fixture = Fixture::new(true);
                let staged = fixture.staged();
                if action != "insert" {
                    fs::create_dir(&staged).unwrap();
                }
                let observed = fixture.open(16);
                let (result, fired) = run_with_media_hook(
                    MediaPrimitive::AfterFirstEnumeration,
                    move || match action {
                        "insert" => fs::create_dir(staged),
                        "remove" => fs::remove_dir(staged),
                        _ => {
                            fs::remove_dir(&staged)?;
                            fs::write(staged, b"replacement")
                        }
                    },
                    || observed.state(),
                );
                assert!(fired);
                assert!(result.is_err(), "{action}");
            }
        }

        #[test]
        fn observation_errors_preserve_their_kind() {
            for kind in [
                io::ErrorKind::PermissionDenied,
                io::ErrorKind::UnexpectedEof,
            ] {
                let fixture = Fixture::new(true);
                let observed = fixture.open(16);
                let (result, fired) = run_with_media_hook(
                    MediaPrimitive::AfterFirstEnumeration,
                    move || Err(io::Error::new(kind, "synthetic observation failure")),
                    || observed.state(),
                );
                assert!(fired);
                assert!(
                    matches!(result, Err(SegmentError::Io { source, .. }) if source.kind() == kind)
                );
            }
        }
    }
}

/// What a segment's place holds when the same segment arrives again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Arrival {
    /// Nothing is there: write it as new.
    Free,
    /// The owner removed it before and only its tombstone stood there. The
    /// tombstone is gone now and the folder is empty: write the arrival into it.
    /// [`reclaim_beside_late_log`] can leave a log in it.
    Reclaimed,
    /// A live segment is there.
    Live,
    /// A removal of it is part-way through, or its place holds something a
    /// segment write must not take. Refuse the arrival for now.
    Removing,
}

/// Whether a segment the owner removed holds nothing but its removal's
/// tombstone and late lines, with no removal of it under way: the place
/// [`reclaim_beside_late_log`] gives to what arrives again. Reads only; takes no
/// lock.
pub fn reclaimable(segment_dir: &Path) -> Result<bool, SegmentError> {
    Ok(
        owner_deletion_state(segment_dir)? == OwnerDeletionState::Deleted
            && gives_way(segment_dir, true)?,
    )
}

/// Whether the removal of `segment_dir` is over, and nothing stands beside its
/// tombstone. With `late_log`, a log of late lines about it may.
fn gives_way(segment_dir: &Path, late_log: bool) -> Result<bool, SegmentError> {
    let io = |source| SegmentError::Io {
        path: segment_dir.to_path_buf(),
        source,
    };
    // A removal staged beside it is still under way.
    if let (Some(parent), Some(name)) = (segment_dir.parent(), segment_dir.file_name()) {
        let mut staged = std::ffi::OsString::from(".removing_");
        staged.push(name);
        match std::fs::symlink_metadata(parent.join(staged)) {
            Ok(_) => return Ok(false),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(io(error)),
        }
    }
    for entry in std::fs::read_dir(segment_dir).map_err(io)? {
        let name = entry.map_err(io)?.file_name();
        let is_late_log = || {
            name == crate::body_only::EVENTS_FILE
                && !crate::body_only::takes_body_records(segment_dir)
                && crate::late_log::only_late_lines(segment_dir)
        };
        if name != TOMBSTONE_NAME && !(late_log && is_late_log()) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Make room for a segment that arrives again where the owner removed it.
///
/// What arrives is new data and comes back: the owner's earlier removal is not
/// a reason to refuse it. A tombstone left by that removal stays only to tell
/// readers the place is removed, so it gives way here, under the same segment
/// lock a removal and the trash take. The folder itself stays, because a
/// stream's chain may name it. A removal still in progress, or a tombstone
/// beside other files, is left alone and refused.
pub fn reclaim_for_arrival(segment_dir: &Path) -> Result<Arrival, SegmentError> {
    reclaim(segment_dir, false)
}

/// As [`reclaim_for_arrival`], for a writer that only adds its own files to what
/// the folder holds. The journal can write a line about a segment just after its
/// removal; such a log stays, and doesn't keep the place from what arrives. In a
/// stream of body records it does: with a log a window isn't one any more.
pub fn reclaim_beside_late_log(segment_dir: &Path) -> Result<Arrival, SegmentError> {
    reclaim(segment_dir, true)
}

fn reclaim(segment_dir: &Path, late_log: bool) -> Result<Arrival, SegmentError> {
    match owner_deletion_state(segment_dir)? {
        OwnerDeletionState::Live => {
            return Ok(if path_present(segment_dir)? {
                Arrival::Live
            } else {
                Arrival::Free
            });
        }
        OwnerDeletionState::Staged | OwnerDeletionState::Occupied => return Ok(Arrival::Removing),
        OwnerDeletionState::Deleted => {}
    }
    let _lock = solstone_core_journal_io::hold_lock(
        segment_dir,
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(|_| SegmentError::StreamInput("the segment is busy; try again"))?;
    if owner_deletion_state(segment_dir)? != OwnerDeletionState::Deleted {
        return reclaim_for_arrival_unlocked(segment_dir);
    }
    if !gives_way(segment_dir, late_log)? {
        return Ok(Arrival::Removing);
    }
    let tombstone = segment_dir.join(TOMBSTONE_NAME);
    #[expect(
        clippy::disallowed_methods,
        reason = "system internal: a removal's tombstone giving way to the same segment arriving again; the tombstone is a marker, not owner data"
    )]
    std::fs::remove_file(&tombstone).map_err(|source| SegmentError::Io {
        path: tombstone,
        source,
    })?;
    if let Ok(dir) = std::fs::File::open(segment_dir) {
        let _ = dir.sync_all();
    }
    Ok(Arrival::Reclaimed)
}

fn reclaim_for_arrival_unlocked(segment_dir: &Path) -> Result<Arrival, SegmentError> {
    Ok(match owner_deletion_state(segment_dir)? {
        OwnerDeletionState::Live if path_present(segment_dir)? => Arrival::Live,
        OwnerDeletionState::Live => Arrival::Free,
        _ => Arrival::Removing,
    })
}

fn path_present(path: &Path) -> Result<bool, SegmentError> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(source) => Err(SegmentError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// A segment folder of `stream` on `day`: the default stream's sit directly in
/// the day.
pub fn stream_segment_dir(
    journal: &std::path::Path,
    day: &str,
    stream: &str,
    key: &str,
) -> std::path::PathBuf {
    let day_dir = journal.join("chronicle").join(day);
    if stream == solstone_core_journal_io::paths::DEFAULT_STREAM {
        day_dir.join(key)
    } else {
        day_dir.join(stream).join(key)
    }
}

/// Whether the owner removed the recording `key` on `day` in `stream`: its
/// place is there and isn't a live recording (a tombstone, or a removal of it
/// part-way through). A place that isn't there isn't a removal, and one a
/// recording arrived at again is live. Found by key, as [`segment_live`].
pub fn segment_removed(journal: &std::path::Path, day: &str, stream: &str, key: &str) -> bool {
    let removed = |dir: &std::path::Path| {
        dir.is_dir()
            && matches!(
                owner_deletion_state(dir),
                Ok(state) if state != OwnerDeletionState::Live
            )
    };
    let dir = stream_segment_dir(journal, day, stream, key);
    if dir.exists() {
        return removed(&dir);
    }
    let Some(parent) = dir.parent() else {
        return false;
    };
    std::fs::read_dir(parent).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            entry
                .file_name()
                .to_str()
                .and_then(solstone_core_format::segment::segment_key)
                .is_some_and(|found| found == key)
                && removed(&entry.path())
        })
    })
}

/// Whether a segment is in the journal: its folder is there, and neither the
/// tombstone a removal left nor a removal part-way through. Unreadable counts
/// as there, so a segment is never taken for gone on a failed read.
///
/// A record names segments by key, and a folder's name can carry more than
/// its key (`093000_300_summary`), so a key with no folder of its own name is
/// looked for among the stream's folders by the key read out of each name.
pub fn segment_live(journal: &std::path::Path, day: &str, stream: &str, key: &str) -> bool {
    let live = |dir: &std::path::Path| {
        dir.is_dir()
            && !matches!(
                owner_deletion_state(dir),
                Ok(state) if state != OwnerDeletionState::Live
            )
    };
    let dir = stream_segment_dir(journal, day, stream, key);
    if dir.exists() {
        return live(&dir);
    }
    let Some(parent) = dir.parent() else {
        return false;
    };
    let entries = match std::fs::read_dir(parent) {
        Ok(entries) => entries,
        Err(error) => return error.kind() != std::io::ErrorKind::NotFound,
    };
    entries.flatten().any(|entry| {
        entry
            .file_name()
            .to_str()
            .and_then(solstone_core_format::segment::segment_key)
            .is_some_and(|found| found == key)
            && live(&entry.path())
    })
}

/// Whether `day` holds a tombstone a removal left, in any stream: something
/// recorded then went to the trash. Unreadable counts as yes.
pub fn day_has_tombstone(journal: &std::path::Path, day: &str) -> bool {
    let day_dir = journal.join("chronicle").join(day);
    let marked = |dir: &std::path::Path| match std::fs::metadata(dir.join(TOMBSTONE_NAME)) {
        Ok(found) => found.is_file(),
        Err(error) => !is_not_there(&error),
    };
    let holds =
        |dir: &std::path::Path, lost: &dyn Fn(&std::path::Path) -> bool| match std::fs::read_dir(
            dir,
        ) {
            Ok(mut entries) => entries.any(|entry| entry.map_or(true, |entry| lost(&entry.path()))),
            Err(error) => !is_not_there(&error),
        };
    holds(&day_dir, &|stream| marked(stream) || holds(stream, &marked))
}

/// Resolve the on-disk folder of a live segment named by `key` in `stream` on
/// `day`. Prefers the exact `key` path; when absent, searches the stream folder
/// for a live directory whose segment key matches `key` (such as
/// `093000_300_summary`), selecting deterministically by path order.
pub fn live_segment_dir(
    journal: &std::path::Path,
    day: &str,
    stream: &str,
    key: &str,
) -> Option<std::path::PathBuf> {
    let live = |dir: &std::path::Path| {
        dir.is_dir()
            && !matches!(
                owner_deletion_state(dir),
                Ok(state) if state != OwnerDeletionState::Live
            )
    };
    let dir = stream_segment_dir(journal, day, stream, key);
    if dir.exists() {
        return live(&dir).then_some(dir);
    }
    let parent = dir.parent()?;
    let mut matches: Vec<std::path::PathBuf> = std::fs::read_dir(parent)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let found = entry
                .file_name()
                .to_str()
                .and_then(solstone_core_format::segment::segment_key)?;
            let path = entry.path();
            (found == key && live(&path)).then_some(path)
        })
        .collect();
    matches.sort();
    matches.into_iter().next()
}

/// Resolve the effective stream for an activity record on `day`.
///
/// Named streams carry `"stream"` explicitly. Records written for the default
/// stream (`_default`, stored directly under `chronicle/<day>/<key>`) omit
/// `"stream"`, so a non-body, non-Strava record with no `"stream"` resolves to
/// `_default` when at least one of its referenced segments exists (live or
/// removed) under `chronicle/<day>/`. Streamless historical or test records
/// whose segments do not exist under `chronicle/<day>/` stay `None`.
pub fn effective_activity_stream<'a>(
    journal: &std::path::Path,
    day: &str,
    record: &'a serde_json::Map<String, serde_json::Value>,
) -> Option<&'a str> {
    use serde_json::Value;
    if let Some(stream) = record
        .get("stream")
        .and_then(Value::as_str)
        .filter(|stream| !stream.is_empty())
    {
        return Some(stream);
    }
    if solstone_core_format::content::is_body_record(record)
        || solstone_core_format::content::is_strava_reading(record)
    {
        return None;
    }
    let resolves_under_default = record
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|key| {
            segment_live(journal, day, DEFAULT_STREAM, key)
                || segment_removed(journal, day, DEFAULT_STREAM, key)
        });
    resolves_under_default.then_some(DEFAULT_STREAM)
}

const MCP_AUDIT_STREAM: &str = "mcp.agent";
const AGENT_MEMORY_STREAM_PREFIX: &str = "agent-memory-";
const SENSE_FILE: &str = "sense.json";

/// Plain single path component, admitting legacy ASCII-uppercase stream names.
fn is_plain_component(value: &str) -> bool {
    !value.is_empty()
        && !matches!(value, "." | "..")
        && !value.starts_with('.')
        && !value.contains('/')
        && !value.contains('\\')
}

/// Whether `stream` names a named chronicle stream whose segments can produce
/// activity records. Excludes non-stream day directories, `_default`, direct
/// segment directories, agent-memory streams, MCP audit streams, body-data
/// streams, and calendar streams. Missing or unreadable stream records fall
/// through to `true` (fail-safe for deletion).
#[must_use]
pub fn is_activity_producing_named_stream(journal: &Path, stream: &str) -> bool {
    use solstone_core_format::content::body_records::BODY_RECORD_STREAMS;
    use solstone_core_format::content::strava_body::STRAVA_STREAM;

    if !is_plain_component(stream)
        || matches!(
            stream,
            DEFAULT_STREAM | "health" | "talents" | MCP_AUDIT_STREAM
        )
        || solstone_core_format::segment::segment_key(stream).is_some()
        || stream == STRAVA_STREAM
        || BODY_RECORD_STREAMS.contains(&stream)
        || stream.starts_with(AGENT_MEMORY_STREAM_PREFIX)
    {
        return false;
    }
    if is_safe_stream_component(stream)
        && matches!(
            crate::stream_record::read_typed_stream_record(&crate::stream_record::stream_record_path(
                journal, stream,
            )),
            Ok(Some(record)) if record.kind == crate::device::Kind::AgentMemory.compat_label()
        )
    {
        return false;
    }
    !crate::is_calendar_stream(journal, stream)
}

fn trailing_named_segment_coords(dir: &Path) -> Option<(&str, &str, &str)> {
    let raw_seg = dir.file_name()?.to_str()?;
    let seg = raw_seg.strip_prefix(STAGED_PREFIX).unwrap_or(raw_seg);
    let stream_dir = dir.parent()?;
    let stream = stream_dir.file_name()?.to_str()?;
    let day = stream_dir.parent()?.file_name()?.to_str()?;
    (is_plain_component(day) && is_plain_component(stream) && is_plain_component(seg))
        .then_some((day, stream, seg))
}

fn parse_strict_tombstone_manifest<'a>(
    body: &'a serde_json::Value,
    day: &str,
    stream: &str,
    seg: &str,
) -> Option<Vec<Vec<&'a str>>> {
    let manifest = body.get("manifest")?.as_array()?;
    let mut rels = Vec::with_capacity(manifest.len());
    for entry in manifest {
        let raw = entry.as_str()?;
        if raw.contains('\\') {
            return None;
        }
        let parts: Vec<&str> = raw.split('/').collect();
        if parts
            .iter()
            .any(|part| part.is_empty() || matches!(*part, "." | ".."))
        {
            return None;
        }
        let ["chronicle", p_day, p_stream, p_seg, rest @ ..] = parts.as_slice() else {
            return None;
        };
        if rest.is_empty() || *p_day != day || *p_stream != stream || *p_seg != seg {
            return None;
        }
        rels.push(rest.to_vec());
    }
    Some(rels)
}

fn is_folder_reserved_or_incidental(name: &OsStr) -> bool {
    name.to_str()
        .is_some_and(|s| crate::content_name::is_reserved_name(s) || s.ends_with(".lock"))
        || solstone_core_journal_io::is_incidental_file_name(name)
}

/// Whether `dir` is provably a non-activity named segment directory (live,
/// staged, or tombstoned): deterministic transaction records, a discarded
/// library-photo receipt under `photos`, or an activity-only watched-folder
/// segment. Symlinks, non-regular files (such as FIFOs or directories standing
/// in for metadata files), malformed/minimal tombstones, mismatched prefixes,
/// and I/O errors all return `false` (fail-safe for deletion).
fn is_non_activity_named_segment_dir(dir: &Path) -> bool {
    use solstone_core_format::content::LIBRARY_PHOTO_RESULT;
    use solstone_core_format::folder::FOLDER_ACTIVITY_FILE;
    use solstone_core_journal_io::is_incidental_file_name;

    use crate::body_only::{
        EVENTS_FILE, IMPORT_KIND_FILE, IMPORT_OWNER_FILE, STREAM_MARKER, TALENTS,
        deterministic_file,
    };

    let Ok(dir_meta) = std::fs::symlink_metadata(dir) else {
        return false;
    };
    if !dir_meta.file_type().is_dir() {
        return false;
    }
    let Some((day, stream, seg)) = trailing_named_segment_coords(dir) else {
        return false;
    };
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return false;
    };
    let mut entries = Vec::new();
    for entry in read_dir {
        let Ok(entry) = entry else {
            return false;
        };
        let Ok(file_type) = entry.file_type() else {
            return false;
        };
        if file_type.is_symlink() {
            return false;
        }
        entries.push((entry.file_name(), file_type));
    }

    if entries
        .iter()
        .any(|(name, _)| name == OsStr::new(TOMBSTONE_NAME))
    {
        // Every entry beside tombstone.json must be a regular file (no dirs,
        // symlinks, or FIFOs/special files).
        if !entries.iter().all(|(_, file_type)| file_type.is_file()) {
            return false;
        }
        let Ok(bytes) = std::fs::read(dir.join(TOMBSTONE_NAME)) else {
            return false;
        };
        let Ok(body) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            return false;
        };
        let Some(rels) = parse_strict_tombstone_manifest(&body, day, stream, seg) else {
            return false;
        };
        let other_names = |allowed: fn(&OsStr) -> bool| {
            entries
                .iter()
                .filter(|(name, _)| name != OsStr::new(TOMBSTONE_NAME))
                .all(|(name, _)| allowed(name))
        };

        // 1. Deterministic record tombstone (opaque "talents" is intentionally rejected).
        let is_tx_sidecar = |name: &OsStr| {
            matches!(
                name.to_str(),
                Some(STREAM_MARKER | IMPORT_KIND_FILE | EVENTS_FILE | IMPORT_OWNER_FILE)
            ) || is_incidental_file_name(name)
        };
        if other_names(is_tx_sidecar) {
            let mut has_tx = false;
            let all_tx = rels.iter().all(|rel| match rel.as_slice() {
                [file] if deterministic_file(OsStr::new(file)) => {
                    has_tx = true;
                    true
                }
                [file] => is_tx_sidecar(OsStr::new(file)),
                _ => false,
            });
            if has_tx && all_tx {
                return true;
            }
        }

        // 2. Discarded library-photo receipt tombstone under literal `photos`.
        let is_photo_sidecar = |name: &OsStr| {
            matches!(name.to_str(), Some(STREAM_MARKER | EVENTS_FILE))
                || is_incidental_file_name(name)
        };
        if stream == crate::PHOTOS_SOURCE && other_names(is_photo_sidecar) {
            let mut has_result = false;
            let all_photo = rels.iter().all(|rel| match rel.as_slice() {
                [file] if *file == LIBRARY_PHOTO_RESULT => {
                    has_result = true;
                    true
                }
                [file] => is_photo_sidecar(OsStr::new(file)),
                _ => false,
            });
            if has_result && all_photo {
                return true;
            }
        }

        // 3. Activity-only watched-folder tombstone.
        if other_names(is_folder_reserved_or_incidental) {
            let mut has_folder_activity = false;
            let all_folder = rels.iter().all(|rel| match rel.as_slice() {
                [parent, file] if *parent == TALENTS && *file == FOLDER_ACTIVITY_FILE => {
                    has_folder_activity = true;
                    true
                }
                [parent, file] if *parent == TALENTS && *file == SENSE_FILE => false,
                [file] => is_folder_reserved_or_incidental(OsStr::new(file)),
                _ => true,
            });
            if has_folder_activity && all_folder {
                return true;
            }
        }

        return false;
    }

    // Live or staged directory (already verified free of top-level symlinks).
    for (name, file_type) in &entries {
        if (deterministic_file(name) || name == OsStr::new(LIBRARY_PHOTO_RESULT))
            && !file_type.is_file()
        {
            return false;
        }
        if name == OsStr::new(TALENTS) {
            if !file_type.is_dir() {
                return false;
            }
            let Ok(talent_entries) = std::fs::read_dir(dir.join(TALENTS)) else {
                return false;
            };
            for talent in talent_entries {
                let Ok(talent) = talent else {
                    return false;
                };
                let Ok(tft) = talent.file_type() else {
                    return false;
                };
                let tname = talent.file_name();
                if tft.is_symlink()
                    || tname == OsStr::new(SENSE_FILE)
                    || (tname == OsStr::new(FOLDER_ACTIVITY_FILE) && !tft.is_file())
                {
                    return false;
                }
            }
        }
    }

    crate::is_deterministic_dir(dir)
        || crate::is_discarded_photo_only_dir(dir)
        || crate::is_activity_only_folder_dir(dir)
}

/// Classification of one named-stream segment location for streamless activity
/// deletion propagation and read-side hiding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NamedSegmentState {
    /// Live activity-producing segment directory.
    Live,
    /// Deleted, staged for removal, or occupied by an owner-deletion marker.
    Removed,
    /// Excluded stream or provably non-activity segment directory.
    Excluded,
    /// No directory or deletion marker exists (includes unmarked symlinks and plain files).
    Absent,
}

/// Classify a single named-stream segment location (`chronicle/<day>/<stream>/<dir_name>`
/// and its sibling `.removing_<dir_name>`). Inspects `.removing_<dir_name>` first so a
/// concurrent staged or occupied marker is never masked by a non-activity `tombstone.json`
/// or live non-activity directory.
pub fn classify_named_segment_state(
    journal: &Path,
    day: &str,
    stream: &str,
    dir_name: &str,
) -> Result<NamedSegmentState, SegmentError> {
    if !is_plain_component(day) || !is_plain_component(dir_name) {
        return Ok(NamedSegmentState::Absent);
    }
    if !is_activity_producing_named_stream(journal, stream) {
        return Ok(NamedSegmentState::Excluded);
    }
    let stream_dir = journal.join("chronicle").join(day).join(stream);
    let mut staged_name = OsString::from(STAGED_PREFIX);
    staged_name.push(dir_name);
    let staged = stream_dir.join(staged_name);
    let staged_excluded = match std::fs::symlink_metadata(&staged) {
        Ok(meta) if meta.file_type().is_dir() => {
            if is_non_activity_named_segment_dir(&staged) {
                true
            } else {
                return Ok(NamedSegmentState::Removed);
            }
        }
        Ok(_) => return Ok(NamedSegmentState::Removed),
        Err(source) if source.kind() == io::ErrorKind::NotFound => false,
        Err(source) => {
            return Err(SegmentError::Io {
                path: staged,
                source,
            });
        }
    };

    let path = stream_dir.join(dir_name);
    match std::fs::symlink_metadata(&path) {
        Ok(meta) if meta.file_type().is_dir() => {
            let tombstone = path.join(TOMBSTONE_NAME);
            match std::fs::symlink_metadata(&tombstone) {
                Ok(tm) if tm.file_type().is_symlink() => Ok(NamedSegmentState::Removed),
                Ok(_) => {
                    if is_non_activity_named_segment_dir(&path) {
                        Ok(NamedSegmentState::Excluded)
                    } else {
                        Ok(NamedSegmentState::Removed)
                    }
                }
                Err(source) if source.kind() == io::ErrorKind::NotFound => {
                    if is_non_activity_named_segment_dir(&path) {
                        Ok(NamedSegmentState::Excluded)
                    } else {
                        Ok(NamedSegmentState::Live)
                    }
                }
                Err(source) => Err(SegmentError::Io {
                    path: tombstone,
                    source,
                }),
            }
        }
        Ok(_) => Ok(if staged_excluded {
            NamedSegmentState::Excluded
        } else {
            NamedSegmentState::Absent
        }),
        Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(if staged_excluded {
            NamedSegmentState::Excluded
        } else {
            NamedSegmentState::Absent
        }),
        Err(source) => Err(SegmentError::Io { path, source }),
    }
}

/// Whether `dir/tombstone.json` is a regular file (never a symlink or FIFO)
/// whose `"cid"` field equals `cid`.
#[must_use]
pub fn tombstone_matches_cid(dir: &Path, cid: &str) -> bool {
    let tombstone = dir.join(TOMBSTONE_NAME);
    let Ok(meta) = std::fs::symlink_metadata(&tombstone) else {
        return false;
    };
    if !meta.file_type().is_file() {
        return false;
    }
    std::fs::read(&tombstone)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .is_some_and(|body| body.get("cid").and_then(serde_json::Value::as_str) == Some(cid))
}

/// Aggregated state for one segment key across all activity-producing named
/// streams of a chronicle day.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NamedKeyDirs {
    /// Live activity-producing segment directories for this key, sorted by path.
    pub live: Vec<PathBuf>,
    /// True if any activity-producing named stream holds a removed, staged, or
    /// occupied marker for this key.
    pub removed: bool,
    /// True if inspecting an entry for this key failed with an I/O error.
    pub unreadable: bool,
}

/// Per-key index of activity-producing named-stream segments on one day.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NamedStreamActivitySegments {
    pub keys: std::collections::BTreeMap<String, NamedKeyDirs>,
    /// True when the day directory or any admitted named stream directory (or
    /// an entry name/type inside it) could not be read.
    pub unreadable_stream: bool,
}

impl NamedStreamActivitySegments {
    /// Scan all activity-producing named streams under `chronicle/<day>`.
    #[must_use]
    pub fn for_day(journal: &Path, day: &str) -> Self {
        use std::collections::BTreeSet;

        let mut index = Self::default();
        if !is_plain_component(day) {
            return index;
        }
        let day_dir = journal.join("chronicle").join(day);
        let day_entries = match std::fs::read_dir(&day_dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return index,
            Err(_) => {
                index.unreadable_stream = true;
                return index;
            }
        };
        let mut streams = BTreeSet::new();
        for entry in day_entries {
            let Ok(entry) = entry else {
                index.unreadable_stream = true;
                continue;
            };
            let Ok(file_type) = entry.file_type() else {
                index.unreadable_stream = true;
                continue;
            };
            // Does not follow symlinks: symlinked stream entries are skipped.
            if !file_type.is_dir() {
                continue;
            }
            let file_name = entry.file_name();
            let Some(stream_name) = file_name.to_str() else {
                index.unreadable_stream = true;
                continue;
            };
            if is_activity_producing_named_stream(journal, stream_name) {
                streams.insert(stream_name.to_owned());
            }
        }

        for stream in streams {
            let stream_dir = day_dir.join(&stream);
            let entries = match std::fs::read_dir(&stream_dir) {
                Ok(entries) => entries,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(_) => {
                    index.unreadable_stream = true;
                    continue;
                }
            };
            let mut dir_names = BTreeSet::new();
            for entry in entries {
                let Ok(entry) = entry else {
                    index.unreadable_stream = true;
                    continue;
                };
                let file_name = entry.file_name();
                let Some(name) = file_name.to_str() else {
                    index.unreadable_stream = true;
                    continue;
                };
                let base = name.strip_prefix(STAGED_PREFIX).unwrap_or(name);
                if solstone_core_format::segment::segment_key(base).is_some() {
                    dir_names.insert(base.to_owned());
                }
            }
            for dir_name in dir_names {
                let Some(key) = solstone_core_format::segment::segment_key(&dir_name) else {
                    continue;
                };
                match classify_named_segment_state(journal, day, &stream, &dir_name) {
                    Ok(NamedSegmentState::Live) => {
                        index
                            .keys
                            .entry(key)
                            .or_default()
                            .live
                            .push(stream_dir.join(&dir_name));
                    }
                    Ok(NamedSegmentState::Removed) => {
                        index.keys.entry(key).or_default().removed = true;
                    }
                    Ok(NamedSegmentState::Excluded | NamedSegmentState::Absent) => {}
                    Err(_) => {
                        index.keys.entry(key).or_default().unreadable = true;
                    }
                }
            }
        }
        for dirs in index.keys.values_mut() {
            dirs.live.sort();
        }
        index
    }

    /// Whether `key` is removed, staged, or occupied in any activity-producing
    /// named stream on this day.
    #[must_use]
    pub fn key_removed(&self, key: &str) -> bool {
        self.keys.get(key).is_some_and(|entry| entry.removed)
    }
}

enum DefaultDirIndex {
    Absent,
    Unreadable,
    Readable {
        raw_lower: HashSet<String>,
        keys_lower: HashSet<String>,
        has_non_ascii_or_err: bool,
    },
}

impl DefaultDirIndex {
    fn scan(journal: &Path, day: &str) -> Self {
        if !is_plain_component(day) || !day.is_ascii() || day.contains(':') {
            return Self::Unreadable;
        }
        let day_dir = journal.join("chronicle").join(day);
        let entries = match std::fs::read_dir(&day_dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Self::Absent,
            Err(_) => return Self::Unreadable,
        };
        let mut raw_lower = HashSet::new();
        let mut keys_lower = HashSet::new();
        let mut has_non_ascii_or_err = false;
        for entry in entries {
            let Ok(entry) = entry else {
                has_non_ascii_or_err = true;
                continue;
            };
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                has_non_ascii_or_err = true;
                continue;
            };
            if !name.is_ascii() {
                has_non_ascii_or_err = true;
                continue;
            }
            raw_lower.insert(name.to_ascii_lowercase());
            if let Some(key) = solstone_core_format::segment::segment_key(name) {
                keys_lower.insert(key.to_ascii_lowercase());
            }
        }
        Self::Readable {
            raw_lower,
            keys_lower,
            has_non_ascii_or_err,
        }
    }

    /// Returns `false` only when `key` is provably absent from direct-layout
    /// `chronicle/<day>` across both case-sensitive and case-insensitive OSes.
    fn key_may_exist(&self, key: &str) -> bool {
        if !key.is_ascii() || !is_plain_component(key) || key.contains(':') {
            return true;
        }
        match self {
            Self::Absent => false,
            Self::Unreadable => true,
            Self::Readable {
                raw_lower,
                keys_lower,
                has_non_ascii_or_err,
            } => {
                if *has_non_ascii_or_err {
                    return true;
                }
                let lower = key.to_ascii_lowercase();
                raw_lower.contains(&lower) || keys_lower.contains(&lower)
            }
        }
    }
}

fn removed_named_keys_for_day(
    journal: &Path,
    day: &str,
    #[cfg(test)] classify_calls: &mut usize,
) -> BTreeSet<String> {
    let mut removed = BTreeSet::new();
    if !is_plain_component(day) {
        return removed;
    }
    let day_dir = journal.join("chronicle").join(day);
    let Ok(day_entries) = std::fs::read_dir(&day_dir) else {
        return removed;
    };
    let mut streams = BTreeSet::new();
    for entry in day_entries {
        let Ok(entry) = entry else {
            continue;
        };
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        // Does not follow symlinks: symlinked stream entries are skipped.
        if !file_type.is_dir() {
            continue;
        }
        let file_name = entry.file_name();
        let Some(stream_name) = file_name.to_str() else {
            continue;
        };
        if is_activity_producing_named_stream(journal, stream_name) {
            streams.insert(stream_name.to_owned());
        }
    }

    for stream in streams {
        let stream_dir = day_dir.join(&stream);
        let Ok(entries) = std::fs::read_dir(&stream_dir) else {
            continue;
        };
        let mut dir_names: BTreeMap<String, bool> = BTreeMap::new();
        let mut staged_bases: HashSet<String> = HashSet::new();
        let mut has_unusual_entry = false;
        for entry in entries {
            let Ok(entry) = entry else {
                has_unusual_entry = true;
                continue;
            };
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                has_unusual_entry = true;
                continue;
            };
            if !name.is_ascii() {
                has_unusual_entry = true;
            }
            let file_type = match entry.file_type() {
                Ok(ft) => Some(ft),
                Err(_) => {
                    has_unusual_entry = true;
                    None
                }
            };
            if let Some(base) = name.strip_prefix(STAGED_PREFIX) {
                if solstone_core_format::segment::segment_key(base).is_some() {
                    staged_bases.insert(base.to_owned());
                    dir_names.entry(base.to_owned()).or_insert(false);
                }
            } else {
                if name
                    .as_bytes()
                    .get(..STAGED_PREFIX.len())
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(STAGED_PREFIX.as_bytes()))
                {
                    has_unusual_entry = true;
                }
                if solstone_core_format::segment::segment_key(name).is_some() {
                    let is_plain_dir = file_type.is_some_and(|ft| ft.is_dir());
                    dir_names
                        .entry(name.to_owned())
                        .and_modify(|plain| *plain |= is_plain_dir)
                        .or_insert(is_plain_dir);
                }
            }
        }
        for (dir_name, is_plain_dir) in dir_names {
            let Some(key) = solstone_core_format::segment::segment_key(&dir_name) else {
                continue;
            };
            let needs_classify = has_unusual_entry
                || staged_bases.contains(&dir_name)
                || (is_plain_dir
                    && !matches!(
                        std::fs::symlink_metadata(stream_dir.join(&dir_name).join(TOMBSTONE_NAME)),
                        Err(err) if err.kind() == io::ErrorKind::NotFound
                    ));
            if !needs_classify {
                continue;
            }
            #[cfg(test)]
            {
                *classify_calls += 1;
            }
            if matches!(
                classify_named_segment_state(journal, day, &stream, &dir_name),
                Ok(NamedSegmentState::Removed)
            ) {
                removed.insert(key);
            }
        }
    }
    removed
}

#[cfg(test)]
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
struct GoneSegmentsStats {
    classify_calls: usize,
    default_fallback_calls: usize,
    stream_predicate_evals: usize,
}

/// Day-scoped lazy cache for [`record_names_gone_segment`],
/// [`Self::record_names_removed_segment`], and [`Self::effective_activity_stream`].
/// Avoids scanning named streams when every activity row on the day carries an
/// explicit stream or resolves under `_default`, avoids reading live segment
/// directories when checking named-stream removals, and avoids repeating
/// `chronicle/<day>` directory listings across streamless rows.
pub struct GoneSegments<'a> {
    journal: &'a Path,
    day: Cow<'a, str>,
    default_dir: Option<DefaultDirIndex>,
    named_removed: Option<BTreeSet<String>>,
    removed_by_stream: HashMap<String, HashMap<String, bool>>,
    gone_by_stream: HashMap<String, HashMap<String, bool>>,
    #[cfg(test)]
    stats: GoneSegmentsStats,
}

impl<'a> GoneSegments<'a> {
    #[must_use]
    pub fn new(journal: &'a Path, day: &'a str) -> Self {
        Self::with_day(journal, Cow::Borrowed(day))
    }

    /// Construct a day-scoped cache owning its day key, for batch caches keyed
    /// by owned day strings.
    #[must_use]
    pub fn for_owned_day(journal: &'a Path, day: String) -> Self {
        Self::with_day(journal, Cow::Owned(day))
    }

    fn with_day(journal: &'a Path, day: Cow<'a, str>) -> Self {
        Self {
            journal,
            day,
            default_dir: None,
            named_removed: None,
            removed_by_stream: HashMap::new(),
            gone_by_stream: HashMap::new(),
            #[cfg(test)]
            stats: GoneSegmentsStats::default(),
        }
    }

    fn default_key_resolves(&mut self, key: &str) -> bool {
        let index = self
            .default_dir
            .get_or_insert_with(|| DefaultDirIndex::scan(self.journal, &self.day));
        if !index.key_may_exist(key) {
            return false;
        }
        #[cfg(test)]
        {
            self.stats.default_fallback_calls += 1;
        }
        segment_live(self.journal, &self.day, DEFAULT_STREAM, key)
            || segment_removed(self.journal, &self.day, DEFAULT_STREAM, key)
    }

    /// Day-cached equivalent of [`effective_activity_stream`].
    pub fn effective_activity_stream<'b>(
        &mut self,
        record: &'b serde_json::Map<String, serde_json::Value>,
    ) -> Option<&'b str> {
        use serde_json::Value;
        if let Some(stream) = record
            .get("stream")
            .and_then(Value::as_str)
            .filter(|stream| !stream.is_empty())
        {
            return Some(stream);
        }
        if solstone_core_format::content::is_body_record(record)
            || solstone_core_format::content::is_strava_reading(record)
        {
            return None;
        }
        let segments = record.get("segments").and_then(Value::as_array)?;
        let resolves_under_default = segments
            .iter()
            .filter_map(Value::as_str)
            .any(|key| self.default_key_resolves(key));
        resolves_under_default.then_some(DEFAULT_STREAM)
    }

    /// Whether `record` names a segment that went to the trash.
    pub fn record_names_gone_segment(
        &mut self,
        record: &serde_json::Map<String, serde_json::Value>,
    ) -> bool {
        self.names(record, false)
    }

    /// [`Self::record_names_gone_segment`], only for what was surely removed: one that
    /// just isn't there doesn't count. Except a synced email's, which leaves no marker,
    /// so that undoing it in the mailbox brings it back.
    pub fn record_names_removed_segment(
        &mut self,
        record: &serde_json::Map<String, serde_json::Value>,
    ) -> bool {
        self.names(record, true)
    }

    fn stream_segment_matches(&mut self, stream: &str, key: &str, removed_only: bool) -> bool {
        let cache = if removed_only {
            &self.removed_by_stream
        } else {
            &self.gone_by_stream
        };
        if let Some(&cached) = cache.get(stream).and_then(|keys| keys.get(key)) {
            return cached;
        }
        #[cfg(test)]
        {
            self.stats.stream_predicate_evals += 1;
        }
        let result = if removed_only {
            (stream == EMAIL_SYNC_STREAM || segment_removed(self.journal, &self.day, stream, key))
                && !segment_live(self.journal, &self.day, stream, key)
        } else {
            !segment_live(self.journal, &self.day, stream, key)
        };
        let cache = if removed_only {
            &mut self.removed_by_stream
        } else {
            &mut self.gone_by_stream
        };
        cache
            .entry(stream.to_owned())
            .or_default()
            .insert(key.to_owned(), result);
        result
    }

    fn names(
        &mut self,
        record: &serde_json::Map<String, serde_json::Value>,
        removed_only: bool,
    ) -> bool {
        use serde_json::Value;

        if solstone_core_format::content::is_body_record(record)
            || solstone_core_format::content::is_strava_reading(record)
        {
            return false;
        }
        let Some(segments) = record.get("segments").and_then(Value::as_array) else {
            return false;
        };
        if let Some(stream) = self.effective_activity_stream(record) {
            return segments
                .iter()
                .filter_map(Value::as_str)
                .any(|key| self.stream_segment_matches(stream, key, removed_only));
        }
        if !segments.iter().any(|value| value.as_str().is_some()) {
            return false;
        }
        let journal = self.journal;
        let day = &self.day;
        #[cfg(test)]
        let classify_calls = &mut self.stats.classify_calls;
        let named = self.named_removed.get_or_insert_with(|| {
            removed_named_keys_for_day(
                journal,
                day,
                #[cfg(test)]
                classify_calls,
            )
        });
        segments
            .iter()
            .filter_map(Value::as_str)
            .any(|key| named.contains(key))
    }
}

/// Whether an activity record names a segment that is no longer in the
/// journal: what it says was made, in part, from a recording that went to the
/// trash. A body record is its body data's own to decide. A streamless record
/// whose segments live under named streams rather than `_default` matches when
/// any referenced key has a removed copy in an activity-producing named stream.
pub fn record_names_gone_segment(
    journal: &std::path::Path,
    day: &str,
    record: &serde_json::Map<String, serde_json::Value>,
) -> bool {
    GoneSegments::new(journal, day).record_names_gone_segment(record)
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod effective_stream_tests {
    use std::fs;

    use serde_json::{Map, Value, json};

    use super::*;
    use crate::test_support::TempDir;

    const DAY: &str = "20261110";

    fn record(value: Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    #[test]
    fn effective_stream_resolves_default_stream_live_removed_and_suffixed_and_ignores_legacy() {
        let root = TempDir::new();
        let day_dir = root.path().join("chronicle").join(DAY);
        // Live unsuffixed _default segment.
        fs::create_dir_all(day_dir.join("090000_300")).unwrap();
        // Tombstoned suffixed _default segment.
        fs::create_dir_all(day_dir.join("090500_300_summary")).unwrap();
        fs::write(day_dir.join("090500_300_summary/tombstone.json"), b"{}").unwrap();
        // Live suffixed _default segment.
        fs::create_dir_all(day_dir.join("091000_300_notes")).unwrap();
        // Named-stream segment only (not under _default).
        fs::create_dir_all(day_dir.join("laptop/100000_300")).unwrap();

        let default_live = record(json!({"id": "a", "segments": ["090000_300"]}));
        assert_eq!(
            effective_activity_stream(root.path(), DAY, &default_live),
            Some(DEFAULT_STREAM)
        );
        assert!(!record_names_gone_segment(root.path(), DAY, &default_live));

        let default_tombstoned = record(json!({"id": "b", "segments": ["090500_300"]}));
        assert_eq!(
            effective_activity_stream(root.path(), DAY, &default_tombstoned),
            Some(DEFAULT_STREAM)
        );
        assert!(record_names_gone_segment(
            root.path(),
            DAY,
            &default_tombstoned
        ));

        let default_suffixed_live =
            record(json!({"id": "c", "source": "user", "segments": ["091000_300"]}));
        assert_eq!(
            effective_activity_stream(root.path(), DAY, &default_suffixed_live),
            Some(DEFAULT_STREAM)
        );
        assert_eq!(
            live_segment_dir(root.path(), DAY, DEFAULT_STREAM, "091000_300"),
            Some(day_dir.join("091000_300_notes"))
        );
        assert_eq!(
            SegmentDir::resolve_live(root.path(), DAY, "091000_300", DEFAULT_STREAM)
                .unwrap()
                .path(),
            fs::canonicalize(day_dir.join("091000_300_notes")).unwrap()
        );

        // Legacy streamless row whose key does NOT exist directly under chronicle/<day>/.
        let legacy = record(json!({"id": "d", "segments": ["100000_300"]}));
        assert_eq!(effective_activity_stream(root.path(), DAY, &legacy), None);
        assert!(!record_names_gone_segment(root.path(), DAY, &legacy));

        // Body record stays None even if a matching _default dir exists.
        let body = record(json!({
            "id": "e",
            "source": solstone_core_format::content::BODY_RECORD_SOURCE,
            "segments": ["090000_300"]
        }));
        assert_eq!(effective_activity_stream(root.path(), DAY, &body), None);
    }

    #[test]
    fn streamless_named_stream_positive_cases() {
        let root = TempDir::new();
        let day_dir = root.path().join("chronicle").join(DAY);
        let write_file = |rel: &str, bytes: &[u8]| {
            let p = root.path().join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, bytes).unwrap();
        };

        // 1. Minimal tombstone under phone.
        write_file(
            &format!("chronicle/{DAY}/phone/090000_300/tombstone.json"),
            b"{}",
        );
        // 2. Live segment alongside tombstoned second segment.
        write_file(
            &format!("chronicle/{DAY}/phone/085500_300/audio.flac"),
            b"live",
        );
        // 3. Tombstoned suffixed segment.
        write_file(
            &format!("chronicle/{DAY}/phone/091000_300_summary/tombstone.json"),
            b"{}",
        );
        // 4a. Staged removal with original absent.
        write_file(
            &format!("chronicle/{DAY}/phone/.removing_090500_300/audio.flac"),
            b"gone",
        );
        // 4b. Staged activity removal beside live non-activity transaction dir.
        write_file(
            &format!("chronicle/{DAY}/phone/091500_300/transaction_transcript.md"),
            b"tx",
        );
        write_file(
            &format!("chronicle/{DAY}/phone/.removing_091500_300/audio.flac"),
            b"gone",
        );
        // 4c. Activity staged removal beside valid non-activity tombstone.
        let photo_manifest = |seg: &str| {
            json!({
                "manifest": [
                    format!("chronicle/{DAY}/photos/{seg}/{}", solstone_core_format::content::LIBRARY_PHOTO_RESULT),
                    format!("chronicle/{DAY}/photos/{seg}/stream.json"),
                ]
            })
            .to_string()
        };
        write_file(
            &format!("chronicle/{DAY}/photos/092000_300/tombstone.json"),
            photo_manifest("092000_300").as_bytes(),
        );
        write_file(
            &format!("chronicle/{DAY}/photos/.removing_092000_300/original.jpg"),
            b"jpg",
        );
        // 4d. Occupied non-dir staged marker beside valid non-activity tombstone.
        write_file(
            &format!("chronicle/{DAY}/photos/092500_300/tombstone.json"),
            photo_manifest("092500_300").as_bytes(),
        );
        write_file(
            &format!("chronicle/{DAY}/photos/.removing_092500_300"),
            b"marker",
        );
        // 4e. Non-activity staged removal beside valid non-activity tombstone -> Excluded.
        write_file(
            &format!("chronicle/{DAY}/photos/093000_300/tombstone.json"),
            photo_manifest("093000_300").as_bytes(),
        );
        write_file(
            &format!(
                "chronicle/{DAY}/photos/.removing_093000_300/{}",
                solstone_core_format::content::LIBRARY_PHOTO_RESULT
            ),
            br#"{"status":"left_out"}"#,
        );
        // 6. Colliding key: removed in phone, live in laptop.
        write_file(
            &format!("chronicle/{DAY}/laptop/090000_300/audio.flac"),
            b"live",
        );
        // 7. Legacy ASCII-uppercase named stream.
        write_file(
            &format!("chronicle/{DAY}/Phone/094000_300/tombstone.json"),
            b"{}",
        );
        // 8. Tombstoned import.audio and import.obsidian.
        write_file(
            &format!("chronicle/{DAY}/import.audio/094500_300/tombstone.json"),
            b"{}",
        );
        write_file(
            &format!("chronicle/{DAY}/import.obsidian/095000_300/tombstone.json"),
            b"{}",
        );
        // 9. Malformed streams/<name>.json falls through to activity-producing.
        write_file("streams/broken_meta.json", b"{not-json");
        write_file(
            &format!("chronicle/{DAY}/broken_meta/095500_300/tombstone.json"),
            b"{}",
        );
        assert!(day_dir.is_dir());

        let mut gone = GoneSegments::new(root.path(), DAY);
        for segs in [
            vec!["090000_300"],
            vec!["085500_300", "090000_300"],
            vec!["091000_300"],
            vec!["090500_300"],
            vec!["091500_300"],
            vec!["092000_300"],
            vec!["092500_300"],
            vec!["094000_300"],
            vec!["094500_300"],
            vec!["095000_300"],
            vec!["095500_300"],
        ] {
            let omitted = record(json!({"id": "x", "segments": segs}));
            let empty_stream = record(json!({"id": "x", "stream": "", "segments": segs}));
            assert!(
                gone.record_names_gone_segment(&omitted),
                "expected omitted stream gone for {segs:?}"
            );
            assert!(
                gone.record_names_gone_segment(&empty_stream),
                "expected empty stream gone for {segs:?}"
            );
            assert!(record_names_gone_segment(root.path(), DAY, &omitted));
        }

        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "phone", "091500_300").unwrap(),
            NamedSegmentState::Removed
        );
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "photos", "092000_300").unwrap(),
            NamedSegmentState::Removed
        );
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "photos", "092500_300").unwrap(),
            NamedSegmentState::Removed
        );
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "photos", "093000_300").unwrap(),
            NamedSegmentState::Excluded
        );
        assert!(
            !gone
                .record_names_gone_segment(&record(json!({"id": "x", "segments": ["093000_300"]})))
        );
    }

    #[test]
    fn streamless_named_stream_negative_and_manifest_cases() {
        use solstone_core_format::content::LIBRARY_PHOTO_RESULT;
        use solstone_core_format::folder::FOLDER_ACTIVITY_FILE;

        let root = TempDir::new();
        let write_file = |rel: &str, bytes: &[u8]| {
            let p = root.path().join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, bytes).unwrap();
        };
        let write_stream_record = |name: &str, kind: &str, source: Option<&str>| {
            let mut body = json!({
                "name": name,
                "kind": kind,
                "host": null,
                "platform": null,
                "created_at": 1,
                "last_day": null,
                "last_segment": null,
                "seq": 1,
            });
            if let Some(src) = source {
                body["source"] = json!(src);
            }
            write_file(&format!("streams/{name}.json"), body.to_string().as_bytes());
        };

        // Live named streams (including import.audio / import.obsidian).
        write_file(
            &format!("chronicle/{DAY}/import.audio/080000_300/audio.flac"),
            b"a",
        );
        write_file(
            &format!("chronicle/{DAY}/import.obsidian/080500_300/note.md"),
            b"n",
        );

        // Excluded streams with tombstones.
        write_stream_record("custom_mem", "agent_memory", None);
        write_stream_record("my_cal", "observer", Some("calendar"));
        let agent_mem = format!("agent-memory-{}", "a".repeat(64));
        for (idx, stream) in [
            agent_mem.as_str(),
            "custom_mem",
            "mcp.agent",
            "import.strava",
            "import.apple_health",
            "import.oura",
            "import.garmin",
            "my_cal",
        ]
        .into_iter()
        .enumerate()
        {
            let key = format!("10{:02}00_300", idx);
            write_file(
                &format!("chronicle/{DAY}/{stream}/{key}/tombstone.json"),
                b"{}",
            );
            assert_eq!(
                classify_named_segment_state(root.path(), DAY, stream, &key).unwrap(),
                NamedSegmentState::Excluded,
                "stream {stream}"
            );
            assert!(!record_names_gone_segment(
                root.path(),
                DAY,
                &record(json!({"id": "x", "segments": [key]}))
            ));
        }

        // Valid live, tombstoned, and staged-only non-activity dirs.
        write_file(
            &format!("chronicle/{DAY}/bank/110000_300/transaction_transcript.md"),
            b"tx",
        );
        write_file(
            &format!("chronicle/{DAY}/bank/110100_300/tombstone.json"),
            json!({"manifest": [
                format!("chronicle/{DAY}/bank/110100_300/transaction_transcript.md"),
                format!("chronicle/{DAY}/bank/110100_300/stream.json"),
            ]})
            .to_string()
            .as_bytes(),
        );
        write_file(
            &format!("chronicle/{DAY}/bank/.removing_110200_300/transaction_transcript.md"),
            b"tx",
        );
        write_file(
            &format!("chronicle/{DAY}/photos/110300_300/{LIBRARY_PHOTO_RESULT}"),
            br#"{"status":"left_out"}"#,
        );
        write_file(
            &format!("chronicle/{DAY}/photos/110400_300/tombstone.json"),
            json!({"manifest": [
                format!("chronicle/{DAY}/photos/110400_300/{LIBRARY_PHOTO_RESULT}"),
                format!("chronicle/{DAY}/photos/110400_300/events.jsonl"),
            ]})
            .to_string()
            .as_bytes(),
        );
        write_file(
            &format!("chronicle/{DAY}/photos/.removing_110500_300/{LIBRARY_PHOTO_RESULT}"),
            br#"{"status":"left_out"}"#,
        );
        write_file(
            &format!("chronicle/{DAY}/folder_a/110600_300/talents/{FOLDER_ACTIVITY_FILE}"),
            b"{}",
        );
        write_file(
            &format!("chronicle/{DAY}/folder_a/110700_300/tombstone.json"),
            json!({"manifest": [
                format!("chronicle/{DAY}/folder_a/110700_300/talents/{FOLDER_ACTIVITY_FILE}"),
                format!("chronicle/{DAY}/folder_a/110700_300/stream.json"),
            ]})
            .to_string()
            .as_bytes(),
        );
        write_file(
            &format!(
                "chronicle/{DAY}/folder_a/.removing_110800_300/talents/{FOLDER_ACTIVITY_FILE}"
            ),
            b"{}",
        );
        for (stream, key) in [
            ("bank", "110000_300"),
            ("bank", "110100_300"),
            ("bank", "110200_300"),
            ("photos", "110300_300"),
            ("photos", "110400_300"),
            ("photos", "110500_300"),
            ("folder_a", "110600_300"),
            ("folder_a", "110700_300"),
            ("folder_a", "110800_300"),
        ] {
            assert_eq!(
                classify_named_segment_state(root.path(), DAY, stream, key).unwrap(),
                NamedSegmentState::Excluded,
                "{stream}/{key}"
            );
            assert!(!record_names_gone_segment(
                root.path(),
                DAY,
                &record(json!({"id": "x", "segments": [key]}))
            ));
        }

        // Live activity <seg> beside excluded non-activity .removing_<seg> stays Live.
        write_file(
            &format!("chronicle/{DAY}/bank/110900_300/audio.flac"),
            b"live",
        );
        write_file(
            &format!("chronicle/{DAY}/bank/.removing_110900_300/transaction_transcript.md"),
            b"tx",
        );
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "bank", "110900_300").unwrap(),
            NamedSegmentState::Live
        );

        // Paired manifest negative twins across all three types -> Removed / true.
        let bad_manifests: &[(&str, &str, Value)] = &[
            (
                "photos",
                "120000_300",
                json!({"manifest": [
                    format!("chronicle/{DAY}/photos/120000_300/{LIBRARY_PHOTO_RESULT}"),
                    format!("chronicle/{DAY}/photos/120000_300/original.jpg"),
                ]}),
            ),
            (
                "photos",
                "120100_300",
                json!({"manifest": [
                    format!("chronicle/{DAY}/photos/120100_300/{LIBRARY_PHOTO_RESULT}"),
                    format!("chronicle/{DAY}/photos/120100_300/photo_observation.json"),
                ]}),
            ),
            (
                "photos",
                "120200_300",
                json!({"manifest": [
                    format!("chronicle/{DAY}/photos/120200_300/{LIBRARY_PHOTO_RESULT}"),
                    format!("chronicle/{DAY}/photos/120200_300/talents/sense.json"),
                ]}),
            ),
            (
                "folder_a",
                "120300_300",
                json!({"manifest": [
                    format!("chronicle/{DAY}/folder_a/120300_300/talents/{FOLDER_ACTIVITY_FILE}"),
                    format!("chronicle/{DAY}/folder_a/120300_300/talents/sense.json"),
                ]}),
            ),
            (
                "folder_a",
                "120400_300",
                json!({"manifest": [
                    format!("chronicle/{DAY}/folder_a/120400_300/talents/{FOLDER_ACTIVITY_FILE}"),
                    format!("chronicle/{DAY}/folder_a/120400_300/talents/./sense.json"),
                ]}),
            ),
            (
                "folder_a",
                "120500_300",
                json!({"manifest": [
                    format!("chronicle/{DAY}/folder_a/120500_300/talents/{FOLDER_ACTIVITY_FILE}"),
                    format!("chronicle/{DAY}/folder_a/120500_300/report.pdf"),
                ]}),
            ),
            (
                "bank",
                "120600_300",
                json!({"manifest": [
                    format!("chronicle/{DAY}/bank/120600_300/transaction_transcript.md"),
                    format!("chronicle/{DAY}/bank/120600_300/talents"),
                ]}),
            ),
            // Mismatched prefix, "..", and "\\" across all three types.
            (
                "bank",
                "120700_300",
                json!({"manifest": [format!("chronicle/{DAY}/bank/999999_300/transaction_transcript.md")]}),
            ),
            (
                "bank",
                "120800_300",
                json!({"manifest": [format!("chronicle/{DAY}/bank/../bank/120800_300/transaction_transcript.md")]}),
            ),
            (
                "bank",
                "120900_300",
                json!({"manifest": [format!("chronicle\\{DAY}\\bank\\120900_300\\transaction_transcript.md")]}),
            ),
            (
                "photos",
                "121000_300",
                json!({"manifest": [format!("chronicle/{DAY}/other/121000_300/{LIBRARY_PHOTO_RESULT}")]}),
            ),
            (
                "photos",
                "121100_300",
                json!({"manifest": [format!("chronicle/{DAY}/photos/121100_300/../121100_300/{LIBRARY_PHOTO_RESULT}")]}),
            ),
            (
                "photos",
                "121200_300",
                json!({"manifest": [format!("chronicle/{DAY}/photos/121200_300\\{LIBRARY_PHOTO_RESULT}")]}),
            ),
            (
                "folder_a",
                "121300_300",
                json!({"manifest": [format!("chronicle/20261111/folder_a/121300_300/talents/{FOLDER_ACTIVITY_FILE}")]}),
            ),
            (
                "folder_a",
                "121400_300",
                json!({"manifest": [format!("chronicle/{DAY}/folder_a/121400_300/talents/../talents/{FOLDER_ACTIVITY_FILE}")]}),
            ),
            (
                "folder_a",
                "121500_300",
                json!({"manifest": [format!("chronicle/{DAY}/folder_a/121500_300/talents\\{FOLDER_ACTIVITY_FILE}")]}),
            ),
        ];
        for (stream, key, body) in bad_manifests {
            write_file(
                &format!("chronicle/{DAY}/{stream}/{key}/tombstone.json"),
                body.to_string().as_bytes(),
            );
            assert_eq!(
                classify_named_segment_state(root.path(), DAY, stream, key).unwrap(),
                NamedSegmentState::Removed,
                "bad manifest {stream}/{key}"
            );
            assert!(record_names_gone_segment(
                root.path(),
                DAY,
                &record(json!({"id": "x", "segments": [key]}))
            ));
        }

        // Directory-typed entry beside valid tombstone.json -> Removed.
        write_file(
            &format!("chronicle/{DAY}/bank/121600_300/tombstone.json"),
            json!({"manifest": [format!("chronicle/{DAY}/bank/121600_300/transaction_transcript.md")]})
                .to_string()
                .as_bytes(),
        );
        fs::create_dir_all(
            root.path()
                .join(format!("chronicle/{DAY}/bank/121600_300/stream.json")),
        )
        .unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "bank", "121600_300").unwrap(),
            NamedSegmentState::Removed
        );
        write_file(
            &format!("chronicle/{DAY}/folder_a/121700_300/tombstone.json"),
            json!({"manifest": [format!("chronicle/{DAY}/folder_a/121700_300/talents/{FOLDER_ACTIVITY_FILE}")]})
                .to_string()
                .as_bytes(),
        );
        fs::create_dir_all(
            root.path()
                .join(format!("chronicle/{DAY}/folder_a/121700_300/foo.lock")),
        )
        .unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "folder_a", "121700_300").unwrap(),
            NamedSegmentState::Removed
        );

        // Non-regular directory standing in for tombstone.json or marker files.
        fs::create_dir_all(
            root.path()
                .join(format!("chronicle/{DAY}/phone/130000_300/tombstone.json")),
        )
        .unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "phone", "130000_300").unwrap(),
            NamedSegmentState::Removed
        );
        fs::create_dir_all(root.path().join(format!(
            "chronicle/{DAY}/bank/130100_300/transaction_transcript.md"
        )))
        .unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "bank", "130100_300").unwrap(),
            NamedSegmentState::Live
        );
        fs::create_dir_all(root.path().join(format!(
            "chronicle/{DAY}/photos/130200_300/{LIBRARY_PHOTO_RESULT}"
        )))
        .unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "photos", "130200_300").unwrap(),
            NamedSegmentState::Live
        );
        fs::create_dir_all(root.path().join(format!(
            "chronicle/{DAY}/folder_a/130300_300/talents/{FOLDER_ACTIVITY_FILE}"
        )))
        .unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "folder_a", "130300_300").unwrap(),
            NamedSegmentState::Live
        );
        write_file(
            &format!("chronicle/{DAY}/folder_a/130400_300/talents/{FOLDER_ACTIVITY_FILE}"),
            b"{}",
        );
        fs::create_dir_all(root.path().join(format!(
            "chronicle/{DAY}/folder_a/130400_300/talents/sense.json"
        )))
        .unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "folder_a", "130400_300").unwrap(),
            NamedSegmentState::Live
        );

        // Live-only, absent-everywhere, empty segments, non-plain day, body, Strava.
        assert!(!record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({"id": "l", "segments": ["080000_300", "080500_300"]}))
        ));
        assert!(!record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({"id": "m", "segments": ["235500_300"]}))
        ));
        assert!(!record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({"id": "e", "segments": []}))
        ));
        assert!(!record_names_gone_segment(
            root.path(),
            "../20261110",
            &record(json!({"id": "d", "segments": ["130000_300"]}))
        ));
        assert!(!record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({
                "id": "b",
                "source": solstone_core_format::content::BODY_RECORD_SOURCE,
                "segments": ["130000_300"]
            }))
        ));
        assert!(!record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({
                "id": "s",
                "stream": solstone_core_format::content::strava_body::STRAVA_STREAM,
                "segments": ["130000_300"]
            }))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn streamless_named_stream_unix_symlinks() {
        use std::os::unix::fs::symlink;

        use solstone_core_format::content::LIBRARY_PHOTO_RESULT;
        use solstone_core_format::folder::FOLDER_ACTIVITY_FILE;

        let root = TempDir::new();
        let outside = TempDir::new();

        // Symlink tombstone.json pointing at valid matching-prefix manifest -> Removed,
        // then replaced in place with identical regular-file bytes -> Excluded.
        let manifest_bytes = json!({
            "manifest": [format!("chronicle/{DAY}/bank/090000_300/transaction_transcript.md")]
        })
        .to_string();
        let target_manifest = outside.path().join("tx_manifest.json");
        fs::write(&target_manifest, &manifest_bytes).unwrap();
        let seg = root.path().join(format!("chronicle/{DAY}/bank/090000_300"));
        fs::create_dir_all(&seg).unwrap();
        symlink(&target_manifest, seg.join("tombstone.json")).unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "bank", "090000_300").unwrap(),
            NamedSegmentState::Removed
        );
        assert!(record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({"id": "x", "segments": ["090000_300"]}))
        ));
        fs::remove_file(seg.join("tombstone.json")).unwrap();
        fs::write(seg.join("tombstone.json"), &manifest_bytes).unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "bank", "090000_300").unwrap(),
            NamedSegmentState::Excluded
        );
        assert!(!record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({"id": "x", "segments": ["090000_300"]}))
        ));

        // Top-level symlink stream.json beside valid tombstone -> Removed.
        let dummy = outside.path().join("stream.json");
        fs::write(&dummy, b"{}").unwrap();
        symlink(&dummy, seg.join("stream.json")).unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "bank", "090000_300").unwrap(),
            NamedSegmentState::Removed
        );

        // Symlinked live non-activity target files, paired with regular-file Excluded twins.
        let tx_src = outside.path().join("tx.md");
        fs::write(&tx_src, b"tx").unwrap();
        let tx_dir = root.path().join(format!("chronicle/{DAY}/bank/090500_300"));
        fs::create_dir_all(&tx_dir).unwrap();
        symlink(&tx_src, tx_dir.join("transaction_transcript.md")).unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "bank", "090500_300").unwrap(),
            NamedSegmentState::Live
        );
        fs::remove_file(tx_dir.join("transaction_transcript.md")).unwrap();
        fs::write(tx_dir.join("transaction_transcript.md"), b"tx").unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "bank", "090500_300").unwrap(),
            NamedSegmentState::Excluded
        );

        let photo_src = outside.path().join("photo.json");
        fs::write(&photo_src, br#"{"status":"left_out"}"#).unwrap();
        let photo_dir = root
            .path()
            .join(format!("chronicle/{DAY}/photos/091000_300"));
        fs::create_dir_all(&photo_dir).unwrap();
        symlink(&photo_src, photo_dir.join(LIBRARY_PHOTO_RESULT)).unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "photos", "091000_300").unwrap(),
            NamedSegmentState::Live
        );
        fs::remove_file(photo_dir.join(LIBRARY_PHOTO_RESULT)).unwrap();
        fs::write(
            photo_dir.join(LIBRARY_PHOTO_RESULT),
            br#"{"status":"left_out"}"#,
        )
        .unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "photos", "091000_300").unwrap(),
            NamedSegmentState::Excluded
        );

        let fa_src = outside.path().join("fa.json");
        fs::write(&fa_src, b"{}").unwrap();
        let folder_dir = root
            .path()
            .join(format!("chronicle/{DAY}/folder_a/091500_300"));
        fs::create_dir_all(folder_dir.join("talents")).unwrap();
        symlink(
            &fa_src,
            folder_dir.join("talents").join(FOLDER_ACTIVITY_FILE),
        )
        .unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "folder_a", "091500_300").unwrap(),
            NamedSegmentState::Live
        );
        fs::remove_file(folder_dir.join("talents").join(FOLDER_ACTIVITY_FILE)).unwrap();
        fs::write(folder_dir.join("talents").join(FOLDER_ACTIVITY_FILE), b"{}").unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "folder_a", "091500_300").unwrap(),
            NamedSegmentState::Excluded
        );

        let talents_src = outside.path().join("talents_dir");
        fs::create_dir_all(&talents_src).unwrap();
        fs::write(talents_src.join(FOLDER_ACTIVITY_FILE), b"{}").unwrap();
        let folder_sym = root
            .path()
            .join(format!("chronicle/{DAY}/folder_a/092000_300"));
        fs::create_dir_all(&folder_sym).unwrap();
        symlink(&talents_src, folder_sym.join("talents")).unwrap();
        assert_eq!(
            classify_named_segment_state(root.path(), DAY, "folder_a", "092000_300").unwrap(),
            NamedSegmentState::Live
        );

        // Symlinked stream dir and unmarked symlinked segment dir never enter entry.live.
        let ext_stream = outside.path().join("ext_stream");
        fs::create_dir_all(ext_stream.join("140000_300/talents")).unwrap();
        fs::write(ext_stream.join("140000_300/talents/sense.json"), b"{}").unwrap();
        symlink(
            &ext_stream,
            root.path().join(format!("chronicle/{DAY}/sym_stream")),
        )
        .unwrap();

        let ext_seg = outside.path().join("ext_seg");
        fs::create_dir_all(ext_seg.join("talents")).unwrap();
        fs::write(ext_seg.join("talents/sense.json"), b"{}").unwrap();
        fs::create_dir_all(root.path().join(format!("chronicle/{DAY}/phone"))).unwrap();
        symlink(
            &ext_seg,
            root.path()
                .join(format!("chronicle/{DAY}/phone/140500_300")),
        )
        .unwrap();

        let scanned = NamedStreamActivitySegments::for_day(root.path(), DAY);
        assert!(!scanned.keys.contains_key("140000_300"));
        assert!(!scanned.keys.contains_key("140500_300"));
        assert!(!record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({"id": "x", "segments": ["140000_300", "140500_300"]}))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn streamless_named_stream_unix_unreadable_and_non_utf8() {
        use std::io::Write;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::{MetadataExt, PermissionsExt};

        struct RestoreMode(PathBuf, u32);
        impl Drop for RestoreMode {
            fn drop(&mut self) {
                let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(self.1));
            }
        }

        let root = TempDir::new();
        let probe = root.path().join("uid_probe");
        fs::write(&probe, b"").unwrap();
        let running_as_root = fs::metadata(&probe).unwrap().uid() == 0;

        // Non-UTF-8 stream dir and entry set unreadable_stream without marking keys removed.
        let day_dir = root.path().join("chronicle").join(DAY);
        fs::create_dir_all(day_dir.join("phone/090000_300")).unwrap();
        let bad_stream = day_dir.join(OsStr::from_bytes(b"bad\xffstream"));
        if fs::create_dir_all(&bad_stream).is_ok() {
            let scanned = NamedStreamActivitySegments::for_day(root.path(), DAY);
            assert!(scanned.unreadable_stream);
            assert!(!scanned.key_removed("090000_300"));
            fs::remove_dir_all(&bad_stream).unwrap();
        }
        let bad_entry = day_dir
            .join("phone")
            .join(OsStr::from_bytes(b"bad\xffentry"));
        if fs::create_dir_all(&bad_entry).is_ok() {
            let scanned = NamedStreamActivitySegments::for_day(root.path(), DAY);
            assert!(scanned.unreadable_stream);
            assert!(!scanned.key_removed("090000_300"));
            fs::remove_dir_all(&bad_entry).unwrap();
        }

        if running_as_root {
            let _ = writeln!(
                std::io::stderr(),
                "skipping chmod 000 assertions in streamless_named_stream_unix_unreadable_and_non_utf8: running as uid 0"
            );
            return;
        }

        let locked_stream = day_dir.join("tablet");
        fs::create_dir_all(locked_stream.join("100000_300")).unwrap();
        let locked_seg = day_dir.join("phone/100500_300");
        fs::create_dir_all(&locked_seg).unwrap();
        let tomb_seg = day_dir.join("watch/101000_300");
        fs::create_dir_all(&tomb_seg).unwrap();
        fs::write(tomb_seg.join("tombstone.json"), b"{}").unwrap();

        fs::set_permissions(&locked_stream, fs::Permissions::from_mode(0o000)).unwrap();
        let _guard_stream = RestoreMode(locked_stream, 0o755);
        fs::set_permissions(&locked_seg, fs::Permissions::from_mode(0o000)).unwrap();
        let _guard_seg = RestoreMode(locked_seg, 0o755);

        let scanned = NamedStreamActivitySegments::for_day(root.path(), DAY);
        assert!(scanned.unreadable_stream);
        assert!(scanned.keys.get("100500_300").is_some_and(|e| e.unreadable));
        assert!(!record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({"id": "a", "segments": ["100000_300", "100500_300"]}))
        ));
        assert!(record_names_gone_segment(
            root.path(),
            DAY,
            &record(json!({"id": "b", "segments": ["101000_300"]}))
        ));
    }

    #[test]
    fn owner_deletion_state_with_mtime_matches_owner_deletion_state() {
        let root = TempDir::new();
        let day_dir = root.path().join("chronicle/20261201");
        fs::create_dir_all(&day_dir).unwrap();

        let live = day_dir.join("090000_300");
        fs::create_dir_all(&live).unwrap();
        let expected_mtime = fs::symlink_metadata(&live).unwrap().modified().ok();
        let live_stamp = owner_deletion_state_with_mtime(&live).unwrap();
        assert!(live_stamp.is_real_dir);
        assert_eq!(live_stamp.modified, expected_mtime);
        assert_eq!(live_stamp.state, OwnerDeletionState::Live);
        assert_eq!(live_stamp.state, owner_deletion_state(&live).unwrap());

        let tomb = day_dir.join("090500_300");
        fs::create_dir_all(&tomb).unwrap();
        fs::write(tomb.join(TOMBSTONE_NAME), b"{}").unwrap();
        let tomb_stamp = owner_deletion_state_with_mtime(&tomb).unwrap();
        assert!(tomb_stamp.is_real_dir);
        assert_eq!(tomb_stamp.state, OwnerDeletionState::Deleted);
        assert_eq!(tomb_stamp.state, owner_deletion_state(&tomb).unwrap());

        let staged = day_dir.join("091000_300");
        fs::create_dir_all(&staged).unwrap();
        fs::create_dir_all(day_dir.join(".removing_091000_300")).unwrap();
        let staged_stamp = owner_deletion_state_with_mtime(&staged).unwrap();
        assert!(staged_stamp.is_real_dir);
        assert_eq!(staged_stamp.state, OwnerDeletionState::Staged);
        assert_eq!(staged_stamp.state, owner_deletion_state(&staged).unwrap());

        let missing = day_dir.join("091500_300");
        let missing_stamp = owner_deletion_state_with_mtime(&missing).unwrap();
        assert!(!missing_stamp.is_real_dir);
        assert_eq!(missing_stamp.modified, None);
        assert_eq!(missing_stamp.state, OwnerDeletionState::Live);
        assert_eq!(missing_stamp.state, owner_deletion_state(&missing).unwrap());

        #[cfg(unix)]
        {
            let target = root.path().join("outside");
            fs::create_dir_all(&target).unwrap();
            let link = day_dir.join("092000_300");
            std::os::unix::fs::symlink(&target, &link).unwrap();
            let link_stamp = owner_deletion_state_with_mtime(&link).unwrap();
            assert!(!link_stamp.is_real_dir);
            assert_eq!(link_stamp.state, owner_deletion_state(&link).unwrap());
        }
    }

    #[test]
    fn gone_segments_fast_paths_match_reference_and_isolate_caches() {
        let root = TempDir::new();
        let day = "20261115";
        let day_dir = root.path().join("chronicle").join(day);
        fs::create_dir_all(&day_dir).unwrap();

        // 1. Clean day with only live activity named-stream segments -> 0 classify_calls, 0 default_fallback_calls
        let live_named = day_dir.join("phone/090000_300");
        fs::create_dir_all(live_named.join("talents")).unwrap();
        fs::write(live_named.join("audio.jsonl"), "{}\n").unwrap();
        let live_det = day_dir.join("phone/090500_300");
        fs::create_dir_all(&live_det).unwrap();
        fs::write(live_det.join("transaction_transcript.md"), "tx\n").unwrap();

        let mut clean_gone = GoneSegments::new(root.path(), day);
        let streamless_live = record(json!({"id": "a", "segments": ["090000_300", "090500_300"]}));
        assert_eq!(
            clean_gone.effective_activity_stream(&streamless_live),
            effective_activity_stream(root.path(), day, &streamless_live)
        );
        assert!(!clean_gone.record_names_removed_segment(&streamless_live));
        assert!(!clean_gone.record_names_gone_segment(&streamless_live));
        assert_eq!(
            clean_gone.stats.classify_calls, 0,
            "clean live named segments must not invoke classify_named_segment_state"
        );
        assert_eq!(
            clean_gone.stats.default_fallback_calls, 0,
            "non-_default streamless segments must not invoke segment_live/segment_removed"
        );

        // 1a. Explicit-stream-only GoneSegments must never initialize default_dir or named_removed.
        let mut explicit_only = GoneSegments::new(root.path(), day);
        let explicit_live =
            record(json!({"id": "el", "stream": "phone", "segments": ["090000_300"]}));
        assert!(!explicit_only.record_names_removed_segment(&explicit_live));
        assert!(!explicit_only.record_names_gone_segment(&explicit_live));
        assert!(
            explicit_only.default_dir.is_none() && explicit_only.named_removed.is_none(),
            "explicit-stream records must not initialize day or named-stream directory scans"
        );

        // 2. Cache isolation between removed_by_stream and gone_by_stream on the same instance,
        //    plus memoization on repeated (stream, key).
        let explicit_absent =
            record(json!({"id": "x", "stream": "phone", "segments": ["091000_300"]}));
        assert!(!clean_gone.record_names_removed_segment(&explicit_absent));
        assert!(clean_gone.record_names_gone_segment(&explicit_absent));
        // Second calls hit caches (no extra predicate evals).
        let evals_before = clean_gone.stats.stream_predicate_evals;
        assert!(!clean_gone.record_names_removed_segment(&explicit_absent));
        assert!(clean_gone.record_names_gone_segment(&explicit_absent));
        assert_eq!(clean_gone.stats.stream_predicate_evals, evals_before);

        // Reverse order (gone first, then removed) on another absent key.
        let explicit_absent_2 =
            record(json!({"id": "x2", "stream": "phone", "segments": ["091500_300"]}));
        assert!(clean_gone.record_names_gone_segment(&explicit_absent_2));
        assert!(!clean_gone.record_names_removed_segment(&explicit_absent_2));

        // Email stream: absent segment counts as removed AND gone.
        let email_absent =
            record(json!({"id": "em", "stream": EMAIL_SYNC_STREAM, "segments": ["092000_300"]}));
        assert!(clean_gone.record_names_removed_segment(&email_absent));
        assert!(clean_gone.record_names_gone_segment(&email_absent));

        // 3. Tombstoned/staged named segments (including non-activity excluded & mcp.agent excluded)
        //    and direct-layout suffixed / non-segment-key / case-variant entries.
        let tomb_act = day_dir.join("phone/100000_300");
        fs::create_dir_all(&tomb_act).unwrap();
        fs::write(tomb_act.join(TOMBSTONE_NAME), "{}").unwrap();

        let tomb_det = day_dir.join("phone/100500_300");
        fs::create_dir_all(&tomb_det).unwrap();
        fs::write(
            tomb_det.join(TOMBSTONE_NAME),
            json!({"manifest": [format!("chronicle/{day}/phone/100500_300/transaction_transcript.md")]})
                .to_string(),
        )
        .unwrap();

        let staged_act = day_dir.join("phone/.removing_101000_300");
        fs::create_dir_all(&staged_act).unwrap();
        fs::write(staged_act.join("audio.jsonl"), "{}\n").unwrap();

        let staged_file = day_dir.join("phone/.removing_101500_300");
        fs::write(&staged_file, "occupied").unwrap();

        let staged_det = day_dir.join("phone/.removing_102000_300");
        fs::create_dir_all(&staged_det).unwrap();
        fs::write(staged_det.join("transaction_transcript.md"), "tx\n").unwrap();

        let mcp_tomb = day_dir.join("mcp.agent/102500_300");
        fs::create_dir_all(&mcp_tomb).unwrap();
        fs::write(mcp_tomb.join(TOMBSTONE_NAME), "{}").unwrap();

        // Direct-layout _default: suffixed live, suffixed tombstoned, case-variant, and non-key dir.
        let def_suff_live = day_dir.join("110000_300_summary");
        fs::create_dir_all(&def_suff_live).unwrap();
        let def_suff_tomb = day_dir.join("110500_300_summary");
        fs::create_dir_all(&def_suff_tomb).unwrap();
        fs::write(def_suff_tomb.join(TOMBSTONE_NAME), "{}").unwrap();
        let def_upper = day_dir.join("111000_300_SUMMARY");
        fs::create_dir_all(&def_upper).unwrap();
        fs::write(def_upper.join(TOMBSTONE_NAME), "{}").unwrap();
        // Direct non-key dir name ("phone" already exists as a stream dir under day_dir!).
        let def_nonkey = day_dir.join("custom_direct");
        fs::create_dir_all(&def_nonkey).unwrap();
        fs::write(def_nonkey.join(TOMBSTONE_NAME), "{}").unwrap();

        let reference_named = NamedStreamActivitySegments::for_day(root.path(), day);
        let mut full_gone = GoneSegments::for_owned_day(root.path(), day.to_owned());

        let cases = [
            record(json!({"id": "c1", "segments": ["090000_300"]})),
            record(json!({"id": "c2", "segments": ["100000_300"]})),
            record(json!({"id": "c3", "segments": ["100500_300"]})),
            record(json!({"id": "c4", "segments": ["101000_300"]})),
            record(json!({"id": "c5", "segments": ["101500_300"]})),
            record(json!({"id": "c6", "segments": ["102000_300"]})),
            record(json!({"id": "c7", "segments": ["102500_300"]})),
            record(json!({"id": "c8", "segments": ["110000_300"]})),
            record(json!({"id": "c9", "segments": ["110000_300_summary"]})),
            record(json!({"id": "c10", "segments": ["110500_300"]})),
            record(json!({"id": "c11", "segments": ["110500_300_summary"]})),
            record(json!({"id": "c12", "segments": ["111000_300_summary"]})),
            record(json!({"id": "c13", "segments": ["111000_300_SUMMARY"]})),
            record(json!({"id": "c14", "segments": ["custom_direct"]})),
            record(json!({"id": "c15", "segments": ["café_090000_300"]})),
        ];

        for row in &cases {
            let expected_stream = effective_activity_stream(root.path(), day, row);
            assert_eq!(
                full_gone.effective_activity_stream(row),
                expected_stream,
                "stream mismatch for {row:?}"
            );
            let expected_removed = match expected_stream {
                Some(stream) => row["segments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|k| {
                        (stream == EMAIL_SYNC_STREAM
                            || segment_removed(root.path(), day, stream, k))
                            && !segment_live(root.path(), day, stream, k)
                    }),
                None => row["segments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|k| reference_named.key_removed(k)),
            };
            assert_eq!(
                full_gone.record_names_removed_segment(row),
                expected_removed,
                "removed mismatch for {row:?}"
            );
            let expected_gone = match expected_stream {
                Some(stream) => row["segments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|k| !segment_live(root.path(), day, stream, k)),
                None => row["segments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|k| reference_named.key_removed(k)),
            };
            assert_eq!(
                full_gone.record_names_gone_segment(row),
                expected_gone,
                "gone mismatch for {row:?}"
            );
        }

        // Verify expected positives explicitly so tests cannot pass vacuously.
        assert!(full_gone.record_names_removed_segment(&cases[1])); // 100000_300 tombstoned
        assert!(!full_gone.record_names_removed_segment(&cases[2])); // 100500_300 deterministic excluded
        assert!(full_gone.record_names_removed_segment(&cases[3])); // 101000_300 staged dir
        assert!(full_gone.record_names_removed_segment(&cases[4])); // 101500_300 staged file
        assert!(!full_gone.record_names_removed_segment(&cases[5])); // 102000_300 staged det excluded
        assert!(!full_gone.record_names_removed_segment(&cases[6])); // 102500_300 mcp.agent excluded
        assert!(full_gone.record_names_removed_segment(&cases[10])); // 110500_300_summary _default tombstoned
        assert!(full_gone.record_names_removed_segment(&cases[13])); // custom_direct _default tombstoned

        // 4. Absent day with non-plain keys must match standalone effective_activity_stream.
        let absent_day = "20261116";
        let mut absent_gone = GoneSegments::new(root.path(), absent_day);
        for weird_key in ["/tmp", "../other", "C:foo", "090000_300"] {
            let row = record(json!({"id": "w", "segments": [weird_key]}));
            assert_eq!(
                absent_gone.effective_activity_stream(&row),
                effective_activity_stream(root.path(), absent_day, &row),
                "absent day stream mismatch for {weird_key}"
            );
        }

        // 5. Multi-byte UTF-8 entry straddling byte 10 and case-variant `.REMOVING_` entry on disk
        //    in a named stream directory must never panic and must match reference.
        let utf8_day = "20261118";
        let utf8_stream = root.path().join("chronicle").join(utf8_day).join("phone");
        fs::create_dir_all(utf8_stream.join("123456789é_090000_300")).unwrap();
        fs::create_dir_all(utf8_stream.join("私の写真_090500_300")).unwrap();
        fs::create_dir_all(utf8_stream.join(".REMOVING_091000_300")).unwrap();
        let utf8_tomb = utf8_stream.join("091500_300");
        fs::create_dir_all(&utf8_tomb).unwrap();
        fs::write(utf8_tomb.join(TOMBSTONE_NAME), "{}").unwrap();
        let utf8_ref = NamedStreamActivitySegments::for_day(root.path(), utf8_day);
        let mut utf8_gone = GoneSegments::new(root.path(), utf8_day);
        for key in ["090000_300", "090500_300", "091000_300", "091500_300"] {
            let row = record(json!({"id": key, "segments": [key]}));
            assert_eq!(
                utf8_gone.record_names_removed_segment(&row),
                utf8_ref.key_removed(key),
                "utf8/case-variant stream mismatch for {key}"
            );
        }
        assert!(
            utf8_gone.record_names_removed_segment(&record(
                json!({"id": "t", "segments": ["091500_300"]})
            ))
        );

        // 6. Unix dangling-symlink `tombstone.json` in a clean named stream must be detected as removed,
        //    and unreadable `chronicle/<day>` (`0o000`) must preserve fail-live semantics (skip as root).
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            let sym_day = "20261119";
            let sym_seg = root
                .path()
                .join("chronicle")
                .join(sym_day)
                .join("phone/093000_300");
            fs::create_dir_all(&sym_seg).unwrap();
            symlink(
                root.path().join("does_not_exist_target"),
                sym_seg.join(TOMBSTONE_NAME),
            )
            .unwrap();
            let sym_row = record(json!({"id": "sym", "segments": ["093000_300"]}));
            let sym_ref = NamedStreamActivitySegments::for_day(root.path(), sym_day);
            let mut sym_gone = GoneSegments::new(root.path(), sym_day);
            assert!(sym_ref.key_removed("093000_300"));
            assert!(sym_gone.record_names_removed_segment(&sym_row));

            let locked_day = "20261117";
            let locked_dir = root.path().join("chronicle").join(locked_day);
            fs::create_dir_all(&locked_dir).unwrap();
            fs::set_permissions(&locked_dir, fs::Permissions::from_mode(0o000)).unwrap();
            let unreadable = fs::read_dir(&locked_dir).is_err();
            if unreadable {
                let row = record(json!({"id": "u", "segments": ["090000_300"]}));
                let mut locked_gone = GoneSegments::new(root.path(), locked_day);
                assert_eq!(
                    locked_gone.effective_activity_stream(&row),
                    effective_activity_stream(root.path(), locked_day, &row)
                );
                assert_eq!(
                    locked_gone.effective_activity_stream(&row),
                    Some(DEFAULT_STREAM)
                );
                assert!(!locked_gone.record_names_removed_segment(&row));
            }
            fs::set_permissions(&locked_dir, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
}
