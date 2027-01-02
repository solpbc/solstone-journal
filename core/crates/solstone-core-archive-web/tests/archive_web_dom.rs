// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::ErrorKind;
use std::process::Command;

/// Runs one of the page tests, and fails when it fails or reports no cases.
fn run(file: &str) {
    match Command::new("node").arg("--version").output() {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            panic!("archive web DOM harness requires node")
        }
        Err(error) => panic!("node availability probe failed: {error}"),
        Ok(output) if !output.status.success() => panic!(
            "node availability probe failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ),
        Ok(_) => {}
    }
    let output = Command::new("node")
        .arg(format!("{}/tests/{file}", env!("CARGO_MANIFEST_DIR")))
        .arg(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("archive web DOM harness starts");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{file} failed:\nstdout:\n{}\nstderr:\n{}",
        stdout,
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(
        stdout.starts_with("DOM CASES: ") && stdout.contains(" passed"),
        "{file} did not report its internal case count:\n{stdout}"
    );
    println!("{}", stdout.trim());
}

#[test]
fn archive_web_dom_contract() {
    run("archive_web_dom.js");
}

#[test]
fn archive_bring_dom_contract() {
    run("archive_bring_dom.js");
}

#[test]
fn archive_look_dom_contract() {
    run("archive_look_dom.js");
}

#[test]
fn archive_last_dom_contract() {
    run("archive_last_dom.js");
}

#[test]
fn archive_out_dom_contract() {
    run("archive_out_dom.js");
}

#[test]
fn archive_oldkey_dom_contract() {
    run("archive_oldkey_dom.js");
}

#[test]
fn archive_lost_dom_contract() {
    run("archive_lost_dom.js");
}

#[test]
fn archive_join_dom_contract() {
    run("archive_join_dom.js");
}
