// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner-only records on local NTFS. The caller supplies a trusted retained
//! root outside the journal, revalidates its binding and authorizes bootstrap.

use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, OwnedHandle, RawHandle};
use std::ptr::null_mut;
use std::time::Duration;

use solstone_core_win_sid::{owner_sid, owner_sid_bytes};
use windows_sys::Wdk::Storage::FileSystem::{
    FILE_CREATE, FILE_DIRECTORY_FILE, FILE_NON_DIRECTORY_FILE, FILE_OPEN, FILE_OPEN_REPARSE_POINT,
    FILE_SYNCHRONOUS_IO_NONALERT,
};
use windows_sys::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, GENERIC_READ, GENERIC_WRITE, LocalFree,
    OBJ_CASE_INSENSITIVE,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SDDL_REVISION_1,
    SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    ACE_HEADER, ACL, CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION, GetAce, GetLengthSid,
    GetSecurityDescriptorControl, GetSecurityDescriptorDacl, GetSecurityDescriptorOwner,
    INHERITED_ACE, IsValidAcl, IsValidSecurityDescriptor, OBJECT_INHERIT_ACE,
    OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ALL_ACCESS, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, SYNCHRONIZE,
};
use windows_sys::Win32::System::SystemServices::ACCESS_ALLOWED_ACE_TYPE;

use crate::atomic::local_ntfs;
use crate::locking::{BoundParentLock, lock_bound_windows};
use crate::name_admission::check_portable_component;
use crate::windows_identity::{file_identity, file_link_count};
use crate::windows_ntcreate::{nt_create_relative, nt_create_secured};
use crate::windows_sync_dir::{
    WindowsFlatDirectory, bind_flat_directory, validate_windows_regular_handle,
};

/// A single refusal avoids exposing paths, identities or descriptor contents.
#[derive(Debug, PartialEq, Eq)]
pub struct CustodyError;

type Result<T> = std::result::Result<T, CustodyError>;

pub(crate) struct Descriptor(PSECURITY_DESCRIPTOR);

impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: both constructors return an owned LocalAlloc descriptor.
        #[allow(unsafe_code)]
        unsafe {
            LocalFree(self.0);
        }
    }
}

impl Descriptor {
    pub(crate) fn raw(&self) -> *const std::ffi::c_void {
        self.0.cast_const()
    }

    fn parse(text: &str) -> Result<Self> {
        let wide: Vec<_> = text.encode_utf16().chain(Some(0)).collect();
        let mut descriptor = null_mut();
        // SAFETY: terminated UTF-16 input and writable descriptor pointer.
        #[allow(unsafe_code)]
        let ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                null_mut(),
            )
        };
        if ok == 0 || descriptor.is_null() {
            return Err(CustodyError);
        }
        Ok(Self(descriptor))
    }

    fn private(directory: bool) -> Result<Self> {
        let sid = owner_sid().map_err(|_| CustodyError)?;
        let flags = if directory { "OICI" } else { "" };
        Self::parse(&format!("O:{sid}D:P(A;{flags};FA;;;{sid})"))
    }

    fn query(handle: RawHandle) -> Result<Self> {
        let mut descriptor = null_mut();
        // SAFETY: the caller retains the handle. Only the owned descriptor
        // is requested. No interior pointer escapes.
        #[allow(unsafe_code)]
        let result = unsafe {
            GetSecurityInfo(
                handle,
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
                &mut descriptor,
            )
        };
        if result != ERROR_SUCCESS || descriptor.is_null() {
            return Err(CustodyError);
        }
        Ok(Self(descriptor))
    }

    fn matches(&self, directory: bool) -> bool {
        let Ok(sid) = owner_sid_bytes() else {
            return false;
        };
        let (mut owner, mut acl, mut ace) = (null_mut(), null_mut::<ACL>(), null_mut());
        let (mut present, mut defaulted, mut flags, mut rev) = (0, 0, 0, 0);
        // SAFETY: Windows constructs and validates this descriptor. All
        // pointers are borrowed for its lifetime. Read only the sole ACE,
        // bounded by its header, and compare the complete binary SID.
        #[allow(unsafe_code)]
        unsafe {
            if IsValidSecurityDescriptor(self.0) == 0
                || GetSecurityDescriptorControl(self.0, &mut flags, &mut rev) == 0
                || (directory && flags & SE_DACL_PROTECTED == 0)
                || GetSecurityDescriptorOwner(self.0, &mut owner, &mut defaulted) == 0
                || owner.is_null()
                || GetLengthSid(owner) as usize != sid.len()
                || std::slice::from_raw_parts(owner.cast::<u8>(), sid.len()) != sid
                || GetSecurityDescriptorDacl(self.0, &mut present, &mut acl, &mut defaulted) == 0
                || present == 0
                || acl.is_null()
                || IsValidAcl(acl) == 0
                || (*acl).AceCount != 1
                || GetAce(acl, 0, &mut ace) == 0
                || ace.is_null()
            {
                return false;
            }
            let header = ace.cast::<ACE_HEADER>().read_unaligned();
            let header_size = size_of::<ACE_HEADER>();
            let grant_size = header_size + size_of::<u32>();
            let flags = u32::from(header.AceFlags);
            let effective = if directory {
                flags == (OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE)
            } else {
                flags == 0 || flags == INHERITED_ACE
            };
            let bytes = ace.cast::<u8>();
            effective
                && u32::from(header.AceType) == ACCESS_ALLOWED_ACE_TYPE
                && usize::from(header.AceSize) == grant_size + sid.len()
                && bytes.add(header_size).cast::<u32>().read_unaligned() == FILE_ALL_ACCESS
                && std::slice::from_raw_parts(bytes.add(grant_size), sid.len()) == sid
        }
    }
}

pub(crate) fn private_file(handle: RawHandle) -> bool {
    matches!(file_link_count(handle), Ok(1))
        && Descriptor::query(handle).is_ok_and(|d| d.matches(false))
}

/// Binds the private leaf to its original root for the life of the handle.
pub struct PrivateDirectory {
    root: OwnedHandle,
    name: std::ffi::OsString,
    directory: WindowsFlatDirectory,
}

impl std::ops::Deref for PrivateDirectory {
    type Target = WindowsFlatDirectory;
    fn deref(&self) -> &Self::Target {
        &self.directory
    }
}

pub(crate) fn private_parent(parent: &PrivateDirectory) -> bool {
    parent.revalidate_bound().is_ok()
        && local_ntfs(parent)
        && crate::atomic::current_parent(parent)
        && existing(&parent.root, &parent.name, true)
            .and_then(|handle| file_identity(handle.as_raw_handle()))
            .is_ok_and(|id| id == parent.identity())
        && Descriptor::query(parent.handle().as_raw_handle()).is_ok_and(|d| d.matches(true))
}

const OPTIONS: u32 = FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT;

pub(crate) fn create(
    parent: &OwnedHandle,
    name: &OsStr,
    access: u32,
    directory: bool,
) -> io::Result<OwnedHandle> {
    let descriptor = Descriptor::private(directory).map_err(|_| io::ErrorKind::PermissionDenied)?;
    nt_create_secured(
        parent.as_raw_handle(),
        name,
        access | SYNCHRONIZE,
        FILE_CREATE,
        OPTIONS
            | if directory {
                FILE_DIRECTORY_FILE
            } else {
                FILE_NON_DIRECTORY_FILE
            },
        OBJ_CASE_INSENSITIVE,
        if access & windows_sys::Win32::Storage::FileSystem::DELETE != 0 {
            FILE_SHARE_READ
        } else {
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE
        },
        Some(&descriptor),
    )
}

fn portable(name: &OsStr) -> Result<()> {
    check_portable_component(name.to_str().ok_or(CustodyError)?).map_err(|_| CustodyError)
}

fn existing(parent: &OwnedHandle, name: &OsStr, directory: bool) -> io::Result<OwnedHandle> {
    nt_create_relative(
        parent.as_raw_handle(),
        name,
        GENERIC_READ | SYNCHRONIZE,
        FILE_OPEN,
        OPTIONS
            | if directory {
                FILE_DIRECTORY_FILE
            } else {
                FILE_NON_DIRECTORY_FILE
            },
    )
}

/// Open a direct child without repairing its permissions. Only authorized
/// bootstrap may create it and supplies the protected descriptor at creation.
pub fn open_private_directory(
    root: &WindowsFlatDirectory,
    name: &OsStr,
    bootstrap: bool,
) -> Result<PrivateDirectory> {
    portable(name)?;
    root.revalidate_bound().map_err(|_| CustodyError)?;
    if !local_ntfs(root) || !crate::atomic::current_parent(root) {
        return Err(CustodyError);
    }
    let handle = match existing(root.handle(), name, true) {
        Ok(handle) => handle,
        Err(e) if bootstrap && e.raw_os_error() == Some(ERROR_FILE_NOT_FOUND as i32) => {
            create(root.handle(), name, GENERIC_READ, true).map_err(|_| CustodyError)?
        }
        Err(_) => return Err(CustodyError),
    };
    bind_private(root, name, handle)
}

/// Consume a first installation only when the private name was absent.
pub fn create_private_directory(
    root: &WindowsFlatDirectory,
    name: &OsStr,
) -> Result<PrivateDirectory> {
    portable(name)?;
    root.revalidate_bound().map_err(|_| CustodyError)?;
    if !local_ntfs(root) || !crate::atomic::current_parent(root) {
        return Err(CustodyError);
    }
    let handle = create(root.handle(), name, GENERIC_READ, true).map_err(|_| CustodyError)?;
    bind_private(root, name, handle)
}

fn bind_private(
    root: &WindowsFlatDirectory,
    name: &OsStr,
    handle: OwnedHandle,
) -> Result<PrivateDirectory> {
    let dir =
        bind_flat_directory(handle, root.diagnostic_entry_path(name)).map_err(|_| CustodyError)?;
    let dir = PrivateDirectory {
        root: root.handle().try_clone().map_err(|_| CustodyError)?,
        name: name.to_owned(),
        directory: dir,
    };
    if !private_parent(&dir) {
        return Err(CustodyError);
    }
    Ok(dir)
}

/// Observe one regular owner-only file and retain its full identity.
pub fn open_private_file(dir: &PrivateDirectory, name: &OsStr) -> Result<Option<File>> {
    portable(name)?;
    if !private_parent(dir) {
        return Err(CustodyError);
    }
    let handle = match existing(dir.handle(), name, false) {
        Ok(handle) => handle,
        Err(e) if e.raw_os_error() == Some(ERROR_FILE_NOT_FOUND as i32) => return Ok(None),
        Err(_) => return Err(CustodyError),
    };
    validate_windows_regular_handle(handle.as_raw_handle(), dir.diagnostic_path())
        .map_err(|_| CustodyError)?;
    if !private_file(handle.as_raw_handle()) {
        return Err(CustodyError);
    }
    Ok(Some(File::from(handle)))
}

/// Pins both the first observation and the actual locked file across retries.
pub struct PrivateLock {
    guard: BoundParentLock,
    first: File,
}

fn verify_lock(dir: &PrivateDirectory, name: &OsStr, first: &File) -> Result<()> {
    let current = open_private_file(dir, name)?.ok_or(CustodyError)?;
    let id = |file: &File| file_identity(file.as_raw_handle()).map_err(|_| CustodyError);
    if id(&current)? != id(first)? {
        return Err(CustodyError);
    }
    Ok(())
}

impl PrivateLock {
    /// Only bootstrap creates the sidecar. Contention never authorizes recreation.
    pub fn acquire(
        dir: &PrivateDirectory,
        name: &OsStr,
        bootstrap: bool,
        timeout: Duration,
    ) -> Result<Self> {
        if crate::read_only_locks_enabled() {
            return Err(CustodyError);
        }
        let first = match open_private_file(dir, name)? {
            Some(file) => file,
            None if bootstrap => {
                let file = File::from(
                    create(dir.handle(), name, GENERIC_READ | GENERIC_WRITE, false)
                        .map_err(|_| CustodyError)?,
                );
                file.sync_all().map_err(|_| CustodyError)?;
                file
            }
            None => return Err(CustodyError),
        };
        let guard = lock_bound_windows(
            &dir.directory,
            name,
            timeout,
            Duration::from_millis(10),
            false,
            &|| {
                #[cfg(all(test, feature = "full-tests"))]
                crate::atomic::private_checkpoint("ntfs-lock").map_err(|_| String::new())?;
                verify_lock(dir, name, &first).map_err(|_| String::new())
            },
        )
        .map_err(|_| CustodyError)?;
        let held = Self { guard, first };
        held.verify(dir, name)?;
        Ok(held)
    }

    /// Check the held guard and both names before each transition.
    pub fn verify(&self, dir: &PrivateDirectory, name: &OsStr) -> Result<()> {
        self.guard
            .revalidate_bound(&dir.directory, name)
            .map_err(|_| CustodyError)?;
        verify_lock(dir, name, &self.first)
    }
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    pub(crate) static WRITTEN: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn written(count: usize) {
    WRITTEN.set(WRITTEN.get() + count);
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) mod control {
    use super::*;
    use crate::locking::open_windows_path;
    use std::path::Path;
    use windows_sys::Win32::Security::Authorization::ConvertSecurityDescriptorToStringSecurityDescriptorW;
    use windows_sys::Win32::Security::SetKernelObjectSecurity;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, OPEN_EXISTING, READ_CONTROL,
        WRITE_DAC,
    };

    fn open(path: &Path, access: u32) -> File {
        open_windows_path(
            path,
            access,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
        )
        .unwrap()
    }

    pub(crate) fn inspect(path: &Path) -> String {
        let file = open(path, READ_CONTROL);
        let descriptor = Descriptor::query(file.as_raw_handle()).unwrap();
        let mut text = null_mut();
        let mut length = 0;
        // SAFETY: the descriptor outlives conversion. Copy the returned UTF-16
        // before releasing the allocation exactly once.
        #[allow(unsafe_code)]
        unsafe {
            assert_ne!(
                ConvertSecurityDescriptorToStringSecurityDescriptorW(
                    descriptor.0,
                    SDDL_REVISION_1,
                    OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
                    &mut text,
                    &mut length
                ),
                0
            );
            let out = String::from_utf16(std::slice::from_raw_parts(text, length as usize));
            LocalFree(text.cast());
            out.unwrap().trim_end_matches('\0').to_owned()
        }
    }

    pub(crate) fn broaden(path: &Path) {
        let sid = owner_sid().unwrap();
        let file = open(path, WRITE_DAC | READ_CONTROL);
        let descriptor = Descriptor::parse(&format!(
            "D:P(A;OICI;FA;;;{sid})(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)"
        ))
        .unwrap();
        // SAFETY: replace only this synthetic object's DACL via the
        // retained handle, without attempting tree-wide propagation.
        #[allow(unsafe_code)]
        let ok = unsafe {
            SetKernelObjectSecurity(
                file.as_raw_handle(),
                DACL_SECURITY_INFORMATION,
                descriptor.0,
            )
        };
        assert_ne!(ok, 0, "{}", io::Error::last_os_error());
        assert_eq!(inspect(path).matches('(').count(), 3);
    }

    #[test]
    fn ntfs_custody_distinguishes_owner_grant_protection_and_inheritance() {
        let sid = owner_sid().unwrap();
        let grant = format!("(A;OICI;FA;;;{sid})");
        assert!(Descriptor::private(true).unwrap().matches(true));
        assert!(Descriptor::private(false).unwrap().matches(false));
        for sddl in [
            format!("O:SYD:P{grant}"),
            format!("O:{sid}D:P(A;OICI;FA;;;SY)"),
            format!("O:{sid}D:P{grant}(A;;FR;;;SY)"),
            format!("O:{sid}D:{grant}"),
            format!("O:{sid}D:P(A;OI;FA;;;{sid})"),
            format!("O:{sid}D:P(A;OICIIO;FA;;;{sid})"),
            format!("O:{sid}"),
            format!("O:{sid}D:NO_ACCESS_CONTROL"),
        ] {
            assert!(!Descriptor::parse(&sddl).unwrap().matches(true));
        }
    }
}
