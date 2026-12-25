// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A Node harness run straight from node loads the test guard itself. Cargo's
//! preload (`.cargo/config.toml`) reaches only the harnesses a cargo test
//! starts, and one failing comparison of a page node in an unguarded one can
//! take all the memory the machine has.

use std::path::{Path, PathBuf};
use std::process::Command;

// Ends the process the moment the guard loads, or at the harness's first
// assertion if that comes sooner. No case runs either way, so an unguarded
// harness can't build the message that exhausts the machine.
const STOP_AT_GUARD: &str = r#"
const assert = require('node:assert');
const stop = (text) => {
  require('node:fs').writeSync(1, text);
  process.exit(0);
};
Object.defineProperty(globalThis, '__solstoneNodeTestGuard', { get: () => undefined, set: () => stop('guarded') });
for (const target of [assert, assert.strict]) {
  for (const name of Object.keys(target)) {
    if (typeof target[name] === 'function' && !['AssertionError', 'strict'].includes(name)) {
      target[name] = () => stop('assertion first');
    }
  }
}
"#;

/// Every file in a crate's `tests` directory that node runs on its own: all but
/// the modules other harnesses load.
fn harnesses() -> Vec<PathBuf> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(crates).expect("crates directory") {
        let Ok(files) = std::fs::read_dir(entry.expect("crate").path().join("tests")) else {
            continue;
        };
        for file in files {
            let path = file.expect("test file").path();
            if !matches!(
                path.extension().and_then(|name| name.to_str()),
                Some("js" | "mjs")
            ) {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("harness source");
            if !source.contains("module.exports") || source.contains("require.main") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

#[test]
fn a_harness_run_straight_from_node_loads_the_guard_before_it_asserts() {
    let harnesses = harnesses();
    assert!(harnesses.len() > 40, "found only {}", harnesses.len());
    let directory = tempfile::tempdir().expect("temporary directory");
    let stop = directory.path().join("stop-at-guard.js");
    std::fs::write(&stop, STOP_AT_GUARD).expect("write the preload");

    let mut unguarded = Vec::new();
    for harness in &harnesses {
        let output = Command::new("node")
            .env_remove("NODE_OPTIONS")
            .env_remove("NODE_PATH")
            .arg("--require")
            .arg(&stop)
            .arg(harness)
            .output()
            .expect("node starts");
        if output.stdout != b"guarded" {
            unguarded.push(harness.display().to_string());
        }
    }
    assert!(
        unguarded.is_empty(),
        "these harnesses reach an assertion, or their end, without the test guard. If there are \
         many, journal_catalog_dom.js or view_runtime.js no longer loads it. Otherwise require \
         tests/node/solstone-node-test-guard.js at the top of each:\n{}",
        unguarded.join("\n")
    );
}
