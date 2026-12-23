// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

mod message_parts;

use std::process::Command;

#[test]
fn view_router_dom_contract() {
    let parts = message_parts::write_served_parts();
    let output = Command::new("node")
        .arg(format!(
            "{}/tests/view_router_dom.js",
            env!("CARGO_MANIFEST_DIR")
        ))
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg(parts.path())
        .output()
        .expect("view router DOM harness starts (requires node)");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "view router DOM harness failed:\nstdout:\n{}\nstderr:\n{}",
        stdout,
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(
        stdout.starts_with("DOM CASES: ") && stdout.contains(" passed"),
        "view router DOM harness did not report its case count:\n{stdout}"
    );
    println!("{}", stdout.trim());
}
