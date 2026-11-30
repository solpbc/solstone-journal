// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! On macOS, compile the Secure Enclave bridge (`swift/secure_enclave.swift`)
//! into a static library and link it with the operating system's Swift
//! runtime. Every other target builds nothing here.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const SOURCE: &str = "swift/secure_enclave.swift";
const LIBRARY: &str = "solstone_sign_in_custody_se";

fn main() {
    println!("cargo:rerun-if-changed={SOURCE}");
    println!("cargo:rerun-if-env-changed=MACOSX_DEPLOYMENT_TARGET");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64",
        Ok("x86_64") => "x86_64",
        other => panic!("no Secure Enclave bridge for target arch {other:?}"),
    };
    // Build the Swift objects for the same minimum macOS the Rust link uses,
    // so the linker sees one deployment target. Without the variable, rustc
    // links aarch64 for 11.0; CryptoKit needs 10.15 on x86_64.
    let deployment = env::var("MACOSX_DEPLOYMENT_TARGET")
        .unwrap_or_else(|_| if arch == "arm64" { "11.0" } else { "10.15" }.to_owned());
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));

    let sdk = xcrun(&["--sdk", "macosx", "--show-sdk-path"]);
    let swiftc = PathBuf::from(xcrun(&["--sdk", "macosx", "--find", "swiftc"]));
    let status = Command::new(&swiftc)
        .args(["-sdk", &sdk])
        .args(["-target", &format!("{arch}-apple-macos{deployment}")])
        .args(["-module-name", "SolstoneSignInCustodySecureEnclave"])
        .args(["-swift-version", "5"])
        .args([
            "-parse-as-library",
            "-emit-library",
            "-static",
            "-O",
            "-whole-module-optimization",
        ])
        .arg("-module-cache-path")
        .arg(out.join("swift-module-cache"))
        .arg("-o")
        .arg(out.join(format!("lib{LIBRARY}.a")))
        .arg(manifest.join(SOURCE))
        .status()
        .unwrap_or_else(|err| panic!("run {}: {err}", swiftc.display()));
    assert!(status.success(), "swiftc failed on {SOURCE}: {status}");

    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static={LIBRARY}");
    // The Swift runtime and overlays the objects name are the operating
    // system's own (`/usr/lib/swift`); link against the SDK's stubs for them.
    println!("cargo:rustc-link-search=native={sdk}/usr/lib/swift");
    // Back-deployment shims the compiler adds for deployment targets older
    // than the runtime it was built against are static archives in the
    // toolchain.
    if let Some(toolchain) = swiftc.parent().and_then(Path::parent) {
        println!(
            "cargo:rustc-link-search=native={}",
            toolchain.join("lib/swift/macosx").display()
        );
    }
    for framework in ["CryptoKit", "Foundation", "Security"] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}

fn xcrun(args: &[&str]) -> String {
    let output = Command::new("xcrun")
        .args(args)
        .output()
        .unwrap_or_else(|err| {
            panic!("run xcrun {args:?}: {err} (Xcode or its command line tools are required)")
        });
    assert!(
        output.status.success(),
        "xcrun {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    String::from_utf8(output.stdout)
        .expect("xcrun output is UTF-8")
        .trim()
        .to_owned()
}
