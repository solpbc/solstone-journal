// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::ErrorKind;
use std::process::Command;

#[test]
fn init_dom_contract() {
    match Command::new("node").arg("--version").output() {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            panic!("init DOM harness requires node")
        }
        Err(error) => panic!("node availability probe failed: {error}"),
        Ok(output) if !output.status.success() => panic!(
            "node availability probe failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ),
        Ok(_) => {}
    }
    // The page's own copy, so a key the page reads and the payload lacks fails here.
    let copy = tempfile::NamedTempFile::new().expect("setup copy file");
    serde_json::to_writer(
        &copy,
        &solstone_core_thinking_copy::setup_copy(
            &solstone_core_thinking_copy::current_setup_facts(),
        ),
    )
    .expect("setup copy serializes");
    let output = Command::new("node")
        .arg(format!("{}/tests/init_dom.js", env!("CARGO_MANIFEST_DIR")))
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg(copy.path())
        .output()
        .expect("init DOM harness starts");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "init DOM harness failed:\nstdout:\n{}\nstderr:\n{}",
        stdout,
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(
        stdout.starts_with("DOM ASSERTIONS: ") && stdout.contains(" passed"),
        "init DOM harness did not report its internal assertion count:\n{stdout}"
    );
    println!("{}", stdout.trim());
}
