// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{env, fs, path::PathBuf};

use solstone_core_window_catalog::{packaged_locales, strings};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Matching old reactions needs just two sentences per language. Rendering
    // them at first use keeps every parsed window catalog alive in the reader.
    let mut sentences = Vec::new();
    for &locale in packaged_locales() {
        for kind in ["like", "repost"] {
            let id = format!("journal.window.sources.bluesky.activity.{kind}");
            let text = strings(
                locale,
                &id,
                [("account", "\u{f0000}"), ("subject", "\u{f0001}")],
            );
            assert!(
                text.contains('\u{f0000}') && text.contains('\u{f0001}'),
                "{locale} {id}"
            );
            sentences.push((locale, kind, text));
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("reactions.rs"), format!("&{sentences:?}")).unwrap();
}
