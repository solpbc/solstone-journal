// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded no-follow access to one direct Windows directory.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Read};
use std::mem::{offset_of, size_of};
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::{AsHandle, AsRawHandle, BorrowedHandle, OwnedHandle};
use std::path::{Path, PathBuf};

use windows_sys::Wdk::Storage::FileSystem::{
    FILE_DIRECTORY_FILE, FILE_INFORMATION_CLASS, FILE_OPEN, FILE_OPEN_FOR_BACKUP_INTENT,
    FILE_OPEN_IF, FILE_OPEN_REPARSE_POINT, FILE_SYNCHRONOUS_IO_NONALERT,
    FileFullDirectoryInformation, FileIdExtdDirectoryInformation, NtQueryDirectoryFile,
};
use windows_sys::Win32::Foundation::{
    ERROR_DIRECTORY, ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_FILES, ERROR_PATH_NOT_FOUND, GENERIC_READ,
    GENERIC_WRITE, RtlNtStatusToDosError, STATUS_SUCCESS,
};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_ATTRIBUTE_TAG_INFO, FILE_DISPOSITION_INFO, FILE_FULL_DIR_INFO, FILE_ID_EXTD_DIR_INFO,
    FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_TRAVERSE, FILE_TYPE_DISK,
    FileAttributeTagInfo, FileDispositionInfo, GetFileInformationByHandle,
    GetFileInformationByHandleEx, GetFileType, SYNCHRONIZE, SetFileInformationByHandle,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_POSIX_SEMANTICS, FILE_DISPOSITION_INFO_EX,
    FileDispositionInfoEx,
};
use windows_sys::Win32::System::IO::IO_STATUS_BLOCK;

use crate::errors::FlatDirectoryError;
use crate::journal_root::JournalEntryKind;
use crate::name_admission::{NameAdmissionReason, check_portable_component};
use crate::observation::{
    FileObservation, FlatDirectoryEntry, NativeMtime, UnmatchedEntryPolicy, same_entry_metadata,
};
use crate::windows_identity::{WindowsFileIdentity, file_identity, file_link_count};
use crate::windows_ntcreate::{
    nt_create_relative, nt_create_relative_exact, nt_create_relative_share_read,
};

const DIRECTORY_BUFFER_BYTES: usize = 64 * 1024;
const WINDOWS_TO_UNIX_EPOCH_100NS: i128 = 116_444_736_000_000_000;
const HUNDRED_NANOSECONDS_PER_SECOND: i128 = 10_000_000;

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WindowsFlatDirectoryTestPrimitive {
    BeforeEntrySelection,
    BeforeEntryStat,
}

#[cfg(test)]
struct WindowsFlatDirectoryTestHook {
    primitive: WindowsFlatDirectoryTestPrimitive,
    entry_name: Option<OsString>,
    callback: Box<dyn FnOnce()>,
}

#[cfg(test)]
thread_local! {
    static WINDOWS_FLAT_DIRECTORY_TEST_HOOK: std::cell::RefCell<Option<WindowsFlatDirectoryTestHook>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(test)]
struct WindowsFlatDirectoryHookReset;

#[cfg(test)]
impl Drop for WindowsFlatDirectoryHookReset {
    fn drop(&mut self) {
        WINDOWS_FLAT_DIRECTORY_TEST_HOOK.with(|hook| {
            let _ = hook.borrow_mut().take();
        });
    }
}

#[cfg(test)]
fn run_with_windows_flat_directory_entry_hook<T>(
    primitive: WindowsFlatDirectoryTestPrimitive,
    entry_name: impl AsRef<OsStr>,
    callback: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> (T, bool) {
    WINDOWS_FLAT_DIRECTORY_TEST_HOOK.with(|hook| {
        assert!(
            hook.borrow().is_none(),
            "windows flat-directory test hook is already active"
        );
        *hook.borrow_mut() = Some(WindowsFlatDirectoryTestHook {
            primitive,
            entry_name: Some(entry_name.as_ref().to_os_string()),
            callback: Box::new(callback),
        });
    });
    let _reset = WindowsFlatDirectoryHookReset;
    let result = op();
    let callback = WINDOWS_FLAT_DIRECTORY_TEST_HOOK.with(|hook| hook.borrow_mut().take());
    (result, callback.is_none())
}

#[cfg(test)]
pub(crate) fn before_removal_open(name: &OsStr) {
    windows_flat_directory_test_hook(WindowsFlatDirectoryTestPrimitive::BeforeEntryStat, name);
}

#[cfg(test)]
fn windows_flat_directory_test_hook(
    primitive: WindowsFlatDirectoryTestPrimitive,
    entry_name: &OsStr,
) {
    let callback = WINDOWS_FLAT_DIRECTORY_TEST_HOOK.with(|hook| {
        let mut hook = hook.borrow_mut();
        if hook.as_ref().is_some_and(|candidate| {
            candidate.primitive == primitive
                && candidate
                    .entry_name
                    .as_deref()
                    .is_none_or(|target| target == entry_name)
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
fn windows_flat_directory_test_hook(_primitive: (), _entry_name: &OsStr) {}

/// An acquired Windows directory for direct-entry operations only.
pub struct WindowsFlatDirectory {
    directory: OwnedHandle,
    identity: WindowsFileIdentity,
    diagnostic_path: PathBuf,
}

impl WindowsFlatDirectory {
    fn revalidate(&self) -> Result<(), FlatDirectoryError> {
        let attributes = attribute_tag(self.directory.as_raw_handle(), &self.diagnostic_path)?;
        if !is_directory(attributes) {
            return Err(FlatDirectoryError::NotDirectory {
                path: self.diagnostic_path.clone(),
            });
        }
        if is_reparse_point(attributes) {
            return Err(FlatDirectoryError::SymlinkRefused {
                path: self.diagnostic_path.clone(),
            });
        }
        if entry_identity(self.directory.as_raw_handle(), &self.diagnostic_path)? != self.identity {
            return Err(FlatDirectoryError::IdentityChanged {
                path: self.diagnostic_path.clone(),
            });
        }
        Ok(())
    }

    fn diagnostic_entry(&self, name: &OsStr) -> PathBuf {
        self.diagnostic_path.join(name)
    }

    pub fn open_child_bound(&self, name: &OsStr) -> Result<Option<Self>, FlatDirectoryError> {
        open_windows_flat_directory_bound(self, name, self.diagnostic_path())
    }

    pub fn create_child_bound(&self, name: &OsStr) -> Result<Self, FlatDirectoryError> {
        create_or_open_windows_flat_directory_bound(self, name, self.diagnostic_path())
    }

    /// Revalidate the retained directory before a descriptor-relative operation.
    pub fn revalidate_bound(&self) -> Result<(), FlatDirectoryError> {
        self.revalidate()
    }

    /// Full identity captured when this directory was bound.
    pub const fn identity(&self) -> WindowsFileIdentity {
        self.identity
    }

    /// Compare this retained directory with the flat listing's identity representation.
    pub fn matches_entry(&self, entry: &FlatDirectoryEntry) -> bool {
        entry.kind == JournalEntryKind::Directory
            && self.identity.volume_serial() == entry.device
            && self.identity.folded_file_id() == entry.inode
    }

    /// The bound directory's identity, comparable with a media directory's.
    pub fn object_identity(&self) -> crate::journal_root::ObjectIdentity {
        crate::journal_root::ObjectIdentity::from_volume_and_file_id(
            self.identity.volume_serial(),
            self.identity.file_id(),
        )
    }

    /// Retained directory handle used as the authority for relative operations.
    #[allow(
        dead_code,
        reason = "retained for generic capability-bound file operations"
    )]
    pub(crate) fn handle(&self) -> &OwnedHandle {
        &self.directory
    }

    /// Diagnostic path only; it is never authority for a child operation.
    #[allow(
        dead_code,
        reason = "retained for generic capability-bound file operations"
    )]
    pub(crate) fn diagnostic_path(&self) -> &Path {
        &self.diagnostic_path
    }

    /// Diagnostic path for one direct child.
    #[allow(
        dead_code,
        reason = "retained for generic capability-bound file operations"
    )]
    pub(crate) fn diagnostic_entry_path(&self, name: &OsStr) -> PathBuf {
        self.diagnostic_entry(name)
    }
}

/// Validate an already-opened child as a direct regular non-reparse file.
#[allow(
    dead_code,
    reason = "retained for generic capability-bound file operations"
)]
pub(crate) fn validate_windows_regular_handle(
    handle: std::os::windows::io::RawHandle,
    path: &Path,
) -> Result<WindowsFileIdentity, FlatDirectoryError> {
    let attributes = attribute_tag(handle, path)?;
    if is_reparse_point(attributes) {
        return Err(FlatDirectoryError::SymlinkRefused {
            path: path.to_path_buf(),
        });
    }
    if is_directory(attributes) {
        return Err(FlatDirectoryError::NotRegular {
            path: path.to_path_buf(),
        });
    }
    let file_type = {
        // SAFETY: `handle` remains valid for the synchronous type query.
        #[allow(unsafe_code)]
        unsafe {
            GetFileType(handle)
        }
    };
    if file_type != FILE_TYPE_DISK {
        return Err(FlatDirectoryError::NotRegular {
            path: path.to_path_buf(),
        });
    }
    entry_identity(handle, path)
}

impl AsHandle for WindowsFlatDirectory {
    fn as_handle(&self) -> BorrowedHandle<'_> {
        self.directory.as_handle()
    }
}

/// Create or accept one direct portable child directory beneath a bound parent.
pub fn create_or_open_windows_flat_directory_bound(
    parent: &impl AsHandle,
    name: &OsStr,
    parent_diagnostic: &Path,
) -> Result<WindowsFlatDirectory, FlatDirectoryError> {
    open_windows_flat_directory(parent, name, parent_diagnostic, FILE_OPEN_IF)?.ok_or_else(|| {
        FlatDirectoryError::EnumerationChanged {
            path: parent_diagnostic.join(name),
        }
    })
}

/// Open one direct portable child directory beneath a bound parent without creating it.
pub fn open_windows_flat_directory_bound(
    parent: &impl AsHandle,
    name: &OsStr,
    parent_diagnostic: &Path,
) -> Result<Option<WindowsFlatDirectory>, FlatDirectoryError> {
    open_windows_flat_directory(parent, name, parent_diagnostic, FILE_OPEN)
}

/// Open one direct regular non-reparse child beneath an already-bound parent.
///
/// The caller owns the lifetime and revalidation of `parent`; this function
/// obtains the child through that retained handle, never through its diagnostic
/// pathname. A missing child is `Ok(None)`.
pub fn open_windows_regular_file_from_bound_parent(
    parent: &impl AsHandle,
    name: &OsStr,
    parent_diagnostic: &Path,
) -> Result<Option<File>, FlatDirectoryError> {
    let name = validate_portable_name(name)?;
    let path = parent_diagnostic.join(&name);
    let handle = match open_relative(
        parent.as_handle().as_raw_handle(),
        &name,
        FILE_READ_ATTRIBUTES | FILE_READ_DATA,
        0,
        &path,
        FILE_OPEN,
    ) {
        Ok(handle) => handle,
        Err(FlatDirectoryError::Io { source, .. })
            if matches!(
                source.raw_os_error(),
                Some(code)
                    if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32
            ) =>
        {
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    validate_windows_regular_handle(handle.as_raw_handle(), &path)?;
    Ok(Some(File::from(handle)))
}

/// Create or open one direct regular file for a held append and file flush.
/// Competing writes and replacement are excluded while the handle is retained.
pub fn create_or_open_windows_append_file_bound(
    parent: &impl AsHandle,
    name: &OsStr,
    parent_diagnostic: &Path,
) -> Result<File, FlatDirectoryError> {
    let name = validate_portable_name(name)?;
    let path = parent_diagnostic.join(&name);
    let failure = |source| FlatDirectoryError::Io {
        operation: "open direct writable file",
        path: path.clone(),
        source,
    };
    let handle = nt_create_relative_share_read(
        parent.as_handle().as_raw_handle(),
        &name,
        GENERIC_READ | GENERIC_WRITE | SYNCHRONIZE,
        FILE_OPEN_IF,
        FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT | FILE_OPEN_FOR_BACKUP_INTENT,
    )
    .map_err(failure)?;
    validate_windows_regular_handle(handle.as_raw_handle(), &path)?;
    if file_link_count(handle.as_raw_handle()).map_err(failure)? != 1 {
        return Err(failure(io::Error::new(
            io::ErrorKind::InvalidData,
            "writable file has multiple links",
        )));
    }
    Ok(File::from(handle))
}

fn tolerate_windows_unmatched_disappearance(
    selected: bool,
    unmatched: UnmatchedEntryPolicy,
    listed_attributes: u32,
) -> bool {
    !selected
        && matches!(
            unmatched,
            UnmatchedEntryPolicy::InspectToleratingDisappearance
        )
        && (listed_attributes & FILE_ATTRIBUTE_REPARSE_POINT == 0)
}

fn tolerate_windows_unmatched_replacement(
    selected: bool,
    unmatched: UnmatchedEntryPolicy,
    listed_attributes: u32,
    observed_kind: JournalEntryKind,
) -> bool {
    !selected
        && matches!(
            unmatched,
            UnmatchedEntryPolicy::InspectToleratingDisappearance
        )
        && (listed_attributes & FILE_ATTRIBUTE_REPARSE_POINT == 0)
        && matches!(
            observed_kind,
            JournalEntryKind::RegularFile | JournalEntryKind::Directory
        )
}

fn is_windows_not_found(error: &FlatDirectoryError) -> bool {
    matches!(
        error,
        FlatDirectoryError::Io { source, .. }
            if matches!(
                source.raw_os_error(),
                Some(code)
                    if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32
            )
    )
}

/// List direct entries, returning `None` instead of a partial list above `maximum`.
pub fn list_windows_flat_directory(
    directory: &WindowsFlatDirectory,
    maximum: usize,
) -> Result<Option<Vec<FlatDirectoryEntry>>, FlatDirectoryError> {
    Ok(list_with_identities(directory, maximum)?.map(|v| v.into_iter().map(|e| e.entry).collect()))
}

/// One direct entry with the complete identity verified against the listing.
pub struct IdentifiedEntry {
    pub entry: FlatDirectoryEntry,
    pub identity: WindowsFileIdentity,
}

/// Preserve the full IDs from enumeration for conditional removal.
pub fn list_with_identities(
    directory: &WindowsFlatDirectory,
    maximum: usize,
) -> Result<Option<Vec<IdentifiedEntry>>, FlatDirectoryError> {
    list_matching_with_identities(directory, maximum, |_| true)
}

/// Preserve full IDs for selected names only. Count all names against the bound.
pub fn list_matching_with_identities(
    directory: &WindowsFlatDirectory,
    maximum: usize,
    include: impl Fn(&OsStr) -> bool,
) -> Result<Option<Vec<IdentifiedEntry>>, FlatDirectoryError> {
    list_windows_flat_directory_checked_with_identities(
        directory,
        maximum,
        include,
        UnmatchedEntryPolicy::Skip,
    )
}

/// Select names before inspecting their metadata. The bound still counts every
/// listed name, and selected entries retain the strict disappearance refusal.
pub fn list_windows_flat_directory_matching(
    directory: &WindowsFlatDirectory,
    maximum: usize,
    include: impl Fn(&OsStr) -> bool,
) -> Result<Option<Vec<FlatDirectoryEntry>>, FlatDirectoryError> {
    list_windows_flat_directory_checked(directory, maximum, include, UnmatchedEntryPolicy::Skip)
}

/// List direct entries under an explicit policy for entries not matched by
/// `strict`. The bound counts every listed name, and matched entries always
/// fail closed on concurrent disappearance or replacement.
pub fn list_windows_flat_directory_checked(
    directory: &WindowsFlatDirectory,
    maximum: usize,
    strict: impl Fn(&OsStr) -> bool,
    unmatched: UnmatchedEntryPolicy,
) -> Result<Option<Vec<FlatDirectoryEntry>>, FlatDirectoryError> {
    Ok(
        list_windows_flat_directory_checked_with_identities(directory, maximum, strict, unmatched)?
            .map(|v| v.into_iter().map(|e| e.entry).collect()),
    )
}

fn list_windows_flat_directory_checked_with_identities(
    directory: &WindowsFlatDirectory,
    maximum: usize,
    strict: impl Fn(&OsStr) -> bool,
    unmatched: UnmatchedEntryPolicy,
) -> Result<Option<Vec<IdentifiedEntry>>, FlatDirectoryError> {
    directory.revalidate()?;
    let Some(listed) = list_directory_bounded_with_encoding(
        directory.directory.as_raw_handle(),
        &directory.diagnostic_path,
        maximum,
        false,
    )?
    else {
        return Ok(None);
    };
    let mut entries = Vec::new();
    for listed in listed {
        #[cfg(test)]
        windows_flat_directory_test_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntrySelection,
            &listed.name,
        );
        #[cfg(not(test))]
        windows_flat_directory_test_hook((), &listed.name);
        let selected = strict(&listed.name);
        if !selected && matches!(unmatched, UnmatchedEntryPolicy::Skip) {
            continue;
        }
        #[cfg(test)]
        windows_flat_directory_test_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            &listed.name,
        );
        #[cfg(not(test))]
        windows_flat_directory_test_hook((), &listed.name);
        let name = validate_portable_name(&listed.name)?;
        let path = directory.diagnostic_entry(&name);
        let handle = match open_relative(
            directory.directory.as_raw_handle(),
            &name,
            FILE_READ_ATTRIBUTES,
            0,
            &path,
            FILE_OPEN,
        ) {
            Ok(handle) => handle,
            Err(error) if is_windows_not_found(&error) => {
                if tolerate_windows_unmatched_disappearance(
                    selected,
                    unmatched,
                    listed.file_attributes,
                ) {
                    continue;
                }
                return Err(FlatDirectoryError::EnumerationChanged { path });
            }
            Err(error) => return Err(error),
        };
        let entry = entry_from_handle(name, handle.as_raw_handle(), &path)?;
        let identity = entry_identity(handle.as_raw_handle(), &path)?;
        if identity.file_id() != listed.file_id
            && !tolerate_windows_unmatched_replacement(
                selected,
                unmatched,
                listed.file_attributes,
                entry.kind,
            )
        {
            return Err(FlatDirectoryError::EnumerationChanged { path });
        }
        entries.push(IdentifiedEntry { entry, identity });
    }
    directory.revalidate()?;
    entries.sort_by(|left, right| left.entry.name.cmp(&right.entry.name));
    Ok(Some(entries))
}

/// Stream selected native entries, retaining only one native enumeration buffer.
pub(crate) fn visit_windows_flat_directory_matching(
    directory: &WindowsFlatDirectory,
    include: impl Fn(&OsStr) -> bool,
    mut visit: impl FnMut(FlatDirectoryEntry) -> Result<(), FlatDirectoryError>,
) -> Result<(), FlatDirectoryError> {
    directory.revalidate()?;
    visit_directory(
        directory.directory.as_raw_handle(),
        &directory.diagnostic_path,
        true,
        |listed| {
            if !include(&listed.name) {
                return Ok(());
            }
            let name = validate_portable_name(&listed.name)?;
            let path = directory.diagnostic_entry(&name);
            let handle = open_relative(
                directory.directory.as_raw_handle(),
                &name,
                FILE_READ_ATTRIBUTES,
                0,
                &path,
                FILE_OPEN,
            )?;
            let entry = entry_from_handle(name, handle.as_raw_handle(), &path)?;
            if entry_identity(handle.as_raw_handle(), &path)?.file_id() != listed.file_id {
                return Err(FlatDirectoryError::EnumerationChanged { path });
            }
            visit(entry)
        },
    )?;
    directory.revalidate()
}

pub(crate) struct WindowsNativeListed {
    pub entry: FlatDirectoryEntry,
    pub directory: Option<WindowsFlatDirectory>,
}

pub(crate) fn list_windows_native_entries(
    directory: &WindowsFlatDirectory,
    maximum: usize,
    retain_directories: bool,
    after_enumeration: crate::cortex_use::census::CortexCensusPrimitive,
    before_directory_open: Option<crate::cortex_use::census::CortexCensusPrimitive>,
    enumeration_stage: crate::cortex_use::census::CortexCensusStage,
) -> Result<Option<Vec<WindowsNativeListed>>, crate::cortex_use::census::CortexCensusError> {
    use crate::cortex_use::census::{CortexCensusStage, checkpoint, map_listing};
    directory
        .revalidate()
        .map_err(|error| map_listing(enumeration_stage, error))?;
    let mut listed = list_directory(
        directory.directory.as_raw_handle(),
        &directory.diagnostic_path,
        true,
    )
    .map_err(|error| map_listing(enumeration_stage, error))?;
    if listed.len() > maximum {
        return Ok(None);
    }
    checkpoint(after_enumeration)?;
    listed.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    let mut entries = Vec::new();
    for listed in listed {
        let path = directory.diagnostic_entry(&listed.name);
        let handle = match open_relative_exact(
            directory.directory.as_raw_handle(),
            &listed.name,
            FILE_READ_ATTRIBUTES,
            0,
            &path,
            FILE_OPEN,
        ) {
            Ok(handle) => handle,
            Err(FlatDirectoryError::Io { source, .. })
                if matches!(
                    source.raw_os_error(),
                    Some(code)
                        if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32
                ) =>
            {
                return Err(map_listing(
                    enumeration_stage,
                    FlatDirectoryError::EnumerationChanged { path },
                ));
            }
            Err(error) => return Err(map_listing(enumeration_stage, error)),
        };
        let entry = entry_from_handle(listed.name.clone(), handle.as_raw_handle(), &path)
            .map_err(|error| map_listing(enumeration_stage, error))?;
        let identity = entry_identity(handle.as_raw_handle(), &path)
            .map_err(|error| map_listing(enumeration_stage, error))?;
        if identity.file_id() != listed.file_id {
            return Err(map_listing(
                enumeration_stage,
                FlatDirectoryError::EnumerationChanged { path },
            ));
        }
        let child = if retain_directories && entry.kind == JournalEntryKind::Directory {
            if let Some(primitive) = before_directory_open {
                checkpoint(primitive)?;
            }
            let retained = open_relative_exact(
                directory.directory.as_raw_handle(),
                &listed.name,
                FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | FILE_TRAVERSE,
                FILE_DIRECTORY_FILE | FILE_OPEN_FOR_BACKUP_INTENT,
                &path,
                FILE_OPEN,
            )
            .map_err(|error| map_listing(CortexCensusStage::TalentOpen, error))?;
            let retained_identity = entry_identity(retained.as_raw_handle(), &path)
                .map_err(|error| map_listing(CortexCensusStage::TalentOpen, error))?;
            if retained_identity != identity {
                return Err(map_listing(
                    CortexCensusStage::TalentOpen,
                    FlatDirectoryError::IdentityChanged { path },
                ));
            }
            Some(WindowsFlatDirectory {
                directory: retained,
                identity: retained_identity,
                diagnostic_path: path,
            })
        } else {
            None
        };
        entries.push(WindowsNativeListed {
            entry,
            directory: child,
        });
    }
    Ok(Some(entries))
}

pub(crate) fn native_child_directory_identity(
    parent: &WindowsFlatDirectory,
    name: &OsStr,
) -> Result<Option<WindowsFileIdentity>, FlatDirectoryError> {
    let path = parent.diagnostic_entry(name);
    let handle = match open_relative_exact(
        parent.directory.as_raw_handle(),
        name,
        FILE_READ_ATTRIBUTES,
        0,
        &path,
        FILE_OPEN,
    ) {
        Ok(handle) => handle,
        Err(FlatDirectoryError::Io { source, .. })
            if matches!(
                source.raw_os_error(),
                Some(code)
                    if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32
            ) =>
        {
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    let attributes = attribute_tag(handle.as_raw_handle(), &path)?;
    if !is_directory(attributes) || is_reparse_point(attributes) {
        return Ok(None);
    }
    Ok(Some(entry_identity(handle.as_raw_handle(), &path)?))
}

/// Delete one direct regular file only while it is the exact observed object
/// holding the observed bytes. The handle shares reading only, so nothing can
/// write or rename it between verification and the delete, and the delete goes
/// through that verified handle with POSIX semantics where the filesystem
/// allows, so the name is gone when this returns even if another reader still
/// has it open. Windows has no directory flush, so success is
/// `RemovedUnflushed`; the caller confirms the name is gone. Any refusal leaves
/// the entry untouched.
pub fn remove_windows_observed_file_bounded(
    directory: &WindowsFlatDirectory,
    name: &OsStr,
    observed: &FileObservation,
    limit: usize,
) -> Result<crate::errors::ClaimRemovalOutcome, crate::errors::ClaimRemovalError> {
    use crate::errors::{ClaimRemovalError, ClaimRemovalOutcome};
    let preflight = |source| ClaimRemovalError::Preflight { source };
    let name = validate_portable_name(name).map_err(preflight)?;
    if observed.entry.name != name {
        return Err(ClaimRemovalError::ObservationNameMismatch {
            original: name,
            observed: observed.entry.name.clone(),
        });
    }
    directory.revalidate().map_err(preflight)?;
    let path = directory.diagnostic_entry(&name);
    let changed = || preflight(FlatDirectoryError::IdentityChanged { path: path.clone() });
    let handle = nt_create_relative_share_read(
        directory.directory.as_raw_handle(),
        &name,
        DELETE | FILE_READ_ATTRIBUTES | FILE_READ_DATA | SYNCHRONIZE,
        FILE_OPEN,
        FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
    )
    .map_err(|source| {
        preflight(FlatDirectoryError::Io {
            operation: "open observed file for deletion",
            path: path.clone(),
            source,
        })
    })?;
    let before =
        entry_from_handle(name.clone(), handle.as_raw_handle(), &path).map_err(preflight)?;
    if before.kind != JournalEntryKind::RegularFile
        || !same_entry_metadata(&before, &observed.entry)
        || (before.size as u128) > (limit as u128)
    {
        return Err(changed());
    }
    let mut file = File::from(handle);
    let mut bytes = vec![0; observed.bytes.len()];
    read_exact(&mut file, &mut bytes).map_err(|_| changed())?;
    let mut trailing = [0u8; 1];
    if bytes != observed.bytes || !matches!(file.read(&mut trailing), Ok(0)) {
        return Err(changed());
    }
    let after = entry_from_handle(name, file.as_raw_handle(), &path).map_err(preflight)?;
    if !same_entry_metadata(&after, &observed.entry) {
        return Err(changed());
    }
    directory.revalidate().map_err(preflight)?;
    delete_open_entry(&file).map_err(|source| ClaimRemovalError::Io {
        operation: "delete observed file",
        path,
        source,
    })?;
    drop(file);
    Ok(ClaimRemovalOutcome::RemovedUnflushed)
}

pub(crate) fn delete_open_entry(file: &File) -> io::Result<()> {
    let posix = FILE_DISPOSITION_INFO_EX {
        Flags: FILE_DISPOSITION_FLAG_DELETE | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS,
    };
    // SAFETY: the retained handle was opened with DELETE access and each input
    // is one initialized, correctly sized disposition structure.
    #[allow(unsafe_code)]
    let mut set = unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfoEx,
            (&posix as *const FILE_DISPOSITION_INFO_EX).cast(),
            size_of::<FILE_DISPOSITION_INFO_EX>() as u32,
        )
    };
    if set == 0 {
        // Filesystems without POSIX semantics take the legacy delete-on-close.
        let legacy = FILE_DISPOSITION_INFO { DeleteFile: true };
        // SAFETY: as above, with the legacy disposition structure.
        #[allow(unsafe_code)]
        let retried = unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfo,
                (&legacy as *const FILE_DISPOSITION_INFO).cast(),
                size_of::<FILE_DISPOSITION_INFO>() as u32,
            )
        };
        set = retried;
    }
    if set == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Read one direct regular file while proving stable metadata and enforcing a byte limit.
pub fn read_windows_observed_file_bounded(
    directory: &WindowsFlatDirectory,
    name: &OsStr,
    limit: usize,
) -> Result<Option<FileObservation>, FlatDirectoryError> {
    Ok(read_with_handle(directory, name, limit)?.map(|(observation, _)| observation))
}

/// Keep the actual read handle alive while checking a group of related files.
pub struct RetainedRead {
    file: File,
    identity: WindowsFileIdentity,
    observation: FileObservation,
}

impl RetainedRead {
    pub fn bytes(&self) -> &[u8] {
        &self.observation.bytes
    }

    pub fn identity(&self) -> WindowsFileIdentity {
        self.identity
    }

    pub fn observation(&self) -> &FileObservation {
        &self.observation
    }

    /// Keep this guard through verification of every related file.
    pub fn verify_and_hold(
        &self,
        directory: &WindowsFlatDirectory,
    ) -> Result<File, FlatDirectoryError> {
        let name = &self.observation.entry.name;
        let path = directory.diagnostic_entry(name);
        directory.revalidate()?;
        let guard = nt_create_relative_share_read(
            directory.directory.as_raw_handle(),
            name,
            FILE_READ_ATTRIBUTES | FILE_READ_DATA | SYNCHRONIZE,
            FILE_OPEN,
            FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
        )
        .map_err(|source| FlatDirectoryError::Io {
            operation: "hold committed identity file for verification",
            path: path.clone(),
            source,
        })?;
        validate_windows_regular_handle(guard.as_raw_handle(), &path)?;
        if entry_identity(guard.as_raw_handle(), &path)? != self.identity {
            return Err(FlatDirectoryError::IdentityChanged { path });
        }
        let current = read_single_link_file(directory, name)?
            .ok_or_else(|| FlatDirectoryError::IdentityChanged { path: path.clone() })?;
        if current.identity != self.identity || current.observation != self.observation {
            return Err(FlatDirectoryError::IdentityChanged { path });
        }
        single_link(&self.file, &path)?;
        Ok(File::from(guard))
    }
}

fn single_link(file: &File, path: &Path) -> Result<(), FlatDirectoryError> {
    let links = file_link_count(file.as_raw_handle()).map_err(|source| FlatDirectoryError::Io {
        operation: "check retained file link count",
        path: path.to_owned(),
        source,
    })?;
    if links != 1 {
        return Err(FlatDirectoryError::IdentityChanged {
            path: path.to_owned(),
        });
    }
    Ok(())
}

/// Read a single-link leaf and retain its full identity for verification.
pub fn read_single_link_file(
    directory: &WindowsFlatDirectory,
    name: &OsStr,
) -> Result<Option<RetainedRead>, FlatDirectoryError> {
    read_single_link_file_bounded(directory, name, usize::MAX)
}

/// Enforce the size limit before allocating the retained observation.
pub fn read_single_link_file_bounded(
    directory: &WindowsFlatDirectory,
    name: &OsStr,
    limit: usize,
) -> Result<Option<RetainedRead>, FlatDirectoryError> {
    let Some((observation, file)) = read_with_handle(directory, name, limit)? else {
        return Ok(None);
    };
    let path = directory.diagnostic_entry(name);
    single_link(&file, &path)?;
    let identity = entry_identity(file.as_raw_handle(), &path)?;
    Ok(Some(RetainedRead {
        file,
        identity,
        observation,
    }))
}

fn read_with_handle(
    directory: &WindowsFlatDirectory,
    name: &OsStr,
    limit: usize,
) -> Result<Option<(FileObservation, File)>, FlatDirectoryError> {
    let name = validate_portable_name(name)?;
    directory.revalidate()?;
    let path = directory.diagnostic_entry(&name);
    let Some(handle) = open_regular_relative(directory, &name, &path)? else {
        return Ok(None);
    };
    let entry = entry_from_handle(name.clone(), handle.as_raw_handle(), &path)?;
    if entry.kind != JournalEntryKind::RegularFile {
        return Err(FlatDirectoryError::NotRegular { path });
    }
    #[cfg(feature = "test-hooks")]
    crate::read_test_hook::opened(&path);
    if (entry.size as u128) > (limit as u128) {
        return Err(FlatDirectoryError::SizeLimitExceeded {
            path,
            kind: entry.kind,
            size: entry.size,
            limit,
        });
    }
    let size = usize::try_from(entry.size).map_err(|_| FlatDirectoryError::Io {
        operation: "size observed file buffer",
        path: directory.diagnostic_entry(&name),
        source: io::Error::new(
            io::ErrorKind::InvalidData,
            "observed file exceeds address space",
        ),
    })?;
    let mut file = File::from(handle);
    let mut bytes = vec![0; size];
    if let Err(source) = read_exact(&mut file, &mut bytes) {
        if source.kind() == io::ErrorKind::UnexpectedEof {
            return Err(FlatDirectoryError::IdentityChanged {
                path: directory.diagnostic_entry(&name),
            });
        }
        return Err(FlatDirectoryError::Io {
            operation: "read observed file",
            path: directory.diagnostic_entry(&name),
            source,
        });
    }
    let after = entry_from_handle(
        name,
        file.as_raw_handle(),
        &directory.diagnostic_entry(&entry.name),
    )?;
    if !same_entry_metadata(&entry, &after) {
        return Err(FlatDirectoryError::IdentityChanged {
            path: directory.diagnostic_entry(&entry.name),
        });
    }
    directory.revalidate()?;
    Ok(Some((FileObservation { entry, bytes }, file)))
}

fn open_windows_flat_directory(
    parent: &impl AsHandle,
    name: &OsStr,
    parent_diagnostic: &Path,
    disposition: u32,
) -> Result<Option<WindowsFlatDirectory>, FlatDirectoryError> {
    let name = validate_portable_name(name)?;
    let diagnostic_path = parent_diagnostic.join(&name);
    let handle = match open_relative(
        parent.as_handle().as_raw_handle(),
        &name,
        FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | FILE_TRAVERSE,
        FILE_DIRECTORY_FILE | FILE_OPEN_FOR_BACKUP_INTENT,
        &diagnostic_path,
        disposition,
    ) {
        Ok(handle) => handle,
        Err(FlatDirectoryError::Io { source, .. }) if matches!(source.raw_os_error(), Some(code) if code == ERROR_DIRECTORY as i32) =>
        {
            return Err(FlatDirectoryError::NotDirectory {
                path: diagnostic_path,
            });
        }
        Err(FlatDirectoryError::Io { source, .. })
            if disposition == FILE_OPEN
                && matches!(
                    source.raw_os_error(),
                    Some(code)
                        if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32
                ) =>
        {
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    bind_flat_directory(handle, diagnostic_path).map(Some)
}

pub(crate) fn bind_flat_directory(
    handle: OwnedHandle,
    diagnostic_path: PathBuf,
) -> Result<WindowsFlatDirectory, FlatDirectoryError> {
    let attributes = attribute_tag(handle.as_raw_handle(), &diagnostic_path)?;
    if !is_directory(attributes) {
        return Err(FlatDirectoryError::NotDirectory {
            path: diagnostic_path,
        });
    }
    if is_reparse_point(attributes) {
        return Err(FlatDirectoryError::SymlinkRefused {
            path: diagnostic_path,
        });
    }
    let identity = entry_identity(handle.as_raw_handle(), &diagnostic_path)?;
    Ok(WindowsFlatDirectory {
        directory: handle,
        identity,
        diagnostic_path,
    })
}

fn open_regular_relative(
    directory: &WindowsFlatDirectory,
    name: &OsStr,
    path: &Path,
) -> Result<Option<OwnedHandle>, FlatDirectoryError> {
    match open_relative(
        directory.directory.as_raw_handle(),
        name,
        FILE_READ_ATTRIBUTES | FILE_READ_DATA,
        0,
        path,
        FILE_OPEN,
    ) {
        Ok(handle) => Ok(Some(handle)),
        Err(FlatDirectoryError::Io { source, .. })
            if matches!(
                source.raw_os_error(),
                Some(code)
                    if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn open_relative(
    parent: std::os::windows::io::RawHandle,
    name: &OsStr,
    desired_access: u32,
    extra_options: u32,
    path: &Path,
    disposition: u32,
) -> Result<OwnedHandle, FlatDirectoryError> {
    nt_create_relative(
        parent,
        name,
        desired_access | SYNCHRONIZE,
        disposition,
        FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT | extra_options,
    )
    .map_err(|source| FlatDirectoryError::Io {
        operation: "open flat-directory entry",
        path: path.to_path_buf(),
        source,
    })
}

fn open_relative_exact(
    parent: std::os::windows::io::RawHandle,
    name: &OsStr,
    desired_access: u32,
    extra_options: u32,
    path: &Path,
    disposition: u32,
) -> Result<OwnedHandle, FlatDirectoryError> {
    nt_create_relative_exact(
        parent,
        name,
        desired_access | SYNCHRONIZE,
        disposition,
        FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT | extra_options,
    )
    .map_err(|source| FlatDirectoryError::Io {
        operation: "open flat-directory entry",
        path: path.to_path_buf(),
        source,
    })
}

pub(crate) struct ListedEntry {
    pub name: OsString,
    pub file_id: [u8; 16],
    pub file_attributes: u32,
}

/// Caller supplies a private enumeration file object, never a shared cursor.
pub(crate) fn list_directory_bounded(
    directory: std::os::windows::io::RawHandle,
    path: &Path,
    maximum: usize,
) -> Result<Option<Vec<ListedEntry>>, FlatDirectoryError> {
    list_directory_bounded_with_encoding(directory, path, maximum, true)
}

/// The names and attributes of what's in a folder. Every file system lists
/// these. FAT has no file IDs to list.
pub(crate) fn list_directory_names(
    directory: std::os::windows::io::RawHandle,
    path: &Path,
) -> Result<Vec<(OsString, u32)>, FlatDirectoryError> {
    let mut buffer = vec![0u8; DIRECTORY_BUFFER_BYTES];
    let mut entries = Vec::new();
    let mut restart = true;
    let class = FileFullDirectoryInformation;
    while let Some(used) = query_directory(directory, class, &mut buffer, restart)
        .map_err(|source| listing_failed("list native directory names", path, source))?
    {
        restart = false;
        let used = buffer.get(..used).ok_or_else(|| invalid_listing(path))?;
        parse_directory_names(used, path, &mut entries)?;
    }
    Ok(entries)
}

fn parse_directory_names(
    buffer: &[u8],
    path: &Path,
    entries: &mut Vec<(OsString, u32)>,
) -> Result<(), FlatDirectoryError> {
    let header_bytes = offset_of!(FILE_FULL_DIR_INFO, FileName);
    parse_directory_records(buffer, path, header_bytes, |_, units, attributes| {
        entries.push((OsString::from_wide(units), attributes));
        Ok(true)
    })
    .map(|_| ())
}

fn listing_failed(operation: &'static str, path: &Path, source: io::Error) -> FlatDirectoryError {
    FlatDirectoryError::Io {
        operation,
        path: path.to_path_buf(),
        source,
    }
}

/// How much of the buffer has the next entries. None after the last ones.
fn query_directory(
    directory: std::os::windows::io::RawHandle,
    class: FILE_INFORMATION_CLASS,
    buffer: &mut [u8],
    restart: bool,
) -> io::Result<Option<usize>> {
    // What's put into it begins on 8 bytes. A vector of bytes doesn't promise
    // that, and Windows gives it all the same.
    if !buffer.as_ptr().cast::<u64>().is_aligned() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut status = IO_STATUS_BLOCK::default();
    // SAFETY: private retained synchronous directory and exact live output
    // buffer, aligned for its records; returned byte count is validated before
    // decoding.
    #[allow(unsafe_code)]
    let result = unsafe {
        NtQueryDirectoryFile(
            directory,
            std::ptr::null_mut(),
            None,
            std::ptr::null(),
            &mut status,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
            class,
            false,
            std::ptr::null(),
            restart,
        )
    };
    if result == STATUS_SUCCESS {
        return Ok(Some(status.Information));
    }
    // SAFETY: translates only the status returned by the preceding call.
    #[allow(unsafe_code)]
    let error = unsafe { RtlNtStatusToDosError(result) };
    match error {
        ERROR_NO_MORE_FILES => Ok(None),
        error => Err(io::Error::from_raw_os_error(error as i32)),
    }
}

fn list_directory_bounded_with_encoding(
    directory: std::os::windows::io::RawHandle,
    path: &Path,
    maximum: usize,
    native: bool,
) -> Result<Option<Vec<ListedEntry>>, FlatDirectoryError> {
    let operation = if native {
        "list bounded native directory"
    } else {
        "list flat directory"
    };
    let mut buffer = vec![0u8; DIRECTORY_BUFFER_BYTES];
    let mut entries = Vec::new();
    let mut restart = true;
    let class = FileIdExtdDirectoryInformation;
    while let Some(used) = query_directory(directory, class, &mut buffer, restart)
        .map_err(|source| listing_failed(operation, path, source))?
    {
        restart = false;
        if used == 0 || used > buffer.len() {
            return Err(invalid_listing(path));
        }
        if !parse_directory_buffer_bounded(&buffer[..used], path, &mut entries, native, maximum)? {
            return Ok(None);
        }
    }
    Ok(Some(entries))
}

fn list_directory(
    directory: std::os::windows::io::RawHandle,
    path: &Path,
    native: bool,
) -> Result<Vec<ListedEntry>, FlatDirectoryError> {
    let mut entries = Vec::new();
    visit_directory(directory, path, native, |entry| {
        entries.push(entry);
        Ok(())
    })?;
    Ok(entries)
}

fn visit_directory(
    directory: std::os::windows::io::RawHandle,
    path: &Path,
    native: bool,
    mut visit: impl FnMut(ListedEntry) -> Result<(), FlatDirectoryError>,
) -> Result<(), FlatDirectoryError> {
    let mut buffer = vec![0u8; DIRECTORY_BUFFER_BYTES];
    let mut restart_scan = true;
    loop {
        let mut status = IO_STATUS_BLOCK::default();
        // SAFETY: `directory` is a retained synchronous directory handle and `buffer` is
        // writable for the exact supplied size through this synchronous query.
        #[allow(unsafe_code)]
        let result = unsafe {
            NtQueryDirectoryFile(
                directory,
                std::ptr::null_mut(),
                None,
                std::ptr::null(),
                &mut status,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                FileIdExtdDirectoryInformation,
                false,
                std::ptr::null(),
                restart_scan,
            )
        };
        if result == STATUS_SUCCESS {
            restart_scan = false;
            let used = status.Information;
            if used == 0 || used > buffer.len() {
                return Err(invalid_listing(path));
            }
            let mut entries = Vec::new();
            parse_directory_buffer(&buffer[..used], path, &mut entries, native)?;
            for entry in entries {
                visit(entry)?;
            }
            continue;
        }
        // SAFETY: converts only the NTSTATUS returned by the preceding call.
        #[allow(unsafe_code)]
        let error = unsafe { RtlNtStatusToDosError(result) };
        if error == ERROR_NO_MORE_FILES {
            break;
        }
        return Err(FlatDirectoryError::Io {
            operation: "list flat directory",
            path: path.to_path_buf(),
            source: io::Error::from_raw_os_error(error as i32),
        });
    }
    Ok(())
}

fn parse_directory_buffer(
    buffer: &[u8],
    path: &Path,
    entries: &mut Vec<ListedEntry>,
    native: bool,
) -> Result<(), FlatDirectoryError> {
    parse_directory_buffer_bounded(buffer, path, entries, native, usize::MAX).map(|_| ())
}

fn parse_directory_buffer_bounded(
    buffer: &[u8],
    path: &Path,
    entries: &mut Vec<ListedEntry>,
    native: bool,
    maximum: usize,
) -> Result<bool, FlatDirectoryError> {
    let header_bytes = offset_of!(FILE_ID_EXTD_DIR_INFO, FileName);
    parse_directory_records(
        buffer,
        path,
        header_bytes,
        |header, units, file_attributes| {
            let name = if native {
                OsString::from_wide(units)
            } else {
                OsString::from(String::from_utf16(units).map_err(|_| invalid_listing(path))?)
            };
            let file_id_start = offset_of!(FILE_ID_EXTD_DIR_INFO, FileId);
            let file_id = header
                .get(file_id_start..file_id_start + 16)
                .ok_or_else(|| invalid_listing(path))?
                .try_into()
                .map_err(|_| invalid_listing(path))?;
            if entries.len() == maximum {
                return Ok(false);
            }
            entries.push(ListedEntry {
                name,
                file_id,
                file_attributes,
            });
            Ok(true)
        },
    )
}

/// Hands over the header, name and attributes of each record but the folder's
/// own two. Every class starts the same way, and only has more in its header.
/// It's false when `take` wanted no more.
fn parse_directory_records(
    buffer: &[u8],
    path: &Path,
    header_bytes: usize,
    mut take: impl FnMut(&[u8], &[u16], u32) -> Result<bool, FlatDirectoryError>,
) -> Result<bool, FlatDirectoryError> {
    let mut offset = 0usize;
    loop {
        let remaining = buffer.get(offset..).ok_or_else(|| invalid_listing(path))?;
        let header = remaining
            .get(..header_bytes)
            .ok_or_else(|| invalid_listing(path))?;
        let name_bytes = usize::try_from(directory_u32(
            header,
            offset_of!(FILE_FULL_DIR_INFO, FileNameLength),
            path,
        )?)
        .map_err(|_| invalid_listing(path))?;
        if name_bytes % size_of::<u16>() != 0 {
            return Err(invalid_listing(path));
        }
        let record_bytes = header_bytes
            .checked_add(name_bytes)
            .ok_or_else(|| invalid_listing(path))?;
        let record = remaining
            .get(..record_bytes)
            .ok_or_else(|| invalid_listing(path))?;
        let units = record[header_bytes..]
            .chunks_exact(size_of::<u16>())
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect::<Vec<_>>();
        let file_attributes =
            directory_u32(header, offset_of!(FILE_FULL_DIR_INFO, FileAttributes), path)?;
        let dot = u16::from(b'.');
        if units != [dot] && units != [dot, dot] && !take(header, &units, file_attributes)? {
            return Ok(false);
        }
        let next = directory_u32(
            header,
            offset_of!(FILE_FULL_DIR_INFO, NextEntryOffset),
            path,
        )?;
        if next == 0 {
            return Ok(true);
        }
        let next = usize::try_from(next).map_err(|_| invalid_listing(path))?;
        if next < record_bytes || next > remaining.len() {
            return Err(invalid_listing(path));
        }
        offset = offset
            .checked_add(next)
            .ok_or_else(|| invalid_listing(path))?;
    }
}

const _: () = {
    assert!(
        offset_of!(FILE_FULL_DIR_INFO, NextEntryOffset)
            == offset_of!(FILE_ID_EXTD_DIR_INFO, NextEntryOffset)
    );
    assert!(
        offset_of!(FILE_FULL_DIR_INFO, FileAttributes)
            == offset_of!(FILE_ID_EXTD_DIR_INFO, FileAttributes)
    );
    assert!(
        offset_of!(FILE_FULL_DIR_INFO, FileNameLength)
            == offset_of!(FILE_ID_EXTD_DIR_INFO, FileNameLength)
    );
};

fn directory_u32(
    header: &[u8],
    field_offset: usize,
    path: &Path,
) -> Result<u32, FlatDirectoryError> {
    let end = field_offset
        .checked_add(size_of::<u32>())
        .ok_or_else(|| invalid_listing(path))?;
    let value: [u8; 4] = header
        .get(field_offset..end)
        .ok_or_else(|| invalid_listing(path))?
        .try_into()
        .map_err(|_| invalid_listing(path))?;
    Ok(u32::from_le_bytes(value))
}

fn invalid_listing(path: &Path) -> FlatDirectoryError {
    FlatDirectoryError::Io {
        operation: "parse flat-directory listing",
        path: path.to_path_buf(),
        source: io::Error::new(
            io::ErrorKind::InvalidData,
            "malformed FileIdExtdDirectoryInfo buffer",
        ),
    }
}

fn validate_portable_name(name: &OsStr) -> Result<OsString, FlatDirectoryError> {
    let text = name
        .to_str()
        .ok_or_else(|| FlatDirectoryError::InvalidName {
            name: name.to_os_string(),
            reason: NameAdmissionReason::NotUtf8,
        })?;
    check_portable_component(text).map_err(|reason| FlatDirectoryError::InvalidName {
        name: name.to_os_string(),
        reason,
    })?;
    Ok(name.to_os_string())
}

fn entry_from_handle(
    name: OsString,
    handle: std::os::windows::io::RawHandle,
    path: &Path,
) -> Result<FlatDirectoryEntry, FlatDirectoryError> {
    let attributes = attribute_tag(handle, path)?;
    let kind = if is_reparse_point(attributes) {
        JournalEntryKind::Other
    } else if is_directory(attributes) {
        JournalEntryKind::Directory
    } else {
        let file_type = {
            // SAFETY: `handle` remains valid for the metadata query.
            #[allow(unsafe_code)]
            unsafe {
                GetFileType(handle)
            }
        };
        if file_type != FILE_TYPE_DISK {
            return Err(FlatDirectoryError::NotRegular {
                path: path.to_path_buf(),
            });
        }
        JournalEntryKind::RegularFile
    };
    let identity = entry_identity(handle, path)?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: `info` is writable for its exact size and `handle` remains valid for the call.
    #[allow(unsafe_code)]
    let result = unsafe { GetFileInformationByHandle(handle, &mut info) };
    if result == 0 {
        return Err(FlatDirectoryError::Io {
            operation: "query flat-directory entry metadata",
            path: path.to_path_buf(),
            source: io::Error::last_os_error(),
        });
    }
    let last_write = ((info.ftLastWriteTime.dwHighDateTime as u64) << 32)
        | u64::from(info.ftLastWriteTime.dwLowDateTime);
    Ok(FlatDirectoryEntry {
        name,
        kind,
        device: identity.volume_serial(),
        inode: identity.folded_file_id(),
        size: ((info.nFileSizeHigh as u64) << 32) | u64::from(info.nFileSizeLow),
        mtime: native_mtime(last_write, path)?,
    })
}

fn entry_identity(
    handle: std::os::windows::io::RawHandle,
    path: &Path,
) -> Result<WindowsFileIdentity, FlatDirectoryError> {
    file_identity(handle).map_err(|source| FlatDirectoryError::Io {
        operation: "query flat-directory entry identity",
        path: path.to_path_buf(),
        source,
    })
}

fn attribute_tag(
    handle: std::os::windows::io::RawHandle,
    path: &Path,
) -> Result<FILE_ATTRIBUTE_TAG_INFO, FlatDirectoryError> {
    let mut info = FILE_ATTRIBUTE_TAG_INFO::default();
    // SAFETY: `info` is writable for its exact size and `handle` remains valid for the call.
    #[allow(unsafe_code)]
    let result = unsafe {
        GetFileInformationByHandleEx(
            handle,
            FileAttributeTagInfo,
            (&mut info as *mut FILE_ATTRIBUTE_TAG_INFO).cast(),
            size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32,
        )
    };
    (result != 0)
        .then_some(info)
        .ok_or_else(|| FlatDirectoryError::Io {
            operation: "query flat-directory entry attributes",
            path: path.to_path_buf(),
            source: io::Error::last_os_error(),
        })
}

fn native_mtime(value: u64, path: &Path) -> Result<NativeMtime, FlatDirectoryError> {
    let ticks = i128::from(value) - WINDOWS_TO_UNIX_EPOCH_100NS;
    let seconds = ticks.div_euclid(HUNDRED_NANOSECONDS_PER_SECOND);
    let nanoseconds = ticks.rem_euclid(HUNDRED_NANOSECONDS_PER_SECOND) * 100;
    Ok(NativeMtime {
        seconds: i64::try_from(seconds).map_err(|_| FlatDirectoryError::Io {
            operation: "convert flat-directory modification time",
            path: path.to_path_buf(),
            source: io::Error::new(io::ErrorKind::InvalidData, "modification time exceeds i64"),
        })?,
        nanoseconds: i64::try_from(nanoseconds).expect("Windows FILETIME remainder fits i64"),
    })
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

fn is_directory(attributes: FILE_ATTRIBUTE_TAG_INFO) -> bool {
    attributes.FileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0
}

fn is_reparse_point(attributes: FILE_ATTRIBUTE_TAG_INFO) -> bool {
    attributes.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(test)]
mod bounded_listing_tests {
    use super::*;

    fn record(name: &str, identity: [u8; 16]) -> Vec<u8> {
        let units = name.encode_utf16().collect::<Vec<_>>();
        let header = offset_of!(FILE_ID_EXTD_DIR_INFO, FileName);
        let mut bytes = vec![0; header + units.len() * 2];
        let length = offset_of!(FILE_ID_EXTD_DIR_INFO, FileNameLength);
        bytes[length..length + 4].copy_from_slice(&((units.len() * 2) as u32).to_le_bytes());
        let id = offset_of!(FILE_ID_EXTD_DIR_INFO, FileId);
        bytes[id..id + 16].copy_from_slice(&identity);
        for (index, unit) in units.into_iter().enumerate() {
            bytes[header + index * 2..header + index * 2 + 2].copy_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn bounded_decoder_preserves_full_ids_and_zero_limit_is_unknown() {
        let path = Path::new("diagnostic-only");
        let mut high = [0; 16];
        high[0] = 1;
        high[8] = 1;
        let mut decoded = Vec::new();
        for id in [[0; 16], high] {
            assert!(
                parse_directory_buffer_bounded(&record("leaf", id), path, &mut decoded, true, 2)
                    .unwrap()
            );
        }
        assert_ne!(decoded[0].file_id, decoded[1].file_id);
        assert_eq!(decoded[1].file_id, high);
        let mut decoded = Vec::new();
        assert!(
            !parse_directory_buffer_bounded(&record("leaf", high), path, &mut decoded, true, 0)
                .unwrap()
        );
        assert!(decoded.is_empty());
        for name in [".", ".."] {
            assert!(
                parse_directory_buffer_bounded(&record(name, high), path, &mut decoded, true, 0)
                    .unwrap()
            );
        }
        assert!(decoded.is_empty());
    }

    fn record_with_attributes(name: &str, identity: [u8; 16], attributes: u32) -> Vec<u8> {
        let mut bytes = record(name, identity);
        let attr_offset = offset_of!(FILE_ID_EXTD_DIR_INFO, FileAttributes);
        bytes[attr_offset..attr_offset + 4].copy_from_slice(&attributes.to_le_bytes());
        bytes
    }

    #[test]
    fn bounded_decoder_preserves_file_attributes() {
        let path = Path::new("diagnostic-only");
        let mut decoded = Vec::new();
        for (name, attributes) in [
            ("plain", 0u32),
            ("folder", FILE_ATTRIBUTE_DIRECTORY),
            (
                "junction",
                FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY,
            ),
        ] {
            assert!(
                parse_directory_buffer_bounded(
                    &record_with_attributes(name, [3; 16], attributes),
                    path,
                    &mut decoded,
                    true,
                    4,
                )
                .unwrap()
            );
        }
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0].file_attributes, 0);
        assert_eq!(decoded[1].file_attributes, FILE_ATTRIBUTE_DIRECTORY);
        assert_eq!(
            decoded[2].file_attributes,
            FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY
        );
    }

    /// FAT has only this listing.
    #[test]
    fn a_listing_without_ids_has_every_name_and_what_it_is() {
        let folder = crate::test_support::TempDir::new();
        let names = ["a.txt", "b", "\u{e9}\u{4f60}.bin"];
        for name in names {
            std::fs::write(folder.path().join(name), name).unwrap();
        }
        std::fs::create_dir(folder.path().join("in")).unwrap();
        // More than one answer's worth.
        for n in 0..600 {
            let name = format!("{n:03}{}", "x".repeat(120));
            std::fs::write(folder.path().join(name), b"").unwrap();
        }
        let open = || {
            use std::os::windows::fs::OpenOptionsExt;
            let mut options = std::fs::OpenOptions::new();
            options.read(true).custom_flags(0x0200_0000);
            options.open(folder.path()).unwrap()
        };
        let (one, other) = (open(), open());
        let mut names = list_directory_names(one.as_raw_handle(), folder.path()).unwrap();
        names.sort();
        let with_ids = list_directory_bounded(other.as_raw_handle(), folder.path(), usize::MAX);
        let with_ids = with_ids.unwrap().unwrap().into_iter();
        let mut with_ids: Vec<_> = with_ids
            .map(|entry| (entry.name, entry.file_attributes))
            .collect();
        with_ids.sort();
        assert_eq!(names.len(), 604);
        assert_eq!(names, with_ids);
    }

    #[test]
    fn bounded_decoder_refuses_partial_and_malformed_records() {
        let path = Path::new("diagnostic-only");
        let valid = record("leaf", [7; 16]);
        let mut malformed = Vec::new();
        malformed.push(valid[..offset_of!(FILE_ID_EXTD_DIR_INFO, FileName) - 1].to_vec());
        malformed.push(valid[..valid.len() - 1].to_vec());
        let mut odd = valid.clone();
        let length = offset_of!(FILE_ID_EXTD_DIR_INFO, FileNameLength);
        odd[length..length + 4].copy_from_slice(&3u32.to_le_bytes());
        malformed.push(odd);
        let mut overlap = valid;
        let next = offset_of!(FILE_ID_EXTD_DIR_INFO, NextEntryOffset);
        overlap[next..next + 4].copy_from_slice(&1u32.to_le_bytes());
        malformed.push(overlap);
        for buffer in malformed {
            assert!(
                parse_directory_buffer_bounded(&buffer, path, &mut Vec::new(), true, 10).is_err()
            );
        }
    }
}

#[cfg(test)]
mod observed_removal_tests {
    use super::*;
    use crate::errors::ClaimRemovalOutcome;

    #[test]
    fn only_the_exact_observed_file_is_deleted_through_its_verified_handle() {
        let temp = tempfile::tempdir().unwrap();
        let root = crate::JournalRoot::open(temp.path()).unwrap();
        std::fs::create_dir(temp.path().join("hosted")).unwrap();
        let file = temp.path().join("hosted/binding.json");
        std::fs::write(&file, b"original").unwrap();
        let directory = open_windows_flat_directory_bound(&root, OsStr::new("hosted"), temp.path())
            .unwrap()
            .unwrap();
        let name = OsStr::new("binding.json");
        let observed = read_windows_observed_file_bounded(&directory, name, 1024)
            .unwrap()
            .unwrap();
        // Same size and modification time, different bytes: only the byte
        // comparison can refuse it, and the file stays as it is.
        let modified = std::fs::metadata(&file).unwrap().modified().unwrap();
        std::fs::write(&file, b"changed!").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(modified)
            .unwrap();
        assert_eq!(
            std::fs::metadata(&file).unwrap().modified().unwrap(),
            modified
        );
        assert!(remove_windows_observed_file_bounded(&directory, name, &observed, 1024).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"changed!");
        // A different name than the observation is refused before any open.
        assert!(
            remove_windows_observed_file_bounded(&directory, OsStr::new("other"), &observed, 1024)
                .is_err()
        );
        let observed = read_windows_observed_file_bounded(&directory, name, 1024)
            .unwrap()
            .unwrap();
        assert!(matches!(
            remove_windows_observed_file_bounded(&directory, name, &observed, 1024),
            Ok(ClaimRemovalOutcome::RemovedUnflushed)
        ));
        assert!(!file.exists());
        // Nothing left to remove.
        assert!(remove_windows_observed_file_bounded(&directory, name, &observed, 1024).is_err());
    }
}

#[cfg(test)]
mod filtered_listing_tests {
    use super::*;
    use crate::windows_identity::windows_file_identity;

    fn root_and_flat() -> (tempfile::TempDir, crate::JournalRoot, WindowsFlatDirectory) {
        let temp = tempfile::tempdir().unwrap();
        let root = crate::JournalRoot::open(temp.path()).unwrap();
        std::fs::create_dir(temp.path().join("flat")).unwrap();
        let directory = open_windows_flat_directory_bound(&root, OsStr::new("flat"), temp.path())
            .unwrap()
            .unwrap();
        (temp, root, directory)
    }

    #[test]
    #[expect(clippy::disallowed_methods, reason = "test of the removal primitive")]
    fn cleanup_refuses_a_replacement_after_listing() {
        let temp = tempfile::tempdir().unwrap();
        let tree = temp.path().join("tree");
        let entry = tree.join("child");
        let replacement = temp.path().join("neighbor");
        std::fs::create_dir(&tree).unwrap();
        std::fs::write(&entry, b"old").unwrap();
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            "child",
            move || replace_with_distinct_file_id(&entry, &replacement, b"keep"),
            || crate::remove_dir_all(temp.path(), "tree"),
        );
        assert!(fired && result.is_err());
        assert_eq!(std::fs::read(tree.join("child")).unwrap(), b"keep");
    }

    fn replace_with_distinct_file_id(target: &Path, staged: &Path, contents: &[u8]) {
        let before = {
            let file = File::open(target).unwrap();
            windows_file_identity(&file).unwrap().file_id()
        };
        std::fs::write(staged, contents).unwrap();
        std::fs::remove_file(target).unwrap();
        std::fs::rename(staged, target).unwrap();
        let after = {
            let file = File::open(target).unwrap();
            windows_file_identity(&file).unwrap().file_id()
        };
        assert_ne!(before, after, "replacement must produce a distinct file_id");
    }

    #[test]
    fn windows_unmatched_policy_helpers_fail_closed_on_reparse_and_nonregular() {
        for attributes in [0u32, FILE_ATTRIBUTE_DIRECTORY] {
            assert!(tolerate_windows_unmatched_disappearance(
                false,
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                attributes,
            ));
            assert!(!tolerate_windows_unmatched_disappearance(
                true,
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                attributes,
            ));
            assert!(!tolerate_windows_unmatched_disappearance(
                false,
                UnmatchedEntryPolicy::Skip,
                attributes,
            ));
            for kind in [JournalEntryKind::RegularFile, JournalEntryKind::Directory] {
                assert!(tolerate_windows_unmatched_replacement(
                    false,
                    UnmatchedEntryPolicy::InspectToleratingDisappearance,
                    attributes,
                    kind,
                ));
                assert!(!tolerate_windows_unmatched_replacement(
                    true,
                    UnmatchedEntryPolicy::InspectToleratingDisappearance,
                    attributes,
                    kind,
                ));
                assert!(!tolerate_windows_unmatched_replacement(
                    false,
                    UnmatchedEntryPolicy::Skip,
                    attributes,
                    kind,
                ));
            }
            for nonregular in [JournalEntryKind::Other, JournalEntryKind::Symlink] {
                assert!(!tolerate_windows_unmatched_replacement(
                    false,
                    UnmatchedEntryPolicy::InspectToleratingDisappearance,
                    attributes,
                    nonregular,
                ));
            }
        }

        for reparse in [
            FILE_ATTRIBUTE_REPARSE_POINT,
            FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY,
        ] {
            assert!(!tolerate_windows_unmatched_disappearance(
                false,
                UnmatchedEntryPolicy::InspectToleratingDisappearance,
                reparse,
            ));
            for kind in [
                JournalEntryKind::RegularFile,
                JournalEntryKind::Directory,
                JournalEntryKind::Other,
                JournalEntryKind::Symlink,
            ] {
                assert!(!tolerate_windows_unmatched_replacement(
                    false,
                    UnmatchedEntryPolicy::InspectToleratingDisappearance,
                    reparse,
                    kind,
                ));
            }
        }
    }

    #[test]
    fn filtered_windows_listing_enforces_bound_and_handles_disappearance_and_replacement() {
        let (temp, _root, flat) = root_and_flat();
        let keep = temp.path().join("flat/keep.json");
        let scratch = temp.path().join("flat/scratch.tmp");
        std::fs::write(&keep, b"keep").unwrap();
        std::fs::write(&scratch, b"tmp").unwrap();

        // Bound counts every listed name, including excluded names.
        assert_eq!(
            list_windows_flat_directory_matching(&flat, 1, |_| false).unwrap(),
            None
        );
        let matched =
            list_windows_flat_directory_matching(&flat, 2, |name| name == OsStr::new("keep.json"))
                .unwrap()
                .unwrap();
        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0].name, "keep.json");

        // Excluded entry unlinked at BeforeEntrySelection is ignored cleanly.
        let scratch_to_remove = scratch.clone();
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntrySelection,
            OsStr::new("scratch.tmp"),
            move || std::fs::remove_file(&scratch_to_remove).unwrap(),
            || {
                list_windows_flat_directory_matching(&flat, 8, |name| {
                    name == OsStr::new("keep.json")
                })
            },
        );
        assert!(fired);
        let entries = result.unwrap().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "keep.json");

        // Selected entry replaced with a distinct file_id at BeforeEntryStat fails closed.
        let keep_to_replace = keep.clone();
        let staged = temp.path().join("staged-keep.json");
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("keep.json"),
            move || replace_with_distinct_file_id(&keep_to_replace, &staged, b"replaced-keep"),
            || {
                list_windows_flat_directory_matching(&flat, 8, |name| {
                    name == OsStr::new("keep.json")
                })
            },
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::EnumerationChanged { .. })
        ));

        // Selected entry unlinked at BeforeEntryStat fails closed.
        let keep_to_remove = keep.clone();
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("keep.json"),
            move || std::fs::remove_file(&keep_to_remove).unwrap(),
            || {
                list_windows_flat_directory_matching(&flat, 8, |name| {
                    name == OsStr::new("keep.json")
                })
            },
        );
        assert!(fired);
        assert!(matches!(
            result,
            Err(FlatDirectoryError::EnumerationChanged { .. })
        ));
    }

    #[test]
    fn checked_windows_listing_tolerates_unselected_regular_churn_and_refuses_selected_churn() {
        let (temp, _root, flat) = root_and_flat();
        let keep = temp.path().join("flat/screen.jsonl");
        let scratch = temp.path().join("flat/scratch.tmp");
        std::fs::write(&keep, b"screen").unwrap();
        std::fs::write(&scratch, b"tmp").unwrap();

        // 1. Unselected regular file replaced with a distinct file_id at BeforeEntryStat is tolerated.
        let scratch_to_replace = scratch.clone();
        let staged = temp.path().join("staged-scratch.tmp");
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("scratch.tmp"),
            move || {
                replace_with_distinct_file_id(&scratch_to_replace, &staged, b"replaced-scratch")
            },
            || {
                list_windows_flat_directory_checked(
                    &flat,
                    8,
                    |name| name == OsStr::new("screen.jsonl"),
                    UnmatchedEntryPolicy::InspectToleratingDisappearance,
                )
            },
        );
        assert!(fired);
        let entries = result.unwrap().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "scratch.tmp");
        assert_eq!(entries[0].kind, JournalEntryKind::RegularFile);
        assert_eq!(entries[1].name, "screen.jsonl");

        // 2. Unselected regular file unlinked at BeforeEntryStat is skipped cleanly.
        let scratch_to_remove = scratch.clone();
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("scratch.tmp"),
            move || std::fs::remove_file(&scratch_to_remove).unwrap(),
            || {
                list_windows_flat_directory_checked(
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

        // 3. Selected entry replaced with a distinct file_id at BeforeEntryStat fails closed.
        let keep_to_replace = keep.clone();
        let staged = temp.path().join("staged-screen.jsonl");
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("screen.jsonl"),
            move || replace_with_distinct_file_id(&keep_to_replace, &staged, b"replaced-screen"),
            || {
                list_windows_flat_directory_checked(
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

        // 4. Selected entry unlinked at BeforeEntryStat fails closed.
        let keep_to_remove = keep.clone();
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("screen.jsonl"),
            move || std::fs::remove_file(&keep_to_remove).unwrap(),
            || {
                list_windows_flat_directory_checked(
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
}

#[cfg(all(test, feature = "full-tests"))]
mod windows_reparse_tests {
    use std::process::Command;

    use super::*;

    fn root_and_flat() -> (tempfile::TempDir, crate::JournalRoot, WindowsFlatDirectory) {
        let temp = tempfile::tempdir().unwrap();
        let root = crate::JournalRoot::open(temp.path()).unwrap();
        std::fs::create_dir(temp.path().join("flat")).unwrap();
        let directory = open_windows_flat_directory_bound(&root, OsStr::new("flat"), temp.path())
            .unwrap()
            .unwrap();
        (temp, root, directory)
    }

    fn create_directory_junction(link: &Path, target: &Path) {
        let output = Command::new("cmd")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .expect("launch cmd.exe for directory junction fixture");
        assert!(
            output.status.success(),
            "create directory junction {} -> {}: status={} stdout={} stderr={}",
            link.display(),
            target.display(),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }

    #[test]
    fn checked_listing_returns_surviving_unselected_junction_as_other() {
        let (temp, _root, flat) = root_and_flat();
        let target = temp.path().join("outside");
        std::fs::create_dir(&target).unwrap();
        let alias = temp.path().join("flat").join("alias");
        create_directory_junction(&alias, &target);

        let entries = list_windows_flat_directory_checked(
            &flat,
            8,
            |name| name == OsStr::new("screen.jsonl"),
            UnmatchedEntryPolicy::InspectToleratingDisappearance,
        )
        .unwrap()
        .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "alias");
        assert_eq!(entries[0].kind, JournalEntryKind::Other);
    }

    #[test]
    fn checked_listing_refuses_unselected_junction_disappearance() {
        let (temp, _root, flat) = root_and_flat();
        let target = temp.path().join("outside");
        std::fs::create_dir(&target).unwrap();
        let alias = temp.path().join("flat").join("alias");
        create_directory_junction(&alias, &target);

        let alias_to_remove = alias.clone();
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("alias"),
            move || std::fs::remove_dir(&alias_to_remove).unwrap(),
            || {
                list_windows_flat_directory_checked(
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
    fn checked_listing_refuses_unselected_junction_replaced_by_regular_file() {
        let (temp, _root, flat) = root_and_flat();
        let target = temp.path().join("outside");
        std::fs::create_dir(&target).unwrap();
        let alias = temp.path().join("flat").join("alias");
        create_directory_junction(&alias, &target);

        let alias_to_replace = alias.clone();
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("alias"),
            move || {
                std::fs::remove_dir(&alias_to_replace).unwrap();
                std::fs::write(&alias_to_replace, b"now-regular").unwrap();
            },
            || {
                list_windows_flat_directory_checked(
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
    fn checked_listing_refuses_unselected_regular_file_replaced_by_junction() {
        let (temp, _root, flat) = root_and_flat();
        let target = temp.path().join("outside");
        std::fs::create_dir(&target).unwrap();
        let alias = temp.path().join("flat").join("alias");
        std::fs::write(&alias, b"was-regular").unwrap();

        let alias_to_replace = alias.clone();
        let target_for_link = target.clone();
        let (result, fired) = run_with_windows_flat_directory_entry_hook(
            WindowsFlatDirectoryTestPrimitive::BeforeEntryStat,
            OsStr::new("alias"),
            move || {
                std::fs::remove_file(&alias_to_replace).unwrap();
                create_directory_junction(&alias_to_replace, &target_for_link);
            },
            || {
                list_windows_flat_directory_checked(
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
}
