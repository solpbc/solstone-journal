// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Checks the media corpus manifest's demuxer and decoder claims against what
//! the controlled FFmpeg build actually opens, and decodes every codec fixture
//! through the product's audio path.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ffmpeg_next as ffmpeg;
use serde_json::Value;
use solstone_core_observe_audio::{INPUT_FORMATS, SAMPLE_RATE, decode_f32_mono};

const CODEC_CORPUS_DIR: &str = "core/fixtures/allowlist_codec_corpus/";
/// Every codec fixture was generated as this many seconds of 440 Hz sine.
const FIXTURE_SECONDS: usize = 1;
/// A decoded clip may differ from the generated length by encoder priming and
/// resampler edges; 40 ms covers AC-3 and AMR framing at 16 kHz.
const SAMPLE_SLOP: usize = 640;
const MIN_PEAK_ABS: f32 = 0.05;

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn manifest() -> Value {
    let text =
        std::fs::read_to_string(repository_root().join("core/fixtures/media_corpus_manifest.json"))
            .expect("read media corpus manifest");
    serde_json::from_str(&text).expect("manifest is JSON")
}

fn probed_fixtures(manifest: &Value) -> Vec<(String, BTreeSet<String>)> {
    manifest["fixtures"]
        .as_array()
        .expect("fixtures")
        .iter()
        .filter(|fixture| fixture["probe"].as_bool() == Some(true))
        .map(|fixture| {
            let path = fixture["path"].as_str().expect("path").to_owned();
            let claims = fixture["proves"]
                .as_array()
                .expect("proves")
                .iter()
                .map(|claim| claim.as_str().expect("claim").to_owned())
                .filter(|claim| claim.ends_with("_DEMUXER") || claim.ends_with("_DECODER"))
                .collect();
            (path, claims)
        })
        .collect()
}

/// What the product opens: the demuxer chosen under the product whitelist and,
/// per stream, the decoder FFmpeg resolves for that stream's codec id.
fn opened_components(path: &Path) -> BTreeSet<String> {
    let mut options = ffmpeg::Dictionary::new();
    options.set("protocol_whitelist", "file");
    options.set("format_whitelist", INPUT_FORMATS);
    let input = ffmpeg::format::input_with_dictionary(path, options)
        .unwrap_or_else(|error| panic!("open {}: {error}", path.display()));
    let format = input.format();
    let demuxer = format.name().split(',').next().unwrap_or_default();
    let mut opened = BTreeSet::from([format!("CONFIG_{}_DEMUXER", demuxer.to_ascii_uppercase())]);
    for stream in input.streams() {
        let parameters = stream.parameters();
        if !matches!(
            parameters.medium(),
            ffmpeg::media::Type::Audio | ffmpeg::media::Type::Video
        ) {
            continue;
        }
        let id = parameters.id();
        let decoder = ffmpeg::decoder::find(id)
            .unwrap_or_else(|| panic!("{}: no decoder for {id:?}", path.display()));
        opened.insert(format!(
            "CONFIG_{}_DECODER",
            decoder.name().to_ascii_uppercase()
        ));
    }
    opened
}

#[test]
fn manifest_demuxer_and_decoder_claims_match_what_ffmpeg_opens() {
    ffmpeg::init().expect("initialize FFmpeg");
    let manifest = manifest();
    let fixtures = probed_fixtures(&manifest);
    assert!(!fixtures.is_empty(), "the manifest names no probed fixture");
    let mut claimed_anywhere = BTreeSet::new();
    let mut opened_anywhere = BTreeSet::new();
    for (path, claims) in &fixtures {
        let opened = opened_components(&repository_root().join(path));
        assert_eq!(
            &opened, claims,
            "{path}: opened components differ from the manifest"
        );
        claimed_anywhere.extend(claims.iter().cloned());
        opened_anywhere.extend(opened);
    }
    assert_eq!(claimed_anywhere, opened_anywhere);
}

#[test]
fn every_codec_fixture_decodes_through_the_product_audio_path() {
    ffmpeg::init().expect("initialize FFmpeg");
    let manifest = manifest();
    let codec_fixtures: Vec<_> = probed_fixtures(&manifest)
        .into_iter()
        .filter(|(path, _)| path.starts_with(CODEC_CORPUS_DIR))
        .collect();
    let listed = manifest["fixtures"]
        .as_array()
        .expect("fixtures")
        .iter()
        .filter(|fixture| {
            fixture["path"]
                .as_str()
                .is_some_and(|path| path.starts_with(CODEC_CORPUS_DIR))
        })
        .count();
    assert!(listed > 0, "no fixtures under {CODEC_CORPUS_DIR}");
    assert_eq!(
        codec_fixtures.len(),
        listed,
        "every codec fixture is probed"
    );
    for (path, _) in codec_fixtures {
        let source = repository_root().join(&path);
        let samples = decode_f32_mono(&source).unwrap_or_else(|error| panic!("{path}: {error}"));
        // Every codec fixture is one second of sine (see its receipt). Raw AMR has no
        // container duration, so the generated length is the oracle, not a probe.
        let expected = FIXTURE_SECONDS * SAMPLE_RATE as usize;
        assert!(
            samples.len().abs_diff(expected) <= SAMPLE_SLOP,
            "{path}: decoded {} samples, expected about {expected}",
            samples.len()
        );
        let peak = samples
            .iter()
            .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        assert!(peak >= MIN_PEAK_ABS, "{path}: decoded audio is silent");
    }
}
