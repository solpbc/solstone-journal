// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::json;

use super::*;
use crate::repo::{INIT_LIMIT, WRITE_LIMIT};
use crate::runner::{ToolOutput, ToolRequest};

const RESTIC: &str = "/fixture/restic";

/// An owner's storage, answering as restic does: by the key it is asked with.
#[derive(Default)]
struct Storage {
    repository: bool,
    opens: RefCell<BTreeSet<String>>,
    snapshots: Vec<&'static str>,
    /// What one command answers instead: its first word, exit code, stdout, stderr.
    instead: Option<(&'static str, i32, &'static str, &'static str)>,
    /// What opening it answers once a key was added.
    after_a_key: Option<i32>,
    /// A write this storage never ends by itself.
    write_stopped: Option<io::ErrorKind>,
    calls: RefCell<Vec<(Vec<String>, Option<Duration>)>>,
}

impl Storage {
    fn with(keys: &[&str], snapshots: &[&'static str]) -> Self {
        Self {
            repository: true,
            opens: RefCell::new(keys.iter().map(|key| (*key).to_owned()).collect()),
            snapshots: snapshots.to_vec(),
            ..Self::default()
        }
    }

    fn asked(&self) -> Vec<String> {
        self.calls
            .borrow()
            .iter()
            .map(|(call, _)| call[..call.len().min(2)].join(" "))
            .collect()
    }

    fn wrote(&self) -> bool {
        self.asked()
            .iter()
            .any(|call| call.starts_with("init") || call.starts_with("key"))
    }
}

impl ToolRunner for Storage {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        let call: Vec<String> = request
            .argv
            .iter()
            .map(|word| word.to_string_lossy().into_owned())
            .filter(|word| !word.starts_with("--no-"))
            .collect();
        self.calls
            .borrow_mut()
            .push((call.clone(), request.timeout));
        let answer = |returncode, stdout: &str, stderr: &str| {
            Ok(ToolOutput {
                returncode,
                stdout: stdout.as_bytes().to_vec(),
                stderr: stderr.as_bytes().to_vec(),
            })
        };
        if let Some((command, code, stdout, stderr)) = self.instead
            && call[0] == command
        {
            return answer(code, stdout, stderr);
        }
        let password = request.env[&std::ffi::OsString::from("RESTIC_PASSWORD")]
            .to_string_lossy()
            .into_owned();
        if let Some(kind) = self.write_stopped
            && matches!(call[0].as_str(), "init" | "key")
        {
            return Err(kind.into());
        }
        if let Some(code) = self.after_a_key
            && call[0] == "cat"
            && self.asked().iter().any(|asked| asked == "key add")
        {
            return answer(code, "", "");
        }
        if call[0] == "init" {
            self.opens.borrow_mut().insert(password);
            return answer(0, "", "");
        }
        if !self.repository && self.opens.borrow().is_empty() {
            return answer(10, "", "Fatal: unable to open config file");
        }
        if !self.opens.borrow().contains(&password) {
            return answer(12, "", "Fatal: wrong password or no key found");
        }
        match call[0].as_str() {
            "cat" => answer(0, "{}", ""),
            "list" => answer(0, &self.snapshots.join("\n"), ""),
            "key" => {
                assert_eq!(call[1], "add");
                self.opens.borrow_mut().insert(new_password(request));
                answer(0, "", "")
            }
            other => panic!("unexpected call: {other}"),
        }
    }
}

/// The key a `key add` brings: over a pipe, or on stdin on Windows.
fn new_password(request: &ToolRequest<'_>) -> String {
    if let Some(stdin) = &request.stdin {
        return String::from_utf8_lossy(stdin).trim().to_owned();
    }
    #[cfg(unix)]
    {
        use std::io::Read;
        let copy = request.pass_fds[0].try_clone_to_owned().unwrap();
        let mut key = String::new();
        std::fs::File::from(copy).read_to_string(&mut key).unwrap();
        key.trim().to_owned()
    }
    #[cfg(not(unix))]
    panic!("no new key was given")
}

fn destination() -> Destination {
    Destination {
        repository: "s3:https://storage.example/bucket/journal".into(),
        backend: "s3".into(),
        credentials: serde_json::from_value(
            json!({"access_key_id":"made-up","secret_access_key":"made-up"}),
        )
        .unwrap(),
    }
}

fn look(storage: &Storage, daily: Option<&str>, recovery: Option<&str>) -> OwnRepository {
    own_repository(
        storage,
        &destination(),
        OwnKeys { daily, recovery },
        Path::new(RESTIC),
    )
    .unwrap()
}

fn turn_on(storage: &Storage, use_existing: bool) -> Result<OwnRepository, OwnSetupRefusal> {
    let journal = tempfile::tempdir().unwrap();
    init_own_repository(
        journal.path(),
        storage,
        &destination(),
        "new-daily",
        "recovery",
        Path::new(RESTIC),
        use_existing,
    )
}

#[test]
fn storage_a_turn_off_emptied_takes_the_new_daily_key() {
    let storage = Storage::with(&["old-daily", "recovery"], &[]);
    let found = turn_on(&storage, false).unwrap();
    assert_eq!(found, OwnRepository::Ours { backups: false });
    assert_eq!(found.status().reason_code, "repo_exists");
    assert_eq!(
        *storage.opens.borrow(),
        BTreeSet::from(["new-daily", "old-daily", "recovery"].map(str::to_owned))
    );
    assert_eq!(
        storage.asked(),
        [
            "cat config",
            "cat config",
            "list snapshots",
            "key add",
            "cat config"
        ]
    );
}

#[test]
fn a_backup_only_the_recovery_key_opens_is_joined_when_the_owner_says_so() {
    let storage = Storage::with(&["old-daily", "recovery"], &["ab12"]);
    let refused = turn_on(&storage, false).unwrap_err();
    assert_eq!(refused.reason_code(), "existing_backup");
    assert!(!storage.wrote());

    let found = turn_on(&storage, true).unwrap();
    assert_eq!(found, OwnRepository::Ours { backups: true });
    assert!(storage.opens.borrow().contains("new-daily"));
}

#[test]
fn a_listing_that_failed_is_never_an_empty_one() {
    for (code, stdout, stderr) in [
        (
            1,
            "",
            "Fatal: Get https://storage.example: connection reset",
        ),
        (124, "", ""),
        (0, "not an id", ""),
        (0, "ab12\n[]", ""),
    ] {
        for yes in [false, true] {
            let mut storage = Storage::with(&["recovery"], &["ab12"]);
            storage.instead = Some(("list", code, stdout, stderr));
            let refused = turn_on(&storage, yes).unwrap_err();
            assert!(
                matches!(refused.reason_code(), "unreachable" | "timeout"),
                "{code} {stderr}: {}",
                refused.reason_code()
            );
            assert!(!storage.wrote());
        }
    }
}

#[test]
fn storage_neither_key_opens_is_left_alone() {
    let storage = Storage::with(&["someone-else"], &["ab12"]);
    for yes in [false, true] {
        let refused = turn_on(&storage, yes).unwrap_err();
        assert_eq!(refused.reason_code(), "repository_key_refused");
    }
    for (daily, recovery) in [
        (None, None),
        (Some("daily"), None),
        (None, Some("recovery")),
        (Some("daily"), Some("recovery")),
    ] {
        assert_eq!(look(&storage, daily, recovery), OwnRepository::KeysRefused);
    }
    assert!(!storage.wrote());
}

#[test]
fn credentials_the_storage_refuses_are_not_a_refused_key() {
    let mut storage = Storage::with(&["daily"], &[]);
    storage.instead = Some((
        "cat",
        1,
        "",
        "Fatal: unable to open repository at b2:x: b2.NewClient: b2_authorize_account: 401:",
    ));
    let status = look(&storage, Some("daily"), Some("recovery")).status();
    assert_eq!(
        (status.reason_code, status.repo_exists),
        ("credentials_refused", false)
    );
    assert!(status.error_text.unwrap().contains("b2_authorize_account"));
    assert_eq!(storage.asked(), ["cat config"]);
}

/// Storage that says no after the first look, while a key is being added, hasn't
/// refused a key: nothing more is tried, and what it said is kept without the key.
#[test]
fn credentials_refused_partway_are_not_a_refused_key_either() {
    for (stderr, reason) in [
        (
            "Stat: The Access Key Id you provided does not exist in our records.\n",
            "credentials_refused",
        ),
        ("Fatal: Stat: Access Denied\n", "access"),
    ] {
        let mut storage = Storage::with(&["recovery"], &[]);
        storage.instead = Some(("key", 1, "", stderr));
        let refused = turn_on(&storage, false).unwrap_err();
        assert_eq!(refused.reason_code(), reason);
        assert_eq!(refused.error_text(), Some(stderr.trim()));
        assert_eq!(
            storage
                .asked()
                .iter()
                .filter(|call| *call == "key add")
                .count(),
            1
        );
    }
    let mut storage = Storage::with(&["recovery"], &[]);
    storage.instead = Some(("key", 1, "", "Fatal: no such key: new-daily\n"));
    let refused = turn_on(&storage, false).unwrap_err();
    assert!(
        refused
            .error_text()
            .is_none_or(|text| !text.contains("new-daily")),
        "{:?}",
        refused.error_text()
    );
}

#[test]
fn storage_the_daily_key_opens_is_never_asked_about() {
    for snapshots in [&[][..], &["ab12"][..]] {
        let storage = Storage::with(&["new-daily", "recovery"], snapshots);
        assert!(matches!(
            turn_on(&storage, false),
            Ok(OwnRepository::Open(_))
        ));
        assert_eq!(storage.asked(), ["cat config", "cat config"]);
    }
}

#[test]
fn only_a_repository_that_is_not_there_is_set_up() {
    let storage = Storage::default();
    assert!(matches!(
        turn_on(&storage, false),
        Ok(OwnRepository::Missing(_))
    ));
    assert_eq!(
        storage.asked(),
        ["cat config", "init", "key add", "cat config"]
    );

    // Stopped at the limit, and what restic 0.19.0 says to the next try if that
    // left a key with no config.
    for (code, stderr, reason) in [
        (124, "", "timeout"),
        (
            1,
            "Fatal: Fatal: create key in repository at s3:x failed: repository already contains keys\n",
            "setup_cut_short",
        ),
    ] {
        let storage = Storage {
            instead: Some(("init", code, "", stderr)),
            ..Storage::default()
        };
        assert_eq!(turn_on(&storage, false).unwrap_err().reason_code(), reason);
        assert_eq!(storage.asked(), ["cat config", "init"]);
    }
}

/// The restic linked on iPhone answers with a catalog, and fails when it can't.
#[test]
fn a_catalog_is_empty_only_when_it_was_read() {
    let listing = |returncode, json| ResticResult {
        returncode,
        stdout: String::new(),
        stderr: String::new(),
        json,
        argv: vec![],
        error_text: None,
    };
    for (returncode, json, any) in [
        (0, Some(json!([])), Some(false)),
        (0, Some(json!([{"id": "ab12"}])), Some(true)),
        (0, Some(json!({})), None),
        (0, None, None),
        (1, Some(json!([])), None),
    ] {
        assert_eq!(any_listed(&listing(returncode, json), true), any);
    }
}

/// Windows can reach the limit without being able to say the process ended.
#[test]
fn only_a_tool_that_never_started_says_nothing_about_the_destination() {
    struct Fails(io::ErrorKind);
    impl ToolRunner for Fails {
        fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            Err(self.0.into())
        }
    }
    let look = |kind| {
        own_repository(
            &Fails(kind),
            &destination(),
            OwnKeys::default(),
            Path::new(RESTIC),
        )
    };
    for (kind, reason) in [
        (io::ErrorKind::TimedOut, "timeout"),
        // Stopped by the owner, or by the journal closing.
        (io::ErrorKind::Interrupted, "unreachable"),
        (io::ErrorKind::Other, "unreachable"),
    ] {
        let status = look(kind).unwrap().status();
        assert_eq!(status.reason_code, reason, "{kind}");
        assert!(!destination_usable(status.reason_code), "{kind}");
    }
    for kind in [io::ErrorKind::NotFound, io::ErrorKind::PermissionDenied] {
        assert!(look(kind).is_err(), "{kind}");
    }
}

#[test]
fn a_set_up_that_fails_after_the_first_look_says_why() {
    let ours = || Storage::with(&["recovery"], &[]);
    for (storage, reason) in [
        (
            Storage {
                write_stopped: Some(io::ErrorKind::TimedOut),
                ..Storage::default()
            },
            "timeout",
        ),
        (
            Storage {
                write_stopped: Some(io::ErrorKind::TimedOut),
                ..ours()
            },
            "timeout",
        ),
        (
            Storage {
                instead: Some(("key", 11, "", "")),
                ..ours()
            },
            "locked",
        ),
        (
            Storage {
                after_a_key: Some(124),
                ..ours()
            },
            "timeout",
        ),
        (
            Storage {
                after_a_key: Some(11),
                ..ours()
            },
            "locked",
        ),
    ] {
        let refused = turn_on(&storage, false).unwrap_err();
        assert_eq!(refused.reason_code(), reason, "{:?}", storage.asked());
    }
}

#[test]
fn every_call_has_a_limit() {
    for storage in [
        Storage::default(),
        Storage::with(&["old-daily", "recovery"], &["ab12"]),
        Storage::with(&["new-daily"], &[]),
    ] {
        turn_on(&storage, true).unwrap();
        for (call, limit) in storage.calls.borrow().iter() {
            let expected = match call[0].as_str() {
                "init" => INIT_LIMIT,
                "key" => WRITE_LIMIT,
                _ => LOOK_LIMIT,
            };
            assert_eq!(*limit, Some(expected), "{call:?}");
        }
    }
}

#[test]
fn first_setup_saves_only_a_destination_that_can_be_used() {
    for reason in ["repo_missing", "repo_exists", "locked", "existing_backup"] {
        assert!(destination_usable(reason), "{reason}");
    }
    for reason in [
        "unreachable",
        "timeout",
        "bucket_not_found",
        "credentials_refused",
        "access",
        "auth_failed",
        "repository_key_refused",
    ] {
        assert!(!destination_usable(reason), "{reason}");
    }
}

#[test]
fn setup_distinguishes_a_key_left_behind_from_an_unreadable_listing() {
    let journal = tempfile::tempdir().unwrap();
    let config = journal.path().join("config");
    std::fs::create_dir(&config).unwrap();
    let old = "a".repeat(64);
    std::fs::write(
        config.join("journal.json"),
        json!({"backup":{"left_behind_key_ids":[old]}}).to_string(),
    )
    .unwrap();
    for (listed, reason) in [
        (
            r#"[{"id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","current":true},{"id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","current":false}]"#,
            "backup_setup_changed",
        ),
        ("not a listing", "failed"),
    ] {
        let storage = Storage {
            instead: Some(("key", 0, listed, "")),
            ..Storage::with(&["daily"], &[])
        };
        let refusal = init_own_repository(
            journal.path(),
            &storage,
            &destination(),
            "daily",
            "recovery",
            Path::new(RESTIC),
            true,
        )
        .unwrap_err();
        assert_eq!(refusal.reason_code(), reason);
        assert_eq!(storage.asked(), ["cat config", "key list"]);
    }
}
