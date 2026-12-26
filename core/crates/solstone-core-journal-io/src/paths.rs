// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Journal-relative and chronicle path helpers.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::errors::{PathError, PathEscapeError, SegmentIdentityError};

pub const CHRONICLE_DIR: &str = "chronicle";
/// Default stream directory below a chronicle day.
pub const DEFAULT_STREAM: &str = "_default";

/// A day key or an already-resolved day directory.
#[derive(Debug, Clone, Copy)]
pub enum PathOrDay<'a> {
    /// A `YYYYMMDD` chronicle day.
    Day(&'a str),
    /// A day directory resolved by the caller.
    Directory(&'a Path),
}

/// Layout of one discovered chronicle segment.
///
/// `Direct` is a child of the day directory. `Named` is a child of an exact
/// stream-directory basename, including a directory literally named `_default`.
/// The `_default` filter spelling selects `Direct` only. A `Named` directory
/// whose UTF-8 name is `_default` has no [`RecordIdentity`]: that spelling is
/// reserved for [`Direct`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamLocation {
    /// Segment directory sits directly under the chronicle day.
    Direct,
    /// Exact native basename of the stream directory.
    Named(OsString),
}

impl StreamLocation {
    /// True when the segment is a direct day child.
    #[must_use]
    pub fn is_direct(&self) -> bool {
        matches!(self, Self::Direct)
    }

    /// Exact stream-directory name, or `None` for the direct layout.
    #[must_use]
    pub fn directory(&self) -> Option<&OsStr> {
        match self {
            Self::Direct => None,
            Self::Named(name) => Some(name),
        }
    }

    /// Match a UTF-8 filter. `"_default"` selects [`Direct`] only.
    #[must_use]
    pub fn matches(&self, filter: &str) -> bool {
        if filter == DEFAULT_STREAM {
            self.is_direct()
        } else {
            self.directory().and_then(OsStr::to_str) == Some(filter)
        }
    }
}

/// Explicit on-disk chronicle-segment layout.
///
/// Distinguishes a day-child segment ([`Direct`](Self::Direct)) from a child of
/// a stream directory ([`Named`](Self::Named)), including a directory literally
/// named `_default`. This is lossless; [`RecordIdentity`] is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SegmentLayout {
    /// Segment directory sits directly under the chronicle day.
    Direct,
    /// Segment directory sits under a stream-directory basename.
    Named,
}

impl SegmentLayout {
    /// Static string representation of the segment layout.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Named => "named",
        }
    }
}

/// UTF-8 view of a segment for durable or wire records that already emit
/// `(stream, key)` with `_default` as the direct-layout spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordIdentity<'a> {
    /// `_default` for [`StreamLocation::Direct`], otherwise the UTF-8 stream directory.
    pub stream: &'a str,
    /// Parsed `HHMMSS_LEN` key (time metadata / existing record spelling).
    pub key: &'a str,
    /// Exact UTF-8 segment-directory basename.
    pub name: &'a str,
}

/// Lossless UTF-8 view of a discovered segment's on-disk layout.
///
/// [`Direct`](SegmentLayout::Direct) still spells [`stream`](Self::stream) as
/// [`DEFAULT_STREAM`]. A [`Named`](SegmentLayout::Named) directory whose UTF-8
/// name is `_default` is representable here; [`RecordIdentity`] refuses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentLocatorIdentity<'a> {
    /// Explicit on-disk layout. Never inferred from the stream spelling.
    pub layout: SegmentLayout,
    /// `_default` for [`SegmentLayout::Direct`], otherwise the UTF-8 stream directory.
    pub stream: &'a str,
    /// Parsed `HHMMSS_LEN` key (time metadata / existing record spelling).
    pub key: &'a str,
    /// Exact UTF-8 segment-directory basename.
    pub name: &'a str,
}

/// One discovered chronicle segment.
///
/// Fields are private so path, stream location, exact basename, and parsed key
/// stay correlated. The parsed key is time metadata, not the directory name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    stream: StreamLocation,
    name: OsString,
    key: String,
    path: PathBuf,
}

impl Segment {
    /// Resolve one exact native coordinate without enumerating its stream.
    pub fn resolve_exact(
        journal: &Path,
        day: &str,
        stream: &str,
        key: &str,
    ) -> Result<Option<Self>, crate::ExactLookupError> {
        Ok(crate::resolve_segment_locator_exact(
            journal,
            day,
            stream,
            key,
            if stream == DEFAULT_STREAM {
                crate::SegmentLayout::Direct
            } else {
                crate::SegmentLayout::Named
            },
        )?
        .map(|path| Self {
            stream: if stream == DEFAULT_STREAM {
                StreamLocation::Direct
            } else {
                StreamLocation::Named(stream.into())
            },
            name: key.into(),
            key: key.into(),
            path,
        }))
    }

    /// Stream layout of this segment.
    #[must_use]
    pub fn stream(&self) -> &StreamLocation {
        &self.stream
    }

    /// Exact native segment-directory basename.
    #[must_use]
    pub fn name(&self) -> &OsStr {
        &self.name
    }

    /// Parsed `HHMMSS_LEN` time metadata.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Discovered filesystem path. Every path decision goes through this.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Fallible UTF-8 identity for records that spell `_default` and `key`.
    ///
    /// `Direct` spells `stream` as [`DEFAULT_STREAM`]. A `Named` directory
    /// whose UTF-8 name is `_default` is [`SegmentIdentityError::AmbiguousNamedDefault`].
    /// Non-UTF-8 stream directories or basenames are [`SegmentIdentityError::NotUtf8`].
    pub fn record_identity(&self) -> Result<RecordIdentity<'_>, SegmentIdentityError> {
        let stream = match &self.stream {
            StreamLocation::Direct => DEFAULT_STREAM,
            StreamLocation::Named(name) => {
                let Some(name) = name.to_str() else {
                    return Err(SegmentIdentityError::NotUtf8 {
                        path: self.path.clone(),
                    });
                };
                if name == DEFAULT_STREAM {
                    return Err(SegmentIdentityError::AmbiguousNamedDefault {
                        path: self.path.clone(),
                    });
                }
                name
            }
        };
        let Some(name) = self.name.to_str() else {
            return Err(SegmentIdentityError::NotUtf8 {
                path: self.path.clone(),
            });
        };
        Ok(RecordIdentity {
            stream,
            key: &self.key,
            name,
        })
    }

    /// Fallible lossless UTF-8 identity with an explicit [`SegmentLayout`].
    ///
    /// `Direct` spells `stream` as [`DEFAULT_STREAM`]. A `Named` directory whose
    /// UTF-8 name is `_default` is representable. Non-UTF-8 stream directories
    /// or basenames are [`SegmentIdentityError::NotUtf8`].
    pub fn locator_identity(&self) -> Result<SegmentLocatorIdentity<'_>, SegmentIdentityError> {
        let (layout, stream) = match &self.stream {
            StreamLocation::Direct => (SegmentLayout::Direct, DEFAULT_STREAM),
            StreamLocation::Named(name) => {
                let Some(name) = name.to_str() else {
                    return Err(SegmentIdentityError::NotUtf8 {
                        path: self.path.clone(),
                    });
                };
                (SegmentLayout::Named, name)
            }
        };
        let Some(name) = self.name.to_str() else {
            return Err(SegmentIdentityError::NotUtf8 {
                path: self.path.clone(),
            });
        };
        Ok(SegmentLocatorIdentity {
            layout,
            stream,
            key: &self.key,
            name,
        })
    }
}

/// Produce a representable [`RecordIdentity`] for every selected segment.
///
/// Refuses on non-UTF-8 names and on the named-`_default` ambiguity.
pub fn utf8_identities<'a, I>(segments: I) -> Result<Vec<RecordIdentity<'a>>, SegmentIdentityError>
where
    I: IntoIterator<Item = &'a Segment>,
{
    segments.into_iter().map(Segment::record_identity).collect()
}

/// Require `(stream, key)` pairs in `identities` to be unique.
pub fn check_unique_record_keys(
    identities: &[RecordIdentity<'_>],
) -> Result<(), SegmentIdentityError> {
    let mut seen = HashMap::<(&str, &str), ()>::new();
    for identity in identities {
        if seen.insert((identity.stream, identity.key), ()).is_some() {
            return Err(SegmentIdentityError::DuplicateKey {
                stream: identity.stream.to_owned(),
                key: identity.key.to_owned(),
            });
        }
    }
    Ok(())
}

/// UTF-8 representability plus `(stream, key)` uniqueness.
pub fn check_record_identities<'a, I>(
    segments: I,
) -> Result<Vec<RecordIdentity<'a>>, SegmentIdentityError>
where
    I: IntoIterator<Item = &'a Segment>,
{
    let identities = utf8_identities(segments)?;
    check_unique_record_keys(&identities)?;
    Ok(identities)
}

/// Kind of one entry returned by [`list_dir_entries`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirEntryKind {
    /// A regular file.
    File,
    /// A directory.
    Directory,
    /// Any other filesystem entry, including a symlink.
    Other,
}

/// One deterministic entry from a journal directory listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    /// Entry basename.
    pub name: std::ffi::OsString,
    /// Full path to the entry.
    pub path: PathBuf,
    /// Entry kind without following symlinks.
    pub kind: DirEntryKind,
}

/// Re-export the existing core journal-root resolver.
pub use solstone_core_journal::resolve_journal_path as resolve_configured_journal;

/// How to handle a nonempty path made entirely of whitespace after normalization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlankPath {
    Allow,
    Reject,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelativePathProblem {
    Empty,
    Absolute,
    Backslash,
    Component,
    Unreadable,
}

impl RelativePathProblem {
    pub fn of(rel: &str) -> Option<Self> {
        Self::of_normalized(&normalize_rel(rel), BlankPath::Reject)
    }

    fn of_normalized(normalized: &str, blank: BlankPath) -> Option<Self> {
        if normalized.is_empty() || (blank == BlankPath::Reject && normalized.trim().is_empty()) {
            return Some(RelativePathProblem::Empty);
        }
        if normalized.starts_with('/') || Path::new(normalized).has_root() {
            return Some(RelativePathProblem::Absolute);
        }
        if normalized.contains('\\') {
            return Some(RelativePathProblem::Backslash);
        }
        if normalized.split('/').any(|part| {
            part.is_empty()
                || matches!(part, "." | "..")
                || !matches!(
                    Path::new(part).components().collect::<Vec<_>>().as_slice(),
                    [Component::Normal(_)]
                )
        }) {
            return Some(RelativePathProblem::Component);
        }
        let first = normalized.split('/').next().unwrap_or("");
        if solstone_core_journal::is_trash_root_name(std::ffi::OsStr::new(first)) {
            return Some(RelativePathProblem::Unreadable);
        }
        None
    }

    fn message(self) -> &'static str {
        match self {
            Self::Empty => "journal path must not be empty",
            Self::Absolute => "journal path must be relative",
            Self::Backslash => "journal path must use forward slashes",
            Self::Component => "journal path contains invalid component",
            Self::Unreadable => "journal path is not readable",
        }
    }
}

/// Resolve a Python-compatible journal-relative path against `journal`.
pub fn resolve_journal_path(journal: &Path, rel: &str) -> Result<PathBuf, PathError> {
    resolve_relative_path(journal, rel, BlankPath::Reject)
        .map_err(|problem| invalid(rel, problem.message()))
}

/// Resolve a journal-relative name without inspecting the filesystem.
pub fn resolve_relative_path(
    journal: &Path,
    rel: &str,
    blank: BlankPath,
) -> Result<PathBuf, RelativePathProblem> {
    let normalized = normalize_rel(rel);
    if let Some(problem) = RelativePathProblem::of_normalized(&normalized, blank) {
        return Err(problem);
    }
    let first = normalized.split('/').next().unwrap_or("");
    let mut resolved = if is_day_key(first) {
        journal.join(CHRONICLE_DIR)
    } else {
        journal.to_path_buf()
    };
    for part in normalized.split('/') {
        resolved.push(part);
    }
    Ok(resolved)
}

/// Drop trailing slashes, repeated separators, and `.` the way pathlib parts do.
fn normalize_rel(rel: &str) -> String {
    if rel.contains('\\') || rel.starts_with('/') || Path::new(rel).has_root() {
        return rel.to_owned();
    }
    let parts: Vec<&str> = rel
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    if parts.is_empty() {
        return rel.to_owned();
    }
    parts.join("/")
}

/// Return whether `path` exists, including a dangling symlink.
pub fn path_lexists(path: &Path) -> Result<bool, PathError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(source) => Err(path_io(path, source)),
    }
}

/// Create a directory and any missing parents without changing existing contents.
pub fn ensure_directory(path: &Path) -> Result<(), PathError> {
    fs::create_dir_all(path).map_err(|source| path_io(path, source))
}

/// Create a single directory component beneath an already-bound parent.
///
/// `EEXIST` succeeds when the name is already a real directory. A symlink or
/// other kind at that name is an error. This never opens a parent via `AT_FDCWD`.
#[cfg(unix)]
pub(crate) fn create_directory_bound(
    parent: &impl std::os::fd::AsFd,
    name: &OsStr,
    mode: u32,
) -> Result<(), PathError> {
    use nix::errno::Errno;
    use nix::fcntl::AtFlags;
    use nix::sys::stat::{Mode, SFlag, fstatat, mkdirat};

    let path = Path::new(name);
    if mode > 0o777 {
        return Err(path_io(
            path,
            io::Error::new(
                io::ErrorKind::InvalidInput,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.describe.pipeline.publish.mode.exceeds.o",
                    [],
                ),
            ),
        ));
    }
    match mkdirat(
        parent,
        name,
        Mode::from_bits_truncate(mode as nix::libc::mode_t),
    ) {
        Ok(()) => Ok(()),
        Err(Errno::EEXIST) => {
            let status = fstatat(parent, name, AtFlags::AT_SYMLINK_NOFOLLOW)
                .map_err(|source| path_io(path, io::Error::from_raw_os_error(source as i32)))?;
            if SFlag::from_bits_truncate(status.st_mode) & SFlag::S_IFMT == SFlag::S_IFDIR {
                Ok(())
            } else {
                Err(path_io(
                    path,
                    io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        solstone_core_cli_copy::MessageDetail::message(
                            "journal.cli.describe.pipeline.flat.bound",
                            [],
                        ),
                    ),
                ))
            }
        }
        Err(source) => Err(path_io(path, io::Error::from_raw_os_error(source as i32))),
    }
}

/// Create a directory tree and set the final directory's Unix permission mode.
///
/// Existing contents are preserved. On Unix, the final directory is always
/// normalized to `mode`; on other targets, creation remains available and the
/// mode argument is intentionally ignored.
pub fn create_directory_with_mode(path: &Path, mode: u32) -> Result<(), PathError> {
    fs::create_dir_all(path).map_err(|source| path_io(path, source))?;
    let metadata = fs::symlink_metadata(path).map_err(|source| path_io(path, source))?;
    if !metadata.file_type().is_dir() {
        return Err(path_io(
            path,
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "private directory path must not be a symlink",
            ),
        ));
    }
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
        .map_err(|source| path_io(path, source))?;
    #[cfg(not(unix))]
    let _ = mode;
    Ok(())
}

/// List direct directory entries by name without creating anything.
///
/// A missing path or a path that is not a directory produces no entries. This
/// mirrors readers that treat absent durable-store subdirectories as empty.
pub fn list_dir_entries(dir: &Path) -> Result<Vec<DirEntry>, PathError> {
    Ok(list_dir_entries_bounded(dir, usize::MAX)?
        .expect("a directory cannot contain more than usize::MAX entries"))
}

/// List direct directory entries without retaining more than `maximum`.
///
/// `Ok(None)` means the directory contains more entries than the caller's
/// bound. Missing and non-directory paths remain `Ok(Some(Vec::new()))`.
pub fn list_dir_entries_bounded(
    dir: &Path,
    maximum: usize,
) -> Result<Option<Vec<DirEntry>>, PathError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(Some(Vec::new()));
        }
        Err(source) => return Err(path_io(dir, source)),
    };

    let mut listed = Vec::new();
    for entry in entries {
        if listed.len() >= maximum {
            return Ok(None);
        }
        let entry = entry.map_err(|source| path_io(dir, source))?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|source| path_io(&path, source))?;
        listed.push(DirEntry {
            name: entry.file_name(),
            path,
            kind: if kind.is_file() {
                DirEntryKind::File
            } else if kind.is_dir() {
                DirEntryKind::Directory
            } else {
                DirEntryKind::Other
            },
        });
    }
    listed.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(Some(listed))
}

/// Resolve `rel` below `root`, rejecting a symlink-aware escape.
pub fn contained_path(root: &Path, rel: &str) -> Result<PathBuf, PathError> {
    let lexical = resolve_journal_path(root, rel)?;
    let root = realpath_non_strict(root)?;
    let candidate = realpath_non_strict(&lexical)?;
    if candidate.starts_with(&root) {
        Ok(candidate)
    } else {
        Err(PathError::Escape(PathEscapeError {
            path: candidate,
            rel: rel.to_owned(),
        }))
    }
}

/// Result of inspecting a direct `<child_dir>/<file_name>` beneath an already
/// canonical, contained parent directory without re-canonicalizing the parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContainedChildFile {
    /// Non-symlink, non-reparse regular file at this canonical path.
    Present(PathBuf),
    /// File does not exist (`NotFound`) inside a non-symlink, non-reparse directory.
    Absent,
    /// Symlink, Windows reparse point, non-regular entry, or I/O error: fall back
    /// to [`contained_path`].
    Fallback,
}

pub(crate) fn is_plain_contained_dir_meta(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        meta.file_type().is_dir() && (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) == 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_dir()
    }
}

fn is_plain_contained_file_meta(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        meta.file_type().is_file() && (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) == 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_file()
    }
}

/// Inspect `<contained_parent>/<child_dir>/<file_name>` using no-follow metadata
/// when `contained_parent` is already canonical and contained under the journal root.
pub fn inspect_contained_child_file(
    contained_parent: &Path,
    child_dir: &str,
    file_name: &str,
) -> ContainedChildFile {
    if child_dir.is_empty()
        || child_dir == "."
        || child_dir == ".."
        || child_dir.contains(['/', '\\', '\0'])
        || file_name.is_empty()
        || file_name == "."
        || file_name == ".."
        || file_name.contains(['/', '\\', '\0'])
    {
        return ContainedChildFile::Fallback;
    }
    #[cfg(windows)]
    if child_dir.contains(':') || file_name.contains(':') {
        return ContainedChildFile::Fallback;
    }
    let folder = contained_parent.join(child_dir);
    let Ok(folder_meta) = fs::symlink_metadata(&folder) else {
        return ContainedChildFile::Fallback;
    };
    if !is_plain_contained_dir_meta(&folder_meta) {
        return ContainedChildFile::Fallback;
    }
    let candidate = folder.join(file_name);
    match fs::symlink_metadata(&candidate) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => ContainedChildFile::Absent,
        Ok(meta) if is_plain_contained_file_meta(&meta) => ContainedChildFile::Present(candidate),
        _ => ContainedChildFile::Fallback,
    }
}

/// Return the requested day directory, creating it by default.
pub fn day_path(journal: &Path, day: &str, create: bool) -> Result<PathBuf, PathError> {
    if !is_day_key(day) {
        return Err(invalid(day, "day must be YYYYMMDD"));
    }
    let path = journal.join(CHRONICLE_DIR).join(day);
    if create {
        fs::create_dir_all(&path).map_err(|source| path_io(&path, source))?;
    }
    Ok(path)
}

/// Whether an error says a name isn't there, or isn't a folder, rather than
/// that it couldn't be looked at.
#[must_use]
pub fn is_not_there(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// What `path` lists, or nothing when it isn't there or isn't a folder. A
/// folder that can't be opened is an error: `Path::is_dir` would say no.
fn list_if_there(path: &Path) -> io::Result<Option<fs::ReadDir>> {
    match fs::read_dir(path) {
        Ok(entries) => Ok(Some(entries)),
        Err(error) if is_not_there(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Whether a listed entry is a folder, following a link as `Path::is_dir`
/// does. A link that can't be followed is an error unless its target is gone.
fn entry_is_dir(entry: &fs::DirEntry) -> io::Result<bool> {
    let looked = entry.file_type().and_then(|kind| {
        if kind.is_symlink() {
            fs::metadata(entry.path()).map(|target| target.is_dir())
        } else {
            Ok(kind.is_dir())
        }
    });
    match looked {
        Err(error) if is_not_there(&error) => Ok(false),
        looked => looked,
    }
}

/// Map every direct `YYYYMMDD` chronicle directory to its path.
///
/// A day that can't be looked at is listed, so reading that day fails and the
/// others don't. Only a `chronicle` that isn't there has no days: one that
/// isn't a folder is an error.
pub fn day_dirs(journal: &Path) -> Result<HashMap<String, PathBuf>, PathError> {
    let chronicle = journal.join(CHRONICLE_DIR);
    let mut days = HashMap::new();
    let entries = match fs::read_dir(&chronicle) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(days),
        Err(source) => return Err(path_io(&chronicle, source)),
    };
    for entry in entries {
        let entry = entry.map_err(|source| path_io(&chronicle, source))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if is_day_key(name) && entry_is_dir(&entry).unwrap_or(true) {
            days.insert(name.to_owned(), entry.path());
        }
    }
    Ok(days)
}

/// Chronicle-relative origin of a segment directory: `day/segment` for the
/// direct layout, `day/stream/segment` for a named stream. A path that does not
/// pass through `chronicle/` falls back to its basename.
#[must_use]
pub fn segment_origin(segment_dir: &Path) -> String {
    let mut after_chronicle = false;
    let mut parts = Vec::new();
    for component in segment_dir.components() {
        let part = component.as_os_str().to_string_lossy();
        if after_chronicle {
            parts.push(part.into_owned());
        } else if part == "chronicle" {
            after_chronicle = true;
        }
    }
    if after_chronicle {
        parts.join("/")
    } else {
        segment_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_owned()
    }
}

/// Return the segment directory for `segment`, optionally creating it.
pub fn segment_path(
    journal: &Path,
    day: &str,
    segment: &str,
    stream: &str,
    create: bool,
) -> Result<PathBuf, PathError> {
    let day_dir = day_path(journal, day, create)?;
    let path = day_dir.join(stream).join(segment);
    if create {
        let contained = contained_path(&day_dir, &format!("{stream}/{segment}"))?;
        fs::create_dir_all(&contained).map_err(|source| path_io(&contained, source))?;
        return Ok(contained);
    }
    Ok(path)
}

/// One day's segments, and what couldn't be read while listing them.
#[derive(Debug, Default)]
pub struct DaySegments {
    /// In Python-compatible name order.
    pub segments: Vec<Segment>,
    /// The day, stream or entry each error is about. A day with any of these
    /// may hold more than `segments` says.
    pub unread: Vec<(PathBuf, io::Error)>,
}

/// List a day's segments with everything that couldn't be read. Named streams
/// are filtered before entering their directories; direct segments remain
/// included.
pub fn read_day_segments(
    journal: &Path,
    day: PathOrDay<'_>,
    include: impl Fn(&OsStr) -> bool,
) -> Result<DaySegments, PathError> {
    let day_dir = match day {
        PathOrDay::Day(day) => day_path(journal, day, false)?,
        PathOrDay::Directory(path) => path.to_path_buf(),
    };
    let mut found = DaySegments::default();
    for entry in found.list(&day_dir) {
        let name = entry.file_name();
        if segment_key_os(&name).is_some() {
            found.push(entry, StreamLocation::Direct);
        } else if name != OsStr::new("health") && include(&name) && found.is_dir(&entry) {
            for segment in found.list(&entry.path()) {
                found.push(segment, StreamLocation::Named(name.clone()));
            }
        }
    }
    found
        .segments
        .sort_by(|left, right| left.key.cmp(&right.key));
    Ok(found)
}

impl DaySegments {
    fn list(&mut self, dir: &Path) -> Vec<fs::DirEntry> {
        let entries = match list_if_there(dir) {
            Ok(entries) => entries,
            Err(error) => {
                self.unread.push((dir.to_path_buf(), error));
                None
            }
        };
        let mut listed = Vec::new();
        for entry in entries.into_iter().flatten() {
            match entry {
                Ok(entry) => listed.push(entry),
                Err(error) => {
                    self.unread.push((dir.to_path_buf(), error));
                    break;
                }
            }
        }
        listed
    }

    fn is_dir(&mut self, entry: &fs::DirEntry) -> bool {
        entry_is_dir(entry).unwrap_or_else(|error| {
            self.unread.push((entry.path(), error));
            false
        })
    }

    /// Keep `entry` if it is a segment directory.
    fn push(&mut self, entry: fs::DirEntry, stream: StreamLocation) {
        let name = entry.file_name();
        let Some(key) = segment_key_os(&name).map(str::to_owned) else {
            return;
        };
        if self.is_dir(&entry) {
            self.segments.push(Segment {
                stream,
                name,
                key,
                path: entry.path(),
            });
        }
    }

    /// The segments, or the first thing that couldn't be read.
    fn whole(self) -> Result<Vec<Segment>, PathError> {
        match self.unread.into_iter().next() {
            None => Ok(self.segments),
            Some((path, source)) => Err(path_io(&path, source)),
        }
    }
}

/// A day's segments in Python-compatible name order. A folder that can't be
/// read is an error, never an empty answer.
pub fn iter_segments(journal: &Path, day: PathOrDay<'_>) -> Result<Vec<Segment>, PathError> {
    iter_segments_with_stream_filter(journal, day, |_| true)
}

/// Filter named streams before entering their directories. Direct segments
/// remain included; indexed callers can resolve selected named entries exactly.
pub fn iter_segments_with_stream_filter(
    journal: &Path,
    day: PathOrDay<'_>,
    include: impl Fn(&OsStr) -> bool,
) -> Result<Vec<Segment>, PathError> {
    read_day_segments(journal, day, include)?.whole()
}

/// Whether any segment of a day satisfies `holds`, asked in no set order and
/// no further than the first that does. `include` says which stream folders to
/// look in; segments that sit directly in the day are always asked. A folder
/// that can't be read before then is an error, never an empty answer.
pub fn any_day_segment(
    journal: &Path,
    day: &str,
    include: impl Fn(&OsStr) -> bool,
    holds: impl Fn(&Path) -> bool,
) -> Result<bool, PathError> {
    // Whether a folder holds such a segment, and the entries in it that
    // aren't segments at all.
    let ask = |dir: &Path| -> Result<(bool, Vec<fs::DirEntry>), PathError> {
        let failed = |source| path_io(dir, source);
        let mut others = Vec::new();
        for entry in list_if_there(dir).map_err(failed)?.into_iter().flatten() {
            let entry = entry.map_err(failed)?;
            if segment_key_os(&entry.file_name()).is_none() {
                others.push(entry);
            } else if entry_is_dir(&entry).map_err(failed)? && holds(&entry.path()) {
                return Ok((true, others));
            }
        }
        Ok((false, others))
    };
    let (found, others) = ask(&day_path(journal, day, false)?)?;
    if found {
        return Ok(true);
    }
    for entry in others {
        let name = entry.file_name();
        if name != OsStr::new("health")
            && include(&name)
            && entry_is_dir(&entry).map_err(|source| path_io(&entry.path(), source))?
            && ask(&entry.path())?.0
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Segment directories of one stream on one day, in name order.
///
/// Reads the day directory for the default stream, or the one named stream
/// directory under it, and never a sibling stream's directory. A caller that
/// needs one device's segments pays for that device, not for the whole day.
pub fn iter_stream_segments(
    journal: &Path,
    day: &str,
    stream: &str,
) -> Result<Vec<Segment>, PathError> {
    let day_dir = day_path(journal, day, false)?;
    if stream == DEFAULT_STREAM {
        return iter_segments_with_stream_filter(journal, PathOrDay::Directory(&day_dir), |_| {
            false
        });
    }
    let mut components = Path::new(stream).components();
    if !matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(_)), None)
    ) {
        return Err(PathError::Escape(PathEscapeError {
            path: day_dir.join(stream),
            rel: stream.to_owned(),
        }));
    }
    let mut found = DaySegments::default();
    for entry in found.list(&day_dir.join(stream)) {
        found.push(entry, StreamLocation::Named(OsString::from(stream)));
    }
    found
        .segments
        .sort_by(|left, right| left.key.cmp(&right.key));
    found.whole()
}

/// Whether two paths name one existing directory, however they are spelled: a
/// trailing slash, `.` segments, a symlink, or a letter case the filesystem
/// ignores. `false` when either is absent.
pub fn same_directory(left: &Path, right: &Path) -> Result<bool, PathError> {
    if !path_lexists(left)? || !path_lexists(right)? {
        return Ok(false);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let left_meta = fs::metadata(left).map_err(|source| path_io(left, source))?;
        let right_meta = fs::metadata(right).map_err(|source| path_io(right, source))?;
        Ok(left_meta.is_dir()
            && right_meta.is_dir()
            && left_meta.dev() == right_meta.dev()
            && left_meta.ino() == right_meta.ino())
    }
    #[cfg(not(unix))]
    {
        let left_real = fs::canonicalize(left).map_err(|source| path_io(left, source))?;
        let right_real = fs::canonicalize(right).map_err(|source| path_io(right, source))?;
        Ok(left_real.is_dir()
            && left_real.to_string_lossy().to_lowercase()
                == right_real.to_string_lossy().to_lowercase())
    }
}

/// Resolve a path through its longest existing prefix without creating it.
///
/// Existing components are canonicalized, including symlinks. Nonexistent
/// trailing components are retained lexically, so callers can safely compare
/// prospective paths against resolved roots.
pub fn realpath_non_strict(path: &Path) -> Result<PathBuf, PathError> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|source| path_io(path, source))?
            .join(path)
    };
    let mut suffix = Vec::new();
    let mut existing = absolute.as_path();
    while !path_lexists(existing)? {
        let Some(name) = existing.file_name() else {
            break;
        };
        suffix.push(name.to_os_string());
        let Some(parent) = existing.parent() else {
            break;
        };
        existing = parent;
    }
    let mut resolved = fs::canonicalize(existing).map_err(|source| path_io(existing, source))?;
    for component in suffix.iter().rev() {
        resolved.push(component);
    }
    Ok(normalize_lexical(resolved))
}

fn normalize_lexical(path: PathBuf) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            _ => normalized.push(component.as_os_str()),
        }
    }
    normalized
}

/// True when `value` is a canonical chronicle day: exactly eight ASCII digits.
pub fn is_day_key(value: &str) -> bool {
    value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// Extract the canonical `HHMMSS_<digits>` segment key from a directory name, if present.
pub fn segment_key_os(name: &OsStr) -> Option<&str> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        segment_key_from_bytes(name.as_bytes())
    }
    #[cfg(not(unix))]
    {
        segment_key_from_bytes(name.to_str()?.as_bytes())
    }
}

/// True when the whole of `name` is a segment key. A folder may carry more than
/// its key (`093000_300_summary`), and [`segment_key_os`] is the rule for folders.
/// This one is for a key that arrives as a key: in a record, a link or a request.
pub fn is_segment_key(name: &str) -> bool {
    segment_key_os(OsStr::new(name)) == Some(name)
}

fn segment_key_from_bytes(bytes: &[u8]) -> Option<&str> {
    let mut index = 0;
    while index + 8 <= bytes.len() {
        let word_before = index == 0 || !is_word_byte(bytes[index - 1]);
        if !word_before || !bytes[index].is_ascii_digit() {
            index += 1;
            continue;
        }
        if !bytes[index..index + 6]
            .iter()
            .all(|byte| byte.is_ascii_digit())
            || bytes[index + 6] != b'_'
        {
            index += 1;
            continue;
        }
        let mut end = index + 7;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        if end > index + 7
            && (end == bytes.len() || bytes[end] == b'_' || !is_word_byte(bytes[end]))
        {
            return std::str::from_utf8(&bytes[index..end]).ok();
        }
        index += 1;
    }
    None
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn invalid(rel: &str, message: &'static str) -> PathError {
    PathError::InvalidRelativePath {
        rel: rel.to_owned(),
        message,
    }
}

fn path_io(path: &Path, source: io::Error) -> PathError {
    PathError::Io {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};

    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn segment_origin_is_chronicle_relative_for_both_layouts() {
        assert_eq!(
            segment_origin(Path::new("/j/chronicle/20260401/080000_300")),
            "20260401/080000_300"
        );
        assert_eq!(
            segment_origin(Path::new("/j/chronicle/20260401/audio/080000_300")),
            "20260401/audio/080000_300"
        );
        assert_eq!(segment_origin(Path::new("/tmp/080000_300")), "080000_300");
    }

    fn invalid_kind(journal: &Path, rel: &str) -> &'static str {
        match resolve_journal_path(journal, rel) {
            Err(PathError::InvalidRelativePath { message, .. }) => message,
            other => panic!("{rel:?}: {other:?}"),
        }
    }

    #[test]
    fn normalises_trailing_slashes_dots_and_repeated_separators() {
        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        assert_eq!(
            resolve_journal_path(&journal, "chronicle/").unwrap(),
            journal.join("chronicle")
        );
        assert_eq!(
            resolve_journal_path(&journal, "./facets/x").unwrap(),
            journal.join("facets/x")
        );
        assert_eq!(
            resolve_journal_path(&journal, "facets//x").unwrap(),
            journal.join("facets/x")
        );
        assert_eq!(
            resolve_journal_path(&journal, "20240101/").unwrap(),
            journal.join("chronicle/20240101")
        );
        assert_eq!(
            contained_path(&journal, "chronicle/").unwrap(),
            journal.join("chronicle")
        );
    }

    #[test]
    fn is_day_key_is_eight_ascii_digits() {
        assert!(is_day_key("20260823"));
        assert!(!is_day_key("2026823"));
        assert!(!is_day_key("2026082a"));
        assert!(!is_day_key("2026-08-23"));
    }

    #[test]
    fn create_directory_bound_creates_or_accepts_an_existing_directory() {
        use nix::fcntl::{AT_FDCWD, OFlag, openat};
        use nix::sys::stat::Mode;

        let temporary = TempDir::new();
        let parent_fd = openat(
            AT_FDCWD,
            temporary.path(),
            OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC | OFlag::O_NOFOLLOW,
            Mode::empty(),
        )
        .unwrap();
        create_directory_bound(&parent_fd, std::ffi::OsStr::new("nested"), 0o700).unwrap();
        assert!(temporary.path().join("nested").is_dir());
        create_directory_bound(&parent_fd, std::ffi::OsStr::new("nested"), 0o700).unwrap();
        fs::write(temporary.path().join("file"), b"x").unwrap();
        assert!(create_directory_bound(&parent_fd, std::ffi::OsStr::new("file"), 0o700).is_err());
    }

    #[test]
    fn still_rejects_empty_dot_parent_absolute_and_backslash() {
        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        assert!(matches!(
            resolve_journal_path(&journal, ""),
            Err(PathError::InvalidRelativePath { .. })
        ));
        assert_eq!(invalid_kind(&journal, ""), invalid_kind(&journal, "   "));
        assert_eq!(invalid_kind(&journal, "."), invalid_kind(&journal, ".."));
        assert_eq!(invalid_kind(&journal, "./"), invalid_kind(&journal, ".."));
        assert_eq!(invalid_kind(&journal, "//"), invalid_kind(&journal, "/abs"));
        assert!(matches!(
            resolve_journal_path(&journal, "a\\b"),
            Err(PathError::InvalidRelativePath { .. })
        ));
        match resolve_journal_path(&journal, "chronicle/../x") {
            Err(PathError::InvalidRelativePath { rel, .. }) => {
                assert_eq!(rel, "chronicle/../x");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn contained_path_rejects_a_symlink_escape() {
        let temporary = TempDir::new();
        let root = temporary.path().join("journal");
        let outside = temporary.path().join("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        symlink(&outside, root.join("escape")).unwrap();

        assert!(matches!(
            contained_path(&root, "escape/file"),
            Err(PathError::Escape(_))
        ));
        assert_eq!(
            contained_path(&root, "safe/file").unwrap(),
            root.join("safe/file")
        );
    }

    #[test]
    fn list_dir_entries_is_sorted_and_missing_is_empty() {
        let temporary = TempDir::new();
        let directory = temporary.path().join("entries");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("z.json"), b"z").unwrap();
        fs::create_dir(directory.join("a")).unwrap();

        assert_eq!(
            list_dir_entries(&temporary.path().join("missing")).unwrap(),
            []
        );
        assert_eq!(
            list_dir_entries(&directory).unwrap(),
            vec![
                DirEntry {
                    name: "a".into(),
                    path: directory.join("a"),
                    kind: DirEntryKind::Directory,
                },
                DirEntry {
                    name: "z.json".into(),
                    path: directory.join("z.json"),
                    kind: DirEntryKind::File,
                },
            ]
        );
        assert_eq!(list_dir_entries_bounded(&directory, 1).unwrap(), None);
        assert_eq!(
            list_dir_entries_bounded(&directory, 2).unwrap(),
            Some(list_dir_entries(&directory).unwrap())
        );
    }

    #[test]
    fn create_directory_with_mode_normalizes_final_directory_privacy() {
        let temporary = TempDir::new();
        let directory = temporary.path().join("private").join("imports");

        create_directory_with_mode(&directory, 0o700).unwrap();
        assert_eq!(
            fs::metadata(&directory).unwrap().permissions().mode() & 0o777,
            0o700
        );

        fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
        create_directory_with_mode(&directory, 0o700).unwrap();
        assert_eq!(
            fs::metadata(&directory).unwrap().permissions().mode() & 0o777,
            0o700
        );

        let outside = temporary.path().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::set_permissions(&outside, fs::Permissions::from_mode(0o755)).unwrap();
        let linked = temporary.path().join("linked");
        symlink(&outside, &linked).unwrap();
        assert!(create_directory_with_mode(&linked, 0o700).is_err());
        assert_eq!(
            fs::metadata(&outside).unwrap().permissions().mode() & 0o777,
            0o755
        );
    }

    #[test]
    fn a_folder_may_carry_more_than_its_key_and_a_key_may_not() {
        for (name, key) in [
            ("093000_300", Some("093000_300")),
            ("093000_300_summary", Some("093000_300")),
            ("093000_300-copy", Some("093000_300")),
            // Not a time of day. Only a reader that needs the clock refuses it.
            ("999999_1", Some("999999_1")),
            ("copy_093000_300", None),
            ("093000_300x", None),
            ("093000_", None),
            ("health", None),
            ("", None),
        ] {
            assert_eq!(segment_key_os(OsStr::new(name)), key, "{name}");
            assert_eq!(is_segment_key(name), key == Some(name), "{name}");
        }
    }

    #[test]
    fn day_and_segment_helpers_match_chronicle_layout() {
        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        let day = day_path(&journal, "20260102", true).unwrap();
        assert!(day.is_dir());
        assert!(matches!(
            day_path(&journal, "2026-01-02", false),
            Err(PathError::InvalidRelativePath { .. })
        ));
        let segment = segment_path(&journal, "20260102", "123456_300", "other", true).unwrap();
        assert!(segment_path(&journal, "20260102", "123456_300", "../escaped", true).is_err());
        fs::create_dir_all(day.join("080000_300")).unwrap();
        fs::create_dir_all(day.join("health/654321_300")).unwrap();
        fs::create_dir_all(day.join("other/093000_300_summary")).unwrap();
        fs::create_dir_all(day.join("other/not-a-segment")).unwrap();

        let days = day_dirs(&journal).unwrap();
        assert_eq!(days.get("20260102"), Some(&day));
        assert_eq!(
            iter_segments(&journal, PathOrDay::Day("20260102")).unwrap(),
            vec![
                Segment {
                    stream: StreamLocation::Direct,
                    name: "080000_300".into(),
                    key: "080000_300".to_owned(),
                    path: day.join("080000_300")
                },
                Segment {
                    stream: StreamLocation::Named("other".into()),
                    name: "093000_300_summary".into(),
                    key: "093000_300".to_owned(),
                    path: day.join("other/093000_300_summary")
                },
                Segment {
                    stream: StreamLocation::Named("other".into()),
                    name: "123456_300".into(),
                    key: "123456_300".to_owned(),
                    path: segment
                },
            ]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn enumerates_distinct_non_utf8_stream_directories() {
        use std::os::unix::ffi::OsStrExt;

        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        let day = journal.join("chronicle/20260101");
        fs::create_dir_all(day.join(OsStr::from_bytes(b"s\xff")).join("080000_300")).unwrap();
        fs::create_dir_all(day.join(OsStr::from_bytes(b"s\xfe")).join("090000_300")).unwrap();

        let segments = iter_segments(&journal, PathOrDay::Day("20260101")).unwrap();
        assert_eq!(segments.len(), 2);
        assert_ne!(
            segments[0].stream().directory(),
            segments[1].stream().directory()
        );
        assert!(segments.iter().all(|segment| !segment.stream().is_direct()));
        assert!(
            segments
                .iter()
                .all(|segment| segment.record_identity().is_err())
        );
        assert!(
            utf8_identities(&segments).is_err(),
            "{:?}",
            utf8_identities(&segments)
        );
        for segment in &segments {
            assert_eq!(
                segment.path(),
                day.join(segment.stream().directory().unwrap())
                    .join(segment.name())
            );
        }
    }

    #[test]
    fn a_day_is_asked_no_further_than_its_first_answer() {
        let journal = TempDir::new();
        let day = journal.path().join("chronicle/20260101");
        for dir in [
            "phone/080000_300",
            "phone/090000_300",
            "laptop/100000_300",
            "health/110000_300",
        ] {
            fs::create_dir_all(day.join(dir)).unwrap();
        }
        fs::write(day.join("phone/120000_300"), "not a folder").unwrap();
        let ask = |include: &dyn Fn(&OsStr) -> bool, holds: bool| {
            let asked = std::cell::RefCell::new(Vec::new());
            let found = any_day_segment(journal.path(), "20260101", include, |segment| {
                asked
                    .borrow_mut()
                    .push(segment.strip_prefix(&day).unwrap().to_owned());
                holds
            })
            .unwrap();
            let mut asked = asked.into_inner();
            asked.sort();
            (found, asked)
        };
        let paths = |paths: &[&str]| paths.iter().map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(
            ask(&|_| true, false),
            (
                false,
                paths(&["laptop/100000_300", "phone/080000_300", "phone/090000_300"])
            )
        );
        assert_eq!(ask(&|_| true, true).1.len(), 1);
        assert_eq!(
            ask(&|stream| stream == "laptop", true),
            (true, paths(&["laptop/100000_300"]))
        );
        // A segment right in the day is asked whatever streams are wanted.
        fs::create_dir_all(day.join("130000_300")).unwrap();
        assert_eq!(ask(&|_| false, true), (true, paths(&["130000_300"])));
        assert!(!any_day_segment(journal.path(), "20260102", |_| true, |_| true).unwrap());
    }

    #[test]
    fn stream_segments_equal_the_filtered_day_listing() {
        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        let day = journal.join("chronicle/20260101");
        fs::create_dir_all(day.join("080000_300")).unwrap();
        fs::create_dir_all(day.join("_default/090000_300")).unwrap();
        fs::create_dir_all(day.join("laptop/100000_300")).unwrap();
        fs::create_dir_all(day.join("laptop/093000_300")).unwrap();
        fs::create_dir_all(day.join("laptop/not-a-segment")).unwrap();
        fs::write(day.join("laptop/110000_300"), b"a file, not a segment").unwrap();
        fs::create_dir_all(day.join("phone/120000_300")).unwrap();

        let all = iter_segments(&journal, PathOrDay::Day("20260101")).unwrap();
        for stream in [DEFAULT_STREAM, "_default", "laptop", "phone", "absent"] {
            let expected = all
                .iter()
                .filter(|segment| segment.stream().matches(stream))
                .map(|segment| segment.path().to_path_buf())
                .collect::<Vec<_>>();
            let listed = iter_stream_segments(&journal, "20260101", stream)
                .unwrap()
                .into_iter()
                .map(|segment| segment.path().to_path_buf())
                .collect::<Vec<_>>();
            assert_eq!(listed, expected, "{stream}");
        }
        assert!(
            iter_stream_segments(&journal, "20260102", "laptop")
                .unwrap()
                .is_empty(),
            "a missing day lists nothing"
        );
        for escape in ["..", "laptop/..", "../20260101", "/etc", ""] {
            assert!(
                iter_stream_segments(&journal, "20260101", escape).is_err(),
                "{escape:?} is refused"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cant_be_read_is_an_error_and_never_nothing() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        let day = journal.join("chronicle/20260101");
        fs::create_dir_all(day.join("080000_300")).unwrap();
        fs::create_dir_all(day.join("laptop/100000_300")).unwrap();
        fs::create_dir_all(day.join("phone/120000_300")).unwrap();
        fs::create_dir_all(day.join("health")).unwrap();
        fs::write(day.join("a-file"), b"").unwrap();
        symlink(day.join("no-such"), day.join("a-broken-link")).unwrap();
        symlink(day.join("no-such"), day.join("090000_300")).unwrap();
        let keys = |segments: Vec<Segment>| {
            (segments.iter())
                .map(|segment| segment.key().to_owned())
                .collect::<Vec<_>>()
        };
        let all = |_: &OsStr| true;
        let read = || read_day_segments(&journal, PathOrDay::Day("20260101"), all).unwrap();
        assert!(read().unread.is_empty());
        assert_eq!(
            keys(iter_segments(&journal, PathOrDay::Day("20260101")).unwrap()),
            ["080000_300", "100000_300", "120000_300"]
        );

        // Links into a folder that can't be opened: a stream, a segment, a day.
        let shut = temporary.path().join("shut");
        fs::create_dir_all(shut.join("inside")).unwrap();
        symlink(shut.join("inside"), day.join("watch")).unwrap();
        symlink(shut.join("inside"), day.join("phone/130000_300")).unwrap();
        symlink(shut.join("inside"), journal.join("chronicle/20260102")).unwrap();
        // `health` holds no segments, so nothing about it can stop a day.
        fs::set_permissions(day.join("health"), fs::Permissions::from_mode(0o000)).unwrap();
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
        assert!(
            fs::metadata(shut.join("inside")).is_err(),
            "run without root"
        );

        let found = read();
        let mut unread: Vec<_> = found.unread.iter().map(|(path, _)| path.clone()).collect();
        unread.sort();
        assert_eq!(unread, [day.join("phone/130000_300"), day.join("watch")]);
        assert_eq!(
            keys(found.segments),
            ["080000_300", "100000_300", "120000_300"]
        );
        assert!(iter_segments(&journal, PathOrDay::Day("20260101")).is_err());
        let laptop = |name: &OsStr| name == "laptop";
        assert_eq!(
            keys(
                iter_segments_with_stream_filter(&journal, PathOrDay::Day("20260101"), laptop)
                    .unwrap()
            ),
            ["080000_300", "100000_300"]
        );
        assert!(iter_stream_segments(&journal, "20260101", "phone").is_err());
        assert_eq!(
            iter_stream_segments(&journal, "20260101", "laptop")
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            iter_stream_segments(&journal, "20260101", DEFAULT_STREAM)
                .unwrap()
                .len(),
            1
        );

        // The day that can't be looked at is listed, and only it fails. So is a
        // linked one, unless it leads nowhere.
        let aside = |name: &str| journal.join("chronicle").join(name);
        std::os::unix::fs::symlink(&day, aside("20260103")).unwrap();
        std::os::unix::fs::symlink("nowhere", aside("20260104")).unwrap();
        fs::write(aside("20260105"), "a file").unwrap();
        fs::create_dir(aside("20260106 copy")).unwrap();
        let mut days: Vec<_> = day_dirs(&journal).unwrap().into_keys().collect();
        days.sort();
        assert_eq!(days, ["20260101", "20260102", "20260103"]);
        assert!(iter_segments(&journal, PathOrDay::Day("20260102")).is_err());

        let chronicle = journal.join("chronicle");
        fs::set_permissions(day.join("health"), fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&chronicle, fs::Permissions::from_mode(0o000)).unwrap();
        let locked = (
            day_dirs(&journal).is_err(),
            iter_segments(&journal, PathOrDay::Day("20260101")).is_err(),
            !read().unread.is_empty(),
        );
        fs::set_permissions(&chronicle, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(locked, (true, true, true));
        assert!(day_dirs(temporary.path()).unwrap().is_empty());
        fs::write(temporary.path().join("chronicle"), "not a folder").unwrap();
        assert!(day_dirs(temporary.path()).is_err());
    }

    #[test]
    fn named_default_directory_is_distinct_from_direct_layout() {
        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        let day = journal.join("chronicle/20260101");
        fs::create_dir_all(day.join("080000_300")).unwrap();
        fs::create_dir_all(day.join("_default/090000_300")).unwrap();

        let segments = iter_segments(&journal, PathOrDay::Day("20260101")).unwrap();
        assert_eq!(segments.len(), 2);
        let direct = segments
            .iter()
            .find(|segment| segment.name() == OsStr::new("080000_300"))
            .unwrap();
        let named = segments
            .iter()
            .find(|segment| segment.name() == OsStr::new("090000_300"))
            .unwrap();
        assert!(direct.stream().is_direct());
        assert_eq!(named.stream().directory(), Some(OsStr::new(DEFAULT_STREAM)));
        assert!(direct.stream().matches(DEFAULT_STREAM));
        assert!(!named.stream().matches(DEFAULT_STREAM));
        assert_ne!(direct.path(), named.path());
        let identity = direct.record_identity().unwrap();
        assert_eq!(identity.stream, DEFAULT_STREAM);
        assert_eq!(identity.key, "080000_300");
        assert_eq!(
            named.record_identity(),
            Err(SegmentIdentityError::AmbiguousNamedDefault {
                path: named.path().to_path_buf(),
            })
        );
        assert!(
            utf8_identities(&segments).is_err(),
            "{:?}",
            utf8_identities(&segments)
        );

        let lone = journal.join("chronicle/20260102");
        fs::create_dir_all(lone.join("_default/090000_300")).unwrap();
        let lone_segments = iter_segments(&journal, PathOrDay::Day("20260102")).unwrap();
        assert_eq!(lone_segments.len(), 1);
        assert_eq!(
            lone_segments[0].record_identity(),
            Err(SegmentIdentityError::AmbiguousNamedDefault {
                path: lone_segments[0].path().to_path_buf(),
            })
        );
        assert!(utf8_identities(&lone_segments).is_err());
    }

    #[test]
    fn locator_identity_is_lossless_and_leaves_record_identity_unchanged() {
        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        let day = journal.join("chronicle/20260101");
        fs::create_dir_all(day.join("080000_300")).unwrap();
        fs::create_dir_all(day.join("_default/090000_300")).unwrap();
        fs::create_dir_all(day.join("main/093000_300_summary")).unwrap();

        let segments = iter_segments(&journal, PathOrDay::Day("20260101")).unwrap();
        assert_eq!(segments.len(), 3);
        let direct = segments
            .iter()
            .find(|segment| segment.stream().is_direct())
            .unwrap();
        let named_default = segments
            .iter()
            .find(|segment| segment.stream().directory() == Some(OsStr::new(DEFAULT_STREAM)))
            .unwrap();
        let named_main = segments
            .iter()
            .find(|segment| segment.stream().directory() == Some(OsStr::new("main")))
            .unwrap();

        let direct_id = direct.locator_identity().unwrap();
        assert_eq!(direct_id.layout, SegmentLayout::Direct);
        assert_eq!(direct_id.stream, DEFAULT_STREAM);
        assert_eq!(direct_id.key, "080000_300");
        assert_eq!(direct_id.name, "080000_300");

        let named_default_id = named_default.locator_identity().unwrap();
        assert_eq!(named_default_id.layout, SegmentLayout::Named);
        assert_eq!(named_default_id.stream, DEFAULT_STREAM);
        assert_eq!(named_default_id.key, "090000_300");
        assert_eq!(named_default_id.name, "090000_300");

        let named_main_id = named_main.locator_identity().unwrap();
        assert_eq!(named_main_id.layout, SegmentLayout::Named);
        assert_eq!(named_main_id.stream, "main");
        assert_eq!(named_main_id.key, "093000_300");
        assert_eq!(named_main_id.name, "093000_300_summary");

        let record = direct.record_identity().unwrap();
        assert_eq!(record.stream, DEFAULT_STREAM);
        assert_eq!(record.key, "080000_300");
        assert_eq!(record.name, "080000_300");
        assert_eq!(
            named_default.record_identity(),
            Err(SegmentIdentityError::AmbiguousNamedDefault {
                path: named_default.path().to_path_buf(),
            })
        );
        let main_record = named_main.record_identity().unwrap();
        assert_eq!(main_record.stream, "main");
        assert_eq!(main_record.key, "093000_300");
        assert_eq!(main_record.name, "093000_300_summary");
    }

    #[test]
    fn segment_layout_serde_round_trips_lowercase_and_refuses_unknown_or_case_varied() {
        assert_eq!(
            serde_json::to_string(&SegmentLayout::Direct).unwrap(),
            "\"direct\""
        );
        assert_eq!(
            serde_json::to_string(&SegmentLayout::Named).unwrap(),
            "\"named\""
        );
        assert_eq!(
            serde_json::from_str::<SegmentLayout>("\"direct\"").unwrap(),
            SegmentLayout::Direct
        );
        assert_eq!(
            serde_json::from_str::<SegmentLayout>("\"named\"").unwrap(),
            SegmentLayout::Named
        );
        for invalid in ["\"foo\"", "\"Direct\"", "\"DIRECT\"", "\"Named\""] {
            assert!(
                serde_json::from_str::<SegmentLayout>(invalid).is_err(),
                "{invalid}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_named_default_shaped_bytes_are_not_utf8() {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};

        let path = PathBuf::from("chronicle/20260101").join(OsStr::from_bytes(b"_default\xff"));
        let segment = Segment {
            stream: StreamLocation::Named(OsString::from_vec(b"_default\xff".to_vec())),
            name: "090000_300".into(),
            key: "090000_300".to_owned(),
            path: path.clone(),
        };
        assert_eq!(
            segment.record_identity(),
            Err(SegmentIdentityError::NotUtf8 { path })
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn locator_identity_refuses_non_utf8_stream_or_basename() {
        use std::os::unix::ffi::OsStrExt;

        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        let day = journal.join("chronicle/20260101");
        fs::create_dir_all(day.join(OsStr::from_bytes(b"s\xff")).join("080000_300")).unwrap();
        fs::create_dir_all(day.join(OsStr::from_bytes(b"090000_300\xff"))).unwrap();

        let segments = iter_segments(&journal, PathOrDay::Day("20260101")).unwrap();
        assert_eq!(segments.len(), 2);
        let named = segments
            .iter()
            .find(|segment| !segment.stream().is_direct())
            .unwrap();
        let direct = segments
            .iter()
            .find(|segment| segment.stream().is_direct())
            .unwrap();
        assert_eq!(
            named.locator_identity(),
            Err(SegmentIdentityError::NotUtf8 {
                path: named.path().to_path_buf(),
            })
        );
        assert_eq!(
            direct.locator_identity(),
            Err(SegmentIdentityError::NotUtf8 {
                path: direct.path().to_path_buf(),
            })
        );
    }

    #[test]
    fn same_key_siblings_keep_distinct_basenames() {
        let temporary = TempDir::new();
        let journal = temporary.path().join("journal");
        let stream = journal.join("chronicle/20260101/other");
        fs::create_dir_all(stream.join("093000_300_a")).unwrap();
        fs::create_dir_all(stream.join("093000_300_b")).unwrap();

        let segments = iter_segments(&journal, PathOrDay::Day("20260101")).unwrap();
        assert_eq!(segments.len(), 2);
        assert!(segments.iter().all(|segment| segment.key() == "093000_300"));
        let names: Vec<_> = segments
            .iter()
            .map(|segment| segment.name().to_os_string())
            .collect();
        assert!(names.contains(&OsString::from("093000_300_a")));
        assert!(names.contains(&OsString::from("093000_300_b")));
        let identities = utf8_identities(&segments).unwrap();
        let identity_names: Vec<_> = identities.iter().map(|identity| identity.name).collect();
        assert!(identity_names.contains(&"093000_300_a"));
        assert!(identity_names.contains(&"093000_300_b"));
        assert!(check_unique_record_keys(&identities).is_err());
    }
}

#[cfg(test)]
mod native_relative_tests {
    use super::*;

    #[test]
    fn logical_paths_become_native_paths_without_replacing_the_root() {
        let root = Path::new(if cfg!(windows) {
            r"C:\journal"
        } else {
            "/journal"
        });
        let expected = root
            .join("chronicle")
            .join("20260101")
            .join("photos")
            .join("image.jpg");
        let resolved = resolve_journal_path(root, "20260101/photos/image.jpg").unwrap();
        assert_eq!(resolved.as_os_str(), expected.as_os_str());
        for rel in [
            "/escape",
            "//escape",
            "chronicle/../escape",
            r"chronicle\escape",
        ] {
            assert!(resolve_journal_path(root, rel).is_err(), "{rel}");
        }
        #[cfg(windows)]
        for rel in ["D:escape", "chronicle/D:escape", "D:/escape"] {
            assert!(resolve_journal_path(root, rel).is_err(), "{rel}");
        }
    }
}

#[cfg(test)]
mod trash_resolution_tests {
    use super::resolve_journal_path;
    use std::path::Path;

    #[test]
    fn a_path_into_the_trash_resolves_to_nothing() {
        let journal = Path::new("/journal");
        for rel in [
            ".trash",
            ".trash/x/files/chronicle",
            "./.trash/x",
            ".trash/",
            ".TRASH/x",
            ".Trash/x",
            ".trash./x",
            ".trash /x",
        ] {
            assert!(resolve_journal_path(journal, rel).is_err(), "{rel}");
        }
        assert!(resolve_journal_path(journal, "chronicle/.trash").is_ok());
        assert!(resolve_journal_path(journal, "config/journal.json").is_ok());
    }

    #[test]
    fn inspect_contained_child_file_covers_present_absent_and_fallback_branches() {
        use super::{ContainedChildFile, inspect_contained_child_file};
        use crate::test_support::TempDir;
        use std::fs;

        let temp = TempDir::new();
        let parent = temp.path().join("entities");
        fs::create_dir_all(parent.join("alice")).unwrap();
        let alice_file = parent.join("alice/entity.json");
        fs::write(&alice_file, b"{}").unwrap();
        assert_eq!(
            inspect_contained_child_file(&parent, "alice", "entity.json"),
            ContainedChildFile::Present(alice_file)
        );

        fs::create_dir_all(parent.join("empty")).unwrap();
        assert_eq!(
            inspect_contained_child_file(&parent, "empty", "entity.json"),
            ContainedChildFile::Absent
        );

        // Directory standing in for file_name must fall back.
        fs::create_dir_all(parent.join("dirfile/entity.json")).unwrap();
        assert_eq!(
            inspect_contained_child_file(&parent, "dirfile", "entity.json"),
            ContainedChildFile::Fallback
        );

        // Invalid traversal/separator names must fall back.
        for (dir, file) in [
            ("", "entity.json"),
            (".", "entity.json"),
            ("..", "entity.json"),
            ("a/b", "entity.json"),
            (r"a\b", "entity.json"),
            ("alice", ""),
            ("alice", ".."),
            ("alice", "a/b"),
            ("alice", r"a\b"),
        ] {
            assert_eq!(
                inspect_contained_child_file(&parent, dir, file),
                ContainedChildFile::Fallback,
                "({dir:?}, {file:?})"
            );
        }

        #[cfg(unix)]
        {
            let outside_dir = temp.path().join("outside_dir");
            fs::create_dir_all(&outside_dir).unwrap();
            let outside_file = outside_dir.join("entity.json");
            fs::write(&outside_file, b"{}").unwrap();

            // Symlinked child_dir must fall back.
            std::os::unix::fs::symlink(&outside_dir, parent.join("link_dir")).unwrap();
            assert_eq!(
                inspect_contained_child_file(&parent, "link_dir", "entity.json"),
                ContainedChildFile::Fallback
            );

            // Symlinked file_name must fall back.
            fs::create_dir_all(parent.join("link_file")).unwrap();
            std::os::unix::fs::symlink(&outside_file, parent.join("link_file/entity.json"))
                .unwrap();
            assert_eq!(
                inspect_contained_child_file(&parent, "link_file", "entity.json"),
                ContainedChildFile::Fallback
            );
        }
    }
}
