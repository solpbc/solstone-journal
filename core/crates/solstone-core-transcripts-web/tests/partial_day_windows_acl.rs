// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(windows)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use jiff::Timestamp;
use serde_json::Value;
use solstone_core_transcripts_web::{Clock, retire_calendar, router_read_only};
use tempfile::TempDir;
use tower::ServiceExt;

fn windows_native_path(path: &Path) -> PathBuf {
    PathBuf::from(path.to_string_lossy().replace('/', "\\"))
}

struct DeniedDirAcl {
    path: PathBuf,
    account: String,
    active: bool,
    install_output: String,
}

impl DeniedDirAcl {
    fn install(path: &Path, account: &str) -> Self {
        let native = windows_native_path(path);
        let output = Command::new("icacls")
            .arg(&native)
            .arg("/deny")
            .arg(format!("{account}:(OI)(CI)(R)"))
            .output()
            .expect("launch icacls to deny directory ACL");
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            output.status.success(),
            "icacls /deny failed on {}: status={} stdout={} stderr={}",
            native.display(),
            output.status,
            stdout,
            stderr
        );
        assert!(
            stdout.contains("Successfully processed 1 files")
                || (!stdout.contains("Successfully processed 0 files")
                    && !stdout.trim().is_empty()),
            "icacls /deny processed 0 targets on {}: stdout={stdout:?} stderr={stderr:?}",
            native.display()
        );
        Self {
            path: native,
            account: account.to_owned(),
            active: true,
            install_output: format!("stdout={stdout:?} stderr={stderr:?}"),
        }
    }

    fn restore(mut self) {
        let output = Command::new("icacls")
            .arg(&self.path)
            .arg("/remove:d")
            .arg(&self.account)
            .output()
            .expect("launch icacls to restore directory ACL");
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            output.status.success(),
            "icacls /remove:d failed on {}: status={} stdout={} stderr={}",
            self.path.display(),
            output.status,
            stdout,
            stderr
        );
        assert!(
            !stdout.contains("Successfully processed 0 files"),
            "icacls /remove:d processed 0 targets on {}: stdout={stdout:?} stderr={stderr:?}",
            self.path.display()
        );
        self.active = false;
    }
}

impl Drop for DeniedDirAcl {
    fn drop(&mut self) {
        if self.active {
            let _ = Command::new("icacls")
                .arg(&self.path)
                .arg("/remove:d")
                .arg(&self.account)
                .output();
        }
    }
}

struct RetireRootGuard(PathBuf);

impl Drop for RetireRootGuard {
    fn drop(&mut self) {
        retire_calendar(&self.0);
    }
}

fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(path, content).expect("write fixture file");
}

async fn get_json(root: &Path, now: Timestamp, uri: &str) -> (StatusCode, Value, String) {
    let app = router_read_only(root.to_path_buf(), Clock::fixed(now), || {
        "shell".into_response()
    });
    let response = app
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .expect("router response");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("response body");
    let raw = String::from_utf8_lossy(&bytes).into_owned();
    let parsed = serde_json::from_str(&raw).unwrap_or(Value::Null);
    (status, parsed, raw)
}

fn current_windows_account() -> String {
    if let Ok(output) = Command::new("whoami").output()
        && output.status.success()
    {
        let account = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if !account.is_empty() {
            return account;
        }
    }
    let account =
        std::env::var("USERNAME").expect("Windows test runner sets USERNAME or provides whoami");
    assert!(
        !account.is_empty(),
        "Windows current user account must not be empty"
    );
    account
}

const CHILD_MARKER_ENV: &str = "SOLSTONE_PARTIAL_DAY_WIN_ACL_CHILD";
const CHILD_EXE_ENV: &str = "SOLSTONE_PARTIAL_DAY_WIN_ACL_EXE";

/// Strip `SeBackupPrivilege` and `SeRestorePrivilege` from a child token before
/// executing the test body so Windows OpenSSH admin runners enforce directory
/// DACL DENY entries the same way an ordinary owner session does.
const STRIP_BACKUP_PRIVILEGE_PS: &str = r#"
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class PartialDayAclPriv {
    [StructLayout(LayoutKind.Sequential)] struct LUID { public uint LowPart; public int HighPart; }
    [StructLayout(LayoutKind.Sequential)] struct LUID_AND_ATTRIBUTES { public LUID Luid; public uint Attributes; }
    [StructLayout(LayoutKind.Sequential)] struct TOKEN_PRIVILEGES { public uint PrivilegeCount; public LUID_AND_ATTRIBUTES Privileges; }
    [DllImport("advapi32.dll", SetLastError=true)] static extern bool OpenProcessToken(IntPtr h, uint access, out IntPtr tok);
    [DllImport("advapi32.dll", SetLastError=true, CharSet=CharSet.Unicode)] static extern bool LookupPrivilegeValue(string sys, string name, out LUID luid);
    [DllImport("advapi32.dll", SetLastError=true)] static extern bool AdjustTokenPrivileges(IntPtr tok, bool disableAll, ref TOKEN_PRIVILEGES tp, int len, IntPtr prev, IntPtr retLen);
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    public static int Strip(string name) {
        IntPtr tok;
        if (!OpenProcessToken(GetCurrentProcess(), 0x0028, out tok)) return Marshal.GetLastWin32Error();
        try {
            LUID luid;
            if (!LookupPrivilegeValue(null, name, out luid)) return Marshal.GetLastWin32Error();
            var tp = new TOKEN_PRIVILEGES {
                PrivilegeCount = 1,
                Privileges = new LUID_AND_ATTRIBUTES { Luid = luid, Attributes = 4 }
            };
            if (!AdjustTokenPrivileges(tok, false, ref tp, 0, IntPtr.Zero, IntPtr.Zero)) return Marshal.GetLastWin32Error();
            return Marshal.GetLastWin32Error();
        } finally {
            CloseHandle(tok);
        }
    }
}
"@
foreach ($priv in @('SeBackupPrivilege', 'SeRestorePrivilege')) {
    $rc = [PartialDayAclPriv]::Strip($priv)
    if ($rc -ne 0 -and $rc -ne 1300) {
        Write-Error "failed to strip ${priv}: win32 error $rc"
        exit 2
    }
}
& $env:SOLSTONE_PARTIAL_DAY_WIN_ACL_EXE --exact partial_day_windows_acl_lifecycle_and_fingerprint --nocapture --test-threads=1
exit $LASTEXITCODE
"#;

fn encode_utf16le_base64(text: &str) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bytes = Vec::with_capacity(text.len() * 2);
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(b2 & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn run_without_backup_privilege() {
    let exe = std::env::current_exe().expect("current test executable");
    let encoded = encode_utf16le_base64(STRIP_BACKUP_PRIVILEGE_PS);
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded])
        .env(CHILD_MARKER_ENV, "1")
        .env(CHILD_EXE_ENV, &exe)
        .output()
        .expect("spawn PowerShell helper to strip backup privilege");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "Windows ACL child test failed: status={}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status
    );
    assert!(
        stdout.contains("test partial_day_windows_acl_lifecycle_and_fingerprint ... ok"),
        "Windows ACL child did not report passing test:\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

#[tokio::test]
async fn partial_day_windows_acl_lifecycle_and_fingerprint() {
    if std::env::var_os(CHILD_MARKER_ENV).is_none() {
        run_without_backup_privilege();
        return;
    }
    let account = current_windows_account();

    let tmp = TempDir::new().expect("tempdir");
    let root = tmp.path();
    let _retire = RetireRootGuard(root.to_path_buf());
    let day = "20260917";
    let now: Timestamp = "2026-09-17T23:00:00Z".parse().unwrap();

    write_file(&root.join("config.toml"), "timezone = \"UTC\"\n");
    let seg_bad = root
        .join("chronicle")
        .join(day)
        .join("sample")
        .join("170000_300");
    let seg_ok = root
        .join("chronicle")
        .join(day)
        .join("sample")
        .join("180000_300");
    write_file(
        &seg_bad.join("audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"17:00:01\",\"text\":\"first morning talk\"}\n",
    );
    write_file(
        &seg_ok.join("audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"second afternoon talk\"}\n",
    );

    // 1. Before ACL deny: complete day shows both entries and caches cleanly.
    let (s_before, b_before, raw_before) = get_json(
        root,
        now,
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_before, StatusCode::OK, "{raw_before}");
    assert_eq!(b_before["segments"].as_array().unwrap().len(), 2);
    assert!(b_before.get("unreadable").is_none());
    let rev_before = b_before["revision"]
        .as_str()
        .expect("complete day revision")
        .to_owned();

    // 2. While ACL deny blocks sample/170000_300: day returns readable sibling + sanitized unreadable entry.
    let guard = DeniedDirAcl::install(&seg_bad, &account);
    assert!(
        fs::read_dir(&seg_bad).is_err(),
        "denied directory must fail read_dir under Windows ACL for account {account:?} on {} ({})",
        guard.path.display(),
        guard.install_output
    );

    let (s_while, b_while, raw_while) = get_json(
        root,
        now,
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_while, StatusCode::OK, "{raw_while}");
    assert_eq!(b_while["segments"].as_array().unwrap().len(), 1);
    assert_eq!(b_while["segments"][0]["key"], "180000_300");
    assert_eq!(b_while["unreadable"].as_array().unwrap().len(), 1);
    assert_eq!(b_while["unreadable"][0]["stream"], "sample");
    assert_eq!(b_while["unreadable"][0]["key"], "170000_300");
    assert_eq!(
        b_while["unreadable"][0]["path"],
        format!("chronicle/{day}/sample/170000_300")
    );
    let rev_while = b_while["revision"]
        .as_str()
        .expect("partial day revision")
        .to_owned();
    assert_ne!(
        rev_before, rev_while,
        "day revision must change when a segment directory becomes unreadable"
    );

    let decoded_err = b_while["unreadable"][0]["error"].as_str().unwrap_or("");
    assert!(
        !decoded_err.is_empty(),
        "sanitized OS error must not be empty"
    );
    let root_str = root.to_string_lossy();
    let json_escaped_root = serde_json::to_string(root_str.as_ref()).unwrap();
    let json_escaped_root = json_escaped_root.trim_matches('"');
    assert!(
        !decoded_err.contains(root_str.as_ref()),
        "decoded error leaked root path: {decoded_err}"
    );
    assert!(
        !raw_while.contains(json_escaped_root),
        "raw JSON leaked escaped root path: {raw_while}"
    );
    if let Some(leaf) = root.file_name().and_then(|name| name.to_str()) {
        assert!(
            !decoded_err.contains(leaf),
            "decoded error leaked tempdir leaf: {decoded_err}"
        );
        assert!(
            !raw_while.contains(leaf),
            "raw JSON leaked tempdir leaf: {raw_while}"
        );
    }

    // Preview serves the readable sibling while the other folder is denied.
    let (s_win, b_win, raw_win) = get_json(
        root,
        now,
        &format!("/app/transcripts/api/browser/window/{day}?mode=window&from_min=1020&to_min=1140"),
    )
    .await;
    assert_eq!(s_win, StatusCode::OK, "{raw_win}");
    assert_eq!(b_win["items"].as_array().unwrap().len(), 1);
    assert_eq!(b_win["items"][0]["key"], "180000_300");

    // Strict open-day fails closed while the newest day has an unreadable folder.
    let (s_open_while, _, raw_open_while) =
        get_json(root, now, "/app/transcripts/api/open-day?view=memories").await;
    assert_eq!(
        s_open_while,
        StatusCode::INTERNAL_SERVER_ERROR,
        "{raw_open_while}"
    );

    // 3. After restoring ACL: complete day and strict open-day both recover cleanly.
    guard.restore();
    assert!(
        fs::read_dir(&seg_bad).is_ok(),
        "restored directory must be readable again"
    );

    let (s_after, b_after, raw_after) = get_json(
        root,
        now,
        &format!("/app/transcripts/api/browser/day/{day}"),
    )
    .await;
    assert_eq!(s_after, StatusCode::OK, "{raw_after}");
    assert_eq!(b_after["segments"].as_array().unwrap().len(), 2);
    assert!(b_after.get("unreadable").is_none());
    let rev_after = b_after["revision"]
        .as_str()
        .expect("recovered day revision")
        .to_owned();
    assert_ne!(
        rev_while, rev_after,
        "day revision must change after restoring segment permissions"
    );

    let (s_open_after, b_open_after, raw_open_after) =
        get_json(root, now, "/app/transcripts/api/open-day?view=memories").await;
    assert_eq!(s_open_after, StatusCode::OK, "{raw_open_after}");
    assert_eq!(b_open_after["day"], day);

    // 4. Empty-directory Windows ACL cache-invalidation proof:
    //    NTFS ACL denial does not alter file size or timestamps, so hashing `read_dir` errors
    //    is the only mechanism that invalidates a cached day when an empty segment dir or an
    //    empty stream dir becomes unreadable.
    let day2 = "20260918";
    let empty_seg = root
        .join("chronicle")
        .join(day2)
        .join("sample")
        .join("170000_300");
    let ok_seg2 = root
        .join("chronicle")
        .join(day2)
        .join("sample")
        .join("180000_300");
    let empty_stream = root.join("chronicle").join(day2).join("empty_stream");
    fs::create_dir_all(&empty_seg).expect("create empty segment dir");
    fs::create_dir_all(&empty_stream).expect("create empty stream dir");
    write_file(
        &ok_seg2.join("audio.jsonl"),
        "{\"raw\":\"audio.wav\"}\n{\"start\":\"18:00:01\",\"text\":\"day two readable\"}\n",
    );

    let (s2_before, b2_before, raw2_before) = get_json(
        root,
        now,
        &format!("/app/transcripts/api/browser/day/{day2}"),
    )
    .await;
    assert_eq!(s2_before, StatusCode::OK, "{raw2_before}");
    assert_eq!(b2_before["segments"].as_array().unwrap().len(), 1);
    assert!(b2_before.get("unreadable").is_none());
    let rev2_before = b2_before["revision"].as_str().unwrap().to_owned();

    // 4a. ACL-denying an empty segment dir invalidates cache -> 200 partial + distinct revision.
    let empty_seg_guard = DeniedDirAcl::install(&empty_seg, &account);
    assert!(fs::read_dir(&empty_seg).is_err());
    let (s2_seg, b2_seg, raw2_seg) = get_json(
        root,
        now,
        &format!("/app/transcripts/api/browser/day/{day2}"),
    )
    .await;
    assert_eq!(s2_seg, StatusCode::OK, "{raw2_seg}");
    assert_eq!(b2_seg["segments"].as_array().unwrap().len(), 1);
    assert_eq!(b2_seg["unreadable"].as_array().unwrap().len(), 1);
    assert_eq!(
        b2_seg["unreadable"][0]["path"],
        format!("chronicle/{day2}/sample/170000_300")
    );
    let rev2_seg = b2_seg["revision"].as_str().unwrap().to_owned();
    assert_ne!(
        rev2_before, rev2_seg,
        "empty segment dir ACL denial must change cached day revision"
    );
    empty_seg_guard.restore();

    let (s2_restored, b2_restored, raw2_restored) = get_json(
        root,
        now,
        &format!("/app/transcripts/api/browser/day/{day2}"),
    )
    .await;
    assert_eq!(s2_restored, StatusCode::OK, "{raw2_restored}");
    assert!(b2_restored.get("unreadable").is_none());

    // 4b. ACL-denying an empty stream dir invalidates cache -> hard HTTP 500 (never stale 200).
    let empty_stream_guard = DeniedDirAcl::install(&empty_stream, &account);
    assert!(fs::read_dir(&empty_stream).is_err());
    let (s2_stream, _, raw2_stream) = get_json(
        root,
        now,
        &format!("/app/transcripts/api/browser/day/{day2}"),
    )
    .await;
    assert_eq!(
        s2_stream,
        StatusCode::INTERNAL_SERVER_ERROR,
        "empty stream dir ACL denial must invalidate cached day and fail closed: {raw2_stream}"
    );
    empty_stream_guard.restore();

    let (s2_final, b2_final, raw2_final) = get_json(
        root,
        now,
        &format!("/app/transcripts/api/browser/day/{day2}"),
    )
    .await;
    assert_eq!(s2_final, StatusCode::OK, "{raw2_final}");
    assert!(b2_final.get("unreadable").is_none());
}
