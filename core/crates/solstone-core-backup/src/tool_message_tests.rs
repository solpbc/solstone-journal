// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::Path;

use super::*;

// Made up, in the shape of the real ones.
const BACKUP_KEY: &str = "Zk3vR8qLx0TnWb5Yc7Hd2Jf9MgPs4KuA1eQoVi6XzNw";
const KEY_ID: &str = "AKIAMADEUPKEY0000001";
const STORAGE_KEY: &str = "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY";
const SESSION: &str = "IQoJb3JpZ2luX2VjEMADEUP/token+with/slashes==&more";
const OWN: &str = "s3:http://127.0.0.1:9/bucket/folder";

fn secrets() -> Vec<String> {
    [BACKUP_KEY, KEY_ID, STORAGE_KEY, SESSION]
        .map(str::to_owned)
        .into()
}

fn said(stderr: &str) -> String {
    tool_message(stderr, &secrets(), OWN).unwrap_or_default()
}

fn fixture(name: &str) -> String {
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../solstone-core-backup-runtime/fixtures");
    fs::read_to_string(fixtures.join(name)).unwrap()
}

/// No eight characters of `secret` in a row, however they were spelled.
fn assert_clean(text: &str, secret: &str, case: &str) {
    let characters: Vec<char> = secret.trim().chars().collect();
    for piece in characters.windows(8) {
        let piece: String = piece.iter().collect();
        assert!(!text.contains(&piece), "{case}: {piece} is left in {text}");
    }
}

#[test]
fn each_real_error_keeps_its_cause() {
    for (name, cause) in [
        ("restic-check/outage-at-start.txt", "connection refused"),
        ("restic-check/outage-mid-check.txt", "connection refused"),
        ("restic-check/wrong-secret.txt", "signature"),
        (
            "restic-check/flipped-data.txt",
            "ciphertext verification failed",
        ),
        ("restic-check/missing-pack.txt", "does not exist"),
        (
            "restic-errors/no-backup-there.txt",
            "repository does not exist",
        ),
        (
            "restic-errors/wrong-backup-key.txt",
            "wrong password or no key found",
        ),
        ("restic-errors/unreadable-files.txt", "permission denied"),
        (
            "restic-errors/stopped-while-retrying.txt",
            "127.0.0.1:9: connect: connection refused",
        ),
        // All the hosted transport passes on, whatever went wrong.
        (
            "restic-errors/hosted-storage-refuses.txt",
            "500 Internal Server Error",
        ),
    ] {
        let text = said(&fixture(name));
        assert!(text.contains(cause), "{name}: {text}");
        assert!(text.chars().count() <= 4_000, "{name}");
    }
}

#[test]
fn own_storage_is_still_named_and_a_file_only_once() {
    let text = said(&fixture("restic-errors/stopped-while-retrying.txt"));
    assert!(text.contains("http://127.0.0.1:9/bucket/"), "{text}");
    let text = said(&fixture("restic-errors/unreadable-files.txt"));
    assert_eq!(text.matches("/made-up/src/b").count(), 1, "{text}");
    assert!(!text.contains('\u{1b}'), "{text:?}");
    let record =
        r#"{"message_type":"error","error":{"message":"input/output error"},"item":"/a/b"}"#;
    assert_eq!(said(record), "/a/b: input/output error");
}

#[test]
fn a_server_that_repeats_the_keys_gets_them_cleaned() {
    let raw = fixture("restic-errors/server-repeats-the-keys.txt");
    assert!(raw.contains(KEY_ID) && raw.contains(SESSION));
    let text = said(&raw);
    for secret in secrets() {
        assert_clean(&text, &secret, "repeated by the server");
    }
}

/// How the tools and libraries in between could write a secret down.
fn spellings(secret: &str) -> Vec<(&'static str, String)> {
    let quoted = format!("{secret:?}");
    let json = serde_json::to_string(&format!("key {secret} refused")).unwrap();
    let escaped = json
        .replace('&', "\\u0026")
        .replace('<', "\\u003c")
        .replace('>', "\\u003E");
    let encoded = |kept: &str, upper: bool| -> String {
        let each = secret.chars().map(|c| {
            if c.is_ascii_alphanumeric() || kept.contains(c) {
                return c.to_string();
            }
            let bytes = c.to_string().into_bytes();
            let code = |byte: &u8| {
                if upper {
                    format!("%{byte:02X}")
                } else {
                    format!("%{byte:02x}")
                }
            };
            bytes.iter().map(code).collect()
        });
        each.collect()
    };
    vec![
        ("plain", format!("key {secret} refused")),
        (
            "in a record",
            format!(r#"{{"message_type":"exit_error","code":1,"message":{escaped}}}"#),
        ),
        (
            "in a record that was cut",
            format!(r#"{{"message_type":"error","error":{{"message":{escaped}"#),
        ),
        ("quoted", format!("key {quoted} refused")),
        (
            "all encoded",
            format!("https://h/b/{} refused", encoded("", true)),
        ),
        (
            "all encoded, lower case",
            format!("https://h/b/{} refused", encoded("", false)),
        ),
        (
            "as a path",
            format!("https://h/{} refused", encoded("/~", true)),
        ),
        (
            "as a path segment",
            format!("https://h/{} refused", encoded("$&+:=@~", true)),
        ),
        (
            "as a user",
            format!("https://h/{} refused", encoded("$&+,;=~", false)),
        ),
        (
            "where it is shortened",
            format!("{}{secret}{}", "x".repeat(1_980), "y".repeat(5_000)),
        ),
        (
            "at the other cut",
            format!("{}{secret}{}", "x".repeat(5_000), "y".repeat(1_970)),
        ),
    ]
}

#[test]
fn no_spelling_of_a_secret_is_left() {
    let hard = "p a\"s\\s&<w>o%r:d;é~!\u{1f511}k3yT0ken";
    for secret in [
        BACKUP_KEY,
        KEY_ID,
        STORAGE_KEY,
        SESSION,
        hard,
        &format!(" {hard}\n"),
    ] {
        let short = secret.trim().chars().take(12).collect::<String>();
        // The other starts the same and is shorter, so it must not go first.
        let secrets = [short, secret.to_owned(), " \n".to_owned(), String::new()];
        for (case, raw) in spellings(secret.trim()) {
            let text = tool_message(&raw, &secrets, OWN).unwrap();
            assert_clean(&text, secret, case);
            assert!(text.contains("[redacted]"), "{case}: {text}");
        }
    }
    // Longer than any real session token.
    let long = "aB3/+=".repeat(500);
    let text = tool_message(&format!("key {long} refused"), &[long], OWN).unwrap();
    assert_eq!(text, "key [redacted] refused");
}

#[test]
fn nothing_is_kept_when_the_address_could_hold_a_key() {
    let key = "wJalrXUtnFEMI/K7MDENG";
    for repository in [
        format!("s3:https://ID:{key}@host/bucket"),
        format!("s3:ID:{key}@host/bucket"),
        format!("s3:https://ID:{key}/bucket"),
        format!("s3:https://ID:{key}%40host/bucket"),
        format!("s3:host/bucket/folder?secret={key}"),
        format!("s3:https://host/bucket?k={key}"),
        format!("b2:ID:{key}:bucket"),
    ] {
        let raw = format!("Fatal: unable to open {repository}");
        assert_eq!(
            tool_message(&raw, &secrets(), &repository),
            None,
            "{repository}"
        );
    }
    for repository in [
        "s3:https://s3.amazonaws.com/bucket/folder",
        "s3:s3.us-west-000.backblazeb2.com/bucket",
        "s3:http://nas.local:9000/bucket/my folder",
        "b2:bucket",
        "b2:bucket:folder/journal",
        "rclone:spb:bucket/prefix",
    ] {
        let raw = format!("Fatal: unable to open {repository}");
        assert_eq!(
            tool_message(&raw, &secrets(), repository),
            Some(raw),
            "{repository}"
        );
    }
}

#[test]
fn a_query_goes_and_what_follows_it_stays() {
    assert_eq!(
        said(r#"Get "https://host/bucket?X-Amz-Signature=abc123&x=1": connection refused"#),
        r#"Get "https://host/bucket": connection refused"#
    );
}

#[test]
fn damage_and_the_last_try_survive_a_long_outage() {
    let outage = fixture("restic-check/outage-mid-check.txt");
    let damage = fixture("restic-check/flipped-data.txt");
    for all in [format!("{outage}{damage}"), format!("{damage}{outage}")] {
        let text = said(&all);
        assert!(text.contains("ciphertext verification failed"), "{text}");
        assert!(text.contains("connection refused"), "{text}");
    }
    let text = said(&fixture("restic-errors/stopped-while-retrying.txt"));
    assert_eq!(text.matches("retrying after").count(), 1, "{text}");
}

#[test]
fn saying_nothing_is_no_message() {
    for silent in [
        "",
        " \n\t\n",
        r#"{"message_type":"status","percent_done":0.5}"#,
    ] {
        assert_eq!(tool_message(silent, &secrets(), OWN), None, "{silent:?}");
    }
}

/// Measured from `restic key remove` where the storage refuses a delete.
#[test]
fn where_the_tool_was_in_its_own_code_is_left_out() {
    let said = "Remove(<key/344c1b5c14>) failed: client.RemoveObject: Access Denied\n\
        Access Denied\nclient.RemoveObject\n\
        github.com/restic/restic/internal/backend/s3.(*Backend).Remove\n\
        \t/restic/internal/backend/s3/s3.go:392\n\
        runtime.goexit\n\t/usr/local/go/src/runtime/asm_amd64.s:1700\n\
        Fatal: Access Denied\n";
    assert_eq!(
        tool_message(said, &[], "s3:storage.example/bucket").as_deref(),
        Some(
            "Remove(<key/344c1b5c14>) failed: client.RemoveObject: Access Denied\n\
             Access Denied\nclient.RemoveObject\nFatal: Access Denied"
        )
    );
}

#[test]
fn an_error_that_could_name_a_file_is_not_shown() {
    let kept = "another job holds the lock";
    assert_eq!(without_a_path(kept).as_deref(), Some(kept));
    let failing = std::io::Error::from_raw_os_error(5).to_string();
    assert_eq!(without_a_path(&failing).as_ref(), Some(&failing));
    let named = format!("health/offload/a.flac: {failing}");
    assert_eq!(without_a_path(named), Some(failing));
    for named in [
        "/home/someone/journal: denied",
        r"C:\journal: denied",
        "chronicle/20260101",
    ] {
        assert_eq!(without_a_path(named), None, "{named}");
    }
}

#[test]
fn the_systems_error_is_found_in_what_a_failed_step_kept() {
    let full = std::io::Error::from_raw_os_error(28);
    let name = full.to_string();
    let wrapped = std::io::Error::other(format!("/home/someone/journal: {name}"));
    assert_eq!(system_error(&full).as_ref(), Some(&name));
    assert_eq!(system_error(&(None::<u8>, Some(&wrapped), 5)), Some(name));
    // One that never came from the system has no name to give.
    let refused = std::io::Error::other("/home/someone/journal: refused");
    assert_eq!(system_error(&refused), None);
    assert_eq!(system_error(&"code: 28"), None);
}
