// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Windows detailed publication through retained parent and stage handles.

use std::ffi::{OsStr, OsString};
#[cfg(any(test, feature = "test-hooks"))]
use std::fs;
use std::fs::File;
use std::io::{self, Read, Write};
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::path::Path;
#[cfg(any(test, feature = "test-hooks"))]
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use windows_sys::Wdk::Storage::FileSystem::{
    FILE_CREATE, FILE_NON_DIRECTORY_FILE, FILE_OPEN, FILE_OPEN_REPARSE_POINT,
    FILE_SYNCHRONOUS_IO_NONALERT,
};
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_FILE_EXISTS, ERROR_FILE_NOT_FOUND, ERROR_LOCK_VIOLATION,
    ERROR_SHARING_VIOLATION, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_ATTRIBUTE_TAG_INFO, FILE_DISPOSITION_INFO, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_READ_DATA,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FileAttributeTagInfo,
    FileDispositionInfo, FlushFileBuffers, GetFileInformationByHandleEx, OPEN_EXISTING,
    SYNCHRONIZE, SetFileInformationByHandle,
};

use super::{
    ATOMIC_CANDIDATE_MARKER, BoundAtomicPublishError, DetailedAtomicError, DetailedAtomicOutcome,
    TEMP_SEQUENCE, detailed_error, pause_at, publication_candidate_name,
};
use crate::windows_identity::{WindowsFileIdentity, file_identity};
use crate::windows_ntcreate::{nt_create_relative, nt_rename_relative};
use crate::windows_sync_dir::WindowsFlatDirectory;

#[path = "windows_ntfs.rs"]
mod ntfs;
pub(crate) use ntfs::local_ntfs;
pub use ntfs::{
    NtfsPublicationError, checkpoint_ntfs_ledger, checkpoint_ntfs_operation,
    confirm_ntfs_observation, confirm_ntfs_record, preflight_ntfs_ledger, publish_ntfs_record,
    remove_ntfs_stage, replace_ntfs_observed,
};

const MAX_PUBLICATION_ATTEMPTS: usize = 4;
const PUBLICATION_RETRY_DELAY: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DestinationState {
    Absent,
    Present(WindowsFileIdentity),
}

#[derive(Debug)]
enum ParentNamespaceChange {
    RetainedIdentity,
    Pathname,
}

impl std::fmt::Display for ParentNamespaceChange {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RetainedIdentity => {
                formatter.write_str("bound parent identity changed before publication")
            }
            Self::Pathname => formatter.write_str("parent pathname changed before publication"),
        }
    }
}

impl std::error::Error for ParentNamespaceChange {}

fn parent_namespace_changed_error(change: ParentNamespaceChange) -> io::Error {
    io::Error::other(change)
}

pub(crate) fn namespace_change_message(
    cause: &(dyn std::error::Error + Send + Sync + 'static),
) -> Option<solstone_core_cli_copy::MessageDetail> {
    let id = match cause.downcast_ref::<ParentNamespaceChange>()? {
        ParentNamespaceChange::RetainedIdentity => {
            "journal.cli.describe.pipeline.retry.io.parent.identity"
        }
        ParentNamespaceChange::Pathname => "journal.cli.describe.pipeline.retry.io.parent.rename",
    };
    Some(solstone_core_cli_copy::MessageDetail::message(id, []))
}

fn is_parent_namespace_change(error: &DetailedAtomicError) -> bool {
    error
        .source
        .get_ref()
        .and_then(|source| source.downcast_ref::<ParentNamespaceChange>())
        .is_some()
}

/// Atomically replace one regular destination beneath an existing real parent.
pub(super) fn atomic_replace_detailed(
    path: &Path,
    contents: &[u8],
    mode: u32,
    publish_checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<DetailedAtomicOutcome, DetailedAtomicError> {
    if mode > 0o777 {
        return Err(detailed_error(
            path,
            "validate mode",
            io::Error::new(io::ErrorKind::InvalidInput, "mode exceeds 0o777"),
        ));
    }
    let parent_path = path
        .parent()
        .filter(|item| !item.as_os_str().is_empty())
        .ok_or_else(|| {
            detailed_error(
                path,
                "validate destination",
                io::Error::new(io::ErrorKind::InvalidInput, "destination has no parent"),
            )
        })?;
    let destination_name = normal_name(path.file_name()).ok_or_else(|| {
        detailed_error(
            path,
            "validate destination",
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "destination has no normal name",
            ),
        )
    })?;

    let (parent, parent_identity) = open_parent_no_follow(parent_path)
        .map_err(|source| detailed_error(path, "open parent", source))?;
    publish_relative(
        path,
        parent_path,
        &parent,
        &parent,
        parent_identity,
        destination_name,
        contents,
        mode,
        publish_checkpoint,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn publish_relative(
    path: &Path,
    parent_path: &Path,
    parent: &OwnedHandle,
    stages: &OwnedHandle,
    parent_identity: WindowsFileIdentity,
    destination_name: &OsStr,
    contents: &[u8],
    mode: u32,
    publish_checkpoint: &dyn Fn() -> Result<(), String>,
    mut origin: Option<&mut Option<(OwnedHandle, WindowsFileIdentity)>>,
) -> Result<DetailedAtomicOutcome, DetailedAtomicError> {
    publish_checkpoint().map_err(|detail| {
        detailed_error(
            path,
            "authorize stage",
            io::Error::new(io::ErrorKind::Interrupted, detail),
        )
    })?;
    let initial_destination = inspect_relative_destination(parent, destination_name)
        .map_err(|source| detailed_error(path, "inspect destination", source))?;
    checkpoint("temp-create").map_err(|source| detailed_error(path, "create stage", source))?;
    publish_checkpoint().map_err(|detail| {
        detailed_error(
            path,
            "authorize stage creation",
            io::Error::new(io::ErrorKind::Interrupted, detail),
        )
    })?;
    let (stage_name, mut stage_writer) = allocate_stage(stages, destination_name, origin.is_some())
        .map_err(|source| detailed_error(path, "create stage", source))?;
    let stage_identity = match validate_regular_handle(stage_writer.as_raw_handle())
        .and_then(|()| file_identity(stage_writer.as_raw_handle()))
    {
        Ok(identity) => identity,
        Err(source) => {
            return Err(cleanup_stage_handle_error(
                path,
                origin.is_some().then_some(stages),
                stage_writer,
                stage_name,
                "validate stage",
                source,
            ));
        }
    };
    pause_at("temp-create");

    let prepared = (|| -> io::Result<()> {
        checkpoint("write")?;
        if origin.is_some() {
            publish_checkpoint().map_err(|_| io::ErrorKind::PermissionDenied)?;
            if !private_stage(
                stages,
                &stage_name,
                stage_writer.as_raw_handle(),
                stage_identity,
            ) {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
        }
        stage_writer.write_all(contents)?;
        #[cfg(all(test, feature = "full-tests"))]
        if origin.is_some() {
            crate::windows_custody::written(contents.len());
        }
        pause_at("write");
        super::apply_mode(&stage_writer, mode)?;
        checkpoint("fsync-file")?;
        flush_handle(stage_writer.as_raw_handle())?;
        pause_at("fsync-file");
        validate_regular_handle(stage_writer.as_raw_handle())?;
        if file_identity(stage_writer.as_raw_handle())? != stage_identity {
            return Err(io::Error::other(
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.describe.pipeline.retry.io.prepare",
                    [],
                ),
            ));
        }
        Ok(())
    })();
    if let Err(source) = prepared {
        if origin.is_some() {
            return Err(cleanup_stage_handle_error(
                path,
                origin.is_some().then_some(stages),
                stage_writer,
                stage_name,
                "prepare stage",
                source,
            ));
        }
        drop(stage_writer);
        return Err(cleanup_stage_error(
            path,
            stages,
            &stage_name,
            stage_identity,
            "prepare stage",
            source,
        ));
    }
    // A private stage denies delete and write sharing continuously through
    // the rename. Reopen only for an independent name and custody check.
    let stage = if origin.is_some() {
        OwnedHandle::from(stage_writer)
    } else {
        drop(stage_writer);
        checkpoint("close").map_err(|source| {
            cleanup_stage_error(
                path,
                stages,
                &stage_name,
                stage_identity,
                "close stage",
                source,
            )
        })?;
        pause_at("close");

        open_stage_for_publication(stages, &stage_name, stage_identity, false).map_err(
            |source| {
                cleanup_stage_error(
                    path,
                    stages,
                    &stage_name,
                    stage_identity,
                    "reopen stage",
                    source,
                )
            },
        )?
    };
    let mut stage = Some(stage);
    for attempt in 0..MAX_PUBLICATION_ATTEMPTS {
        if let Err(source) = checkpoint("before-publication-revalidation") {
            return Err(cleanup_stage_handle_error(
                path,
                origin.is_some().then_some(stages),
                stage.take().expect("stage remains live before publication"),
                stage_name,
                "reverify before publication",
                source,
            ));
        }
        let stage_handle = stage
            .as_ref()
            .expect("stage remains live until publication");
        if let Err(source) = revalidate_before_publication(
            parent_path,
            parent,
            parent_identity,
            stages,
            stage_handle,
            &stage_name,
            stage_identity,
            destination_name,
            initial_destination,
            origin.is_some(),
        ) {
            return Err(cleanup_stage_handle_error(
                path,
                origin.is_some().then_some(stages),
                stage.take().expect("stage remains live before publication"),
                stage_name,
                "reverify before publication",
                source,
            ));
        }

        if let Err(detail) = publish_checkpoint() {
            return Err(cleanup_stage_handle_error(
                path,
                origin.is_some().then_some(stages),
                stage.take().expect("stage remains live before publication"),
                stage_name,
                "publish checkpoint",
                io::Error::new(io::ErrorKind::Interrupted, detail),
            ));
        }
        match move_stage_to_destination(
            parent_path,
            parent,
            stage_handle,
            &stage_name,
            destination_name,
            origin.is_some(),
            &|| {
                publish_checkpoint()?;
                if origin.is_some()
                    && !private_stage(
                        stages,
                        &stage_name,
                        stage_handle.as_raw_handle(),
                        stage_identity,
                    )
                {
                    return Err(String::new());
                }
                Ok(())
            },
        ) {
            Ok(()) => break,
            Err(source)
                if is_retryable_publication_error(&source)
                    && attempt + 1 < MAX_PUBLICATION_ATTEMPTS =>
            {
                sleep_or_record_publication_backoff(PUBLICATION_RETRY_DELAY);
            }
            Err(source) => {
                return Err(cleanup_stage_handle_error(
                    path,
                    origin.is_some().then_some(stages),
                    stage.take().expect("stage remains live before publication"),
                    stage_name,
                    "publish stage",
                    source,
                ));
            }
        }
    }
    if let Some(receipt) = origin.take() {
        let pin = open_stage_for_publication(parent, destination_name, stage_identity, true);
        match pin {
            Ok(held) => *receipt = Some((held, stage_identity)),
            Err(observation) => {
                return Ok(DetailedAtomicOutcome::PublishedParentPathUnverified {
                    observation,
                    sync_error: None,
                });
            }
        }
    }
    drop(stage.take());

    if let Err(observation) =
        observe_published_destination(parent, destination_name, stage_identity, contents)
    {
        return Ok(DetailedAtomicOutcome::PublishedParentPathUnverified {
            observation,
            sync_error: None,
        });
    }
    pause_at("post-publication-observation");

    Ok(classify_post_publication_parent(
        parent_identity,
        open_parent_no_follow(parent_path).map(|(_, identity)| identity),
    ))
}

fn classify_post_publication_parent(
    expected: WindowsFileIdentity,
    observed: io::Result<WindowsFileIdentity>,
) -> DetailedAtomicOutcome {
    match observed {
        Ok(identity) if identity == expected => DetailedAtomicOutcome::Published,
        Ok(_) => DetailedAtomicOutcome::PublishedParentPathRaced { sync_error: None },
        Err(observation) => DetailedAtomicOutcome::PublishedParentPathUnverified {
            observation,
            sync_error: None,
        },
    }
}

/// Publish beneath a parent that was retained by the caller's persistent alias lock.
///
/// The same retained parent remains load-bearing through staging, rereads, and
/// destination checks after both identity admissions succeed.
pub(super) fn atomic_replace_detailed_bound(
    parent: &WindowsFlatDirectory,
    expected_parent: WindowsFileIdentity,
    destination_name: &OsStr,
    contents: &[u8],
    mode: u32,
) -> Result<DetailedAtomicOutcome, BoundAtomicPublishError> {
    atomic_replace_detailed_bound_checked(
        parent,
        expected_parent,
        destination_name,
        contents,
        mode,
        &|| Ok(()),
    )
}

pub(super) fn atomic_replace_detailed_bound_checked(
    parent: &WindowsFlatDirectory,
    expected_parent: WindowsFileIdentity,
    destination_name: &OsStr,
    contents: &[u8],
    mode: u32,
    publish_checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<DetailedAtomicOutcome, BoundAtomicPublishError> {
    atomic_replace_between(
        parent,
        parent,
        expected_parent,
        destination_name,
        contents,
        mode,
        publish_checkpoint,
    )
}

pub(super) fn atomic_replace_between(
    parent: &WindowsFlatDirectory,
    stages: &WindowsFlatDirectory,
    expected_parent: WindowsFileIdentity,
    destination_name: &OsStr,
    contents: &[u8],
    mode: u32,
    publish_checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<DetailedAtomicOutcome, BoundAtomicPublishError> {
    if !std::ptr::eq(parent, stages) && stages.revalidate_bound().is_err() {
        return Err(BoundAtomicPublishError::NamespaceChanged);
    }
    if parent.revalidate_bound().is_err() || parent.identity() != expected_parent {
        return Err(BoundAtomicPublishError::NamespaceChanged);
    }
    let fresh_parent = open_parent_no_follow(parent.diagnostic_path())
        .map_err(|_| BoundAtomicPublishError::NamespaceChanged)?;
    if fresh_parent.1 != expected_parent {
        return Err(BoundAtomicPublishError::NamespaceChanged);
    }
    let destination_name = normal_name(Some(destination_name)).ok_or_else(|| {
        BoundAtomicPublishError::Atomic(detailed_error(
            &parent.diagnostic_path().join(destination_name),
            "validate destination",
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "destination has no normal name",
            ),
        ))
    })?;
    let path = parent.diagnostic_path().join(destination_name);
    if mode > 0o777 {
        return Err(BoundAtomicPublishError::Atomic(detailed_error(
            &path,
            "validate mode",
            io::Error::new(io::ErrorKind::InvalidInput, "mode exceeds 0o777"),
        )));
    }
    publish_relative(
        &path,
        parent.diagnostic_path(),
        parent.handle(),
        stages.handle(),
        expected_parent,
        destination_name,
        contents,
        mode,
        publish_checkpoint,
        None,
    )
    .map_err(|error| {
        if is_parent_namespace_change(&error) {
            BoundAtomicPublishError::NamespaceChanged
        } else {
            BoundAtomicPublishError::Atomic(error)
        }
    })
}

fn normal_name(value: Option<&OsStr>) -> Option<&OsStr> {
    let value = value?;
    let mut components = Path::new(value).components();
    match (components.next(), components.next()) {
        (Some(std::path::Component::Normal(component)), None) if component == value => Some(value),
        _ => None,
    }
}

pub(crate) fn current_parent(parent: &WindowsFlatDirectory) -> bool {
    open_parent_no_follow(parent.diagnostic_path()).is_ok_and(|(_, id)| id == parent.identity())
}

fn open_parent_no_follow(path: &Path) -> io::Result<(OwnedHandle, WindowsFileIdentity)> {
    let wide = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    // SAFETY: `wide` is NUL-terminated and remains live through the synchronous CreateFileW call.
    #[allow(unsafe_code)]
    let raw = unsafe {
        CreateFileW(
            wide.as_ptr(),
            FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            std::ptr::null_mut(),
        )
    };
    if raw == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: CreateFileW returned one valid owned handle, converted exactly once.
    #[allow(unsafe_code)]
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    validate_directory_handle(handle.as_raw_handle())?;
    let identity = file_identity(handle.as_raw_handle())?;
    Ok((handle, identity))
}

fn inspect_relative_destination(
    parent: &OwnedHandle,
    name: &OsStr,
) -> io::Result<DestinationState> {
    match open_existing_relative(parent, name, FILE_READ_ATTRIBUTES | SYNCHRONIZE) {
        Ok(handle) => {
            validate_regular_handle(handle.as_raw_handle())?;
            Ok(DestinationState::Present(file_identity(
                handle.as_raw_handle(),
            )?))
        }
        Err(error) if error.raw_os_error() == Some(ERROR_FILE_NOT_FOUND as i32) => {
            Ok(DestinationState::Absent)
        }
        Err(error) => Err(error),
    }
}

fn allocate_stage(
    parent: &OwnedHandle,
    destination: &OsStr,
    private: bool,
) -> io::Result<(OsString, File)> {
    for _ in 0..100 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let stage_name = publication_candidate_name(
            destination,
            ATOMIC_CANDIDATE_MARKER,
            &[u128::from(std::process::id()), u128::from(sequence)],
        );
        let opened = if private {
            crate::windows_custody::create(
                parent,
                &stage_name,
                GENERIC_READ | GENERIC_WRITE | DELETE,
                false,
            )
        } else {
            nt_create_relative(
                parent.as_raw_handle(),
                &stage_name,
                GENERIC_READ | GENERIC_WRITE | DELETE | SYNCHRONIZE,
                FILE_CREATE,
                FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
            )
        };
        match opened {
            Ok(handle) => return Ok((stage_name, File::from(handle))),
            Err(error) if error.raw_os_error() == Some(ERROR_FILE_EXISTS as i32) => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        solstone_core_cli_copy::MessageDetail::message(
            "journal.cli.describe.pipeline.retry.io.allocate",
            [],
        ),
    ))
}

fn private_stage(
    parent: &OwnedHandle,
    name: &OsStr,
    held: RawHandle,
    id: WindowsFileIdentity,
) -> bool {
    crate::windows_custody::private_file(held)
        && open_stage_for_publication(parent, name, id, true)
            .is_ok_and(|current| crate::windows_custody::private_file(current.as_raw_handle()))
}

fn open_stage_for_publication(
    parent: &OwnedHandle,
    stage_name: &OsStr,
    expected_identity: WindowsFileIdentity,
    private: bool,
) -> io::Result<OwnedHandle> {
    let handle = open_existing_relative(
        parent,
        stage_name,
        FILE_READ_ATTRIBUTES
            | FILE_READ_DATA
            | SYNCHRONIZE
            | if private {
                windows_sys::Win32::Storage::FileSystem::READ_CONTROL
            } else {
                DELETE
            },
    )?;
    validate_regular_handle(handle.as_raw_handle())?;
    if file_identity(handle.as_raw_handle())? != expected_identity {
        return Err(io::Error::other(
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.describe.pipeline.retry.io.stage.namespace",
                [],
            ),
        ));
    }
    Ok(handle)
}

#[allow(clippy::too_many_arguments)]
fn revalidate_before_publication(
    parent_path: &Path,
    parent: &OwnedHandle,
    parent_identity: WindowsFileIdentity,
    stages: &OwnedHandle,
    stage: &OwnedHandle,
    stage_name: &OsStr,
    stage_identity: WindowsFileIdentity,
    destination_name: &OsStr,
    initial_destination: DestinationState,
    private: bool,
) -> io::Result<()> {
    validate_directory_handle(parent.as_raw_handle())?;
    if file_identity(parent.as_raw_handle())? != parent_identity {
        return Err(parent_namespace_changed_error(
            ParentNamespaceChange::RetainedIdentity,
        ));
    }
    let (_, current_parent) = open_parent_no_follow(parent_path)?;
    if current_parent != parent_identity {
        return Err(parent_namespace_changed_error(
            ParentNamespaceChange::Pathname,
        ));
    }
    validate_regular_handle(stage.as_raw_handle())?;
    if file_identity(stage.as_raw_handle())? != stage_identity {
        return Err(io::Error::other(
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.describe.pipeline.retry.io.stage.identity",
                [],
            ),
        ));
    }
    let reopened_stage = open_stage_for_publication(stages, stage_name, stage_identity, private)?;
    drop(reopened_stage);
    if inspect_relative_destination(parent, destination_name)? != initial_destination {
        return Err(io::Error::other(
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.describe.pipeline.retry.io.dest.namespace",
                [],
            ),
        ));
    }
    checkpoint("pre-publication-validation")?;
    pause_at("pre-publication-validation");
    Ok(())
}

fn move_stage_to_destination(
    parent_path: &Path,
    parent: &OwnedHandle,
    stage: &OwnedHandle,
    stage_name: &OsStr,
    destination_name: &OsStr,
    observed: bool,
    publish_checkpoint: &dyn Fn() -> Result<(), String>,
) -> io::Result<()> {
    checkpoint("rename")?;
    pause_at_terminal_move_receipt(parent_path, stage_name);
    publish_checkpoint().map_err(|detail| io::Error::new(io::ErrorKind::Interrupted, detail))?;
    checkpoint("authorized-rename")?;
    let result = if observed {
        crate::windows_ntcreate::replace_observed(
            parent.as_raw_handle(),
            stage.as_raw_handle(),
            destination_name,
        )
    } else {
        nt_rename_relative(
            parent.as_raw_handle(),
            stage.as_raw_handle(),
            destination_name,
            true,
        )
    };
    #[cfg(any(test, feature = "test-hooks"))]
    if result.is_ok()
        || result
            .as_ref()
            .err()
            .is_some_and(|error| error.raw_os_error().is_some())
    {
        // Only the shared helper's native attempts succeed or have a raw OS
        // error. Buffer validation failures do not count as native moves.
        record_windows_real_move();
    }
    result?;
    pause_at("rename");
    Ok(())
}

fn observe_published_destination(
    parent: &OwnedHandle,
    destination: &OsStr,
    expected_identity: WindowsFileIdentity,
    expected_contents: &[u8],
) -> io::Result<()> {
    checkpoint("post-publication-observation")?;
    let handle = open_existing_relative(
        parent,
        destination,
        FILE_READ_ATTRIBUTES | FILE_READ_DATA | SYNCHRONIZE,
    )?;
    validate_regular_handle(handle.as_raw_handle())?;
    if file_identity(handle.as_raw_handle())? != expected_identity {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "published destination identity changed before verification",
        ));
    }
    let file = File::from(handle);
    let mut bytes = Vec::new();
    file.take(expected_contents.len() as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes != expected_contents {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "published destination bytes changed before verification",
        ));
    }
    checkpoint("post-publication-reread")?;
    Ok(())
}

fn cleanup_stage_error(
    path: &Path,
    parent: &OwnedHandle,
    stage_name: &OsStr,
    stage_identity: WindowsFileIdentity,
    operation: &'static str,
    source: io::Error,
) -> DetailedAtomicError {
    let cleanup = open_stage_for_publication(parent, stage_name, stage_identity, false)
        .and_then(cleanup_stage_handle)
        .err();
    DetailedAtomicError {
        path: path.to_path_buf(),
        operation,
        source,
        orphan_stage: cleanup.as_ref().map(|_| stage_name.to_os_string()),
        cleanup_error: cleanup,
    }
}

fn cleanup_stage_handle_error(
    path: &Path,
    private: Option<&OwnedHandle>,
    stage: impl Into<OwnedHandle>,
    stage_name: OsString,
    operation: &'static str,
    source: io::Error,
) -> DetailedAtomicError {
    let handle = stage.into();
    let cleanup = match private {
        Some(parent) => ntfs::empty_and_remove(parent, &stage_name, handle),
        None => cleanup_stage_handle(handle),
    }
    .err();
    DetailedAtomicError {
        path: path.to_path_buf(),
        operation,
        source,
        orphan_stage: cleanup.as_ref().map(|_| stage_name),
        cleanup_error: cleanup,
    }
}

fn cleanup_stage_handle(stage: impl AsRawHandle) -> io::Result<()> {
    checkpoint("cleanup")?;
    let mut disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: `stage` is an owned file handle opened with DELETE access; `disposition`
    // is initialized for the exact FileDispositionInfo buffer size and remains live for the call.
    #[allow(unsafe_code)]
    let result = unsafe {
        SetFileInformationByHandle(
            stage.as_raw_handle(),
            FileDispositionInfo,
            (&mut disposition as *mut FILE_DISPOSITION_INFO).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    };
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    drop(stage);
    pause_at("cleanup");
    Ok(())
}

fn open_existing_relative(
    parent: &OwnedHandle,
    name: &OsStr,
    desired_access: u32,
) -> io::Result<OwnedHandle> {
    nt_create_relative(
        parent.as_raw_handle(),
        name,
        desired_access,
        FILE_OPEN,
        FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
    )
}

fn validate_directory_handle(handle: RawHandle) -> io::Result<()> {
    let attributes = attribute_tag(handle)?;
    if attributes.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other(
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.describe.pipeline.retry.io.parent.reparse",
                [],
            ),
        ));
    }
    if attributes.FileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0 {
        return Err(io::Error::other(
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.describe.pipeline.retry.io.parent.kind",
                [],
            ),
        ));
    }
    Ok(())
}

fn validate_regular_handle(handle: RawHandle) -> io::Result<()> {
    let attributes = attribute_tag(handle)?;
    if attributes.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other(
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.describe.pipeline.retry.io.file.reparse",
                [],
            ),
        ));
    }
    if attributes.FileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        return Err(io::Error::other(
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.describe.pipeline.retry.io.file.kind",
                [],
            ),
        ));
    }
    Ok(())
}

fn attribute_tag(handle: RawHandle) -> io::Result<FILE_ATTRIBUTE_TAG_INFO> {
    let mut info = FILE_ATTRIBUTE_TAG_INFO::default();
    // SAFETY: `info` is writable for its exact buffer size and `handle` remains valid
    // for the synchronous GetFileInformationByHandleEx call.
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
        .ok_or_else(io::Error::last_os_error)
}

#[cfg(feature = "test-hooks")]
thread_local! {
    static FAILED_FLUSH: std::cell::Cell<Option<WindowsFileIdentity>> = const { std::cell::Cell::new(None) };
}

/// Consume the last failed native flush identity on this test thread.
#[cfg(feature = "test-hooks")]
pub fn take_failed_ntfs_flush() -> Option<WindowsFileIdentity> {
    FAILED_FLUSH.take()
}

fn flush_handle(handle: RawHandle) -> io::Result<()> {
    // SAFETY: `handle` remains valid for the synchronous FlushFileBuffers call.
    #[allow(unsafe_code)]
    let result = unsafe { FlushFileBuffers(handle) };
    let status = (result != 0)
        .then_some(())
        .ok_or_else(io::Error::last_os_error);
    #[cfg(all(test, feature = "full-tests"))]
    ntfs::record_flush(handle, status.is_ok());
    #[cfg(feature = "test-hooks")]
    if status.is_err() {
        FAILED_FLUSH.set(file_identity(handle).ok());
    }
    status
}

fn is_retryable_publication_error(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(code)
            if code == ERROR_SHARING_VIOLATION as i32
                || code == ERROR_LOCK_VIOLATION as i32
                || code == ERROR_ACCESS_DENIED as i32
    )
}

#[cfg(any(test, feature = "test-hooks"))]
struct WindowsPublicationTraceState {
    attempted: Vec<&'static str>,
    real_moves: usize,
    faults: Vec<WindowsPublicationFault>,
    barriers: Vec<WindowsPublicationBarrier>,
}

#[cfg(any(test, feature = "test-hooks"))]
struct WindowsPublicationFault {
    step: &'static str,
    ordinal: usize,
    raw_error: i32,
}

#[cfg(any(test, feature = "test-hooks"))]
struct WindowsPublicationBarrier {
    step: &'static str,
    ordinal: usize,
    callback: Box<dyn FnOnce()>,
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static WINDOWS_PUBLICATION_TRACE: std::cell::RefCell<Option<WindowsPublicationTraceState>> = const {
        std::cell::RefCell::new(None)
    };
    static WINDOWS_PUBLICATION_BACKOFFS: std::cell::RefCell<Option<Vec<Duration>>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(any(test, feature = "test-hooks"))]
static WINDOWS_TERMINAL_MOVE_RECEIPT_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Run `op` while recording requested publication backoffs without sleeping.
#[cfg(feature = "test-hooks")]
pub fn run_with_windows_detailed_atomic_backoffs<T>(op: impl FnOnce() -> T) -> (T, Vec<Duration>) {
    WINDOWS_PUBLICATION_BACKOFFS.with(|backoffs| {
        assert!(
            backoffs.borrow().is_none(),
            "Windows detailed publication backoff recorder is already active"
        );
        *backoffs.borrow_mut() = Some(Vec::new());
    });
    let result = op();
    let backoffs = WINDOWS_PUBLICATION_BACKOFFS.with(|backoffs| {
        backoffs
            .borrow_mut()
            .take()
            .expect("Windows detailed publication backoff recorder remains active")
    });
    (result, backoffs)
}

#[cfg(any(test, feature = "test-hooks"))]
fn sleep_or_record_publication_backoff(delay: Duration) {
    let recorded = WINDOWS_PUBLICATION_BACKOFFS.with(|backoffs| {
        let mut backoffs = backoffs.borrow_mut();
        let Some(backoffs) = backoffs.as_mut() else {
            return false;
        };
        backoffs.push(delay);
        true
    });
    if !recorded {
        thread::sleep(delay);
    }
}

#[cfg(not(any(test, feature = "test-hooks")))]
fn sleep_or_record_publication_backoff(delay: Duration) {
    thread::sleep(delay);
}

/// Inject Windows publication failures and return every checkpoint reached by `op`.
#[cfg(any(test, feature = "test-hooks"))]
pub fn run_with_windows_detailed_atomic_faults<T>(
    faults: impl IntoIterator<Item = (&'static str, usize, i32)>,
    op: impl FnOnce() -> T,
) -> (T, Vec<&'static str>, usize) {
    WINDOWS_PUBLICATION_TRACE.with(|trace| {
        assert!(
            trace.borrow().is_none(),
            "Windows detailed publication trace is already active"
        );
        *trace.borrow_mut() = Some(WindowsPublicationTraceState {
            attempted: Vec::new(),
            real_moves: 0,
            faults: faults
                .into_iter()
                .map(|(step, ordinal, raw_error)| WindowsPublicationFault {
                    step,
                    ordinal,
                    raw_error,
                })
                .collect(),
            barriers: Vec::new(),
        });
    });
    let result = op();
    let state = WINDOWS_PUBLICATION_TRACE.with(|trace| {
        trace
            .borrow_mut()
            .take()
            .expect("Windows detailed publication trace remains active")
    });
    (result, state.attempted, state.real_moves)
}

/// Run `op` with one deterministic Windows detailed-publication barrier callback.
#[cfg(any(test, feature = "test-hooks"))]
pub fn run_with_windows_detailed_atomic_barrier<T>(
    step: &'static str,
    ordinal: usize,
    callback: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> (T, bool) {
    WINDOWS_PUBLICATION_TRACE.with(|trace| {
        assert!(
            trace.borrow().is_none(),
            "Windows detailed publication trace is already active"
        );
        *trace.borrow_mut() = Some(WindowsPublicationTraceState {
            attempted: Vec::new(),
            real_moves: 0,
            faults: Vec::new(),
            barriers: vec![WindowsPublicationBarrier {
                step,
                ordinal,
                callback: Box::new(callback),
            }],
        });
    });
    let result = op();
    let state = WINDOWS_PUBLICATION_TRACE.with(|trace| {
        trace
            .borrow_mut()
            .take()
            .expect("Windows detailed publication trace remains active")
    });
    (result, state.barriers.is_empty())
}

/// Run `op` with injected Windows detailed-publication faults and one barrier callback.
#[cfg(any(feature = "test-hooks", all(test, feature = "full-tests")))]
pub fn run_with_windows_detailed_atomic_faults_and_barrier<T>(
    faults: impl IntoIterator<Item = (&'static str, usize, i32)>,
    step: &'static str,
    ordinal: usize,
    callback: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> (T, Vec<&'static str>, bool) {
    WINDOWS_PUBLICATION_TRACE.with(|trace| {
        assert!(
            trace.borrow().is_none(),
            "Windows detailed publication trace is already active"
        );
        *trace.borrow_mut() = Some(WindowsPublicationTraceState {
            attempted: Vec::new(),
            real_moves: 0,
            faults: faults
                .into_iter()
                .map(|(step, ordinal, raw_error)| WindowsPublicationFault {
                    step,
                    ordinal,
                    raw_error,
                })
                .collect(),
            barriers: vec![WindowsPublicationBarrier {
                step,
                ordinal,
                callback: Box::new(callback),
            }],
        });
    });
    let result = op();
    let state = WINDOWS_PUBLICATION_TRACE.with(|trace| {
        trace
            .borrow_mut()
            .take()
            .expect("Windows detailed publication trace remains active")
    });
    (result, state.attempted, state.barriers.is_empty())
}

/// Run `op` with injected faults and two deterministic barrier callbacks.
#[cfg(feature = "test-hooks")]
#[allow(clippy::too_many_arguments)] // test hook: each barrier is a (step, ordinal, callback) triple
pub fn run_with_windows_detailed_atomic_faults_and_two_barriers<T>(
    faults: impl IntoIterator<Item = (&'static str, usize, i32)>,
    first_step: &'static str,
    first_ordinal: usize,
    first_callback: impl FnOnce() + 'static,
    second_step: &'static str,
    second_ordinal: usize,
    second_callback: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> (T, Vec<&'static str>, usize) {
    WINDOWS_PUBLICATION_TRACE.with(|trace| {
        assert!(
            trace.borrow().is_none(),
            "Windows detailed publication trace is already active"
        );
        *trace.borrow_mut() = Some(WindowsPublicationTraceState {
            attempted: Vec::new(),
            real_moves: 0,
            faults: faults
                .into_iter()
                .map(|(step, ordinal, raw_error)| WindowsPublicationFault {
                    step,
                    ordinal,
                    raw_error,
                })
                .collect(),
            barriers: vec![
                WindowsPublicationBarrier {
                    step: first_step,
                    ordinal: first_ordinal,
                    callback: Box::new(first_callback),
                },
                WindowsPublicationBarrier {
                    step: second_step,
                    ordinal: second_ordinal,
                    callback: Box::new(second_callback),
                },
            ],
        });
    });
    let result = op();
    let state = WINDOWS_PUBLICATION_TRACE.with(|trace| {
        trace
            .borrow_mut()
            .take()
            .expect("Windows detailed publication trace remains active")
    });
    let barriers_fired = 2 - state.barriers.len();
    (result, state.attempted, barriers_fired)
}

#[cfg(any(test, feature = "test-hooks"))]
pub(crate) fn checkpoint(step: &'static str) -> io::Result<()> {
    let (fault, barrier) = WINDOWS_PUBLICATION_TRACE.with(|trace| {
        let mut trace = trace.borrow_mut();
        let Some(state) = trace.as_mut() else {
            return (None, None);
        };
        state.attempted.push(step);
        let ordinal = state
            .attempted
            .iter()
            .filter(|candidate| **candidate == step)
            .count();
        let fault = state
            .faults
            .iter()
            .position(|fault| fault.step == step && fault.ordinal == ordinal)
            .map(|index| state.faults.remove(index).raw_error);
        if fault.is_some() {
            return (fault, None);
        }
        let barrier = state
            .barriers
            .iter()
            .position(|barrier| barrier.step == step && barrier.ordinal == ordinal)
            .map(|index| state.barriers.remove(index).callback);
        (None, barrier)
    });
    if let Some(raw_error) = fault {
        return Err(io::Error::from_raw_os_error(raw_error));
    }
    if let Some(callback) = barrier {
        callback();
    }
    Ok(())
}

#[cfg(any(test, feature = "test-hooks"))]
fn record_windows_real_move() {
    WINDOWS_TERMINAL_MOVE_RECEIPT_COUNT.fetch_add(1, Ordering::Relaxed);
    WINDOWS_PUBLICATION_TRACE.with(|trace| {
        if let Some(state) = trace.borrow_mut().as_mut() {
            state.real_moves += 1;
        }
    });
}

#[cfg(any(test, feature = "test-hooks"))]
fn pause_at_terminal_move_receipt(parent_path: &Path, stage_name: &OsStr) {
    if std::env::var("JOURNAL_IO_TEST_PAUSE_AT").ok().as_deref() != Some("terminal-move") {
        return;
    }
    if let Ok(marker) = std::env::var("JOURNAL_IO_TEST_MARKER")
        && let Ok(file) = File::open(parent_path.join(stage_name))
        && let Ok(identity) = file_identity(file.as_raw_handle())
    {
        let moves_so_far = WINDOWS_TERMINAL_MOVE_RECEIPT_COUNT.load(Ordering::Relaxed);
        let file_id_hex = identity
            .file_id()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        let payload = format!(
            "pid={}\nstage={}\nvolume_serial={}\nfile_id={}\nterminal_move_snapshot_present=1\nterminal_move_snapshot_count={}\n",
            std::process::id(),
            stage_name.to_string_lossy(),
            identity.volume_serial(),
            file_id_hex,
            moves_so_far,
        );
        let _ = fs::write(marker, payload);
    }
    loop {
        thread::sleep(Duration::from_millis(25));
    }
}

#[cfg(not(any(test, feature = "test-hooks")))]
fn pause_at_terminal_move_receipt(_parent_path: &Path, _stage_name: &OsStr) {}

#[cfg(not(any(test, feature = "test-hooks")))]
pub(super) fn checkpoint(_step: &'static str) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_LIST_DIRECTORY,
        FILE_READ_ATTRIBUTES, FILE_TRAVERSE, OPEN_EXISTING,
    };

    use super::{
        WindowsFileIdentity, classify_post_publication_parent,
        run_with_windows_detailed_atomic_barrier, run_with_windows_detailed_atomic_faults,
    };
    use crate::atomic::{DetailedAtomicOutcome, atomic_replace_detailed_bound};
    use crate::locking::{acquire_existing_parent_lock_bound, open_windows_path};
    use crate::test_support::TempDir;
    use crate::windows_sync_dir::{
        WindowsFlatDirectory, create_or_open_windows_flat_directory_bound,
    };

    pub(super) const LOCK_NAME: &str = ".bound-publication-test.lock";
    const DESTINATION_NAME: &str = "bound-publication-test.dat";
    const PUBLISHED_BYTES: &[u8] = b"bound publication record";

    fn root_handle(path: &Path) -> std::fs::File {
        open_windows_path(
            path,
            FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | FILE_TRAVERSE,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
        )
        .unwrap()
    }

    pub(super) fn bound_parent_fixture() -> (
        TempDir,
        WindowsFlatDirectory,
        crate::locking::BoundParentLock,
        PathBuf,
    ) {
        let temporary = TempDir::new();
        let root = root_handle(temporary.path());
        let parent_path = temporary.path().join("publication-parent");
        let parent = create_or_open_windows_flat_directory_bound(
            &root,
            OsStr::new("publication-parent"),
            temporary.path(),
        )
        .unwrap();
        let lock = acquire_existing_parent_lock_bound(
            &parent,
            OsStr::new(LOCK_NAME),
            Duration::from_secs(1),
            Duration::from_millis(10),
        )
        .unwrap();
        (temporary, parent, lock, parent_path)
    }

    pub(super) fn assert_directory_contains_only(directory: &Path, names: &[&str]) {
        let mut found = fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>();
        found.sort();
        let mut expected = names
            .iter()
            .map(std::ffi::OsString::from)
            .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(
            found,
            expected,
            "unexpected entries in {}",
            directory.display()
        );
    }

    #[test]
    fn bound_publication_uses_retained_parent_and_publishes_bytes() {
        let (_temporary, parent, lock, parent_path) = bound_parent_fixture();

        let result = atomic_replace_detailed_bound(
            &parent,
            &lock,
            OsStr::new(DESTINATION_NAME),
            PUBLISHED_BYTES,
            0o600,
        );

        assert!(matches!(result, Ok(DetailedAtomicOutcome::Published)));
        assert_eq!(
            fs::read(parent_path.join(DESTINATION_NAME)).unwrap(),
            PUBLISHED_BYTES
        );
    }

    #[test]
    fn persistent_bound_parent_prevents_path_rebind_before_staging() {
        let (_temporary, parent, lock, parent_path) = bound_parent_fixture();
        let retired_parent = parent_path.with_extension("retired");
        let rename_error = fs::rename(&parent_path, &retired_parent).unwrap_err();
        assert_eq!(
            rename_error.raw_os_error(),
            Some(ERROR_ACCESS_DENIED as i32)
        );

        let result = atomic_replace_detailed_bound(
            &parent,
            &lock,
            OsStr::new(DESTINATION_NAME),
            PUBLISHED_BYTES,
            0o600,
        );

        assert!(matches!(result, Ok(DetailedAtomicOutcome::Published)));
        assert_directory_contains_only(&parent_path, &[DESTINATION_NAME, LOCK_NAME]);
        assert!(!retired_parent.exists());
    }

    #[test]
    fn persistent_bound_parent_prevents_mid_publish_path_rebind() {
        let (_temporary, parent, lock, parent_path) = bound_parent_fixture();
        let retired_parent = parent_path.with_extension("retired");
        let parent_to_replace = parent_path.clone();
        let retired_for_barrier = retired_parent.clone();
        let rename_error = std::sync::Arc::new(std::sync::Mutex::new(None));
        let rename_error_for_barrier = std::sync::Arc::clone(&rename_error);
        let (result, fired) = run_with_windows_detailed_atomic_barrier(
            "close",
            1,
            move || {
                let error = fs::rename(&parent_to_replace, &retired_for_barrier).unwrap_err();
                *rename_error_for_barrier.lock().unwrap() = error.raw_os_error();
            },
            || {
                atomic_replace_detailed_bound(
                    &parent,
                    &lock,
                    OsStr::new(DESTINATION_NAME),
                    PUBLISHED_BYTES,
                    0o600,
                )
            },
        );

        assert!(
            fired,
            "mid-publication parent replacement was not attempted"
        );
        assert_eq!(
            *rename_error.lock().unwrap(),
            Some(ERROR_ACCESS_DENIED as i32)
        );
        assert!(matches!(result, Ok(DetailedAtomicOutcome::Published)));
        assert_directory_contains_only(&parent_path, &[DESTINATION_NAME, LOCK_NAME]);
        assert!(!retired_parent.exists());
    }

    #[test]
    fn bound_publication_reports_unverified_after_a_landed_move_and_failed_reread() {
        let (_temporary, parent, lock, parent_path) = bound_parent_fixture();
        let (result, attempted, real_moves) = run_with_windows_detailed_atomic_faults(
            [(
                "post-publication-observation",
                1,
                ERROR_ACCESS_DENIED as i32,
            )],
            || {
                atomic_replace_detailed_bound(
                    &parent,
                    &lock,
                    OsStr::new(DESTINATION_NAME),
                    PUBLISHED_BYTES,
                    0o600,
                )
            },
        );

        assert!(matches!(
            result,
            Ok(DetailedAtomicOutcome::PublishedParentPathUnverified { .. })
        ));
        assert_eq!(real_moves, 1, "the terminal move must have landed");
        assert!(attempted.contains(&"post-publication-observation"));
        assert_eq!(
            fs::read(parent_path.join(DESTINATION_NAME)).unwrap(),
            PUBLISHED_BYTES,
            "an unverified result must still prove the landed replacement"
        );
    }

    #[test]
    fn post_publication_parent_classifier_reports_a_fresh_identity_mismatch_as_raced() {
        let (_temporary, parent, _lock, _parent_path) = bound_parent_fixture();
        let expected = parent.identity();
        let mut other_file_id = expected.file_id();
        other_file_id[0] ^= 0xff;
        let observed = WindowsFileIdentity::from_parts(expected.volume_serial(), other_file_id);
        let result = classify_post_publication_parent(expected, Ok(observed));
        assert!(matches!(
            result,
            DetailedAtomicOutcome::PublishedParentPathRaced { .. }
        ));
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod ancestor_cut_tests {
    use std::ffi::OsStr;
    use std::fs::{self, File};
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION};

    use super::{file_identity, run_with_windows_detailed_atomic_barrier};
    use crate::atomic::{DetailedAtomicOutcome, atomic_replace_detailed_bound};
    use crate::journal_root::{JournalRoot, ObjectIdentity};
    use crate::locking::{BoundParentLock, acquire_existing_parent_lock_bound};
    use crate::media::MediaDirectory;
    use crate::windows_identity::WindowsFileIdentity;
    use crate::windows_sync_dir::{WindowsFlatDirectory, open_windows_flat_directory_bound};

    const DESTINATION: &str = "journal.json";
    const LOCK: &str = "journal.json.lock";
    const ORIGINAL: &[u8] = b"original config";
    const PREPARED: &[u8] = b"prepared config";
    const COMPETITOR: &[u8] = b"replacement destination";
    const COMPETITOR_STAGE: &[u8] = b"replacement stage";

    struct Fixture {
        _temp: tempfile::TempDir,
        ancestor: PathBuf,
        journal: PathBuf,
        config: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let temp = match std::env::var_os("SOLSTONE_MEDIA_TEST_ROOT") {
                Some(root) => tempfile::tempdir_in(root).unwrap(),
                None => tempfile::tempdir().unwrap(),
            };
            let ancestor = temp.path().join("ancestor");
            let journal = ancestor.join("journal");
            let config = journal.join("config");
            fs::create_dir_all(&config).unwrap();
            fs::write(config.join(DESTINATION), ORIGINAL).unwrap();
            Self {
                _temp: temp,
                ancestor,
                journal,
                config,
            }
        }

        fn admission(
            &self,
        ) -> (
            Arc<JournalRoot>,
            Arc<MediaDirectory>,
            WindowsFlatDirectory,
            BoundParentLock,
        ) {
            let root = Arc::new(JournalRoot::open(&self.journal).unwrap());
            let media = MediaDirectory::open(Arc::clone(&root), Path::new("config")).unwrap();
            let flat = open_windows_flat_directory_bound(
                root.as_ref(),
                OsStr::new("config"),
                root.canonical_path(),
            )
            .unwrap()
            .unwrap();
            let identity = flat.identity();
            assert_eq!(
                media.object_identity(),
                ObjectIdentity::from_volume_and_file_id(
                    identity.volume_serial(),
                    identity.file_id()
                )
            );
            root.revalidate_canonical_binding().unwrap();
            media.revalidate().unwrap();
            let lock = acquire_existing_parent_lock_bound(
                &flat,
                OsStr::new(LOCK),
                Duration::from_secs(1),
                Duration::from_millis(10),
            )
            .unwrap();
            (root, media, flat, lock)
        }

        fn cut(&self, level: usize) -> &Path {
            match level {
                0 => &self.config,
                1 => &self.journal,
                _ => &self.ancestor,
            }
        }
    }

    fn staged_file(config: &Path) -> PathBuf {
        let entries = fs::read_dir(config)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.file_name() != Some(OsStr::new(DESTINATION))
                    && path.file_name() != Some(OsStr::new(LOCK))
            })
            .collect::<Vec<_>>();
        assert_eq!(entries.len(), 1, "must observe the one real staged file");
        entries[0].clone()
    }

    fn identity(path: &Path) -> WindowsFileIdentity {
        file_identity(File::open(path).unwrap().as_raw_handle()).unwrap()
    }

    #[test]
    fn unguarded_parent_root_and_ancestor_substitution_controls_succeed() {
        for level in 0..3 {
            let f = Fixture::new();
            let cut = f.cut(level);
            let saved = cut.with_extension("retired");
            let original_config = saved.join(f.config.strip_prefix(cut).unwrap());
            fs::rename(cut, &saved).unwrap();
            fs::create_dir_all(&f.config).unwrap();
            fs::write(f.config.join(DESTINATION), COMPETITOR).unwrap();
            assert_eq!(
                fs::read(original_config.join(DESTINATION)).unwrap(),
                ORIGINAL
            );
            assert_eq!(fs::read(f.config.join(DESTINATION)).unwrap(), COMPETITOR);
            eprintln!(
                "UNGUARDED_SUBSTITUTION level={level} path={} success=true",
                cut.display()
            );
        }
    }

    #[test]
    fn guarded_positive_publication_confirms_real_stage_full_identity() {
        let f = Fixture::new();
        let (root, media, flat, lock) = f.admission();
        let stage_id = Arc::new(Mutex::new(None));
        let captured_id = Arc::clone(&stage_id);
        let config = f.config.clone();
        let (outcome, fired) = run_with_windows_detailed_atomic_barrier(
            "rename",
            1,
            move || {
                *captured_id.lock().unwrap() = Some(identity(&staged_file(&config)));
            },
            || {
                atomic_replace_detailed_bound(
                    &flat,
                    &lock,
                    OsStr::new(DESTINATION),
                    PREPARED,
                    0o600,
                )
            },
        );
        eprintln!("GUARDED_POSITIVE outcome={outcome:?} metadata_durability=unproven");
        assert!(fired);
        assert!(matches!(outcome, Ok(DetailedAtomicOutcome::Published)));
        assert_eq!(fs::read(f.config.join(DESTINATION)).unwrap(), PREPARED);
        assert_eq!(
            Some(identity(&f.config.join(DESTINATION))),
            *stage_id.lock().unwrap()
        );
        root.revalidate_canonical_binding().unwrap();
        media.revalidate().unwrap();
        // Published is effect/name evidence; this Windows primitive does not sync the parent.
    }

    #[test]
    fn final_gap_parent_root_and_ancestor_cuts_preserve_replacement_namespace() {
        for level in 0..3 {
            let f = Fixture::new();
            let (root, media, flat, lock) = f.admission();
            let cut = f.cut(level).to_path_buf();
            let saved = cut.with_extension("retired");
            let original_config = saved.join(f.config.strip_prefix(&cut).unwrap());
            let config = f.config.clone();
            let observations = Arc::new(Mutex::new(None));
            let captured = Arc::clone(&observations);
            let (outcome, fired) = run_with_windows_detailed_atomic_barrier(
                "rename",
                1,
                move || {
                    let stage = staged_file(&config);
                    let stage_name = stage.file_name().unwrap().to_os_string();
                    let original_stage_id = identity(&stage);
                    let result = fs::rename(&cut, &saved);
                    let raw_error = result.as_ref().err().and_then(std::io::Error::raw_os_error);
                    let swapped = result.is_ok();
                    if swapped {
                        fs::create_dir_all(&config).unwrap();
                        fs::write(config.join(&stage_name), COMPETITOR_STAGE).unwrap();
                        fs::write(config.join(DESTINATION), COMPETITOR).unwrap();
                    }
                    eprintln!(
                        "FINAL_GAP_CUT level={level} path={} swapped={swapped} raw_error={raw_error:?} stage={} stage_id={original_stage_id:?}",
                        cut.display(),
                        stage_name.to_string_lossy()
                    );
                    *captured.lock().unwrap() =
                        Some((swapped, raw_error, stage_name, original_stage_id));
                },
                || {
                    atomic_replace_detailed_bound(
                        &flat,
                        &lock,
                        OsStr::new(DESTINATION),
                        PREPARED,
                        0o600,
                    )
                },
            );
            assert!(fired, "the final native cut must be reached");
            let (swapped, raw_error, stage_name, stage_id) =
                observations.lock().unwrap().take().unwrap();
            let current = fs::read(f.config.join(DESTINATION)).unwrap();
            eprintln!(
                "FINAL_GAP_RESULT level={level} outcome={outcome:?} current_bytes={current:?} metadata_durability=unproven"
            );
            if swapped {
                let original = fs::read(original_config.join(DESTINATION)).unwrap();
                eprintln!("FINAL_GAP_ORIGINAL level={level} original_bytes={original:?}");
                assert_eq!(
                    current, COMPETITOR,
                    "publication touched a replacement destination"
                );
                assert_eq!(
                    fs::read(f.config.join(stage_name)).unwrap(),
                    COMPETITOR_STAGE
                );
                assert!(!matches!(outcome, Ok(DetailedAtomicOutcome::Published)));
                assert!(original == ORIGINAL || original == PREPARED);
            } else {
                assert!(matches!(
                    raw_error,
                    Some(code) if code == ERROR_ACCESS_DENIED as i32 || code == ERROR_SHARING_VIOLATION as i32
                ));
                assert!(matches!(outcome, Ok(DetailedAtomicOutcome::Published)));
                assert_eq!(current, PREPARED);
                assert_eq!(identity(&f.config.join(DESTINATION)), stage_id);
                root.revalidate_canonical_binding().unwrap();
                media.revalidate().unwrap();
                assert!(!original_config.exists());
            }
        }
    }
}
