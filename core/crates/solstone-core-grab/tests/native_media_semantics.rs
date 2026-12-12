// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use solstone_core_grab::test_hooks::{RgbFrame, decode_frames};
use tempfile::tempdir;

const DISTINCT_MKV_SHA256: &str =
    "41b87a9f8c2e52304e39cecca832be635eb28fd56a7ad3d4403c743402127781";
const NULL_PTS_H264_SHA256: &str =
    "94d9948f2789b8b5543c27fd5c2a836a2b3df30541143e7f5d537ed39d923792";
#[cfg(not(target_os = "macos"))]
const DISTINCT_ID3_RGB24_SHA256: &str =
    "8174dfacc8f1c7fddffb2f6fb93070e2a6c41064e52477370ea79695067ec2f4";
#[cfg(target_os = "macos")]
const DISTINCT_ID3_RGB24_SHA256: &str =
    "6c99e979f03f68c0bb955dea95ec8673dab411e8b4b71cbc48f380788ec314aa";
#[cfg(not(target_os = "macos"))]
const DISTINCT_ID1_RGB24_SHA256: &str =
    "0b33dbcdd6754a86355a3230801ca90de867fd57e700029038e33e9cfd9aa341";
#[cfg(target_os = "macos")]
const DISTINCT_ID1_RGB24_SHA256: &str =
    "6dee95a56b50b909f9a73481529a2dd123f5959c28e689185e643947d55f50ea";

fn corpus_path(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/grab_corpus")
        .join(file)
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex_encode(&Sha256::digest(bytes))
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn rgb24_sha256(frame: &RgbFrame) -> String {
    sha256_hex(&frame.pixels)
}

#[test]
fn fixture_bytes_match_the_authored_input_hashes() {
    let distinct = fs::read(corpus_path("distinct.mkv")).expect("read distinct.mkv");
    let null_pts = fs::read(corpus_path("null-pts.h264")).expect("read null-pts.h264");
    assert_eq!(sha256_hex(&distinct), DISTINCT_MKV_SHA256);
    assert_eq!(sha256_hex(&null_pts), NULL_PTS_H264_SHA256);
}

#[test]
fn requested_ids_use_pts_based_linear_identity_and_preserve_order() {
    let distinct = fs::read(corpus_path("distinct.mkv")).expect("read distinct.mkv");
    assert_eq!(sha256_hex(&distinct), DISTINCT_MKV_SHA256);

    let frames = decode_frames(&corpus_path("distinct.mkv"), &[3, 1, 7]).unwrap();
    assert_eq!(frames.len(), 3);
    assert_eq!(
        rgb24_sha256(frames[0].as_ref().expect("id 3 present")),
        DISTINCT_ID3_RGB24_SHA256
    );
    assert_eq!(
        rgb24_sha256(frames[1].as_ref().expect("id 1 present")),
        DISTINCT_ID1_RGB24_SHA256
    );
    assert!(frames[2].is_none(), "id 7 is past the three-frame video");
}

#[test]
fn elementary_streams_and_broken_media_have_the_expected_failure_surface() {
    let null_pts = fs::read(corpus_path("null-pts.h264")).expect("read null-pts.h264");
    assert_eq!(sha256_hex(&null_pts), NULL_PTS_H264_SHA256);
    assert!(
        decode_frames(&corpus_path("null-pts.h264"), &[1, 2]).is_err(),
        "a raw elementary stream is not a container grab reads"
    );

    let temp = tempdir().unwrap();
    let invalid = temp.path().join("invalid.bin");
    fs::write(&invalid, b"not media").unwrap();
    assert!(decode_frames(&invalid, &[1]).is_err());

    let distinct = fs::read(corpus_path("distinct.mkv")).expect("read distinct.mkv");
    let truncated = temp.path().join("truncated.mkv");
    fs::write(&truncated, &distinct[..distinct.len() / 2]).unwrap();
    let result = decode_frames(&truncated, &[3]);
    assert!(
        result
            .as_ref()
            .map(|frames| frames.first().is_none_or(Option::is_none))
            .unwrap_or(true),
        "truncated media must error or return a missing slot, never a partial image"
    );
}

#[test]
fn a_timestamp_returns_the_frame_on_screen_until_the_next_pts() {
    for (offset, expected) in [
        (0, Some((0, DISTINCT_ID1_RGB24_SHA256))),
        (999, Some((0, DISTINCT_ID1_RGB24_SHA256))),
        (2499, Some((2000, DISTINCT_ID3_RGB24_SHA256))),
        (3000, None),
    ] {
        let frame = solstone_core_grab::frame_at(
            fs::File::open(corpus_path("distinct.mkv")).unwrap(),
            offset,
        )
        .unwrap();
        assert_eq!(
            frame.map(|(at, pixels)| (at, sha256_hex(pixels.as_raw()))),
            expected.map(|(at, hash)| (at, hash.to_owned()))
        );
    }
}

#[test]
fn bounded_frame_reads_can_stop_during_input() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let open = || fs::File::open(corpus_path("distinct.mkv")).unwrap();
    let (at, image) = solstone_core_grab::frame_at_bounded(open(), 2499, Arc::new(|| false))
        .unwrap()
        .unwrap();
    assert_eq!(at, 2000);
    assert_eq!(sha256_hex(image.as_raw()), DISTINCT_ID3_RGB24_SHA256);
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    use std::io::Seek;
    let mut source = open();
    let interrupted = solstone_core_grab::frame_at_bounded(
        source.try_clone().unwrap(),
        2499,
        Arc::new(move || count.fetch_add(1, Ordering::Relaxed) > 0),
    );
    assert!(calls.load(Ordering::Relaxed) > 1);
    assert_eq!(
        source.stream_position().unwrap(),
        0,
        "probe read through cancellation"
    );
    assert!(!matches!(interrupted, Ok(Some(_))));
}
