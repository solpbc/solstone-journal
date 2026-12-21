// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{env, fs, path::Path, path::PathBuf};

fn main() {
    println!("cargo::rustc-check-cfg=cfg(pseudo_locale_window)");
    println!("cargo:rerun-if-env-changed=SOLSTONE_PSEUDO_WINDOW_CATALOG_DIR");
    let default_resources = PathBuf::from("../../../i18n/generated/window/rust/journal-window");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let resources = if let Some(dir) = env::var_os("SOLSTONE_PSEUDO_WINDOW_CATALOG_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
    {
        assert!(
            env::var("PROFILE").as_deref() != Ok("release"),
            "SOLSTONE_PSEUDO_WINDOW_CATALOG_DIR is forbidden in release builds"
        );
        let src = dir.join("rust/journal-window");
        let staged = out.join("pseudo_window");
        if staged.exists() {
            fs::remove_dir_all(&staged).expect("clear staged pseudo window catalog");
        }
        fs::create_dir_all(&staged).expect("create staged pseudo window catalog");
        copy_flat_dir(&src, &staged);
        println!("cargo:rerun-if-changed={}", src.display());
        println!("cargo:rustc-cfg=pseudo_locale_window");
        staged
    } else {
        println!("cargo:rerun-if-changed={}", default_resources.display());
        default_resources
    };
    let mut locales = Vec::new();
    for entry in fs::read_dir(&resources).expect("open generated journal resources") {
        let path = entry.expect("read journal resource").path();
        if path.extension().is_some_and(|ext| ext == "ftl") {
            locales.push(path.file_stem().unwrap().to_str().unwrap().to_owned());
        }
    }
    locales.sort();
    fs::write(out.join("locales.rs"), format!("&{locales:?}")).unwrap();
}

fn copy_flat_dir(src: &Path, dst: &Path) {
    for entry in fs::read_dir(src).expect("open pseudo window catalog dir") {
        let entry = entry.expect("read pseudo window catalog entry");
        let path = entry.path();
        if path.is_file() {
            let target = dst.join(entry.file_name());
            fs::copy(&path, &target).expect("copy pseudo window catalog file");
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}
