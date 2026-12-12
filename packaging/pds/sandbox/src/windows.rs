// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    io::{self, Read, Write},
    os::windows::ffi::OsStrExt,
    os::windows::io::{AsRawHandle, FromRawHandle},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::*, *},
    Storage::FileSystem::*,
    System::{Console::*, JobObjects::*, Threading::*},
};

#[track_caller]
fn ok(value: i32) -> io::Result<()> {
    if value == 0 {
        Err(io::Error::other(format!(
            "{}: {}",
            std::panic::Location::caller(),
            io::Error::last_os_error()
        )))
    } else {
        Ok(())
    }
}
fn check(code: u32) -> io::Result<()> {
    if code == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}
// Files normally inherit medium integrity. Allow worker writes
// only in the dedicated store, including existing children on restore.
fn label_store(path: &[u16]) -> io::Result<()> {
    let label: Vec<u16> = "S:(ML;OICI;NW;;;S-1-16-0)\0".encode_utf16().collect();
    let mut descriptor = null_mut();
    let mut acl = null_mut();
    let (mut present, mut defaulted) = (0, 0);
    // SAFETY: the ACL is borrowed from descriptor until LocalFree below.
    unsafe {
        ok(ConvertStringSecurityDescriptorToSecurityDescriptorW(
            label.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            null_mut(),
        ))?;
        let result = ok(GetSecurityDescriptorSacl(
            descriptor,
            &mut present,
            &mut acl,
            &mut defaulted,
        ))
        .and_then(|_| {
            if present == 0 || acl.is_null() {
                return Err(io::Error::other("missing store label"));
            }
            check(SetNamedSecurityInfoW(
                path.as_ptr(),
                SE_FILE_OBJECT,
                LABEL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                null(),
                acl,
            ))
        });
        LocalFree(descriptor);
        result
    }
}

// Derive a store-specific restricting SID. It grants nothing by itself:
// the original user also needs access. Avoid giving every restricted
// process for this user write access to every PDS.
fn store_sid() -> io::Result<[u32; 9]> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    // The file ID follows a directory across a rename. Recreating its old
    // path produces a different SID, even before the moved store restarts.
    let dir = std::fs::File::options()
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(".")?;
    let mut id = FILE_ID_INFO::default();
    // SAFETY: the handle stays live and the fixed-size output matches FileIdInfo.
    unsafe {
        ok(GetFileInformationByHandleEx(
            dir.as_raw_handle(),
            FileIdInfo,
            (&mut id as *mut FILE_ID_INFO).cast(),
            size_of_val(&id) as u32,
        ))?;
    }
    let serial = id.VolumeSerialNumber;
    let mut parts = [
        0x0701,
        0x05000000,
        21,
        serial as u32,
        (serial >> 32) as u32,
        0,
        0,
        0,
        0,
    ];
    for (part, bytes) in parts[5..]
        .iter_mut()
        .zip(id.FileId.Identifier.chunks_exact(4))
    {
        *part = u32::from_le_bytes(bytes.try_into().unwrap());
    }
    Ok(parts)
}

fn verify_worker(token: HANDLE, sid: PSID, low: PSID) -> io::Result<()> {
    let mut buffer = [0usize; 128];
    let mut len = 0;
    let ptr = buffer.as_mut_ptr().cast();
    let size = size_of_val(&buffer) as u32;
    // SAFETY: pointer-aligned scratch holds the fixed-size label and the
    // three expected restricting groups, with their SIDs. Check count first.
    unsafe {
        ok(GetTokenInformation(
            token,
            TokenIntegrityLevel,
            ptr,
            size,
            &mut len,
        ))?;
        if EqualSid((*ptr.cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid, low) == 0 {
            return Err(io::Error::other("invalid worker integrity"));
        }
        ok(GetTokenInformation(
            token,
            TokenRestrictedSids,
            ptr,
            size,
            &mut len,
        ))?;
        let groups = ptr.cast::<TOKEN_GROUPS>();
        if (*groups).GroupCount == 3 {
            let first = std::ptr::addr_of!((*groups).Groups).cast::<SID_AND_ATTRIBUTES>();
            if (0..3).any(|i| EqualSid((*first.add(i)).Sid, sid) != 0) {
                return Ok(());
            }
        }
        Err(io::Error::other("invalid worker token"))
    }
}

fn allow_store(sid: PSID, token: HANDLE) -> io::Result<()> {
    let dir = std::env::current_dir()?;
    let path: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut updated = null_mut();
    let entry = EXPLICIT_ACCESS_W {
        grfAccessPermissions: FILE_ALL_ACCESS,
        grfAccessMode: SET_ACCESS,
        grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
        Trustee: TRUSTEE_W {
            TrusteeForm: TRUSTEE_IS_SID,
            TrusteeType: TRUSTEE_IS_UNKNOWN,
            ptstrName: sid.cast(),
            ..Default::default()
        },
    };
    // SAFETY: pointers refer to live NUL-terminated buffers and an initialized SID.
    // ACL storage returned by Windows is released before returning.
    unsafe {
        // Replace stale store grants and do not inherit shared write ACLs.
        let mut user = [0usize; 64];
        let mut len = 0;
        ok(GetTokenInformation(
            token,
            TokenUser,
            user.as_mut_ptr().cast(),
            size_of_val(&user) as u32,
            &mut len,
        ))?;
        let mut owner = entry;
        owner.Trustee.ptstrName = (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid.cast();
        check(SetEntriesInAclW(
            2,
            [entry, owner].as_ptr(),
            null(),
            &mut updated,
        ))?;
        let result = check(SetNamedSecurityInfoW(
            path.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            updated,
            null(),
        ));
        LocalFree(updated.cast());
        result?;
        label_store(&path)
    }
}

// Before parsing any credentials or creating runtime threads, re-exec with a
// restricted primary token. Windows requires both the user and restricting
// SID to have access. The journal's private directory lacks the latter.
pub fn restrict() -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let wide: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    let mut command: Vec<u16> = "solstone-pds.exe\0".encode_utf16().collect();
    // SAFETY: this single-threaded bootstrap passes only initialized handles
    // and live buffers. Its lifetime ends when the restricted worker exits.
    unsafe {
        let mut store = store_sid().map_err(|e| io::Error::other(format!("file ID: {e}")))?;
        let sid = store.as_mut_ptr().cast();
        let mut label = [0u32; 17];
        let mut size = SECURITY_MAX_SID_SIZE;
        let low = label.as_mut_ptr().cast();
        ok(CreateWellKnownSid(
            WinLowLabelSid,
            null_mut(),
            low,
            &mut size,
        ))?;
        // GetCurrentProcessToken() is a pseudo-handle defined by the SDK.
        if IsTokenRestricted((-4isize) as HANDLE) != 0 {
            verify_worker((-4isize) as HANDLE, sid, low)?;
            // Windows needs low integrity during DLL startup. Drop to
            // untrusted before accepting input so shared low directories
            // remain unwritable.
            let pipe = std::env::var("PDS_WORKER_PIPE")
                .ok()
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or_else(|| io::Error::other("missing worker token"))?
                as HANDLE;
            std::env::remove_var("PDS_WORKER_PIPE");
            let mut value = [0; size_of::<usize>()];
            io::PipeReader::from_raw_handle(pipe).read_exact(&mut value)?;
            let worker = usize::from_ne_bytes(value) as HANDLE;
            size = SECURITY_MAX_SID_SIZE;
            ok(CreateWellKnownSid(
                WinUntrustedLabelSid,
                null_mut(),
                low,
                &mut size,
            ))?;
            let integrity = TOKEN_MANDATORY_LABEL {
                Label: SID_AND_ATTRIBUTES {
                    Sid: low,
                    Attributes: 0x20,
                },
            };
            ok(SetTokenInformation(
                worker,
                TokenIntegrityLevel,
                (&integrity as *const TOKEN_MANDATORY_LABEL).cast(),
                size_of_val(&integrity) as u32 + GetLengthSid(low),
            ))?;
            verify_worker((-4isize) as HANDLE, sid, low)?;
            CloseHandle(worker);
            return Ok(());
        }
        let mut token = null_mut();
        ok(OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY | TOKEN_ADJUST_DEFAULT,
            &mut token,
        ))?;
        if !std::fs::symlink_metadata(".writer")?.is_file()
            || !std::fs::symlink_metadata("../control.json")?.is_file()
        {
            return Err(io::Error::other("invalid PDS working directory"));
        }
        allow_store(sid, token).map_err(|e| io::Error::other(format!("store ACL: {e}")))?;
        let mut builtin = [0u32; 17];
        let mut size = SECURITY_MAX_SID_SIZE;
        ok(CreateWellKnownSid(
            WinBuiltinUsersSid,
            null_mut(),
            builtin.as_mut_ptr().cast(),
            &mut size,
        ))?;
        let mut world = [0u32; 17];
        let mut size = SECURITY_MAX_SID_SIZE;
        ok(CreateWellKnownSid(
            WinWorldSid,
            null_mut(),
            world.as_mut_ptr().cast(),
            &mut size,
        ))?;
        let restrict = [
            SID_AND_ATTRIBUTES {
                Sid: world.as_mut_ptr().cast(),
                Attributes: 0,
            },
            SID_AND_ATTRIBUTES {
                Sid: sid,
                Attributes: 0,
            },
            SID_AND_ATTRIBUTES {
                Sid: builtin.as_mut_ptr().cast(),
                Attributes: 0,
            },
        ];
        let mut limited = null_mut();
        ok(CreateRestrictedToken(
            token,
            DISABLE_MAX_PRIVILEGE,
            0,
            null(),
            0,
            null(),
            restrict.len() as u32,
            restrict.as_ptr(),
            &mut limited,
        ))?;
        let integrity = TOKEN_MANDATORY_LABEL {
            Label: SID_AND_ATTRIBUTES {
                Sid: low,
                Attributes: 0x20, /* SE_GROUP_INTEGRITY */
            },
        };
        ok(SetTokenInformation(
            limited,
            TokenIntegrityLevel,
            (&integrity as *const TOKEN_MANDATORY_LABEL).cast(),
            size_of::<TOKEN_MANDATORY_LABEL>() as u32 + GetLengthSid(low),
        ))?;
        let job = CreateJobObjectW(null(), null());
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        limits.BasicLimitInformation.ActiveProcessLimit = 1;
        ok(SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of_val(&limits) as u32,
        ))?;
        // CreateProcessAsUser duplicates the primary token. Pass the
        // worker a handle to its own copy, never the launcher token.
        let (reader, mut writer) = io::pipe()?;
        ok(SetHandleInformation(
            reader.as_raw_handle(),
            HANDLE_FLAG_INHERIT,
            HANDLE_FLAG_INHERIT,
        ))?;
        std::env::set_var(
            "PDS_WORKER_PIPE",
            (reader.as_raw_handle() as usize).to_string(),
        );
        let info = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            dwFlags: STARTF_USESTDHANDLES,
            hStdInput: GetStdHandle(STD_INPUT_HANDLE),
            hStdOutput: GetStdHandle(STD_OUTPUT_HANDLE),
            hStdError: GetStdHandle(STD_ERROR_HANDLE),
            ..Default::default()
        };
        for handle in [info.hStdInput, info.hStdOutput, info.hStdError] {
            if !handle.is_null() && handle != INVALID_HANDLE_VALUE {
                ok(SetHandleInformation(
                    handle,
                    HANDLE_FLAG_INHERIT,
                    HANDLE_FLAG_INHERIT,
                ))?;
            }
        }
        let mut process = PROCESS_INFORMATION::default();
        ok(CreateProcessAsUserW(
            limited,
            wide.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            1,
            DETACHED_PROCESS | CREATE_SUSPENDED,
            null(),
            null(),
            &info,
            &mut process,
        ))?;
        if AssignProcessToJobObject(job, process.hProcess) == 0 {
            let error = io::Error::last_os_error();
            TerminateProcess(process.hProcess, 1);
            return Err(error);
        }
        drop(reader);
        let mut child_token = null_mut();
        let mut remote = null_mut();
        ok(OpenProcessToken(
            process.hProcess,
            TOKEN_ADJUST_DEFAULT | TOKEN_QUERY,
            &mut child_token,
        ))?;
        ok(DuplicateHandle(
            GetCurrentProcess(),
            child_token,
            process.hProcess,
            &mut remote,
            0,
            0,
            DUPLICATE_SAME_ACCESS,
        ))?;
        CloseHandle(child_token);
        writer.write_all(&(remote as usize).to_ne_bytes())?;
        drop(writer);
        if ResumeThread(process.hThread) == u32::MAX {
            return Err(io::Error::last_os_error());
        }
        CloseHandle(token);
        CloseHandle(process.hThread);
        CloseHandle(limited);
        if WaitForSingleObject(process.hProcess, INFINITE) != WAIT_OBJECT_0 {
            return Err(io::Error::last_os_error());
        }
        let mut code = 1;
        ok(GetExitCodeProcess(process.hProcess, &mut code))?;
        CloseHandle(process.hProcess);
        CloseHandle(job);
        std::process::exit(code as i32);
    }
}
