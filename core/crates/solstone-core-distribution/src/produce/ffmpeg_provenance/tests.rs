// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_ffmpeg_build_support::{
    ConfigureReceipt, ConfigureRunRecord, EVIDENCE_DIR, FfmpegPin, write_configure_receipt,
    write_current_run_record,
};

use super::*;

const PINNED_SOURCE: &str = "1111111111111111111111111111111111111111111111111111111111111111";

fn pin() -> FfmpegPin {
    FfmpegPin {
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        filename: "ffmpeg.tar.gz".to_owned(),
        url: "https://example.invalid/ffmpeg.tar.gz".to_owned(),
        sha256: PINNED_SOURCE.to_owned(),
        size: 42,
    }
}

/// A production-shaped host: the work directory under `$HOME`, the checkout and
/// target directory inside it, the sysroot under `~/.rustup`.
fn host_remap() -> Remap {
    Remap::new(&[
        (
            Path::new("/home/builder/work/checkout-linux-x86_64"),
            "/source",
        ),
        (Path::new("/home/builder/work/target"), "/target"),
        (
            Path::new("/home/builder/.rustup/toolchains/1.90-x86_64-unknown-linux-gnu"),
            "/rustc",
        ),
        (Path::new("/home/builder/work"), "/work"),
        (Path::new("/home/builder"), "~"),
    ])
}

#[test]
fn remap_rewrites_the_longest_prefix_anywhere_in_a_string() {
    let remap = host_remap();
    assert_eq!(
        remap.apply("--prefix=/home/builder/work/target/release/build/ffmpeg-sys-next-1/out/dist"),
        "--prefix=/target/release/build/ffmpeg-sys-next-1/out/dist"
    );
    assert_eq!(
        remap.apply("--cc=/home/builder/work/wrappers/x86_64-linux-musl-cc"),
        "--cc=/work/wrappers/x86_64-linux-musl-cc"
    );
    assert_eq!(
        remap.apply("/home/builder/.rustup/toolchains/1.90-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"),
        "/rustc/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
    );
    assert_eq!(
        remap.apply(
            "-I/home/builder/work/checkout-linux-x86_64/core/include -L/home/builder/zig/lib"
        ),
        "-I/source/core/include -L~/zig/lib"
    );
    assert_eq!(remap.apply("/usr/bin/cc"), "/usr/bin/cc");
}

#[test]
fn remap_matches_only_whole_path_components() {
    let remap = host_remap();
    assert_eq!(remap.apply("/home/builder2/cc"), "/home/builder2/cc");
    assert_eq!(
        remap.apply("/home/builder/work-old/cc"),
        "~/work-old/cc",
        "a sibling of the work directory is only under home"
    );
}

#[test]
fn a_host_path_left_after_rewriting_fails() {
    let remap = host_remap();
    for leaked in [
        "/home/builder2/cc",
        "/home/other/zig/zig",
        "--prefix=/var/tmp/out/dist",
        "/tmp/cc",
        "/private/var/folders/x/cc",
        "/Users/someone/cc",
        "/root/cc",
    ] {
        let mut value = json!({"configured_with": {"cc": leaked}});
        let error = remap_strings(&mut value, &remap, "")
            .unwrap_err()
            .to_string();
        assert!(error.contains("host path"), "{leaked}: {error}");
    }
    let mut clean = json!({"cc": "/home/builder/work/wrappers/cc", "ld": "/usr/bin/ld"});
    remap_strings(&mut clean, &remap, "").unwrap();
    assert_eq!(
        clean,
        json!({"cc": "/work/wrappers/cc", "ld": "/usr/bin/ld"})
    );
}

#[test]
fn lavf_idents_finds_only_complete_version_idents() {
    assert_eq!(
        lavf_idents(b"\0junkLavf62.3.100\0more"),
        BTreeSet::from(["Lavf62.3.100".to_owned()])
    );
    assert!(lavf_idents(b"Lavf62.3\0").is_empty());
    assert!(lavf_idents(b"Lavf\0Lavfx").is_empty());
    assert!(lavf_idents(b"no ffmpeg here").is_empty());
}

struct OutDir {
    _root: tempfile::TempDir,
    path: PathBuf,
}

/// An FFmpeg build-script out directory as the vendored build script leaves it.
fn out_dir(components: &[&str], libraries: &[&str], source_sha256: &str) -> OutDir {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("out");
    let evidence = path.join(EVIDENCE_DIR);
    fs::create_dir_all(&evidence).unwrap();
    let receipt = ConfigureReceipt::new(
        "x86_64-unknown-linux-musl",
        "release",
        source_sha256,
        "/source/configure",
        &[format!("--prefix={}/dist", path.display())],
        &components
            .iter()
            .map(|c| (*c).to_owned())
            .collect::<Vec<_>>(),
    );
    let stored = write_configure_receipt(&evidence, &receipt).unwrap();
    let record = ConfigureRunRecord::new("run", &stored, true).unwrap();
    write_current_run_record(&evidence, &record).unwrap();
    let source = path.join("ffmpeg-8.0");
    fs::create_dir_all(source.join("ffbuild")).unwrap();
    fs::create_dir_all(source.join("libavformat")).unwrap();
    fs::write(
        source.join("config.h"),
        "#define FFMPEG_CONFIGURATION \"\"\n#define CC_IDENT \"clang version 20.1.2\"\n",
    )
    .unwrap();
    fs::write(
        source.join("ffbuild/config.mak"),
        "CC=/home/builder/work/wrappers/cc\nLD=/home/builder/work/wrappers/cc\nAR=/home/builder/work/wrappers/ar\n",
    )
    .unwrap();
    fs::write(
        source.join("libavformat/version_major.h"),
        "#define LIBAVFORMAT_VERSION_MAJOR  62\n",
    )
    .unwrap();
    fs::write(
        source.join("libavformat/version.h"),
        "#define LIBAVFORMAT_VERSION_MINOR   3\n#define LIBAVFORMAT_VERSION_MICRO 100\n",
    )
    .unwrap();
    fs::create_dir_all(path.join("dist/lib")).unwrap();
    for library in libraries {
        fs::write(path.join("dist/lib").join(library), library.as_bytes()).unwrap();
    }
    OutDir { _root: root, path }
}

const AUDIO_LIBRARIES: &[&str] = &[
    "libavcodec.a",
    "libavformat.a",
    "libavutil.a",
    "libswresample.a",
    "libswscale.a",
];

#[test]
fn a_complete_build_reads_its_identity() {
    let dir = out_dir(&["CONFIG_OPUS_MUXER"], AUDIO_LIBRARIES, PINNED_SOURCE);
    let build = read_build(&dir.path, "x86_64-unknown-linux-musl", &pin()).unwrap();
    assert_eq!(build.role, "audio-remux");
    assert_eq!(build.lavf_ident, "Lavf62.3.100");
    assert_eq!(
        build.record["configured_with"]["cc_ident"],
        "clang version 20.1.2"
    );
    assert_eq!(build.record["libraries"].as_array().unwrap().len(), 5);

    let video = out_dir(
        &["CONFIG_VP9_DECODER"],
        &AUDIO_LIBRARIES[..3],
        PINNED_SOURCE,
    );
    fs::write(video.path.join("dist/lib/libswscale.a"), b"s").unwrap();
    let build = read_build(&video.path, "x86_64-unknown-linux-gnu", &pin()).unwrap();
    assert_eq!(build.role, "video-decode");
}

#[test]
fn a_build_of_another_source_fails() {
    let dir = out_dir(&["CONFIG_OPUS_MUXER"], AUDIO_LIBRARIES, &"2".repeat(64));
    let error = read_build(&dir.path, "x86_64-unknown-linux-musl", &pin())
        .unwrap_err()
        .to_string();
    assert!(error.contains("pinned source"), "{error}");
}

#[test]
fn a_build_missing_a_library_its_role_needs_fails() {
    let dir = out_dir(&["CONFIG_OPUS_MUXER"], &AUDIO_LIBRARIES[..4], PINNED_SOURCE);
    let error = read_build(&dir.path, "x86_64-unknown-linux-musl", &pin())
        .unwrap_err()
        .to_string();
    assert!(error.contains("libswscale.a"), "{error}");
}

#[test]
fn a_build_without_a_compiler_ident_fails() {
    let dir = out_dir(&["CONFIG_OPUS_MUXER"], AUDIO_LIBRARIES, PINNED_SOURCE);
    fs::write(dir.path.join("ffmpeg-8.0/config.h"), "#define ARCH_X86 1\n").unwrap();
    let error = read_build(&dir.path, "x86_64-unknown-linux-musl", &pin())
        .unwrap_err()
        .to_string();
    assert!(error.contains("CC_IDENT"), "{error}");
}

#[test]
fn a_build_without_evidence_fails() {
    let dir = out_dir(&["CONFIG_OPUS_MUXER"], AUDIO_LIBRARIES, PINNED_SOURCE);
    fs::remove_dir_all(dir.path.join(EVIDENCE_DIR)).unwrap();
    assert!(read_build(&dir.path, "x86_64-unknown-linux-musl", &pin()).is_err());
}

fn artifact(bin: &str) -> ArtifactId {
    ArtifactId {
        package: bin.to_owned(),
        bin: bin.to_owned(),
        triple: "x86_64-unknown-linux-musl".to_owned(),
    }
}

struct Fixture {
    root: tempfile::TempDir,
    invocations: Vec<Invocation>,
    artifacts: BTreeMap<ArtifactId, PathBuf>,
}

/// One invocation that built FFmpeg and two binaries, one of which links it.
fn fixture(core_bytes: &[u8]) -> Fixture {
    let root = tempfile::tempdir().unwrap();
    let mut artifacts = BTreeMap::new();
    for (bin, bytes) in [
        ("solstone-core", core_bytes),
        ("solstone-core-journal", b"plain" as &[u8]),
    ] {
        let path = root.path().join(bin);
        fs::write(&path, bytes).unwrap();
        artifacts.insert(artifact(bin), path);
    }
    let invocations = vec![Invocation {
        triple: "x86_64-unknown-linux-musl".to_owned(),
        out_dirs: vec![PathBuf::from("/home/builder/work/target/out")],
        artifacts: artifacts.keys().cloned().collect(),
    }];
    Fixture {
        root,
        invocations,
        artifacts,
    }
}

fn fake_build(_: &Path, triple: &str) -> Result<FfmpegBuild, ProduceError> {
    Ok(FfmpegBuild {
        triple: triple.to_owned(),
        role: "audio-remux",
        lavf_ident: "Lavf62.3.100".to_owned(),
        configure_executed: false,
        record: json!({
            "configure": {"args": ["--prefix=/home/builder/work/target/out/dist"]},
            "configured_with": {"cc": "/home/builder/work/wrappers/cc"},
            "role": "audio-remux",
            "triple": triple,
        }),
    })
}

fn assemble_fixture(fixture: &Fixture) -> Result<Provenance, ProduceError> {
    let remap = host_remap();
    assemble(
        &Inputs {
            target_id: "linux-x86_64",
            commit: "abc",
            cargo_lock_sha256: "def",
            pin: &pin(),
            invocations: &fixture.invocations,
            lanes: &[LaneToolchain {
                triple: "x86_64-unknown-linux-musl".to_owned(),
                linked_with: BTreeMap::from([(
                    "linker".to_owned(),
                    "/home/builder/.rustup/toolchains/1.90-x86_64-unknown-linux-gnu/bin/rust-lld"
                        .to_owned(),
                )]),
            }],
            artifacts: &fixture.artifacts,
            remap: &remap,
        },
        fake_build,
    )
}

#[test]
fn a_bound_build_renders_a_deterministic_host_free_file() {
    let fixture = fixture(b"..Lavf62.3.100..");
    let first = assemble_fixture(&fixture).unwrap();
    let second = assemble_fixture(&fixture).unwrap();
    assert_eq!(first.document, second.document);
    assert_eq!(first.outputs, BTreeSet::from(["solstone-core".to_owned()]));
    let text = String::from_utf8(first.document).unwrap();
    assert!(!text.contains("/home/"), "{text}");
    let document: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(document["schema"], SCHEMA);
    assert_eq!(document["source"]["sha256"], PINNED_SOURCE);
    assert_eq!(document["builds"][0]["outputs"][0]["name"], "solstone-core");
    assert_eq!(
        document["builds"][0]["configure"]["args"][0],
        "--prefix=/target/out/dist"
    );
    assert_eq!(
        document["lanes"][0]["linked_with"]["linker"],
        "/rustc/bin/rust-lld"
    );
    let _ = &fixture.root;
}

#[test]
fn a_binary_carrying_ffmpeg_its_invocation_did_not_build_fails() {
    let mut fixture = fixture(b"..Lavf62.3.100..");
    fixture.invocations[0].out_dirs.clear();
    let error = assemble_fixture(&fixture).unwrap_err().to_string();
    assert!(error.contains("emitted no FFmpeg build"), "{error}");
}

#[test]
fn a_binary_carrying_another_libavformat_fails() {
    let fixture = fixture(b"..Lavf61.7.100..");
    let error = assemble_fixture(&fixture).unwrap_err().to_string();
    assert!(error.contains("its FFmpeg build defines"), "{error}");
}

#[test]
fn a_build_no_binary_carries_fails() {
    let fixture = fixture(b"stripped");
    let error = assemble_fixture(&fixture).unwrap_err().to_string();
    assert!(error.contains("carried by no shipped binary"), "{error}");
}

#[test]
fn one_invocation_with_two_ffmpeg_builds_fails() {
    let mut fixture = fixture(b"..Lavf62.3.100..");
    fixture.invocations[0]
        .out_dirs
        .push(PathBuf::from("/home/builder/work/target/other"));
    let error = assemble_fixture(&fixture).unwrap_err().to_string();
    assert!(error.contains("2 FFmpeg builds"), "{error}");
}

#[test]
fn a_staged_binary_carrying_ffmpeg_must_be_named() {
    let outputs = BTreeSet::from(["solstone-core".to_owned()]);
    let named: &[(&str, &[u8])] = &[
        ("bin/solstone-core", b"Lavf62.3.100"),
        ("bin/solstone-core-journal", b"plain"),
        ("share/doc/readme", b"Lavf62.3.100"),
    ];
    require_named_outputs(named.iter().copied(), &outputs).unwrap();
    let unnamed: &[(&str, &[u8])] = &[("bin/solstone-core-describe", b"Lavf62.3.100")];
    let error = require_named_outputs(unnamed.iter().copied(), &outputs)
        .unwrap_err()
        .to_string();
    assert!(error.contains("bin/solstone-core-describe"), "{error}");
}

/// The Apple lane names its linker and SDK from the host toolchain, and nothing
/// it reports carries a host path once rewritten.
#[cfg(target_os = "macos")]
#[test]
fn the_apple_lane_names_its_linker_and_sdk() {
    let lane = lane_toolchain("aarch64-apple-darwin", &BTreeMap::new(), None).unwrap();
    for key in ["ld", "linker", "rustc_llvm", "rustc_release", "sdk"] {
        assert!(
            lane.linked_with
                .get(key)
                .is_some_and(|value| !value.is_empty()),
            "{key}: {:?}",
            lane.linked_with
        );
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap();
    let remap = Remap::new(&[(home.as_path(), "~")]);
    let mut value = json!({ "linked_with": lane.linked_with });
    remap_strings(&mut value, &remap, "").unwrap();
}
