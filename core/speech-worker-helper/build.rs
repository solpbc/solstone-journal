// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(not(feature = "native-sherpa"))]
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
}

#[cfg(feature = "native-sherpa")]
fn main() {
    use std::env;
    use std::path::PathBuf;

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=csrc/speech_worker_shim.cc");
    println!("cargo:rerun-if-env-changed=SOLSTONE_SHERPA_SOURCE_DIR");
    println!("cargo:rerun-if-env-changed=SOLSTONE_SHERPA_BUILD_DIR");
    println!("cargo:rerun-if-env-changed=SOLSTONE_ORT_INCLUDE_DIR");
    println!("cargo:rerun-if-env-changed=SOLSTONE_SPEECH_ZIG_CPP");
    println!("cargo:rerun-if-env-changed=SOLSTONE_SPEECH_STATIC_CRT");
    println!("cargo:rerun-if-env-changed=SOLSTONE_SPEECH_DYNAMIC_STDCPP");

    let sherpa_src = PathBuf::from(
        env::var("SOLSTONE_SHERPA_SOURCE_DIR")
            .expect("SOLSTONE_SHERPA_SOURCE_DIR must point to pinned sherpa-onnx source"),
    );
    let sherpa_build = PathBuf::from(
        env::var("SOLSTONE_SHERPA_BUILD_DIR")
            .expect("SOLSTONE_SHERPA_BUILD_DIR must point to built sherpa-onnx static libs"),
    );
    let ort_inc = PathBuf::from(
        env::var("SOLSTONE_ORT_INCLUDE_DIR")
            .expect("SOLSTONE_ORT_INCLUDE_DIR must point to pinned ONNX Runtime C/C++ headers"),
    );

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .file("csrc/speech_worker_shim.cc")
        .include(&sherpa_src)
        .include(&ort_inc)
        .define("ORT_API_MANUAL_INIT", None);

    if target_os == "macos" {
        build.define("SHERPA_ONNX_DISABLE_COREML", None);
        build.flag("-std=c++17");
    } else if target_os == "windows" && target_env == "msvc" {
        build.flag("/std:c++17");
        build.flag("/EHsc");
        build.flag("/utf-8");
        if env::var("SOLSTONE_SPEECH_STATIC_CRT").as_deref() == Ok("1") {
            build.static_crt(true);
        }
    } else {
        build.flag("-std=c++17");
        if env::var("SOLSTONE_SPEECH_ZIG_CPP").as_deref() == Ok("1") {
            build.cpp_link_stdlib(None);
        }
    }

    if cfg!(feature = "native-cohere") {
        for file in ["csrc/cohere.cc", "csrc/align.cc"] {
            println!("cargo:rerun-if-changed={file}");
            build.file(file);
        }
        for dep in [
            "eigen-src",
            "kaldi_native_fbank-src",
            "kaldi_native_io-src",
            "kaldi_decoder-src",
            "openfst-src/src/include",
            "kaldifst-src",
            "simple-sentencepiece-src",
        ] {
            build.include(sherpa_build.join("_deps").join(dep));
        }
        build.define("NOMINMAX", None);
    }
    build.compile("solstone_speech_worker_shim");

    // Locate static archives produced by CMake (handle both Unix lib/ and Windows Release/ layouts).
    for candidate in [
        sherpa_build.join("lib"),
        sherpa_build.join("lib").join("Release"),
        sherpa_build.join("Release"),
        sherpa_build.clone(),
    ] {
        if candidate.is_dir() {
            println!("cargo:rustc-link-search=native={}", candidate.display());
        }
    }

    // Link static sherpa-onnx C API + core + pinned static C++ deps (GNU ld topological order).
    let libs = [
        "sherpa-onnx-c-api",
        "sherpa-onnx-core",
        "kaldi-native-fbank-core",
        "kaldi-decoder-core",
        "kaldi-hmm-gmm-core",
        "sherpa-onnx-kaldifst-core",
        "sherpa-onnx-fstfar",
        "sherpa-onnx-fstngram",
        "sherpa-onnx-fst",
        "kaldi-native-io-core",
        "kaldi_native_io_core",
        "kissfft-float",
        "ssentencepiece_core",
        "utf8proc",
    ];
    for lib in libs {
        let found = [
            sherpa_build.join("lib").join(format!("lib{lib}.a")),
            sherpa_build.join("lib").join(format!("{lib}.lib")),
            sherpa_build
                .join("lib")
                .join("Release")
                .join(format!("{lib}.lib")),
            sherpa_build.join("Release").join(format!("{lib}.lib")),
        ]
        .iter()
        .any(|p| p.is_file());
        if found {
            println!("cargo:rustc-link-lib=static={lib}");
        }
    }

    if target_os == "linux" {
        if env::var("SOLSTONE_SPEECH_ZIG_CPP").as_deref() == Ok("1") {
            // zig c++ uses bundled static libc++/libc++abi; link via zig's C++ driver flags.
            println!("cargo:rustc-link-arg=-lc++");
            println!("cargo:rustc-link-arg=-lc++abi");
        } else if env::var("SOLSTONE_SPEECH_DYNAMIC_STDCPP").as_deref() == Ok("1") {
            println!("cargo:rustc-link-lib=stdc++");
        } else {
            println!("cargo:rustc-link-arg=-Wl,-Bstatic");
            println!("cargo:rustc-link-arg=-lstdc++");
            println!("cargo:rustc-link-arg=-Wl,-Bdynamic");
            println!("cargo:rustc-link-arg=-static-libgcc");
        }
        println!("cargo:rustc-link-lib=m");
        println!("cargo:rustc-link-lib=pthread");
        println!("cargo:rustc-link-lib=dl");
    } else if target_os == "macos" {
        println!("cargo:rustc-link-lib=c++");
        println!("cargo:rustc-link-lib=framework=Foundation");
    } else if target_os == "windows" {
        println!("cargo:rustc-link-lib=kernel32");
    }
}
