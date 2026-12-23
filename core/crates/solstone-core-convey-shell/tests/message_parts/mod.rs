// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

/// Writes the message engine and every part the shell serves under a scratch
/// directory, as `messages.js` and `<language>/<part>`, for Node to read.
pub fn write_served_parts() -> tempfile::TempDir {
    let scratch = tempfile::tempdir().expect("scratch directory");
    let mut parts = 0;
    for record in solstone_core_convey_shell::assets::INVENTORY {
        let relative = if record.path == "/static/messages.js" {
            "messages.js"
        } else if let Some(rest) = record.path.strip_prefix("/static/messages/") {
            parts += 1;
            rest
        } else {
            continue;
        };
        let asset = solstone_core_convey_shell::assets::lookup(record.path).expect("a served part");
        let file = scratch.path().join(relative);
        std::fs::create_dir_all(file.parent().expect("a directory")).expect("scratch directory");
        std::fs::write(file, asset.bytes().as_ref()).expect("part writes");
    }
    assert!(parts > 0, "the shell serves the catalog's parts");
    scratch
}
