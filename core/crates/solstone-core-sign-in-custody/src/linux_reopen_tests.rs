// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

//! What a restarted journal says about a saved key: each case is read by a
//! fresh process, over a stand-in `systemd-creds` that is first on its path.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use super::{KEY_FILE, seal, set_host_source_for_tests, status};

const JOURNAL: &str = "SOLSTONE_TEST_REOPEN_JOURNAL";
const TPM_SEAL: &str = "Kh+HekJ1Qxqz+e0fXY9mASAAAAABAAAA";
const HOST_SEAL: &str = "VbntHThZTUOoMZ0uuzMqxiAAAAABAAAA";
const UNKNOWN_SEAL: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

const OPENS: &str = "printf 0123456789abcdef0123456789abcdef";
const REFUSES: &str = "echo 'Failed to decrypt: Bad message' >&2; exit 1";
const UNREACHABLE: &str = "echo 'Failed to connect to bus: Connection refused' >&2; exit 1";

/// Runs only as the child of the test below.
#[test]
fn child_writes_its_status() {
    let Some(journal) = std::env::var_os(JOURNAL) else {
        return;
    };
    let journal = Path::new(&journal);
    // The saved key's own mechanism is looked up directly. This computer's
    // stores are never probed.
    set_host_source_for_tests(Some(Vec::new));
    let said = serde_json::to_vec(&status(journal)).expect("status serializes");
    fs::write(journal.join("status.json"), said).expect("status is written");
}

fn status_after_restart(sealed: &str, claimed: &str, decrypt: &str) -> Value {
    let root = tempfile::tempdir().expect("tempdir");
    let journal = root.path().join("journal");
    fs::create_dir_all(journal.join("config")).expect("config dir");
    fs::write(
        journal.join(KEY_FILE),
        json!({
            "version": 1,
            "key_id": "aa",
            "mechanism": "systemd-creds",
            "tier": claimed,
            "wrapped": seal::hex_encode(sealed.as_bytes()),
        })
        .to_string(),
    )
    .expect("key file");
    let bin = root.path().join("bin");
    fs::create_dir(&bin).expect("bin dir");
    let program = bin.join("systemd-creds");
    fs::write(&program, format!("#!/bin/sh\ncat >/dev/null\n{decrypt}\n")).expect("stand-in");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("stand-in runs");

    let child = Command::new(std::env::current_exe().expect("test program"))
        .args(["linux_reopen_tests::child_writes_its_status", "--exact"])
        .env(JOURNAL, &journal)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .output()
        .expect("child runs");
    assert!(child.status.success(), "{child:?}");
    serde_json::from_slice(&fs::read(journal.join("status.json")).expect("child status"))
        .expect("status JSON")
}

#[test]
fn a_restarted_journal_reports_the_protection_its_key_was_sealed_with() {
    for (sealed, claimed, tier) in [
        (TPM_SEAL, "hardware", "hardware"),
        (TPM_SEAL, "os_store", "hardware"),
        (HOST_SEAL, "os_store", "os_store"),
        (HOST_SEAL, "hardware", "os_store"),
        (UNKNOWN_SEAL, "hardware", "os_store"),
    ] {
        let said = status_after_restart(sealed, claimed, OPENS);
        assert_eq!(said["tier"], tier, "{sealed} saved as {claimed}: {said}");
        assert_eq!(said["mechanism"], "systemd-creds", "{said}");
        assert_eq!(said["saved_key_unopenable"], false, "{said}");
        assert_eq!(said["saved_key_unavailable"], false, "{said}");
    }
}

#[test]
fn a_key_that_does_not_open_lends_no_tier() {
    let refused = status_after_restart(TPM_SEAL, "hardware", REFUSES);
    assert_eq!(refused["tier"], "memory_only", "{refused}");
    assert_eq!(refused["saved_key_unopenable"], true, "{refused}");

    let unreachable = status_after_restart(TPM_SEAL, "hardware", UNREACHABLE);
    assert_eq!(unreachable["tier"], "memory_only", "{unreachable}");
    assert_eq!(unreachable["saved_key_unavailable"], true, "{unreachable}");
    assert_eq!(unreachable["saved_key_unopenable"], false, "{unreachable}");
}
