// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Descriptor-bound, non-mutating access to one flat journal directory.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use nix::errno::Errno;
use nix::fcntl::{AtFlags, OFlag, openat};
use nix::sys::stat::{FileStat, Mode, SFlag, fstat, fstatat};

use crate::errors::{FlatDirectoryError, PathError};
use crate::journal_root::{JournalEntryKind, JournalRoot, JournalRootError, ObjectIdentity};
use crate::name_admission::{NameAdmissionReason, check_portable_component};
use crate::observation::{
    FileObservation, FlatDirectoryEntry, NativeMtime, UnmatchedEntryPolicy, same_entry_metadata,
};
use crate::paths::create_directory_bound;

const DIRECTORY_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_DIRECTORY)
    .union(OFlag::O_CLOEXEC)
    .union(OFlag::O_NOFOLLOW);
const FILE_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_NONBLOCK)
    .union(OFlag::O_CLOEXEC)
    .union(OFlag::O_NOFOLLOW);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FlatDirectoryTestPrimitive {
    BeforeDescendantOpen,
    BeforeEntrySelection,
    BeforeEntryStat,
    BeforeObservedFileOpen,
    AfterObservedFileStat,
}

#[cfg(test)]
struct FlatDirectoryTestHook {
    primitive: FlatDirectoryTestPrimitive,
    entry_name: Option<OsString>,
    callback: Box<dyn FnOnce()>,
}

#[cfg(test)]
thread_local! {
    static FLAT_DIRECTORY_TEST_HOOK: std::cell::RefCell<Option<FlatDirectoryTestHook>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(test)]
struct FlatDirectoryHookReset;

#[cfg(test)]
impl Drop for FlatDirectoryHookReset {
    fn drop(&mut self) {
        FLAT_DIRECTORY_TEST_HOOK.with(|hook| {
            let _ = hook.borrow_mut().take();
        });
    }
}

#[cfg(test)]
pub(crate) fn run_with_flat_directory_hook<T>(
    primitive: FlatDirectoryTestPrimitive,
    callback: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> (T, bool) {
    run_with_flat_directory_hook_filtered(primitive, None, callback, op)
}

#[cfg(test)]
pub(crate) fn run_with_flat_directory_entry_hook<T>(
    primitive: FlatDirectoryTestPrimitive,
    entry_name: impl AsRef<OsStr>,
    callback: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> (T, bool) {
    run_with_flat_directory_hook_filtered(
        primitive,
        Some(entry_name.as_ref().to_os_string()),
        callback,
        op,
    )
}

#[cfg(test)]
fn run_with_flat_directory_hook_filtered<T>(
    primitive: FlatDirectoryTestPrimitive,
    entry_name: Option<OsString>,
    callback: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> (T, bool) {
    FLAT_DIRECTORY_TEST_HOOK.with(|hook| {
        assert!(
            hook.borrow().is_none(),
            "flat-directory test hook is already active"
        );
        *hook.borrow_mut() = Some(FlatDirectoryTestHook {
            primitive,
            entry_name,
            callback: Box::new(callback),
        });
    });
    let _reset = FlatDirectoryHookReset;
    let result = op();
    let callback = FLAT_DIRECTORY_TEST_HOOK.with(|hook| hook.borrow_mut().take());
    (result, callback.is_none())
}

#[cfg(test)]
fn flat_directory_test_hook(primitive: FlatDirectoryTestPrimitive, entry_name: Option<&OsStr>) {
    let callback = FLAT_DIRECTORY_TEST_HOOK.with(|hook| {
        let mut hook = hook.borrow_mut();
        if hook.as_ref().is_some_and(|candidate| {
            candidate.primitive == primitive
                && candidate
                    .entry_name
                    .as_deref()
                    .is_none_or(|target| entry_name == Some(target))
        }) {
            hook.take().map(|hook| hook.callback)
        } else {
            None
        }
    });
    if let Some(callback) = callback {
        callback();
    }
}

#[cfg(not(test))]
fn flat_directory_test_hook(_primitive: FlatDirectoryTestPrimitive, _entry_name: Option<&OsStr>) {}

/// An acquired directory descriptor for direct-entry operations only.
pub struct FlatDirectory {
    directory: OwnedFd,
    identity: ObjectIdentity,
    diagnostic_path: PathBuf,
}

impl FlatDirectory {
    /// Retain the root itself for direct-entry operations without a synthetic child.
    pub fn from_root(root: &JournalRoot) -> Result<Self, FlatDirectoryError> {
        root.revalidate().map_err(|error| {
            map_root_revalidation_error(error, root.canonical_path().to_path_buf())
        })?;
        let directory = nix::unistd::dup(root).map_err(|error| {
            errno_error(
                "duplicate flat root",
                root.canonical_path().to_path_buf(),
                error,
            )
        })?;
        Ok(Self {
            directory,
            identity: root.identity(),
            diagnostic_path: root.canonical_path().to_path_buf(),
        })
    }

    /// Open only the regular file observed in this directory, without buffering its bytes.
    /// The caller must invoke `verify_regular_file` after its bounded read.
    pub fn open_regular_file(
        &self,
        expected: &FlatDirectoryEntry,
    ) -> Result<File, FlatDirectoryError> {
        validate_normal_name(&expected.name)?;
        self.revalidate()?;
        flat_directory_test_hook(FlatDirectoryTestPrimitive::BeforeObservedFileOpen, None);
        let path = self.diagnostic_entry(&expected.name);
        let fd = openat(self, expected.name.as_os_str(), FILE_FLAGS, Mode::empty())
            .map_err(|error| errno_error("open streaming observed file", path.clone(), error))?;
        let file = File::from(fd);
        self.verify_regular_file(&file, expected)?;
        Ok(file)
    }

    /// Check the opened object and its direct name against the same metadata observation.
    pub fn verify_regular_file(
        &self,
        file: &File,
        expected: &FlatDirectoryEntry,
    ) -> Result<(), FlatDirectoryError> {
        validate_normal_name(&expected.name)?;
        self.revalidate()?;
        let path = self.diagnostic_entry(&expected.name);
        let stat = fstat(file)
            .map_err(|error| errno_error("stat streaming observed file", path.clone(), error))?;
        let current = entry_from_stat(expected.name.clone(), &stat, &path)?;
        if expected.kind != JournalEntryKind::RegularFile
            || !same_entry_metadata(expected, &current)
            || stat_entry(self, &expected.name)?.as_ref() != Some(expected)
        {
            return Err(FlatDirectoryError::IdentityChanged { path });
        }
        Ok(())
    }

    /// Exclusively create one regular file relative to this retained directory.
    pub fn create_file(&self, name: &OsStr, mode: u32) -> Result<File, FlatDirectoryError> {
        validate_normal_name(name)?;
        self.revalidate()?;
        let flags =
            OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;
        openat(
            self,
            name,
            flags,
            Mode::from_bits_truncate((mode & 0o777) as _),
        )
        .map(File::from)
        .map_err(|error| errno_error("create flat file", self.diagnostic_entry(name), error))
    }

    /// Exclusively create one direct directory; an occupied name is refused.
    pub fn create_child(&self, name: &OsStr, mode: u32) -> Result<Self, FlatDirectoryError> {
        validate_normal_name(name)?;
        self.revalidate()?;
        nix::sys::stat::mkdirat(self, name, Mode::from_bits_truncate((mode & 0o777) as _))
            .map_err(|error| {
                errno_error("create flat child", self.diagnostic_entry(name), error)
            })?;
        let path = self.diagnostic_entry(name);
        let (directory, identity) = open_verified_child_directory(self, name, &path)?
            .ok_or_else(|| FlatDirectoryError::EnumerationChanged { path: path.clone() })?;
        Ok(Self {
            directory,
            identity,
            diagnostic_path: path,
        })
    }

    /// Descend from `root` through a nonempty portable relative directory path.
    ///
    /// Every component is checked and opened relative to an already verified
    /// descriptor. [`JournalRoot::canonical_path`] contributes only diagnostic
    /// metadata to errors; it is never reopened or used as authority.
    pub fn open(root: &JournalRoot, relative: &Path) -> Result<Self, FlatDirectoryError> {
        let components = portable_relative_components(relative)?;
        root.revalidate().map_err(|error| {
            map_root_revalidation_error(error, root.canonical_path().to_path_buf())
        })?;

        let mut diagnostic_path = root.canonical_path().to_path_buf();
        let mut opened: Option<(OwnedFd, ObjectIdentity)> = None;

        for component in components {
            diagnostic_path.push(component);
            let parent: &dyn AsFd = match &opened {
                Some((directory, _)) => directory,
                None => root,
            };
            let next = open_verified_child_directory(parent, component, &diagnostic_path)?
                .ok_or_else(|| {
                    errno_error(
                        "stat flat-directory descendant",
                        diagnostic_path.clone(),
                        Errno::ENOENT,
                    )
                })?;
            opened = Some(next);
        }

        let (directory, identity) = opened.expect("nonempty components open one descriptor");
        Ok(Self {
            identity,
            directory,
            diagnostic_path,
        })
    }

    /// Open native normal components, preserving names that are not portable to Windows.
    /// Each component remains relative and no-follow; empty paths retain the root.
    pub fn open_normal_relative(
        root: &JournalRoot,
        relative: &Path,
    ) -> Result<Self, FlatDirectoryError> {
        if relative.as_os_str().is_empty() {
            return Self::from_root(root);
        }
        let mut current = Self::from_root(root)?;
        for raw in relative.as_os_str().as_bytes().split(|byte| *byte == b'/') {
            let name = OsStr::from_bytes(raw);
            validate_normal_name(name)?;
            let diagnostic_path = current.diagnostic_entry(name);
            let (directory, identity) =
                open_verified_child_directory(&current, name, &diagnostic_path)?.ok_or_else(
                    || FlatDirectoryError::EnumerationChanged {
                        path: diagnostic_path.clone(),
                    },
                )?;
            current = Self {
                directory,
                identity,
                diagnostic_path,
            };
        }
        Ok(current)
    }

    /// Descend from this retained directory without reopening its diagnostic path.
    pub fn descend_normal(&self, relative: &Path) -> Result<Self, FlatDirectoryError> {
        if !relative.as_os_str().is_empty() {
            for raw in relative.as_os_str().as_bytes().split(|byte| *byte == b'/') {
                validate_normal_name(OsStr::from_bytes(raw))?;
            }
        }
        self.descend_listed(relative)
    }

    // Paths built only from native directory entries or validated components.
    fn descend_listed(&self, relative: &Path) -> Result<Self, FlatDirectoryError> {
        self.revalidate()?;
        let mut current = Self {
            directory: nix::unistd::dup(self).map_err(|error| {
                errno_error("retain flat directory", self.diagnostic_path.clone(), error)
            })?,
            identity: self.identity,
            diagnostic_path: self.diagnostic_path.clone(),
        };
        if relative.as_os_str().is_empty() {
            return Ok(current);
        }
        for raw in relative.as_os_str().as_bytes().split(|byte| *byte == b'/') {
            let name = OsStr::from_bytes(raw);
            let diagnostic_path = current.diagnostic_entry(name);
            let (directory, identity) =
                open_verified_child_directory(&current, name, &diagnostic_path)?.ok_or_else(
                    || FlatDirectoryError::EnumerationChanged {
                        path: diagnostic_path.clone(),
                    },
                )?;
            current = Self {
                directory,
                identity,
                diagnostic_path,
            };
        }
        Ok(current)
    }

    /// Observe a direct entry without following it or reopening this directory.
    pub fn observe(&self, name: &OsStr) -> Result<Option<FlatDirectoryEntry>, FlatDirectoryError> {
        validate_normal_name(name)?;
        self.revalidate()?;
        stat_entry(self, name)
    }

    /// Remove a direct entry only while its kind and object identity still match.
    /// Callers own exclusion against writers to this private namespace.
    pub fn remove_observed_entry(
        &self,
        entry: &FlatDirectoryEntry,
    ) -> Result<(), FlatDirectoryError> {
        validate_normal_name(&entry.name)?;
        self.remove_listed(entry)
    }

    fn remove_listed(&self, entry: &FlatDirectoryEntry) -> Result<(), FlatDirectoryError> {
        use nix::unistd::{UnlinkatFlags, unlinkat};
        self.revalidate()?;
        let Some(current) = stat_entry(self, &entry.name)? else {
            return Ok(());
        };
        if current.kind != entry.kind
            || current.device != entry.device
            || current.inode != entry.inode
        {
            return Err(FlatDirectoryError::IdentityChanged {
                path: self.diagnostic_entry(&entry.name),
            });
        }
        let flags = if current.kind == JournalEntryKind::Directory {
            UnlinkatFlags::RemoveDir
        } else {
            UnlinkatFlags::NoRemoveDir
        };
        unlinkat(self, entry.name.as_os_str(), flags).map_err(|error| {
            errno_error(
                "remove owned flat entry",
                self.diagnostic_entry(&entry.name),
                error,
            )
        })
    }

    /// Remove an exclusively owned tree through retained directory descriptors.
    /// A replacement of the direct tree name is preserved. Descents do not
    /// follow links; depth does not retain one descriptor per ancestor.
    pub fn remove_tree_if_identity(
        &self,
        name: &OsStr,
        identity: ObjectIdentity,
    ) -> Result<(), FlatDirectoryError> {
        let Some(entry) = self.observe(name)? else {
            return Ok(());
        };
        self.remove_listed_tree(entry, identity)
    }

    pub(crate) fn remove_relative_tree(
        root: &Path,
        relative: &Path,
    ) -> Result<(), FlatDirectoryError> {
        let directory = match nix::fcntl::open(root, DIRECTORY_FLAGS, Mode::empty()) {
            Ok(fd) => fd,
            Err(Errno::ENOENT) => return Ok(()),
            Err(error) => return Err(errno_error("open removal root", root.to_owned(), error)),
        };
        let stat = fstat(&directory)
            .map_err(|error| errno_error("stat removal root", root.to_owned(), error))?;
        let identity = identity_from_stat(&stat, root)?;
        let mut parent = Self {
            directory,
            identity,
            diagnostic_path: root.to_owned(),
        };
        let mut names = relative.components().peekable();
        while let Some(std::path::Component::Normal(name)) = names.next() {
            if names.peek().is_none() {
                let Some(entry) = stat_entry(&parent, name)? else {
                    return Ok(());
                };
                let identity = ObjectIdentity::from_device_inode(entry.device, entry.inode);
                return parent.remove_listed_tree(entry, identity);
            }
            let diagnostic_path = parent.diagnostic_entry(name);
            let Some((directory, identity)) =
                open_verified_child_directory(&parent, name, &diagnostic_path)?
            else {
                return Ok(());
            };
            parent = Self {
                directory,
                identity,
                diagnostic_path,
            };
        }
        Err(FlatDirectoryError::InvalidRelativePath {
            path: relative.to_owned(),
            reason: "cannot remove the journal root",
        })
    }

    fn remove_listed_tree(
        &self,
        entry: FlatDirectoryEntry,
        identity: ObjectIdentity,
    ) -> Result<(), FlatDirectoryError> {
        let name = &entry.name;
        let tree = self.descend_listed(Path::new(name))?;
        if tree.identity() != identity || !tree.matches_entry(&entry) {
            return Err(FlatDirectoryError::IdentityChanged {
                path: self.diagnostic_entry(name),
            });
        }
        let mut work = vec![(PathBuf::new(), entry.clone(), false)];
        while let Some((relative, expected, finish)) = work.pop() {
            let directory = tree.descend_listed(&relative)?;
            if !directory.matches_entry(&expected) {
                return Err(FlatDirectoryError::IdentityChanged {
                    path: directory.diagnostic_path.clone(),
                });
            }
            if finish {
                drop(directory);
                if relative.as_os_str().is_empty() {
                    self.remove_listed(&entry)?;
                } else {
                    let parent = tree.descend_listed(relative.parent().unwrap_or(Path::new("")))?;
                    parent.remove_listed(&expected)?;
                }
                continue;
            }
            let entries = list_entries(
                &directory,
                usize::MAX,
                |_| true,
                UnmatchedEntryPolicy::Skip,
                Some(expected.device),
            )?
            .ok_or_else(|| FlatDirectoryError::EnumerationChanged {
                path: directory.diagnostic_path.clone(),
            })?;
            work.push((relative.clone(), expected, true));
            for child in entries {
                if child.kind == JournalEntryKind::Directory {
                    work.push((relative.join(&child.name), child, false));
                } else {
                    directory.remove_listed(&child)?;
                }
            }
        }
        Ok(())
    }

    /// Read metadata through this directory descriptor.
    pub fn metadata(&self) -> io::Result<std::fs::Metadata> {
        File::from(nix::unistd::dup(self)?).metadata()
    }

    /// Apply a copied modification time to this directory descriptor.
    pub fn set_modified(&self, modified: std::time::SystemTime) -> io::Result<()> {
        File::from(nix::unistd::dup(self)?)
            .set_times(std::fs::FileTimes::new().set_modified(modified))
    }

    /// Return the identity frozen when this flat directory was acquired.
    #[must_use]
    pub fn identity(&self) -> ObjectIdentity {
        self.identity
    }

    /// Compare this retained directory with its prior flat-listing identity.
    pub fn matches_entry(&self, entry: &FlatDirectoryEntry) -> bool {
        entry.kind == JournalEntryKind::Directory
            && self.identity == ObjectIdentity::from_device_inode(entry.device, entry.inode)
    }

    /// Confirm the retained descriptor still names the acquired directory identity.
    pub fn revalidate(&self) -> Result<(), FlatDirectoryError> {
        let stat = fstat(self).map_err(|error| {
            errno_error(
                "revalidate flat directory",
                self.diagnostic_path.clone(),
                error,
            )
        })?;
        if kind_from_stat(&stat) != JournalEntryKind::Directory
            || identity_from_stat(&stat, &self.diagnostic_path)? != self.identity
        {
            return Err(FlatDirectoryError::IdentityChanged {
                path: self.diagnostic_path.clone(),
            });
        }
        Ok(())
    }

    /// Return the recorded diagnostic spelling, which is not source authority.
    #[must_use]
    pub(crate) fn diagnostic_path(&self) -> &Path {
        &self.diagnostic_path
    }

    pub(crate) fn diagnostic_entry(&self, name: &OsStr) -> PathBuf {
        self.diagnostic_path.join(name)
    }
}

/// Create or accept one direct portable child directory beneath a bound parent.
pub fn create_or_open_flat_directory_bound(
    parent: &impl AsFd,
    name: &OsStr,
    mode: u32,
    diagnostic_parent: &Path,
) -> Result<FlatDirectory, FlatDirectoryError> {
    validate_portable_name(name)?;
    let diagnostic_path = diagnostic_parent.join(name);
    create_directory_bound(parent, name, mode)
        .map_err(|error| map_create_directory_error(error, diagnostic_path.clone()))?;
    let Some((directory, identity)) =
        open_verified_child_directory(parent, name, &diagnostic_path)?
    else {
        return Err(FlatDirectoryError::EnumerationChanged {
            path: diagnostic_path,
        });
    };
    Ok(FlatDirectory {
        directory,
        identity,
        diagnostic_path,
    })
}

/// Open one direct portable child directory beneath a bound parent without creating it.
pub fn open_flat_directory_bound(
    parent: &impl AsFd,
    name: &OsStr,
    diagnostic_parent: &Path,
) -> Result<Option<FlatDirectory>, FlatDirectoryError> {
    validate_portable_name(name)?;
    let diagnostic_path = diagnostic_parent.join(name);
    let Some((directory, identity)) =
        open_verified_child_directory(parent, name, &diagnostic_path)?
    else {
        return Ok(None);
    };
    Ok(Some(FlatDirectory {
        directory,
        identity,
        diagnostic_path,
    }))
}

impl AsFd for FlatDirectory {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.directory.as_fd()
    }
}

/// Open a regular source under a retained parent without following a leaf alias.
/// The returned file, rather than its diagnostic spelling, remains the source.
pub fn open_regular_file_from_bound_parent(
    directory: &FlatDirectory,
    name: &OsStr,
) -> Result<Option<File>, FlatDirectoryError> {
    validate_portable_name(name)?;
    directory.revalidate()?;
    let path = directory.diagnostic_entry(name);
    let fd = match openat(directory, name, FILE_FLAGS, Mode::empty()) {
        Ok(fd) => fd,
        Err(Errno::ENOENT) => return Ok(None),
        Err(Errno::ELOOP) => return Err(FlatDirectoryError::NotRegular { path }),
        Err(error) => return Err(errno_error("open bound source file", path, error)),
    };
    let status =
        fstat(&fd).map_err(|error| errno_error("stat bound source file", path.clone(), error))?;
    let entry = entry_from_stat(name.to_os_string(), &status, &path)?;
    if entry.kind != JournalEntryKind::RegularFile {
        return Err(FlatDirectoryError::NotRegular { path });
    }
    directory.revalidate()?;
    Ok(Some(File::from(fd)))
}

/// List direct entries, returning `None` instead of a partial list above `maximum`.
pub fn list_flat_directory(
    directory: &FlatDirectory,
    maximum: usize,
) -> Result<Option<Vec<FlatDirectoryEntry>>, FlatDirectoryError> {
    list_flat_directory_matching(directory, maximum, |_| true)
}

/// Visit selected native entries without a resident directory list. Names are
/// selected before metadata reads; selected entries retain no-follow inspection.
pub(crate) fn visit_flat_directory_matching(
    directory: &FlatDirectory,
    include: impl Fn(&OsStr) -> bool,
    mut visit: impl FnMut(FlatDirectoryEntry) -> Result<(), FlatDirectoryError>,
) -> Result<(), FlatDirectoryError> {
    directory.revalidate()?;
    let mut opened = nix::dir::Dir::openat(directory, ".", DIRECTORY_FLAGS, Mode::empty())
        .map_err(|e| {
            errno_error(
                "open copy-policy directory",
                directory.diagnostic_path().to_path_buf(),
                e,
            )
        })?;
    for listed in opened.iter() {
        let listed = listed.map_err(|e| {
            errno_error(
                "iterate copy-policy directory",
                directory.diagnostic_path().to_path_buf(),
                e,
            )
        })?;
        let bytes = listed.file_name().to_bytes();
        if matches!(bytes, b"." | b"..") {
            continue;
        }
        let name = OsString::from_vec(bytes.to_vec());
        if !include(&name) {
            continue;
        }
        let entry = stat_entry(directory, &name)?.ok_or_else(|| {
            FlatDirectoryError::EnumerationChanged {
                path: directory.diagnostic_entry(&name),
            }
        })?;
        visit(entry)?;
    }
    directory.revalidate()
}

fn tolerate_unmatched_disappearance(
    selected: bool,
    unmatched: UnmatchedEntryPolicy,
    listed_type: Option<nix::dir::Type>,
) -> bool {
    !selected
        && matches!(
            unmatched,
            UnmatchedEntryPolicy::InspectToleratingDisappearance
        )
        && matches!(
            listed_type,
            Some(nix::dir::Type::File | nix::dir::Type::Directory)
        )
}

fn refuse_nonregular_replacement(
    unmatched: UnmatchedEntryPolicy,
    listed_type: Option<nix::dir::Type>,
    observed_kind: JournalEntryKind,
) -> bool {
    matches!(
        unmatched,
        UnmatchedEntryPolicy::InspectToleratingDisappearance
    ) && matches!(
        listed_type,
        Some(entry_type)
            if !matches!(entry_type, nix::dir::Type::File | nix::dir::Type::Directory)
    ) && matches!(
        observed_kind,
        JournalEntryKind::RegularFile | JournalEntryKind::Directory
    )
}

/// Select names before inspecting their metadata. The bound still counts every
/// listed name, and selected entries retain the strict disappearance refusal.
pub fn list_flat_directory_matching(
    directory: &FlatDirectory,
    maximum: usize,
    include: impl Fn(&OsStr) -> bool,
) -> Result<Option<Vec<FlatDirectoryEntry>>, FlatDirectoryError> {
    list_flat_directory_checked(directory, maximum, include, UnmatchedEntryPolicy::Skip)
}

/// List direct entries under an explicit policy for entries not matched by
/// `strict`. The bound counts every listed name, and matched entries always
/// fail closed on concurrent disappearance.
pub fn list_flat_directory_checked(
    directory: &FlatDirectory,
    maximum: usize,
    strict: impl Fn(&OsStr) -> bool,
    unmatched: UnmatchedEntryPolicy,
) -> Result<Option<Vec<FlatDirectoryEntry>>, FlatDirectoryError> {
    list_entries(directory, maximum, strict, unmatched, None)
}

fn list_entries(
    directory: &FlatDirectory,
    maximum: usize,
    strict: impl Fn(&OsStr) -> bool,
    unmatched: UnmatchedEntryPolicy,
    removal_device: Option<u64>,
) -> Result<Option<Vec<FlatDirectoryEntry>>, FlatDirectoryError> {
    directory.revalidate()?;
    let mut opened = nix::dir::Dir::openat(directory, ".", DIRECTORY_FLAGS, Mode::empty())
        .map_err(|error| {
            errno_error(
                "open flat directory for listing",
                directory.diagnostic_path().to_path_buf(),
                error,
            )
        })?;
    let mut entries = Vec::new();
    let mut listed_count = 0;
    for listed in opened.iter() {
        let listed = listed.map_err(|error| {
            errno_error(
                "iterate flat directory",
                directory.diagnostic_path().to_path_buf(),
                error,
            )
        })?;
        let bytes = listed.file_name().to_bytes();
        if matches!(bytes, b"." | b"..") {
            continue;
        }
        if listed_count == maximum {
            return Ok(None);
        }
        listed_count += 1;
        let name = OsString::from_vec(bytes.to_vec());
        flat_directory_test_hook(
            FlatDirectoryTestPrimitive::BeforeEntrySelection,
            Some(&name),
        );
        let selected = strict(&name);
        if !selected && matches!(unmatched, UnmatchedEntryPolicy::Skip) {
            continue;
        }
        flat_directory_test_hook(FlatDirectoryTestPrimitive::BeforeEntryStat, Some(&name));
        match stat_entry(directory, &name)? {
            Some(entry) => {
                if let Some(device) = removal_device
                    && (listed.ino() == 0 || listed.ino() != entry.inode || device != entry.device)
                {
                    return Err(FlatDirectoryError::IdentityChanged {
                        path: directory.diagnostic_entry(&name),
                    });
                }
                if refuse_nonregular_replacement(unmatched, listed.file_type(), entry.kind) {
                    return Err(FlatDirectoryError::EnumerationChanged {
                        path: directory.diagnostic_entry(&name),
                    });
                }
                entries.push(entry);
            }
            None => {
                if tolerate_unmatched_disappearance(selected, unmatched, listed.file_type()) {
                    continue;
                }
                return Err(FlatDirectoryError::EnumerationChanged {
                    path: directory.diagnostic_entry(&name),
                });
            }
        }
    }
    entries.sort_by(|left, right| left.name.as_bytes().cmp(right.name.as_bytes()));
    Ok(Some(entries))
}

pub(crate) struct NativeListed {
    pub entry: FlatDirectoryEntry,
    pub directory: Option<FlatDirectory>,
}

pub(crate) fn list_native_entries(
    directory: &FlatDirectory,
    maximum: usize,
    retain_directories: bool,
    after_enumeration: crate::cortex_use::census::CortexCensusPrimitive,
    before_directory_open: Option<crate::cortex_use::census::CortexCensusPrimitive>,
    enumeration_stage: crate::cortex_use::census::CortexCensusStage,
) -> Result<Option<Vec<NativeListed>>, crate::cortex_use::census::CortexCensusError> {
    use crate::cortex_use::census::{CortexCensusStage, checkpoint, map_listing};
    directory
        .revalidate()
        .map_err(|error| map_listing(enumeration_stage, error))?;
    let mut opened = nix::dir::Dir::openat(directory, ".", DIRECTORY_FLAGS, Mode::empty())
        .map_err(|error| {
            map_listing(
                enumeration_stage,
                errno_error(
                    "open flat directory for listing",
                    directory.diagnostic_path().to_path_buf(),
                    error,
                ),
            )
        })?;
    let mut names = Vec::new();
    for listed in opened.iter() {
        let listed = listed.map_err(|error| {
            map_listing(
                enumeration_stage,
                errno_error(
                    "iterate flat directory",
                    directory.diagnostic_path().to_path_buf(),
                    error,
                ),
            )
        })?;
        let bytes = listed.file_name().to_bytes();
        if matches!(bytes, b"." | b"..") {
            continue;
        }
        names.push(OsString::from_vec(bytes.to_vec()));
    }
    if names.len() > maximum {
        return Ok(None);
    }
    checkpoint(after_enumeration)?;
    names.sort_unstable_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    let mut entries = Vec::new();
    for name in names {
        let path = directory.diagnostic_entry(&name);
        let entry = stat_entry(directory, &name)
            .map_err(|error| map_listing(enumeration_stage, error))?
            .ok_or_else(|| {
                map_listing(
                    enumeration_stage,
                    FlatDirectoryError::EnumerationChanged { path: path.clone() },
                )
            })?;
        let child = if retain_directories && entry.kind == JournalEntryKind::Directory {
            if let Some(primitive) = before_directory_open {
                checkpoint(primitive)?;
            }
            let opened = open_verified_child_directory(directory, &name, &path)
                .map_err(|error| map_listing(CortexCensusStage::TalentOpen, error))?;
            let Some((fd, identity)) = opened else {
                return Err(map_listing(
                    CortexCensusStage::TalentOpen,
                    FlatDirectoryError::EnumerationChanged { path: path.clone() },
                ));
            };
            if identity
                != crate::journal_root::ObjectIdentity::from_device_inode(entry.device, entry.inode)
            {
                return Err(map_listing(
                    CortexCensusStage::TalentOpen,
                    FlatDirectoryError::IdentityChanged { path: path.clone() },
                ));
            }
            Some(FlatDirectory {
                directory: fd,
                identity,
                diagnostic_path: path,
            })
        } else {
            None
        };
        entries.push(NativeListed {
            entry,
            directory: child,
        });
    }
    Ok(Some(entries))
}

/// Read one direct regular file while proving stable metadata and exact bytes.
pub fn read_observed_file(
    directory: &FlatDirectory,
    name: &OsStr,
) -> Result<Option<FileObservation>, FlatDirectoryError> {
    read_observed_file_bounded(directory, name, usize::MAX)
}

/// Read one direct regular file while proving stable metadata and enforcing a byte limit.
pub fn read_observed_file_bounded(
    directory: &FlatDirectory,
    name: &OsStr,
    maximum: usize,
) -> Result<Option<FileObservation>, FlatDirectoryError> {
    validate_portable_name(name)?;
    read_observed_file_unchecked_bounded(directory, name, maximum)
}

/// Read one direct regular file from a retained root descriptor.
///
/// This has the same no-follow, stable-metadata, and bounded-read contract as
/// [`read_observed_file_bounded`], without requiring callers to invent a
/// synthetic child directory merely to read a direct root member.
pub fn read_observed_root_file_bounded(
    root: &JournalRoot,
    name: &OsStr,
    maximum: usize,
) -> Result<Option<FileObservation>, FlatDirectoryError> {
    validate_portable_name(name)?;
    let root_path = root.canonical_path().to_path_buf();
    let path = root_path.join(name);
    read_observed_file_from_parent(root, name, path, maximum, || {
        root.revalidate()
            .map_err(|error| map_root_revalidation_error(error, root_path.clone()))
    })
}

pub(crate) fn read_observed_file_unchecked_bounded(
    directory: &FlatDirectory,
    name: &OsStr,
    maximum: usize,
) -> Result<Option<FileObservation>, FlatDirectoryError> {
    let path = directory.diagnostic_entry(name);
    read_observed_file_from_parent(directory, name, path, maximum, || directory.revalidate())
}

fn read_observed_file_from_parent(
    parent: &impl AsFd,
    name: &OsStr,
    path: PathBuf,
    maximum: usize,
    revalidate: impl Fn() -> Result<(), FlatDirectoryError>,
) -> Result<Option<FileObservation>, FlatDirectoryError> {
    revalidate()?;
    flat_directory_test_hook(FlatDirectoryTestPrimitive::BeforeObservedFileOpen, None);
    let fd = match openat(parent, name, FILE_FLAGS, Mode::empty()) {
        Ok(fd) => fd,
        Err(Errno::ENOENT) => return Ok(None),
        Err(Errno::ELOOP) => return Err(FlatDirectoryError::NotRegular { path }),
        Err(error) => return Err(errno_error("open observed file", path, error)),
    };
    let before = fstat(&fd)
        .map_err(|error| errno_error("stat opened observed file", path.clone(), error))?;
    let entry = entry_from_stat(name.to_os_string(), &before, &path)?;
    if entry.kind != JournalEntryKind::RegularFile {
        return Err(FlatDirectoryError::NotRegular { path });
    }
    flat_directory_test_hook(FlatDirectoryTestPrimitive::AfterObservedFileStat, None);
    #[cfg(feature = "test-hooks")]
    crate::read_test_hook::opened(&path);
    if (entry.size as u128) > (maximum as u128) {
        return Err(FlatDirectoryError::SizeLimitExceeded {
            path,
            kind: entry.kind,
            size: entry.size,
            limit: maximum,
        });
    }
    let size = usize::try_from(entry.size).map_err(|_| FlatDirectoryError::Io {
        operation: "size observed file buffer",
        path: path.clone(),
        source: io::Error::new(
            io::ErrorKind::InvalidData,
            "observed file exceeds address space",
        ),
    })?;
    let mut file = File::from(fd);
    let mut bytes = vec![0; size];
    if let Err(source) = read_exact(&mut file, &mut bytes) {
        if source.kind() == io::ErrorKind::UnexpectedEof {
            return Err(FlatDirectoryError::IdentityChanged { path });
        }
        return Err(FlatDirectoryError::Io {
            operation: "read observed file",
            path,
            source,
        });
    }
    let after =
        fstat(&file).map_err(|error| errno_error("restat observed file", path.clone(), error))?;
    let after_entry = entry_from_stat(name.to_os_string(), &after, &path)?;
    if !same_entry_metadata(&entry, &after_entry) {
        return Err(FlatDirectoryError::IdentityChanged { path });
    }
    revalidate()?;
    Ok(Some(FileObservation { entry, bytes }))
}

fn read_exact(reader: &mut impl Read, bytes: &mut [u8]) -> io::Result<()> {
    let mut offset = 0;
    while offset < bytes.len() {
        match reader.read(&mut bytes[offset..]) {
            Ok(0) => return Err(io::Error::from(io::ErrorKind::UnexpectedEof)),
            Ok(read) => offset += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

pub(crate) fn stat_entry(
    directory: &FlatDirectory,
    name: &OsStr,
) -> Result<Option<FlatDirectoryEntry>, FlatDirectoryError> {
    match fstatat(directory, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(stat) => Ok(Some(entry_from_stat(
            name.to_os_string(),
            &stat,
            &directory.diagnostic_entry(name),
        )?)),
        Err(Errno::ENOENT) => Ok(None),
        Err(error) => Err(errno_error(
            "stat flat-directory entry",
            directory.diagnostic_entry(name),
            error,
        )),
    }
}

fn validate_normal_name(name: &OsStr) -> Result<(), FlatDirectoryError> {
    let bytes = name.as_bytes();
    if bytes.is_empty()
        || matches!(bytes, b"." | b"..")
        || bytes.iter().any(|b| matches!(b, b'/' | b'\\' | 0))
    {
        return Err(FlatDirectoryError::InvalidRelativePath {
            path: PathBuf::from(name),
            reason: "name must be one normal component",
        });
    }
    Ok(())
}

fn portable_relative_components(relative: &Path) -> Result<Vec<&OsStr>, FlatDirectoryError> {
    let bytes = relative.as_os_str().as_bytes();
    if bytes.is_empty() || bytes.starts_with(b"/") {
        return Err(FlatDirectoryError::InvalidRelativePath {
            path: relative.to_path_buf(),
            reason: "path must be a nonempty sequence of normal portable components",
        });
    }

    let mut components = Vec::new();
    for raw_component in bytes.split(|byte| *byte == b'/') {
        if raw_component.is_empty() || matches!(raw_component, b"." | b"..") {
            return Err(FlatDirectoryError::InvalidRelativePath {
                path: relative.to_path_buf(),
                reason: "path must be a nonempty sequence of normal portable components",
            });
        }
        let component = OsStr::from_bytes(raw_component);
        validate_portable_name(component)?;
        components.push(component);
    }
    Ok(components)
}

fn map_root_revalidation_error(
    error: JournalRootError,
    diagnostic_path: PathBuf,
) -> FlatDirectoryError {
    match error {
        JournalRootError::Changed => FlatDirectoryError::IdentityChanged {
            path: diagnostic_path,
        },
        JournalRootError::Io {
            operation,
            path,
            source,
        } => FlatDirectoryError::Io {
            operation,
            path,
            source,
        },
        JournalRootError::Invalid { root, reason, .. }
        | JournalRootError::Unsupported { root, reason, .. } => FlatDirectoryError::Io {
            operation: "revalidate journal root",
            path: root,
            source: io::Error::other(reason),
        },
    }
}

fn open_verified_child_directory(
    parent: &(impl AsFd + ?Sized),
    name: &OsStr,
    diagnostic_path: &Path,
) -> Result<Option<(OwnedFd, ObjectIdentity)>, FlatDirectoryError> {
    let before = match fstatat(parent, name, AtFlags::AT_SYMLINK_NOFOLLOW) {
        Ok(stat) => stat,
        Err(Errno::ENOENT) => return Ok(None),
        Err(Errno::ELOOP) => {
            return Err(FlatDirectoryError::SymlinkRefused {
                path: diagnostic_path.to_path_buf(),
            });
        }
        Err(error) => {
            return Err(errno_error(
                "stat flat-directory descendant",
                diagnostic_path.to_path_buf(),
                error,
            ));
        }
    };
    match kind_from_stat(&before) {
        JournalEntryKind::Symlink => {
            return Err(FlatDirectoryError::SymlinkRefused {
                path: diagnostic_path.to_path_buf(),
            });
        }
        JournalEntryKind::Directory => {}
        _ => {
            return Err(FlatDirectoryError::NotDirectory {
                path: diagnostic_path.to_path_buf(),
            });
        }
    }
    flat_directory_test_hook(FlatDirectoryTestPrimitive::BeforeDescendantOpen, None);
    let directory = match openat(parent, name, DIRECTORY_FLAGS, Mode::empty()) {
        Ok(fd) => fd,
        Err(Errno::ELOOP) => {
            return Err(FlatDirectoryError::SymlinkRefused {
                path: diagnostic_path.to_path_buf(),
            });
        }
        Err(error) => {
            return Err(errno_error(
                "open flat-directory descendant",
                diagnostic_path.to_path_buf(),
                error,
            ));
        }
    };
    let after = fstat(&directory).map_err(|error| {
        errno_error(
            "stat opened flat-directory descendant",
            diagnostic_path.to_path_buf(),
            error,
        )
    })?;
    if kind_from_stat(&after) != JournalEntryKind::Directory {
        return Err(FlatDirectoryError::NotDirectory {
            path: diagnostic_path.to_path_buf(),
        });
    }
    let identity = identity_from_stat(&before, diagnostic_path)?;
    if identity != identity_from_stat(&after, diagnostic_path)? {
        return Err(FlatDirectoryError::IdentityChanged {
            path: diagnostic_path.to_path_buf(),
        });
    }
    Ok(Some((directory, identity)))
}

fn map_create_directory_error(error: PathError, path: PathBuf) -> FlatDirectoryError {
    match error {
        PathError::Io { source, .. } => FlatDirectoryError::Io {
            operation: "create flat-directory child",
            path,
            source,
        },
        error => FlatDirectoryError::Io {
            operation: "create flat-directory child",
            path,
            source: io::Error::new(io::ErrorKind::InvalidInput, error.to_string()),
        },
    }
}

fn validate_portable_name(name: &OsStr) -> Result<(), FlatDirectoryError> {
    let text = name
        .to_str()
        .ok_or_else(|| FlatDirectoryError::InvalidName {
            name: name.to_os_string(),
            reason: NameAdmissionReason::NotUtf8,
        })?;
    check_portable_component(text).map_err(|reason| FlatDirectoryError::InvalidName {
        name: name.to_os_string(),
        reason,
    })
}

fn checked_identifier(
    value: impl TryInto<u64>,
    operation: &'static str,
    path: &Path,
) -> Result<u64, FlatDirectoryError> {
    value.try_into().map_err(|_| FlatDirectoryError::Io {
        operation,
        path: path.to_path_buf(),
        source: io::Error::new(
            io::ErrorKind::InvalidData,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.describe.pipeline.publish.identity.value.out.of.range",
                [],
            ),
        ),
    })
}

pub(crate) fn entry_from_stat(
    name: OsString,
    stat: &FileStat,
    path: &Path,
) -> Result<FlatDirectoryEntry, FlatDirectoryError> {
    Ok(FlatDirectoryEntry {
        name,
        kind: kind_from_stat(stat),
        device: checked_identifier(stat.st_dev, "read flat-directory entry identity", path)?,
        inode: checked_identifier(stat.st_ino, "read flat-directory entry identity", path)?,
        size: stat.st_size as u64,
        mtime: native_mtime(stat),
    })
}

fn identity_from_stat(stat: &FileStat, path: &Path) -> Result<ObjectIdentity, FlatDirectoryError> {
    Ok(ObjectIdentity::from_device_inode(
        checked_identifier(stat.st_dev, "read flat-directory identity", path)?,
        checked_identifier(stat.st_ino, "read flat-directory identity", path)?,
    ))
}

fn kind_from_stat(stat: &FileStat) -> JournalEntryKind {
    JournalEntryKind::from_mode(SFlag::from_bits_truncate(stat.st_mode))
}

fn native_mtime(stat: &FileStat) -> NativeMtime {
    NativeMtime {
        seconds: stat.st_mtime,
        nanoseconds: stat.st_mtime_nsec,
    }
}

fn errno_error(operation: &'static str, path: PathBuf, error: Errno) -> FlatDirectoryError {
    FlatDirectoryError::Io {
        operation,
        path,
        source: io::Error::from_raw_os_error(error as i32),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::ffi::OsString;
    use std::fs::{self, File, FileTimes};
    use std::io::{self, Read};
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::{MetadataExt, symlink};
    use std::time::{Duration, UNIX_EPOCH};

    use nix::sys::stat::Mode;
    use nix::unistd::mkfifo;

    use super::*;
    use crate::test_support::TempDir;

    fn root_and_flat() -> (TempDir, JournalRoot, FlatDirectory) {
        let temporary = TempDir::new();
        fs::create_dir(temporary.path().join("flat")).unwrap();
        let root = JournalRoot::open(temporary.path()).unwrap();
        let flat = FlatDirectory::open(&root, Path::new("flat")).unwrap();
        (temporary, root, flat)
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn owned_tree_cleanup_uses_the_retained_parent_after_its_name_is_replaced() {
        let (temporary, _, flat) = root_and_flat();
        let tree = flat.create_child(OsStr::new("copy"), 0o700).unwrap();
        let identity = tree.identity();
        tree.create_child(OsStr::new("nested"), 0o700)
            .unwrap()
            .create_file(OsStr::new("note.md"), 0o600)
            .unwrap();
        drop(tree);
        fs::rename(
            temporary.path().join("flat"),
            temporary.path().join("original"),
        )
        .unwrap();
        fs::create_dir_all(temporary.path().join("flat/copy/nested")).unwrap();
        fs::write(
            temporary.path().join("flat/copy/nested/note.md"),
            b"replacement stays",
        )
        .unwrap();
        flat.remove_tree_if_identity(OsStr::new("copy"), identity)
            .unwrap();
        assert!(!temporary.path().join("original/copy").exists());
        assert_eq!(
            fs::read(temporary.path().join("flat/copy/nested/note.md")).unwrap(),
            b"replacement stays"
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn owned_entry_removal_preserves_replacements_of_both_tree_and_claim_names() {
        let (temporary, _, flat) = root_and_flat();
        let tree = flat.create_child(OsStr::new("copy"), 0o700).unwrap();
        let identity = tree.identity();
        drop(tree);
        drop(flat.create_file(OsStr::new("copy.claim"), 0o600).unwrap());
        let claim = flat.observe(OsStr::new("copy.claim")).unwrap().unwrap();
        let directory = temporary.path().join("flat");
        fs::rename(directory.join("copy"), directory.join("original-copy")).unwrap();
        fs::rename(
            directory.join("copy.claim"),
            directory.join("original.claim"),
        )
        .unwrap();
        fs::create_dir(directory.join("copy")).unwrap();
        fs::write(directory.join("copy/sentinel.md"), b"replacement tree").unwrap();
        fs::write(directory.join("copy.claim"), b"replacement claim").unwrap();
        assert!(
            flat.remove_tree_if_identity(OsStr::new("copy"), identity)
                .is_err()
        );
        assert!(flat.remove_observed_entry(&claim).is_err());
        assert_eq!(
            fs::read(directory.join("copy/sentinel.md")).unwrap(),
            b"replacement tree"
        );
        assert_eq!(
            fs::read(directory.join("copy.claim")).unwrap(),
            b"replacement claim"
        );
    }

    #[test]
    fn no_follow_root_refuses_a_link_with_trailing_directory_syntax() {
        let (temporary, _, _) = root_and_flat();
        let link = temporary.path().join("link");
        symlink("flat", &link).unwrap();
        for suffix in ["", "/", "/."] {
            let spelling = PathBuf::from(format!("{}{suffix}", link.display()));
            assert!(
                JournalRoot::open_no_follow(&spelling).is_err(),
                "{spelling:?}"
            );
        }
        assert!(JournalRoot::open_no_follow(&temporary.path().join("flat/")).is_ok());
    }

    #[test]
    fn streaming_open_refuses_a_listed_file_replaced_by_a_link() {
        let (temporary, _root, flat) = root_and_flat();
        let source = temporary.path().join("flat/note.md");
        fs::write(&source, b"selected").unwrap();
        let outside = temporary.path().join("outside");
        fs::write(&outside, b"must not read").unwrap();
        let entry = list_flat_directory(&flat, 2).unwrap().unwrap().remove(0);
        let (result, fired) = run_with_flat_directory_hook(
            FlatDirectoryTestPrimitive::BeforeObservedFileOpen,
            move || {
                fs::remove_file(&source).unwrap();
                symlink(&outside, &source).unwrap();
            },
            || flat.open_regular_file(&entry),
        );
        assert!(fired);
        assert!(result.is_err());
    }

    #[test]
    fn streaming_file_recheck_refuses_growth_and_retains_native_names() {
        let (temporary, root, flat) = root_and_flat();
        fs::write(temporary.path().join("flat/note:one.md"), b"selected").unwrap();
        let entry = list_flat_directory(&flat, 2).unwrap().unwrap().remove(0);
        let mut input = flat.open_regular_file(&entry).unwrap();
        let mut bytes = [0; 8];
        input.read_exact(&mut bytes).unwrap();
        assert_eq!(&bytes, b"selected");
        fs::write(temporary.path().join("flat/note:one.md"), b"changed bytes").unwrap();
        assert!(flat.verify_regular_file(&input, &entry).is_err());
        let child = flat.create_child(OsStr::new("dir:one"), 0o700).unwrap();
        assert!(flat.create_child(OsStr::new("dir:one"), 0o700).is_err());
        assert_eq!(
            FlatDirectory::open_normal_relative(&root, Path::new("flat/dir:one"))
                .unwrap()
                .identity(),
            child.identity()
        );
    }

    #[test]
    fn output_stays_in_the_retained_parent_when_its_path_is_replaced() {
        let (temporary, root, flat) = root_and_flat();
        let displaced = temporary.path().join("displaced");
        let outside = temporary.path().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::rename(temporary.path().join("flat"), &displaced).unwrap();
        symlink(&outside, temporary.path().join("flat")).unwrap();
        flat.create_file(OsStr::new("owned"), 0o600).unwrap();
        assert!(displaced.join("owned").is_file());
        assert!(!outside.join("owned").exists());
        assert!(FlatDirectory::open_normal_relative(&root, Path::new("flat")).is_err());
        assert!(JournalRoot::open_no_follow(&temporary.path().join("flat")).is_err());
    }

    #[test]
    fn acquisition_refuses_non_normal_paths_non_directories_and_symlinks() {
        let temporary = TempDir::new();
        fs::create_dir(temporary.path().join("directory")).unwrap();
        fs::write(temporary.path().join("file"), b"not a directory").unwrap();
        symlink("directory", temporary.path().join("link")).unwrap();
        let root = JournalRoot::open(temporary.path()).unwrap();
        for relative in [
            Path::new(""),
            Path::new("/absolute"),
            Path::new("."),
            Path::new("./directory"),
            Path::new("directory/."),
            Path::new("directory/.."),
            Path::new("flat/./file"),
        ] {
            assert!(matches!(
                FlatDirectory::open(&root, relative),
                Err(FlatDirectoryError::InvalidRelativePath { .. })
            ));
        }
        assert!(matches!(
            FlatDirectory::open(&root, Path::new("link")),
            Err(FlatDirectoryError::SymlinkRefused { .. })
        ));
        assert!(matches!(
            FlatDirectory::open(&root, Path::new("file")),
            Err(FlatDirectoryError::NotDirectory { .. })
        ));
    }

    #[test]
    fn acquisition_rejects_a_descendant_replaced_between_stat_and_open() {
        let temporary = TempDir::new();
        let descendant = temporary.path().join("flat");
        fs::create_dir(&descendant).unwrap();
        let original_metadata = fs::metadata(&descendant).unwrap();
        let original_identity = (original_metadata.dev(), original_metadata.ino());
        let root = JournalRoot::open(temporary.path()).unwrap();
        let moved_descendant = temporary.path().join("flat-original");
        let replacement = descendant.clone();
        let moved_for_hook = moved_descendant.clone();
        let (result, fired) = run_with_flat_directory_hook(
            FlatDirectoryTestPrimitive::BeforeDescendantOpen,
            move || {
                fs::rename(&replacement, moved_for_hook).unwrap();
                fs::create_dir(&replacement).unwrap();
            },
            || FlatDirectory::open(&root, Path::new("flat")),
        );
        assert!(fired);
        let moved_metadata = fs::metadata(&moved_descendant).unwrap();
        assert_eq!(
            (moved_metadata.dev(), moved_metadata.ino()),
            original_identity
        );
        let fresh_metadata = fs::metadata(&descendant).unwrap();
        assert_ne!(
            (fresh_metadata.dev(), fresh_metadata.ino()),
            original_identity
        );
        assert!(matches!(
            result,
            Err(FlatDirectoryError::IdentityChanged { .. })
        ));
    }

    #[test]
    fn bound_child_open_creates_accepts_and_observes_absence_without_creation() {
        let temporary = TempDir::new();
        let root = JournalRoot::open(temporary.path()).unwrap();

        assert!(
            open_flat_directory_bound(&root, OsStr::new("health"), root.canonical_path())
                .unwrap()
                .is_none()
        );
        assert!(!temporary.path().join("health").exists());

        let health = create_or_open_flat_directory_bound(
            &root,
            OsStr::new("health"),
            0o700,
            root.canonical_path(),
        )
        .unwrap();
        let accepted = create_or_open_flat_directory_bound(
            &root,
            OsStr::new("health"),
            0o700,
            root.canonical_path(),
        )
        .unwrap();
        let reopened =
            open_flat_directory_bound(&root, OsStr::new("health"), root.canonical_path())
                .unwrap()
                .expect("created child is openable");

        assert_eq!(health.identity(), accepted.identity());
        assert_eq!(health.identity(), reopened.identity());
        assert!(matches!(
            create_or_open_flat_directory_bound(
                &root,
                OsStr::new("health/sync"),
                0o700,
                root.canonical_path(),
            ),
            Err(FlatDirectoryError::InvalidName { .. })
        ));
    }

    #[test]
    fn listing_uses_an_all_or_nothing_overflow_sentinel_at_both_boundaries() {
        let (temporary, _root, flat) = root_and_flat();
        fs::write(temporary.path().join("flat/a"), b"a").unwrap();
        fs::write(temporary.path().join("flat/b"), b"b").unwrap();
        assert_eq!(list_flat_directory(&flat, 1).unwrap(), None);
        let entries = list_flat_directory(&flat, 2).unwrap().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "a");
        assert_eq!(entries[1].name, "b");
    }

    #[test]
    fn filtered_listing_keeps_the_bound_on_all_names() {
        let (temporary, _root, flat) = root_and_flat();
        fs::write(temporary.path().join("flat/a"), b"a").unwrap();
        fs::write(temporary.path().join("flat/b"), b"b").unwrap();
        assert_eq!(
            list_flat_directory_matching(&flat, 1, |_| false).unwrap(),
            None
        );
        assert!(
            list_flat_directory_matching(&flat, 2, |_| false)
                .unwrap()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn unmatched_disappearance_and_replacement_helpers_fail_closed_on_unknown_and_nonregular() {
        use nix::dir::Type;

        for listed_type in [Some(Type::File), Some(Type::Directory)] {
            assert!(tolerate_unmatched_disappearance(
                false,
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                listed_type,
            ));
            assert!(!tolerate_unmatched_disappearance(
                true,
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                listed_type,
            ));
            assert!(!tolerate_unmatched_disappearance(
                false,
                UnmatchedEntryPolicy::Skip,
                listed_type,
            ));
            assert!(!refuse_nonregular_replacement(
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                listed_type,
                JournalEntryKind::RegularFile,
            ));
            assert!(!refuse_nonregular_replacement(
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                listed_type,
                JournalEntryKind::Directory,
            ));
        }

        // Unknown `d_type` (`DT_UNKNOWN` -> `None`) must always fail closed.
        assert!(!tolerate_unmatched_disappearance(
            false,
            UnmatchedEntryPolicy::InspectToleratingDisappearance,
            None,
        ));
        assert!(!refuse_nonregular_replacement(
            UnmatchedEntryPolicy::InspectToleratingDisappearance,
            None,
            JournalEntryKind::RegularFile,
        ));

        for nonregular in [
            Some(Type::Symlink),
            Some(Type::Fifo),
            Some(Type::Socket),
            Some(Type::CharacterDevice),
            Some(Type::BlockDevice),
        ] {
            assert!(!tolerate_unmatched_disappearance(
                false,
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                nonregular,
            ));
            assert!(refuse_nonregular_replacement(
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                nonregular,
                JournalEntryKind::RegularFile,
            ));
            assert!(refuse_nonregular_replacement(
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                nonregular,
                JournalEntryKind::Directory,
            ));
            assert!(!refuse_nonregular_replacement(
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                nonregular,
                JournalEntryKind::Symlink,
            ));
            assert!(!refuse_nonregular_replacement(
                UnmatchedEntryPolicy::Skip,
                nonregular,
                JournalEntryKind::RegularFile,
            ));
        }
    }

    #[test]
    fn filtered_listing_tolerates_excluded_disappearance_and_refuses_selected_disappearance() {
        let (temporary, _root, flat) = root_and_flat();
        let keep = temporary.path().join("flat/keep.json");
        let scratch = temporary.path().join("flat/scratch.tmp");
        fs::write(&keep, b"keep").unwrap();
        fs::write(&scratch, b"tmp").unwrap();

        let scratch_to_remove = scratch.clone();
        let (result, fired) = run_with_flat_directory_entry_hook(
            FlatDirectoryTestPrimitive::BeforeEntrySelection,
            OsStr::new("scratch.tmp"),
            move || fs::remove_file(&scratch_to_remove).unwrap(),
            || list_flat_directory_matching(&flat, 8, |name| name == OsStr::new("keep.json")),
        );
        assert!(fired);
        let entries = result.unwrap().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "keep.json");

        let keep_to_remove = keep.clone();
        let (result, fired) = run_with_flat_directory_entry_hook(
            FlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("keep.json"),
            move || fs::remove_file(&keep_to_remove).unwrap(),
            || list_flat_directory_matching(&flat, 8, |name| name == OsStr::new("keep.json")),
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::EnumerationChanged { .. })
        ));
    }

    #[test]
    fn checked_listing_tolerates_unselected_regular_disappearance_and_refuses_selected_or_symlink()
    {
        let (temporary, _root, flat) = root_and_flat();
        let keep = temporary.path().join("flat/screen.jsonl");
        let scratch = temporary.path().join("flat/scratch.tmp");
        fs::write(&keep, b"screen").unwrap();
        fs::write(&scratch, b"tmp").unwrap();

        // 1. Unselected regular file unlinked at BeforeEntryStat is skipped cleanly.
        let scratch_to_remove = scratch.clone();
        let (result, fired) = run_with_flat_directory_entry_hook(
            FlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("scratch.tmp"),
            move || fs::remove_file(&scratch_to_remove).unwrap(),
            || {
                list_flat_directory_checked(
                    &flat,
                    8,
                    |name| name == OsStr::new("screen.jsonl"),
                    UnmatchedEntryPolicy::InspectToleratingDisappearance,
                )
            },
        );
        assert!(fired);
        let entries = result.unwrap().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "screen.jsonl");

        // 2. Selected entry unlinked at BeforeEntryStat still fails closed.
        let keep_to_remove = keep.clone();
        let (result, fired) = run_with_flat_directory_entry_hook(
            FlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("screen.jsonl"),
            move || fs::remove_file(&keep_to_remove).unwrap(),
            || {
                list_flat_directory_checked(
                    &flat,
                    8,
                    |name| name == OsStr::new("screen.jsonl"),
                    UnmatchedEntryPolicy::InspectToleratingDisappearance,
                )
            },
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::EnumerationChanged { .. })
        ));

        // 3. Surviving unselected symlink is still returned with Symlink kind so callers refuse it.
        let alias = temporary.path().join("flat/alias");
        symlink("missing", &alias).unwrap();
        let entries = list_flat_directory_checked(
            &flat,
            8,
            |name| name == OsStr::new("screen.jsonl"),
            UnmatchedEntryPolicy::InspectToleratingDisappearance,
        )
        .unwrap()
        .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "alias");
        assert_eq!(entries[0].kind, JournalEntryKind::Symlink);

        // 4. Unselected symlink unlinked at BeforeEntryStat fails closed.
        let alias_to_remove = alias.clone();
        let (result, fired) = run_with_flat_directory_entry_hook(
            FlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("alias"),
            move || fs::remove_file(&alias_to_remove).unwrap(),
            || {
                list_flat_directory_checked(
                    &flat,
                    8,
                    |name| name == OsStr::new("screen.jsonl"),
                    UnmatchedEntryPolicy::InspectToleratingDisappearance,
                )
            },
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::EnumerationChanged { .. })
        ));

        // 5. Unselected symlink swapped for a regular file at BeforeEntryStat fails closed.
        symlink("missing", &alias).unwrap();
        let alias_to_replace = alias.clone();
        let (result, fired) = run_with_flat_directory_entry_hook(
            FlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("alias"),
            move || {
                fs::remove_file(&alias_to_replace).unwrap();
                fs::write(&alias_to_replace, b"now-regular").unwrap();
            },
            || {
                list_flat_directory_checked(
                    &flat,
                    8,
                    |name| name == OsStr::new("screen.jsonl"),
                    UnmatchedEntryPolicy::InspectToleratingDisappearance,
                )
            },
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::EnumerationChanged { .. })
        ));
    }

    #[test]
    fn listing_entry_disappearance_is_one_error_not_a_partial_listing() {
        let (temporary, _root, flat) = root_and_flat();
        let entry = temporary.path().join("flat/entry");
        fs::write(&entry, b"entry").unwrap();
        let (result, fired) = run_with_flat_directory_hook(
            FlatDirectoryTestPrimitive::BeforeEntryStat,
            move || fs::remove_file(&entry).unwrap(),
            || list_flat_directory(&flat, 1),
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::EnumerationChanged { .. })
        ));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn listing_round_trips_non_utf8_names_without_loss() {
        let (temporary, _root, flat) = root_and_flat();
        let name = OsString::from_vec(b"entry-\xff".to_vec());
        fs::write(temporary.path().join("flat").join(&name), b"entry").unwrap();
        let entries = list_flat_directory(&flat, 1).unwrap().unwrap();
        assert_eq!(entries[0].name.as_bytes(), name.as_bytes());
    }

    #[test]
    fn observed_read_returns_exact_bytes_and_loops_for_short_reads() {
        let (temporary, _root, flat) = root_and_flat();
        fs::write(temporary.path().join("flat/record"), b"bytes").unwrap();
        let observed = read_observed_file(&flat, OsStr::new("record"))
            .unwrap()
            .unwrap();
        assert_eq!(observed.bytes, b"bytes");
        assert_eq!(observed.entry.kind, JournalEntryKind::RegularFile);

        let mut reader = ShortReader::new(b"short-read".to_vec(), 2);
        let mut bytes = vec![0; 10];
        read_exact(&mut reader, &mut bytes).unwrap();
        assert_eq!(bytes, b"short-read");
    }

    #[test]
    fn observed_root_read_is_direct_no_follow_and_bounded() {
        let temporary = TempDir::new();
        let record = temporary.path().join("record");
        fs::write(&record, b"bytes").unwrap();
        let root = JournalRoot::open(temporary.path()).unwrap();
        assert_eq!(
            read_observed_root_file_bounded(&root, OsStr::new("record"), 5)
                .unwrap()
                .expect("record")
                .bytes,
            b"bytes"
        );
        assert!(matches!(
            read_observed_root_file_bounded(&root, OsStr::new("record"), 4),
            Err(FlatDirectoryError::SizeLimitExceeded { .. })
        ));
        symlink(&record, temporary.path().join("link")).unwrap();
        assert!(matches!(
            read_observed_root_file_bounded(&root, OsStr::new("link"), 5),
            Err(FlatDirectoryError::NotRegular { .. })
        ));
    }

    #[test]
    fn checked_identifier_accepts_a_valid_value() {
        assert_eq!(
            checked_identifier(7_i32, "read test identity", Path::new("entry")).unwrap(),
            7
        );
    }

    #[test]
    fn bounded_observed_read_enforces_the_post_open_size_limit() {
        let (temporary, _root, flat) = root_and_flat();
        let entry = temporary.path().join("flat/record");
        let exact = vec![b'x'; 16 * 1024];
        fs::write(&entry, &exact).unwrap();
        assert_eq!(
            read_observed_file_bounded(&flat, OsStr::new("record"), exact.len())
                .unwrap()
                .expect("exact limit reads")
                .bytes,
            exact
        );

        let over_limit = (16 * 1024) + 1;
        fs::write(&entry, vec![b'y'; over_limit]).unwrap();
        assert!(matches!(
            read_observed_file_bounded(&flat, OsStr::new("record"), 16 * 1024),
            Err(FlatDirectoryError::SizeLimitExceeded {
                kind: JournalEntryKind::RegularFile,
                size,
                limit: 16_384,
                ..
            }) if size == over_limit as u64
        ));

        fs::write(&entry, b"small").unwrap();
        let replacement = entry.clone();
        let (result, fired) = run_with_flat_directory_hook(
            FlatDirectoryTestPrimitive::BeforeObservedFileOpen,
            move || fs::write(replacement, vec![b'z'; over_limit]).unwrap(),
            || read_observed_file_bounded(&flat, OsStr::new("record"), 16 * 1024),
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::SizeLimitExceeded {
                kind: JournalEntryKind::RegularFile,
                size,
                limit: 16_384,
                ..
            }) if size == over_limit as u64
        ));
        assert_eq!(
            read_observed_file_bounded(&flat, OsStr::new("missing"), 16 * 1024).unwrap(),
            None
        );
    }

    #[test]
    fn checked_identifier_rejects_an_out_of_range_value() {
        let error =
            checked_identifier(-1_i32, "read test identity", Path::new("entry")).unwrap_err();
        match error {
            FlatDirectoryError::Io {
                operation,
                path,
                source,
            } => {
                assert_eq!(operation, "read test identity");
                assert_eq!(path, Path::new("entry"));
                assert_eq!(source.kind(), io::ErrorKind::InvalidData);
                assert_eq!(source.to_string(), "identity value out of range");
            }
            error => panic!("expected identity conversion error, got {error:?}"),
        }
    }

    #[test]
    fn observed_read_round_trips_native_mtime_exactly() {
        let (temporary, _root, flat) = root_and_flat();
        let entry_path = temporary.path().join("flat/record");
        fs::write(&entry_path, b"record").unwrap();
        let seconds = 1_700_000_001;
        let nanoseconds = 123_456_789;
        let modified = UNIX_EPOCH + Duration::new(seconds, nanoseconds);
        File::options()
            .write(true)
            .open(&entry_path)
            .unwrap()
            .set_times(FileTimes::new().set_modified(modified))
            .unwrap();

        let observed = read_observed_file(&flat, OsStr::new("record"))
            .unwrap()
            .unwrap();
        let expected_mtime = NativeMtime {
            seconds: seconds.try_into().unwrap(),
            nanoseconds: nanoseconds.into(),
        };
        assert_eq!(observed.entry.mtime, expected_mtime);
    }

    #[test]
    fn observed_read_rejects_early_eof_and_growth_after_initial_stat() {
        let (temporary, _root, flat) = root_and_flat();
        let entry = temporary.path().join("flat/record");
        fs::write(&entry, b"old").unwrap();
        let truncate = entry.clone();
        let (result, fired) = run_with_flat_directory_hook(
            FlatDirectoryTestPrimitive::AfterObservedFileStat,
            move || fs::write(truncate, b"").unwrap(),
            || read_observed_file(&flat, OsStr::new("record")),
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::IdentityChanged { .. })
        ));

        fs::write(&entry, b"old").unwrap();
        let grow = entry.clone();
        let (result, fired) = run_with_flat_directory_hook(
            FlatDirectoryTestPrimitive::AfterObservedFileStat,
            move || fs::write(grow, b"newer").unwrap(),
            || read_observed_file(&flat, OsStr::new("record")),
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::IdentityChanged { .. })
        ));
    }

    #[test]
    fn observed_read_refuses_every_supported_non_regular_kind() {
        let (temporary, _root, flat) = root_and_flat();
        let parent = temporary.path().join("flat");
        fs::write(parent.join("target"), b"target").unwrap();
        symlink("target", parent.join("link")).unwrap();
        mkfifo(&parent.join("fifo"), Mode::S_IRUSR | Mode::S_IWUSR).unwrap();
        fs::create_dir(parent.join("directory")).unwrap();
        for name in ["link", "fifo", "directory"] {
            assert!(matches!(
                read_observed_file(&flat, OsStr::new(name)),
                Err(FlatDirectoryError::NotRegular { .. })
            ));
        }
    }

    #[test]
    fn observed_read_refuses_a_regular_leaf_replaced_before_open() {
        let (temporary, _root, flat) = root_and_flat();
        let entry = temporary.path().join("flat/record");
        fs::write(&entry, b"regular").unwrap();
        let replacement = entry.clone();
        let (result, fired) = run_with_flat_directory_hook(
            FlatDirectoryTestPrimitive::BeforeObservedFileOpen,
            move || {
                fs::remove_file(&replacement).unwrap();
                fs::create_dir(&replacement).unwrap();
            },
            || read_observed_file(&flat, OsStr::new("record")),
        );
        assert!(fired);
        assert!(matches!(result, Err(FlatDirectoryError::NotRegular { .. })));
    }

    #[test]
    fn stable_comparison_includes_identity_but_excludes_atime_and_ctime() {
        let entry = FlatDirectoryEntry {
            name: OsString::from("entry"),
            kind: JournalEntryKind::RegularFile,
            device: 1,
            inode: 2,
            size: 3,
            mtime: NativeMtime {
                seconds: 4,
                nanoseconds: 5,
            },
        };
        let same_bytes_new_inode = FlatDirectoryEntry {
            inode: 6,
            ..entry.clone()
        };
        assert!(!same_entry_metadata(&entry, &same_bytes_new_inode));

        // `FlatDirectoryEntry` intentionally has no atime or ctime field, so
        // equal exposed stable fields remain equal when only either changes.
        assert!(same_entry_metadata(&entry, &entry.clone()));
    }

    #[test]
    fn observed_read_refuses_the_full_portable_leaf_name_matrix_before_io() {
        let (_temporary, _root, flat) = root_and_flat();
        let over_limit = "a".repeat(256);
        let invalid = [
            OsString::from(""),
            OsString::from("a/b"),
            OsString::from(r"a\b"),
            OsString::from("."),
            OsString::from(".."),
            OsString::from("trailing."),
            OsString::from("trailing "),
            OsString::from("CON"),
            OsString::from(over_limit),
            OsString::from_vec(b"embedded\0nul".to_vec()),
        ];
        for name in invalid {
            assert!(matches!(
                read_observed_file(&flat, &name),
                Err(FlatDirectoryError::InvalidName { .. })
            ));
        }
    }

    struct ShortReader {
        chunks: VecDeque<u8>,
        maximum: usize,
    }

    impl ShortReader {
        fn new(bytes: Vec<u8>, maximum: usize) -> Self {
            Self {
                chunks: bytes.into(),
                maximum,
            }
        }
    }

    impl Read for ShortReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let count = buffer.len().min(self.maximum).min(self.chunks.len());
            for destination in &mut buffer[..count] {
                *destination = self.chunks.pop_front().expect("count bounds chunks");
            }
            Ok(count)
        }
    }
}
