// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The media corpus manifest ties every component the controlled FFmpeg build
//! enables to the committed media that proves it. An allowlist change, or a
//! fixture change, fails here until the manifest moves with it.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{
    AUDIO_REMUX_COMPONENT_ARGS, AUDIO_REMUX_COMPONENT_INVENTORY, VIDEO_DECODE_COMPONENT_ARGS,
    VIDEO_DECODE_COMPONENT_INVENTORY, sha256_hex,
};

const MANIFEST: &str = "core/fixtures/media_corpus_manifest.json";
const SCHEMA: &str = "solstone.media-corpus-manifest.v1";
/// Every media file in these directories must be listed in the manifest.
const CORPUS_DIRS: &[&str] = &[
    "core/fixtures/allowlist_codec_corpus",
    "core/fixtures/audio_decode_corpus",
    "core/fixtures/describe_corpus",
    "core/fixtures/import_video_audio",
    "core/fixtures/long_audio_remux_corpus",
];
const MEDIA_EXTENSIONS: &[&str] = &[
    "3gp", "aac", "amr", "flac", "m4a", "mov", "mp3", "mp4", "ogg", "opus", "wav", "webm",
];
const LIBRARIES: &[&str] = &["library=swresample", "library=swscale"];

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn manifest() -> Value {
    let text = fs::read_to_string(repository_root().join(MANIFEST)).expect("read manifest");
    serde_json::from_str(&text).expect("manifest is JSON")
}

/// The allowlist revision: both requested argument sets and both effective
/// inventories, so a change in what configure selects moves the digest too.
fn allowlist_sha256() -> String {
    let mut text = String::new();
    for (name, lines) in [
        ("audio-remux-args", AUDIO_REMUX_COMPONENT_ARGS),
        ("audio-remux-inventory", AUDIO_REMUX_COMPONENT_INVENTORY),
        ("video-decode-args", VIDEO_DECODE_COMPONENT_ARGS),
        ("video-decode-inventory", VIDEO_DECODE_COMPONENT_INVENTORY),
    ] {
        text.push_str(name);
        text.push('\n');
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
    }
    sha256_hex(text.as_bytes())
}

fn universe() -> BTreeSet<String> {
    AUDIO_REMUX_COMPONENT_INVENTORY
        .iter()
        .chain(VIDEO_DECODE_COMPONENT_INVENTORY)
        .chain(LIBRARIES)
        .map(|component| (*component).to_owned())
        .collect()
}

fn strings(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} is an array"))
        .iter()
        .map(|item| item.as_str().expect("string").to_owned())
        .collect()
}

fn components(manifest: &Value, key: &str) -> Vec<String> {
    manifest[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} is an array"))
        .iter()
        .map(|row| {
            assert!(
                row["reason"]
                    .as_str()
                    .is_some_and(|reason| !reason.is_empty()),
                "{key} entry without a reason: {row}"
            );
            row["component"].as_str().expect("component").to_owned()
        })
        .collect()
}

#[test]
fn manifest_pins_the_current_allowlist_revision() {
    let manifest = manifest();
    assert_eq!(manifest["schema"], SCHEMA);
    assert_eq!(
        manifest["allowlist_sha256"].as_str(),
        Some(allowlist_sha256().as_str()),
        "the FFmpeg allowlist changed: update the media corpus manifest's claims and allowlist_sha256 together"
    );
}

#[test]
fn every_fixture_is_present_at_its_pinned_digest() {
    let root = repository_root();
    let manifest = manifest();
    let fixtures = manifest["fixtures"].as_array().expect("fixtures");
    assert!(!fixtures.is_empty());
    for fixture in fixtures {
        let path = fixture["path"].as_str().expect("path");
        let bytes = fs::read(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"));
        assert_eq!(
            fixture["bytes"].as_u64(),
            Some(bytes.len() as u64),
            "{path} size"
        );
        assert_eq!(
            fixture["sha256"].as_str(),
            Some(sha256_hex(&bytes).as_str()),
            "{path} digest"
        );
    }
}

#[test]
fn no_corpus_media_file_is_unlisted() {
    let root = repository_root();
    let listed: BTreeSet<String> = manifest()["fixtures"]
        .as_array()
        .expect("fixtures")
        .iter()
        .map(|fixture| fixture["path"].as_str().expect("path").to_owned())
        .collect();
    let mut seen = 0;
    for directory in CORPUS_DIRS {
        for entry in fs::read_dir(root.join(directory)).expect("read corpus directory") {
            let path = entry.expect("directory entry").path();
            let is_media = path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    MEDIA_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
                });
            if !is_media {
                continue;
            }
            seen += 1;
            let relative = format!(
                "{directory}/{}",
                path.file_name().expect("file name").to_string_lossy()
            );
            assert!(
                listed.contains(&relative),
                "{relative} is not in the manifest"
            );
        }
    }
    assert!(seen > 0, "no corpus media found under {CORPUS_DIRS:?}");
}

#[test]
fn every_enabled_component_is_proven_indirect_or_named_unproven() {
    let manifest = manifest();
    let universe = universe();
    let mut proven = BTreeSet::new();
    for fixture in manifest["fixtures"].as_array().expect("fixtures") {
        let path = fixture["path"].as_str().expect("path");
        let role = fixture["role"].as_str().expect("role");
        let proves = strings(fixture, "proves");
        assert!(
            (role == "negative") == proves.is_empty(),
            "{path}: a proof fixture proves something and a negative one proves nothing"
        );
        for component in proves {
            assert!(
                universe.contains(&component),
                "{path} claims {component}, which the allowlist does not enable"
            );
            proven.insert(component);
        }
    }
    let mut accounted = proven.clone();
    for key in ["indirect", "unproven"] {
        for component in components(&manifest, key) {
            assert!(
                universe.contains(&component),
                "{key} names {component}, which the allowlist does not enable"
            );
            assert!(
                !proven.contains(&component),
                "{component} is both proven and {key}"
            );
            assert!(
                accounted.insert(component.clone()),
                "{component} listed twice"
            );
        }
    }
    let missing: Vec<_> = universe.difference(&accounted).collect();
    assert!(
        missing.is_empty(),
        "enabled but neither proven, indirect nor named unproven: {missing:?}"
    );
}
