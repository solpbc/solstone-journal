// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::ErrorKind;
use std::process::Command;

#[test]
fn transcripts_workspace_dom_contract() {
    match Command::new("node").arg("--version").output() {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            panic!("transcripts workspace DOM harness requires node")
        }
        Err(error) => panic!("node availability probe failed: {error}"),
        Ok(output) if !output.status.success() => panic!(
            "node availability probe failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ),
        Ok(_) => {}
    }
    let registered_items = serde_json::to_string(
        &solstone_core_format::content::kinds::DashboardImportItem::all_registered(),
    )
    .expect("serialize registered dashboard import items");
    let output = Command::new("node")
        .arg("--expose-gc")
        .arg(format!(
            "{}/tests/transcripts_workspace_dom.js",
            env!("CARGO_MANIFEST_DIR")
        ))
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg(registered_items)
        .output()
        .expect("transcripts workspace DOM harness starts");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "transcripts workspace DOM harness failed:\nstdout:\n{}\nstderr:\n{}",
        stdout,
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(
        stdout.starts_with("DOM CASES: ") && stdout.contains(" passed"),
        "transcripts workspace DOM harness did not report its internal case count:\n{stdout}"
    );
    println!("{}", stdout.trim());
}
