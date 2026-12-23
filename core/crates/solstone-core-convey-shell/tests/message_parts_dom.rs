// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The window catalog's parts under Node, from the bytes the shell serves:
//! every message in every packaged language drawn from the parts and from the
//! complete catalog, and how `JournalI18n.ready` loads them.
//! Runs in `make ci-full`, which every journal release runs on its final
//! source; keep it there.

mod message_parts;

use std::process::Command;

#[test]
fn message_parts_dom_contract() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let scratch = message_parts::write_served_parts();
    let output = Command::new("node")
        .arg(format!("{manifest}/tests/message_parts_dom.js"))
        .arg(scratch.path())
        .arg(format!(
            "{manifest}/../../../i18n/generated/window/classic/journal-window/api.js"
        ))
        .arg(format!("{manifest}/assets/static/convey_copy.js"))
        .arg(solstone_core_journal_config::packaged_locales().join(","))
        .output()
        .expect("message parts DOM harness starts (requires node)");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.starts_with("DOM CASES: "),
        "message parts DOM harness failed:\nstdout:\n{stdout}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr),
    );
    println!("{}", stdout.trim());
}
