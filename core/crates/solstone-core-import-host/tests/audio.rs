// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use jiff::civil::DateTime;
use serde_json::Map;
use serde_json::{Value, json};
use solstone_core_callosum::{CallosumEnvelope, CallosumSocketServer};
use solstone_core_import::events::observing_fields;
use solstone_core_import::{ImportError, ObservingSegment};
use solstone_core_import_host::audio::{
    AudioImportOutcome, AudioImportRequest, AudioImportSeams, AudioProbeError,
    AudioProcessingState, AudioSliceError, AudioSourceProbe, AudioWaitRecord,
    import_audio_with_seams, native_processing_wait, preview, read_audio_import_record,
};
use tempfile::TempDir;
use tokio::time::timeout;

const ORACLE: &str = include_str!("../../../fixtures/import_audio_oracles.json");

/// A probe result for the shared `source.m4a` request: AAC, the codec an `.m4a` carries.
pub(crate) fn probed(duration_seconds: f64) -> AudioSourceProbe {
    AudioSourceProbe {
        duration_seconds,
        audio_codec: Some(ffmpeg_next::codec::Id::AAC),
    }
}

/// A running journal's root exists before its Callosum server binds.
async fn bind_journal_callosum(journal_root: &Path) -> CallosumSocketServer {
    fs::create_dir_all(journal_root).unwrap();
    CallosumSocketServer::bind(journal_root.join("health/callosum.sock"))
        .await
        .unwrap()
}

fn request(temp: &TempDir, import_id: &str) -> AudioImportRequest {
    AudioImportRequest {
        source_instant: None,
        source_media: temp.path().join("source.m4a"),
        journal_root: temp.path().join("journal"),
        day: "20260811".to_owned(),
        base_timestamp: DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T12:00:00").unwrap(),
        import_id: import_id.to_owned(),
        stream: "import.audio".to_owned(),
        facet: None,
        setting: None,
        wait_for_processing: false,
        stall_timeout: Duration::from_secs(600),
        stall_audio_factor: 0.0,
        poll_interval: Duration::from_secs(1),
    }
}

async fn fake_import(
    request: AudioImportRequest,
    duration: f64,
    failed_chunk: Option<u64>,
    emitted: Rc<RefCell<Vec<ObservingSegment>>>,
) -> Result<AudioImportOutcome, ImportError> {
    fake_import_with_calls(
        request,
        duration,
        failed_chunk,
        emitted,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
}

async fn fake_import_with_calls(
    request: AudioImportRequest,
    duration: f64,
    failed_chunk: Option<u64>,
    emitted: Rc<RefCell<Vec<ObservingSegment>>>,
    calls: Rc<RefCell<Vec<(f64, f64)>>>,
) -> Result<AudioImportOutcome, ImportError> {
    import_audio_with_seams(
        request,
        AudioImportSeams {
            probe: move |_: &Path| Ok(probed(duration)),
            slice: move |_: &Path, output: &Path, start: f64, chunk_duration: f64| {
                calls.borrow_mut().push((start, chunk_duration));
                if failed_chunk == Some((start / 300.0) as u64) {
                    return Err(AudioSliceError::Remux {
                        error: ffmpeg_next::Error::InvalidData,
                    });
                }
                fs::write(output, b"audio").map_err(|error| AudioSliceError::InputUnreadable {
                    detail: error.to_string(),
                })
            },
            emit_observing: move |segment: &ObservingSegment| {
                emitted.borrow_mut().push(segment.clone());
            },
            wait: native_processing_wait,
        },
    )
    .await
}

fn created(outcome: &AudioImportOutcome) -> &solstone_core_import_host::audio::AudioImportComplete {
    outcome.created()
}

fn stream_generation(request: &AudioImportRequest) -> u64 {
    let marker = request
        .journal_root
        .join("chronicle")
        .join(&request.day)
        .join("health/stream.updated");
    let value: Value = serde_json::from_slice(&fs::read(marker).unwrap()).unwrap();
    value["generation"].as_u64().unwrap()
}

fn write_analyzed_processing_record(sidecar: &Path) {
    fs::write(
        sidecar,
        "{\"_solstone_processing\":{\"schema\":\"solstone.processing.v1\",\"state\":\"analyzed\",\"handler\":\"transcribe\",\"input_size\":5}}\n",
    )
    .unwrap();
}

async fn wait_for_segment_state(
    request: &AudioImportRequest,
    key: &str,
    expected: AudioProcessingState,
) {
    timeout(Duration::from_secs(1), async {
        loop {
            let reached = read_audio_import_record(&request.journal_root, &request.import_id)
                .ok()
                .flatten()
                .is_some_and(|record| {
                    record
                        .created_segments
                        .iter()
                        .any(|segment| segment.key == key && segment.processing == expected)
                });
            if reached {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("observed event did not update the durable audio record");
}

#[tokio::test]
async fn ac1_integral_segment_arithmetic_matches_the_vendored_oracle() {
    let oracle: Value = serde_json::from_str(ORACLE).unwrap();
    let cases = [
        ("exactly_one_chunk", 120.0),
        ("exact_multiple", 600.0),
        ("ceiling_division", 601.0),
        ("zero_duration_floors_to_one", 0.0),
    ];

    for (name, duration) in cases {
        let temp = TempDir::new().unwrap();
        let emitted = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::new(RefCell::new(Vec::new()));
        let outcome = fake_import_with_calls(
            request(&temp, name),
            duration,
            None,
            emitted.clone(),
            calls.clone(),
        )
        .await
        .unwrap();
        let expected = oracle["cases"][name]["segments_returned"].as_u64().unwrap() as usize;
        assert_eq!(created(&outcome).segments.len(), expected, "{name}");
        let expected_calls = oracle["cases"][name]["slice_calls"]
            .as_array()
            .unwrap()
            .iter()
            .map(|call| {
                (
                    call["start_seconds"].as_f64().unwrap(),
                    call["chunk_duration"].as_f64().unwrap(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(*calls.borrow(), expected_calls, "{name}");
        assert_eq!(
            emitted.borrow().len(),
            oracle["cases"][name]["slice_attempts"].as_u64().unwrap() as usize,
            "{name}"
        );
    }
}

#[tokio::test]
async fn ac2_fractional_segment_arithmetic_uses_the_oracle_authority() {
    let oracle: Value = serde_json::from_str(ORACLE).unwrap();
    for case in oracle["fractional_durations"]["cases"].as_array().unwrap() {
        let duration = case["duration"].as_f64().unwrap();
        let temp = TempDir::new().unwrap();
        let emitted = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::new(RefCell::new(Vec::new()));
        let _outcome = fake_import_with_calls(
            request(&temp, &format!("fractional-{duration}")),
            duration,
            None,
            emitted,
            calls.clone(),
        )
        .await
        .unwrap();
        let record = read_audio_import_record(
            &request(&temp, &format!("fractional-{duration}")).journal_root,
            &format!("fractional-{duration}"),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            record.created_segments.len(),
            case["segments"].as_u64().unwrap() as usize
        );
        let actual = record.created_segments.last().unwrap().duration_seconds;
        let expected = case["last_chunk_seconds"].as_f64().unwrap();
        assert!((actual - expected).abs() < 0.000_001, "duration {duration}");
        let expected_calls = (0..record.created_segments.len())
            .map(|index| {
                (
                    index as f64 * 300.0,
                    if index + 1 == record.created_segments.len() {
                        expected
                    } else {
                        300.0
                    },
                )
            })
            .collect::<Vec<_>>();
        let actual_calls = calls.borrow();
        assert_eq!(
            actual_calls.len(),
            expected_calls.len(),
            "duration {duration}"
        );
        for ((actual_start, actual_duration), (expected_start, expected_duration)) in
            actual_calls.iter().zip(expected_calls)
        {
            assert!((actual_start - expected_start).abs() < 0.000_001);
            assert!((actual_duration - expected_duration).abs() < 0.000_001);
        }
    }
}

#[tokio::test]
async fn ac3_duration_probe_failure_does_not_allocate_or_slice() {
    let temp = TempDir::new().unwrap();
    let slice_called = Cell::new(false);
    let result = import_audio_with_seams(
        request(&temp, "duration-failure"),
        AudioImportSeams {
            probe: |_: &Path| {
                Err(AudioProbeError::Unavailable {
                    detail: "unavailable".to_owned(),
                })
            },
            slice: |_: &Path, _: &Path, _: f64, _: f64| {
                slice_called.set(true);
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await;
    assert!(matches!(
        result,
        Err(ImportError::AudioDurationUnavailable { .. })
    ));
    assert!(!slice_called.get());

    let non_finite = import_audio_with_seams(
        request(&temp, "non-finite"),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(f64::NAN)),
            slice: |_: &Path, _: &Path, _: f64, _: f64| Ok(()),
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await;
    assert!(matches!(
        non_finite,
        Err(ImportError::AudioDurationUnavailable { .. })
    ));
}

#[tokio::test]
async fn ac4_middle_slice_failure_is_partial_and_total_loss_aborts() {
    let temp = TempDir::new().unwrap();
    let emitted = Rc::new(RefCell::new(Vec::new()));
    let outcome = fake_import(request(&temp, "middle-failure"), 900.0, Some(1), emitted)
        .await
        .unwrap();
    let AudioImportOutcome::Partial(partial) = outcome else {
        panic!("middle failure must be structurally partial");
    };
    assert_eq!(partial.created.segments.len(), 2);
    assert_eq!(partial.dropped_chunks.len(), 1);
    assert_eq!(partial.dropped_chunks[0].index, 1);
    assert_eq!(partial.dropped_chunks[0].start_offset_seconds, 300.0);
    assert_eq!(partial.dropped_chunks[0].duration_seconds, 300.0);
    assert!(!AudioImportOutcome::Partial(partial.clone()).writes_dedupe_manifest());

    let complete_temp = TempDir::new().unwrap();
    let complete = fake_import(
        request(&complete_temp, "complete"),
        900.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    assert!(matches!(complete, AudioImportOutcome::Complete(_)));
    assert!(complete.dropped_chunks().is_empty());
    assert!(complete.writes_dedupe_manifest());

    let failed_temp = TempDir::new().unwrap();
    let all_failed_request = request(&failed_temp, "all-failed");
    let all_failed = import_audio_with_seams(
        all_failed_request.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(900.0)),
            slice: |_: &Path, _: &Path, _: f64, _: f64| {
                Err(AudioSliceError::Remux {
                    error: ffmpeg_next::Error::InvalidData,
                })
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await;
    assert!(matches!(
        all_failed,
        Err(ImportError::NoAudioSegmentsCreated { .. })
    ));
    let total_loss_record = read_audio_import_record(
        &all_failed_request.journal_root,
        &all_failed_request.import_id,
    )
    .unwrap()
    .unwrap();
    assert_eq!(total_loss_record.created_segments.len(), 0);
    assert_eq!(total_loss_record.dropped_chunks.len(), 3);
    let total_loss_abort = total_loss_record.abort.as_ref().unwrap();
    assert_eq!(total_loss_abort.chunk_index, None);
    assert_eq!(total_loss_abort.start_offset_seconds, None);
    assert_eq!(total_loss_abort.duration_seconds, None);
    assert!(
        total_loss_abort
            .reason
            .contains("no audio segments created")
    );

    let destination_temp = TempDir::new().unwrap();
    let destination_request = request(&destination_temp, "destination-error");
    let destination_error = import_audio_with_seams(
        destination_request.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(601.0)),
            slice: |_: &Path, output: &Path, start: f64, _: f64| {
                if start == 0.0 {
                    fs::write(output, b"audio").unwrap();
                    Ok(())
                } else {
                    Err(AudioSliceError::Remux {
                        error: ffmpeg_next::Error::Other {
                            errno: ffmpeg_next::error::EACCES,
                        },
                    })
                }
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await;
    assert!(matches!(
        destination_error,
        Err(ImportError::AudioSliceRejected {
            chunk_index: 1,
            start_offset_seconds: 300.0,
            duration_seconds: 300.0,
            ..
        })
    ));
    let destination_record = read_audio_import_record(
        &destination_request.journal_root,
        &destination_request.import_id,
    )
    .unwrap()
    .unwrap();
    assert!(
        destination_record.created_segments.is_empty(),
        "mid-loop non-tolerated slice abort rolls back prior chunk 0"
    );
    assert!(destination_record.dropped_chunks.is_empty());
    let dest_parent = destination_request
        .journal_root
        .join("chronicle")
        .join(&destination_request.day)
        .join(&destination_request.stream);
    assert!(!dest_parent.join("120000_300").exists());
    let destination_abort = destination_record.abort.as_ref().unwrap();
    assert_eq!(destination_abort.chunk_index, Some(1));
    assert_eq!(destination_abort.start_offset_seconds, Some(300.0));
    assert_eq!(destination_abort.duration_seconds, Some(300.0));
    assert!(destination_abort.reason.contains("audio slice rejected"));
    assert!(
        destination_abort.reason.contains(
            &ffmpeg_next::Error::Other {
                errno: ffmpeg_next::error::EACCES,
            }
            .to_string()
        )
    );
    // Retrying the same file allocates the exact canonical timestamp keys without +1s duplicates.
    let retry_outcome = fake_import(
        request(&destination_temp, "destination-error-retry"),
        601.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    let retry_keys: Vec<&str> = created(&retry_outcome)
        .segments
        .iter()
        .map(|s| s.segment.as_str())
        .collect();
    assert_eq!(retry_keys, vec!["120000_300", "120500_300", "121000_1"]);
}

#[tokio::test]
async fn completed_audio_import_dirties_its_exact_day_before_success() {
    let temp = TempDir::new().unwrap();
    let request = request(&temp, "marker-complete");
    let outcome = fake_import(
        request.clone(),
        120.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();

    assert!(matches!(outcome, AudioImportOutcome::Complete(_)));
    assert_eq!(stream_generation(&request), 1);
    assert!(
        !request
            .journal_root
            .join("chronicle/20260812/health/stream.updated")
            .exists()
    );
}

#[tokio::test]
async fn partial_audio_import_with_created_content_still_dirties_its_day() {
    let temp = TempDir::new().unwrap();
    let request = request(&temp, "marker-partial");
    let outcome = fake_import(
        request.clone(),
        900.0,
        Some(1),
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();

    assert!(matches!(outcome, AudioImportOutcome::Partial(_)));
    assert_eq!(outcome.created().segments.len(), 2);
    assert_eq!(stream_generation(&request), 1);
}

#[tokio::test]
async fn audio_marker_failure_is_terminal_and_retains_content_and_diagnostic_record() {
    let temp = TempDir::new().unwrap();
    let request = request(&temp, "marker-failure");
    let marker = request
        .journal_root
        .join("chronicle")
        .join(&request.day)
        .join("health/stream.updated");
    fs::create_dir_all(&marker).unwrap();
    let emitted = Rc::new(RefCell::new(Vec::new()));

    let result = fake_import(request.clone(), 120.0, None, emitted.clone()).await;

    assert!(matches!(
        result,
        Err(ImportError::StreamMarkerWrite { path, .. }) if path == marker
    ));
    assert!(emitted.borrow().is_empty());
    let record = read_audio_import_record(&request.journal_root, &request.import_id)
        .unwrap()
        .unwrap();
    assert_eq!(record.created_segments.len(), 1);
    assert!(record.created_segments[0].file_path.is_file());
    assert!(
        record
            .abort
            .as_ref()
            .unwrap()
            .reason
            .contains("could not advance stream marker")
    );
    assert_eq!(record.wait, AudioWaitRecord::NotRequested);
}

#[tokio::test]
async fn ac5_dropped_chunks_are_read_back_from_the_durable_record() {
    let temp = TempDir::new().unwrap();
    let import_id = "durable-drop";
    let outcome = fake_import(
        request(&temp, import_id),
        900.0,
        Some(1),
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    let record = read_audio_import_record(&request(&temp, import_id).journal_root, import_id)
        .unwrap()
        .unwrap();
    assert_eq!(record.dropped_chunks, outcome.dropped_chunks());
    assert_eq!(
        record.dropped_chunks[0].reason,
        ffmpeg_next::Error::InvalidData.to_string()
    );
}

#[tokio::test]
async fn allocation_steps_past_a_segment_mid_removal() {
    let temp = TempDir::new().unwrap();
    let initial = request(&temp, "mid-removal");
    let parent = initial
        .journal_root
        .join("chronicle")
        .join(&initial.day)
        .join(&initial.stream);
    // An owner removal in progress: the segment has been moved aside under its
    // staged name, and nothing sits at its own name.
    fs::create_dir_all(parent.join(".removing_120000_300")).unwrap();
    fs::write(parent.join(".removing_120000_300/marker"), b"removing").unwrap();
    let outcome = fake_import(
        initial.clone(),
        300.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    assert_eq!(created(&outcome).segments[0].segment, "120001_300");
    assert!(!parent.join("120000_300").exists());
    assert_eq!(
        fs::read(parent.join(".removing_120000_300/marker")).unwrap(),
        b"removing"
    );
}

#[tokio::test]
async fn audio_arriving_again_at_a_key_the_owner_removed_lands_at_that_key() {
    let temp = TempDir::new().unwrap();
    let initial = request(&temp, "removed-key");
    let parent = initial
        .journal_root
        .join("chronicle")
        .join(&initial.day)
        .join(&initial.stream);
    // The owner removed the segment at this key: only its tombstone stands.
    fs::create_dir_all(parent.join("120000_300")).unwrap();
    fs::write(parent.join("120000_300/tombstone.json"), b"{}").unwrap();
    let preview =
        solstone_core_import_host::audio::preview_with_probe(&initial, probed(300.0)).unwrap();
    assert_eq!(
        preview
            .recordings
            .iter()
            .map(|recording| recording.segment.as_str())
            .collect::<Vec<_>>(),
        ["120000_300"]
    );
    let outcome = fake_import(
        initial.clone(),
        300.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    assert_eq!(created(&outcome).segments[0].segment, "120000_300");
    assert!(!parent.join("120000_300/tombstone.json").exists());
    assert_eq!(
        fs::read(parent.join("120000_300/imported_audio.m4a")).unwrap(),
        b"audio"
    );
    assert!(!parent.join("120001_300").exists());

    // A chunk whose slice fails at a reclaimed key leaves the folder standing,
    // emptied: a stream chain may still name it.
    let failing = TempDir::new().unwrap();
    let failing_request = request(&failing, "removed-key-failed");
    let failing_parent = failing_request
        .journal_root
        .join("chronicle")
        .join(&failing_request.day)
        .join(&failing_request.stream);
    fs::create_dir_all(failing_parent.join("120000_300")).unwrap();
    fs::write(failing_parent.join("120000_300/tombstone.json"), b"{}").unwrap();
    fake_import(
        failing_request,
        600.0,
        Some(0),
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    assert!(failing_parent.join("120000_300").is_dir());
    assert_eq!(
        fs::read_dir(failing_parent.join("120000_300"))
            .unwrap()
            .count(),
        0
    );
}

#[tokio::test]
async fn ac6_allocation_is_exclusive_bounded_and_cleans_failed_leaves() {
    let temp = TempDir::new().unwrap();
    let initial = request(&temp, "collision");
    let parent = initial
        .journal_root
        .join("chronicle")
        .join(&initial.day)
        .join(&initial.stream);
    fs::create_dir_all(parent.join("120000_300")).unwrap();
    fs::write(parent.join("120000_300/marker"), b"original").unwrap();
    let outcome = fake_import(
        initial.clone(),
        300.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    assert_ne!(created(&outcome).segments[0].segment, "120000_300");
    assert_eq!(
        fs::read(parent.join("120000_300/marker")).unwrap(),
        b"original"
    );

    let cleanup_temp = TempDir::new().unwrap();
    let failed = fake_import(
        request(&cleanup_temp, "cleanup"),
        900.0,
        Some(1),
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    let cleanup_parent = request(&cleanup_temp, "cleanup")
        .journal_root
        .join("chronicle/20260811/import.audio");
    let mut remaining_segments = Vec::new();
    for entry in fs::read_dir(&cleanup_parent).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if ["120000_300.lock", "120500_300.lock", "121000_300.lock"].contains(&name.as_str()) {
            assert!(entry.file_type().unwrap().is_file());
        } else {
            assert!(entry.file_type().unwrap().is_dir());
            remaining_segments.push(name);
        }
    }
    remaining_segments.sort();
    assert_eq!(remaining_segments, ["120000_300", "121000_300"]);
    assert_eq!(remaining_segments.len(), created(&failed).segments.len());

    let exhaustion = TempDir::new().unwrap();
    let exhaustion_request = request(&exhaustion, "exhaustion");
    let exhaustion_parent = exhaustion_request
        .journal_root
        .join("chronicle")
        .join(&exhaustion_request.day)
        .join(&exhaustion_request.stream);
    for second in 0..60 {
        fs::create_dir_all(exhaustion_parent.join(format!("1200{second:02}_300"))).unwrap();
    }
    let exhausted = fake_import(
        exhaustion_request,
        300.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    assert!(matches!(
        exhausted,
        Err(ImportError::AudioSegmentCollision { attempts: 60, .. })
    ));

    let mid_loop = TempDir::new().unwrap();
    let mid_loop_request = request(&mid_loop, "mid-loop-collision");
    let mid_loop_parent = mid_loop_request
        .journal_root
        .join("chronicle")
        .join(&mid_loop_request.day)
        .join(&mid_loop_request.stream);
    for second in 0..60 {
        fs::create_dir_all(mid_loop_parent.join(format!("1205{second:02}_300"))).unwrap();
    }
    let mid_loop_error = fake_import(
        mid_loop_request.clone(),
        601.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    assert!(matches!(
        mid_loop_error,
        Err(ImportError::AudioSegmentCollision { .. })
    ));
    let mid_loop_record =
        read_audio_import_record(&mid_loop_request.journal_root, &mid_loop_request.import_id)
            .unwrap()
            .unwrap();
    assert!(
        mid_loop_record.created_segments.is_empty(),
        "mid-loop collision abort rolls back chunk 0"
    );
    let mid_loop_abort = mid_loop_record.abort.as_ref().unwrap();
    assert_eq!(mid_loop_abort.chunk_index, Some(1));
    assert_eq!(mid_loop_abort.start_offset_seconds, Some(300.0));
    assert_eq!(mid_loop_abort.duration_seconds, Some(300.0));
    assert!(mid_loop_abort.reason.contains("audio segment collision"));
    assert!(
        !mid_loop_parent.join("120000_300").exists(),
        "the already-created audio is rolled back so retries do not create +1s duplicates"
    );
    assert!(
        !mid_loop_request
            .journal_root
            .join("chronicle")
            .join(&mid_loop_request.day)
            .join("health/stream.updated")
            .exists(),
        "clean rollback does not spuriously advance stream.updated"
    );

    let midnight = TempDir::new().unwrap();
    let mut midnight_request = request(&midnight, "midnight");
    midnight_request.base_timestamp =
        DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T23:59:59").unwrap();
    let midnight_parent = midnight_request
        .journal_root
        .join("chronicle")
        .join(&midnight_request.day)
        .join(&midnight_request.stream);
    fs::create_dir_all(midnight_parent.join("235959_300")).unwrap();
    let overflow = fake_import(
        midnight_request,
        300.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    assert!(matches!(
        overflow,
        Err(ImportError::AudioSegmentDayOverflow { .. })
    ));
}

#[tokio::test]
async fn ac7_record_keeps_true_source_range_independent_of_the_key() {
    let temp = TempDir::new().unwrap();
    let request = request(&temp, "true-range");
    let parent = request
        .journal_root
        .join("chronicle")
        .join(&request.day)
        .join(&request.stream);
    fs::create_dir_all(parent.join("120000_300")).unwrap();
    let outcome = fake_import(
        request.clone(),
        601.482,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    let record = read_audio_import_record(&request.journal_root, &request.import_id)
        .unwrap()
        .unwrap();
    let first = record.created_segments.first().unwrap();
    assert_eq!(first.start_offset_seconds, 0.0);
    assert_eq!(first.start_timestamp, "2026-08-11T12:00:00");
    assert_ne!(&first.key[..6], "120000");
    let last = record.created_segments.last().unwrap();
    assert_eq!(last.start_offset_seconds, 600.0);
    assert_eq!(last.start_timestamp, "2026-08-11T12:10:00");
    assert!((last.duration_seconds - 1.482).abs() < 0.000_001);
    assert!(last.key.ends_with("_2"));
    assert_ne!(last.key.rsplit('_').next().unwrap(), "1");
    assert_eq!(created(&outcome).segments.last().unwrap().segment, last.key);
}

#[tokio::test]
async fn ac8_emit_seam_receives_one_complete_observing_event_per_segment() {
    let temp = TempDir::new().unwrap();
    let mut import_request = request(&temp, "with-meta");
    import_request.facet = Some("work".to_owned());
    import_request.setting = Some("desk".to_owned());
    let emitted = Rc::new(RefCell::new(Vec::new()));
    let outcome = fake_import(import_request.clone(), 600.0, None, emitted.clone())
        .await
        .unwrap();
    {
        let events = emitted.borrow();
        assert_eq!(events.len(), created(&outcome).segments.len());
        for (event, segment) in events.iter().zip(&created(&outcome).segments) {
            assert_eq!(event.segment, segment.segment);
            assert_eq!(event.day, segment.day);
            assert_eq!(event.stream, segment.stream);
            assert_eq!(event.files, vec!["imported_audio.m4a".to_owned()]);
            assert_eq!(event.meta.import_id, import_request.import_id);
            assert_eq!(event.meta.stream, import_request.stream);
            assert_eq!(event.meta.facet.as_deref(), Some("work"));
            assert_eq!(event.meta.setting.as_deref(), Some("desk"));
            let fields = observing_fields(event);
            assert_eq!(fields["batch"], true);
            assert_eq!(fields["files"], json!(["imported_audio.m4a"]));
            assert_eq!(fields["meta"]["facet"], "work");
            assert_eq!(fields["meta"]["setting"], "desk");
        }
    }

    let without_meta = TempDir::new().unwrap();
    let emitted_without_meta = Rc::new(RefCell::new(Vec::new()));
    fake_import(
        request(&without_meta, "without-meta"),
        120.0,
        None,
        emitted_without_meta.clone(),
    )
    .await
    .unwrap();
    assert!(emitted_without_meta.borrow()[0].meta.facet.is_none());
    assert!(emitted_without_meta.borrow()[0].meta.setting.is_none());
    let fields = observing_fields(&emitted_without_meta.borrow()[0]);
    assert_eq!(fields["files"], json!(["imported_audio.m4a"]));
    assert!(fields["meta"].get("facet").is_none());
    assert!(fields["meta"].get("setting").is_none());
}

#[tokio::test]
async fn ac9_wait_false_returns_after_emission_without_processing_wait() {
    let temp = TempDir::new().unwrap();
    let emitted = Rc::new(RefCell::new(Vec::new()));
    let outcome = fake_import(request(&temp, "no-wait"), 600.0, None, emitted.clone())
        .await
        .unwrap();
    assert_eq!(emitted.borrow().len(), 2);
    assert!(!created(&outcome).processing.requested);
    let record = read_audio_import_record(&request(&temp, "no-wait").journal_root, "no-wait")
        .unwrap()
        .unwrap();
    assert!(matches!(record.wait, AudioWaitRecord::NotRequested));
    assert!(
        record
            .created_segments
            .iter()
            .all(|segment| segment.processing == AudioProcessingState::NotRequested)
    );
}

#[tokio::test]
async fn ac10_wait_reconciles_disk_and_reports_failures_without_partial() {
    let success_temp = TempDir::new().unwrap();
    let mut success_request = request(&success_temp, "dropped-event");
    success_request.wait_for_processing = true;
    // This arm asserts the absence of a stall; allow a loaded machine to reconcile instead of
    // making host scheduling delay the thing under test.
    success_request.stall_timeout = Duration::from_secs(10);
    success_request.poll_interval = Duration::from_millis(1);
    let success = import_audio_with_seams(
        success_request.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(120.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").unwrap();
                fs::write(
                    output.with_extension("jsonl"),
                    format!(
                        "{{\"_solstone_processing\":{}}}\n",
                        json!({
                            "schema": "solstone.processing.v1",
                            "state": "analyzed",
                            "handler": "transcribe",
                            "input_size": 5,
                        })
                    ),
                )
                .unwrap();
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await
    .unwrap();
    assert!(matches!(success, AudioImportOutcome::Complete(_)));
    assert!(created(&success).processing.failed_segments.is_empty());
    assert!(created(&success).processing.stalled_segments.is_empty());
    let success_record =
        read_audio_import_record(&success_request.journal_root, &success_request.import_id)
            .unwrap()
            .unwrap();
    assert_eq!(
        success_record.created_segments[0].processing,
        AudioProcessingState::Succeeded
    );

    let during_temp = TempDir::new().unwrap();
    let mut during_request = request(&during_temp, "during-loop");
    during_request.wait_for_processing = true;
    // The event and import are joined here, so host contention can delay either side. This tests
    // reconciliation, not scheduling latency.
    during_request.stall_timeout = Duration::from_secs(10);
    during_request.poll_interval = Duration::from_millis(1);
    let during_wait_request = during_request.clone();
    let during_sidecar = during_request
        .journal_root
        .join("chronicle/20260811/import.audio/120500_300/imported_audio.jsonl");
    let during_server = bind_journal_callosum(&during_request.journal_root).await;
    let send_during_event = async {
        while during_server.client_count() == 0 {
            tokio::task::yield_now().await;
        }
        assert!(during_server.broadcast(CallosumEnvelope {
            tract: "observe".to_owned(),
            event: "observed".to_owned(),
            ts: None,
            extra: Map::from_iter([(String::from("segment"), json!("120000_300"))]),
        }));
        wait_for_segment_state(
            &during_wait_request,
            "120000_300",
            AudioProcessingState::Succeeded,
        )
        .await;
        write_analyzed_processing_record(&during_sidecar);
    };
    let during_import = import_audio_with_seams(
        during_request.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(600.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").unwrap();
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    );
    let (during, ()) = tokio::join!(during_import, send_during_event);
    during_server.stop().await;
    let during = during.unwrap();
    assert!(created(&during).processing.failed_segments.is_empty());
    assert!(created(&during).processing.stalled_segments.is_empty());
    let during_record =
        read_audio_import_record(&during_request.journal_root, &during_request.import_id)
            .unwrap()
            .unwrap();
    assert!(
        during_record
            .created_segments
            .iter()
            .all(|segment| segment.processing == AudioProcessingState::Succeeded)
    );

    let after_temp = TempDir::new().unwrap();
    let mut after_request = request(&after_temp, "after-loop");
    after_request.wait_for_processing = true;
    // This arm asserts the ABSENCE of stalls, so its budget only needs to be longer than a
    // loaded machine's reconcile. At 20ms it was a concurrency detector rather than a stall
    // detector: enough parallel work in this binary and a healthy segment reads as stalled.
    // The arm that must actually observe a stall (failure_request, below) keeps its short one.
    after_request.stall_timeout = Duration::from_secs(10);
    after_request.poll_interval = Duration::from_millis(20);
    let after_wait_request = after_request.clone();
    let after_sidecar = after_request
        .journal_root
        .join("chronicle/20260811/import.audio/120500_300/imported_audio.jsonl");
    let after_server = bind_journal_callosum(&after_request.journal_root).await;
    let send_last_event = async {
        while after_server.client_count() == 0 {
            tokio::task::yield_now().await;
        }
        assert!(after_server.broadcast(CallosumEnvelope {
            tract: "observe".to_owned(),
            event: "observed".to_owned(),
            ts: None,
            extra: Map::from_iter([(String::from("segment"), json!("120000_300"))]),
        }));
        wait_for_segment_state(
            &after_wait_request,
            "120000_300",
            AudioProcessingState::Succeeded,
        )
        .await;
        write_analyzed_processing_record(&after_sidecar);
    };
    let after_import = import_audio_with_seams(
        after_request.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(600.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").unwrap();
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    );
    let (after, ()) = tokio::join!(after_import, send_last_event);
    after_server.stop().await;
    let after = after.unwrap();
    assert!(created(&after).processing.failed_segments.is_empty());
    assert!(created(&after).processing.stalled_segments.is_empty());
    let after_record =
        read_audio_import_record(&after_request.journal_root, &after_request.import_id)
            .unwrap()
            .unwrap();
    assert!(
        after_record
            .created_segments
            .iter()
            .all(|segment| segment.processing == AudioProcessingState::Succeeded)
    );

    let failure_temp = TempDir::new().unwrap();
    let mut failure_request = request(&failure_temp, "processing-failure");
    failure_request.wait_for_processing = true;
    failure_request.stall_timeout = Duration::from_millis(20);
    failure_request.poll_interval = Duration::from_millis(1);
    let failure = import_audio_with_seams(
        failure_request.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(120.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").unwrap();
                fs::write(
                    output.with_extension("jsonl"),
                    format!(
                        "{{\"_solstone_processing\":{}}}\n",
                        json!({
                            "schema": "solstone.processing.v1",
                            "state": "failed",
                            "attempts": 3,
                        })
                    ),
                )
                .unwrap();
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await
    .unwrap();
    assert!(matches!(failure, AudioImportOutcome::Complete(_)));
    assert_eq!(created(&failure).processing.failed_segments.len(), 1);
    let failure_record =
        read_audio_import_record(&failure_request.journal_root, &failure_request.import_id)
            .unwrap()
            .unwrap();
    assert_eq!(
        failure_record.created_segments[0].processing,
        AudioProcessingState::Failed
    );

    let stalled_temp = TempDir::new().unwrap();
    let mut stalled_request = request(&stalled_temp, "stall");
    stalled_request.wait_for_processing = true;
    stalled_request.stall_timeout = Duration::from_millis(2);
    stalled_request.poll_interval = Duration::from_millis(1);
    let stalled = fake_import(
        stalled_request,
        120.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await
    .unwrap();
    assert_eq!(created(&stalled).processing.stalled_segments.len(), 1);
    let stalled_record = read_audio_import_record(&stalled_temp.path().join("journal"), "stall")
        .unwrap()
        .unwrap();
    assert_eq!(
        stalled_record.created_segments[0].processing,
        AudioProcessingState::Stalled
    );

    let event_temp = TempDir::new().unwrap();
    let mut event_request = request(&event_temp, "event-without-sidecar");
    event_request.wait_for_processing = true;
    // The event is this arm's success signal; let a loaded host process it before calling it a
    // stall.
    event_request.stall_timeout = Duration::from_secs(10);
    event_request.poll_interval = Duration::from_millis(1);
    let server = bind_journal_callosum(&event_request.journal_root).await;
    let wait_for_client = async {
        while server.client_count() == 0 {
            tokio::task::yield_now().await;
        }
        assert!(server.broadcast(CallosumEnvelope {
            tract: "observe".to_owned(),
            event: "observed".to_owned(),
            ts: None,
            extra: Map::from_iter([(String::from("segment"), json!("120000_120"))]),
        }));
    };
    let import = import_audio_with_seams(
        event_request.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(120.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").unwrap();
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    );
    let (event_outcome, ()) = tokio::join!(import, wait_for_client);
    server.stop().await;
    let event_outcome = event_outcome.unwrap();
    assert!(
        created(&event_outcome)
            .processing
            .failed_segments
            .is_empty()
    );
    assert!(
        created(&event_outcome)
            .processing
            .stalled_segments
            .is_empty()
    );
    let event_record =
        read_audio_import_record(&event_request.journal_root, &event_request.import_id)
            .unwrap()
            .unwrap();
    assert_eq!(
        event_record.created_segments[0].processing,
        AudioProcessingState::Succeeded
    );
}

/// Importing a recording again adds a copy, and the import answers for both.
#[tokio::test]
async fn deleting_an_import_that_ran_again_takes_what_every_run_made() {
    const ID: &str = "20261224_120000";
    let temp = TempDir::new().unwrap();
    let mut made = Vec::new();
    // The second run saves nothing, and its record takes the first one's place.
    for failed_chunk in [None, Some(0), None] {
        let request = request(&temp, ID);
        let journal = request.journal_root.clone();
        let emitted = Rc::new(RefCell::new(Vec::new()));
        let outcome = fake_import(request, 120.0, failed_chunk, emitted).await;
        assert_eq!(outcome.is_err(), failed_chunk.is_some());
        let record = read_audio_import_record(&journal, ID).unwrap().unwrap();
        let earlier = record.earlier_segments.iter().map(|part| part.key.clone());
        assert_eq!(earlier.collect::<Vec<_>>(), made);
        made.extend(record.created_segments.into_iter().map(|part| part.key));
        let things = solstone_core_import::import_trash::import_things(&journal, ID).unwrap();
        assert_eq!(things.segments.len(), made.len(), "{:?}", things.segments);
    }
    assert_eq!(made.len(), 2);
}

#[tokio::test]
async fn a_segment_sense_held_is_still_processing_not_done_or_failed() {
    let temp = TempDir::new().unwrap();
    let mut held_request = request(&temp, "held");
    held_request.wait_for_processing = true;
    // Long enough for a loaded host to deliver both events before the wait gives up; the held
    // segment must then read as still processing.
    held_request.stall_timeout = Duration::from_secs(3);
    held_request.poll_interval = Duration::from_millis(1);
    let wait_request = held_request.clone();
    let server = bind_journal_callosum(&held_request.journal_root).await;
    let send_events = async {
        while server.client_count() == 0 {
            tokio::task::yield_now().await;
        }
        // Too little free memory to transcribe the first segment: sense holds it and says so.
        assert!(server.broadcast(CallosumEnvelope {
            tract: "observe".to_owned(),
            event: "observed".to_owned(),
            ts: None,
            extra: Map::from_iter([
                (String::from("segment"), json!("120000_300")),
                (String::from("note"), json!("handler_deferred")),
            ]),
        }));
        // The second finishes, and arrives after the first on the same connection.
        assert!(server.broadcast(CallosumEnvelope {
            tract: "observe".to_owned(),
            event: "observed".to_owned(),
            ts: None,
            extra: Map::from_iter([(String::from("segment"), json!("120500_300"))]),
        }));
        wait_for_segment_state(&wait_request, "120500_300", AudioProcessingState::Succeeded).await;
    };
    let import = import_audio_with_seams(
        held_request.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(600.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").unwrap();
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    );
    let (outcome, ()) = tokio::join!(import, send_events);
    server.stop().await;
    let outcome = outcome.unwrap();
    assert!(created(&outcome).processing.failed_segments.is_empty());
    assert_eq!(
        created(&outcome).processing.stalled_segments,
        vec!["120000_300".to_owned()]
    );
}

#[cfg(feature = "native-remux-corpus")]
#[test]
fn native_remux_preserves_long_form_audio_packets_without_unbounded_buffers() {
    solstone_core_import_host::audio::native_long_audio_remux_corpus::run();
}

#[cfg(feature = "native-remux-corpus")]
#[test]
fn native_remux_keeps_codec_configuration_and_bounds_damaged_sources() {
    solstone_core_import_host::audio::native_long_audio_remux_corpus::run_configuration_and_damage(
    );
}

// --- Half A: the import row reports its true outcome -------------------------------
//
// Before this, a generic audio import wrote no attempt facts, so the web reader fell to
// its legacy rule and reported `Failed("Import never completed", "timeout")` an hour
// after upload over content sitting safely on disk. These pin the real outcomes.

use solstone_core_import::{
    AttemptState, ProjectionStatus, admit_running_attempt, get_attempt_facts,
    project_import_result, read_import_metadata,
};
use solstone_core_import_host::audio_publication::finish_audio_attempt;

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Admit an attempt the way `run_audio` does, returning its generation.
///
/// The start stamp must be a real recent clock, not a small constant. At `started_at_ms = 1000`
/// every admitted attempt is dated 1970, so it instantly exceeds the one-hour Running bound and
/// the projection reports `Unconfirmed` no matter what the terminal write did -- which silently
/// turned the stalled-segment test into a pass that survived deleting the code under test.
fn admit(request: &AudioImportRequest) -> u64 {
    admit_running_attempt(&request.journal_root, &request.import_id, now_ms(), None)
        .unwrap()
        .generation
}

fn stream_record_seq(journal_root: &Path, stream: &str) -> Option<u64> {
    let path = journal_root.join("streams").join(format!("{stream}.json"));
    let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    value.get("seq").and_then(Value::as_u64)
}

fn imported_json_bytes(request: &AudioImportRequest) -> Option<Vec<u8>> {
    fs::read(
        request
            .journal_root
            .join("imports")
            .join(&request.import_id)
            .join("imported.json"),
    )
    .ok()
}

/// A clean import reads `success`, not the legacy timeout failure.
#[tokio::test]
async fn a_clean_audio_import_projects_success() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("source.m4a"), b"source").unwrap();
    let request = request(&temp, "20260811_120000");
    let generation = admit(&request);

    let outcome = fake_import(
        request.clone(),
        120.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    finish_audio_attempt(
        &request.journal_root,
        &request.import_id,
        generation,
        &outcome,
    );

    let projection = project_import_result(&request.journal_root, &request.import_id);
    assert_eq!(projection.status, ProjectionStatus::Success);
    assert!(!projection.has_gaps, "a clean import has no gaps");
    // The metrics generalization: a successful row renders a real count, not null.
    assert_eq!(projection.entries_written, Some(1));
    // source_type comes from the publication's stream prefix, never from a source hint.
    assert_eq!(projection.source_type, "audio");
}

/// A dropped chunk keeps the import a success and marks it as carrying gaps.
#[tokio::test]
async fn a_dropped_chunk_projects_success_with_gaps() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("source.m4a"), b"source").unwrap();
    let request = request(&temp, "20260811_130000");
    let generation = admit(&request);

    // 900s of audio is three 300s chunks; drop the middle one.
    let outcome = fake_import(
        request.clone(),
        900.0,
        Some(1),
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    finish_audio_attempt(
        &request.journal_root,
        &request.import_id,
        generation,
        &outcome,
    );

    let projection = project_import_result(&request.journal_root, &request.import_id);
    assert_eq!(projection.status, ProjectionStatus::Success);
    assert!(
        projection.has_gaps,
        "a dropped chunk is a gap, not a silent success"
    );
}

/// N created segments advance the stream record by exactly N.
///
/// No "a replay advances by zero" twin: `replayable_unbound_advance` matches only when the
/// segment is the record head, so replaying N>1 segments advances by N. That is the tree's
/// real behaviour and pinning the opposite would have been pinning a wish.
#[tokio::test]
async fn publishing_n_segments_advances_the_stream_record_by_n() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("source.m4a"), b"source").unwrap();
    let request = request(&temp, "20260811_140000");
    let generation = admit(&request);

    let outcome = fake_import(
        request.clone(),
        900.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    let created_count = created(outcome.as_ref().unwrap()).segments.len() as u64;
    assert_eq!(created_count, 3, "900s of audio is three chunks");

    finish_audio_attempt(
        &request.journal_root,
        &request.import_id,
        generation,
        &outcome,
    );

    assert_eq!(
        stream_record_seq(&request.journal_root, "import.audio"),
        Some(created_count),
        "each created segment advances the chain exactly once"
    );
}

/// The stream record an audio publication creates is labelled as an import.
///
/// `Kind::Imported(_)` flattens to the compat label `"import"` -- the `Named("audio")`
/// payload is discarded by the record writer -- so `"import"` is the observable that
/// exists. What matters is that it is never `"unknown"`, which is what re-deriving the
/// segments instead of using the producer's own `CreatedSegment` list would have minted.
#[tokio::test]
async fn an_audio_publication_labels_its_stream_record_as_an_import() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("source.m4a"), b"source").unwrap();
    let request = request(&temp, "20260811_150000");
    let generation = admit(&request);

    let outcome = fake_import(
        request.clone(),
        120.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    finish_audio_attempt(
        &request.journal_root,
        &request.import_id,
        generation,
        &outcome,
    );

    let path = request.journal_root.join("streams/import.audio.json");
    let record: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(record.get("kind").and_then(Value::as_str), Some("import"));
}

/// A superseded generation writes nothing, advances nothing and emits nothing.
///
/// The control in the same binary is the point: every assertion here is an absence, and
/// absences are all trivially true on a tree where audio never published at all. The
/// control fails unless the new path is live.
#[tokio::test]
async fn a_superseded_generation_touches_nothing_while_a_live_one_publishes() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("source.m4a"), b"source").unwrap();

    // Control: a live generation does publish and does advance the chain.
    let live = request(&temp, "20260811_160000");
    let live_generation = admit(&live);
    let live_outcome =
        fake_import(live.clone(), 120.0, None, Rc::new(RefCell::new(Vec::new()))).await;
    finish_audio_attempt(
        &live.journal_root,
        &live.import_id,
        live_generation,
        &live_outcome,
    );
    assert!(
        imported_json_bytes(&live).is_some(),
        "control: a live generation writes a publication record"
    );
    let seq_after_live = stream_record_seq(&live.journal_root, "import.audio");
    assert_eq!(seq_after_live, Some(1), "control: the chain advanced");

    // Superseded: generation 1 finishes after generation 2 has been admitted.
    let stale = request(&temp, "20260811_170000");
    let stale_generation = admit(&stale);
    let stale_outcome = fake_import(
        stale.clone(),
        120.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    let successor = admit_running_attempt(&stale.journal_root, &stale.import_id, now_ms(), None)
        .unwrap()
        .generation;
    assert!(successor > stale_generation, "a successor was admitted");

    let metadata_before = read_import_metadata(&stale.journal_root, &stale.import_id).unwrap();
    let seq_before = stream_record_seq(&stale.journal_root, "import.audio");

    finish_audio_attempt(
        &stale.journal_root,
        &stale.import_id,
        stale_generation,
        &stale_outcome,
    );

    assert!(
        imported_json_bytes(&stale).is_none(),
        "a superseded child must not write a publication record"
    );
    assert_eq!(
        stream_record_seq(&stale.journal_root, "import.audio"),
        seq_before,
        "a superseded child must not advance the stream record"
    );
    let metadata_after = read_import_metadata(&stale.journal_root, &stale.import_id).unwrap();
    assert_eq!(
        serde_json::to_value(&metadata_before).unwrap(),
        serde_json::to_value(&metadata_after).unwrap(),
        "a superseded child must not rewrite import.json"
    );
    // The successor is still live and untouched.
    let facts = get_attempt_facts(&metadata_after).unwrap();
    assert_eq!(facts.generation, successor);
    assert_eq!(facts.state, AttemptState::Running);
}

/// An abort records a real failure and publishes nothing.
///
/// Every mid-loop abort rolls back prior segments before returning `Err` and publishes no
/// publication record. The control is the same shape as the superseded test's: "no publication
/// record" is trivially true wherever audio never published.
#[tokio::test]
async fn an_aborted_import_reads_failed_and_publishes_nothing() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("source.m4a"), b"source").unwrap();

    let control = request(&temp, "20260811_180000");
    let control_generation = admit(&control);
    let control_outcome = fake_import(
        control.clone(),
        120.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    finish_audio_attempt(
        &control.journal_root,
        &control.import_id,
        control_generation,
        &control_outcome,
    );
    assert!(
        imported_json_bytes(&control).is_some(),
        "control: a successful import does write a publication record"
    );

    // Total loss: the only chunk fails to remux, so the import aborts.
    let aborted = request(&temp, "20260811_190000");
    let aborted_generation = admit(&aborted);
    let aborted_outcome = fake_import(
        aborted.clone(),
        120.0,
        Some(0),
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    assert!(aborted_outcome.is_err(), "a total loss aborts");
    finish_audio_attempt(
        &aborted.journal_root,
        &aborted.import_id,
        aborted_generation,
        &aborted_outcome,
    );

    assert!(
        imported_json_bytes(&aborted).is_none(),
        "an abort publishes nothing"
    );
    let projection = project_import_result(&aborted.journal_root, &aborted.import_id);
    assert_eq!(
        projection.status,
        ProjectionStatus::Failed,
        "an abort is a definitive failure, not an unconfirmed one"
    );
    assert_eq!(projection.error_stage.as_deref(), Some("execution"));
}

/// A row with no attempt keeps the landed legacy rule, unchanged.
///
/// This is the symptom the whole part exists to remove, and the memo requires that rows
/// written by earlier releases keep their base classification. Asserted in the same binary
/// as an admitted row, so it only passes while the new path is live.
#[tokio::test]
async fn a_row_with_no_attempt_keeps_the_landed_legacy_rule() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("source.m4a"), b"source").unwrap();

    // The admitted row, so this guard cannot be green on a tree where nothing was built.
    let admitted = request(&temp, "20260811_200000");
    let admitted_generation = admit(&admitted);
    let admitted_outcome = fake_import(
        admitted.clone(),
        120.0,
        None,
        Rc::new(RefCell::new(Vec::new())),
    )
    .await;
    finish_audio_attempt(
        &admitted.journal_root,
        &admitted.import_id,
        admitted_generation,
        &admitted_outcome,
    );
    assert_eq!(
        project_import_result(&admitted.journal_root, &admitted.import_id).status,
        ProjectionStatus::Success
    );

    // The legacy row: a web-started import that never finalized, older than the bound.
    let legacy_id = "20260811_210000";
    let legacy_dir = admitted.journal_root.join("imports").join(legacy_id);
    fs::create_dir_all(&legacy_dir).unwrap();
    let two_hours_ago_ms = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64)
        .saturating_sub(7_200_000);
    let mut legacy = Map::new();
    legacy.insert("task_id".to_owned(), json!("1755000000000"));
    legacy.insert("upload_timestamp".to_owned(), json!(two_hours_ago_ms));
    fs::write(
        legacy_dir.join("import.json"),
        serde_json::to_vec(&Value::Object(legacy)).unwrap(),
    )
    .unwrap();

    let projection = project_import_result(&admitted.journal_root, legacy_id);
    assert_eq!(projection.status, ProjectionStatus::Failed);
    assert_eq!(
        projection.error.as_deref(),
        Some("Import never completed"),
        "the landed legacy rule is preserved verbatim for rows with no attempt"
    );
    assert_eq!(projection.error_stage.as_deref(), Some("timeout"));
}

/// A segment whose processing failed reads `failed`.
///
/// The shared `request()` helper leaves the processing wait off, so without this the
/// `failed_segments` arm of the terminal classification never executed at all.
#[tokio::test]
async fn a_failed_segment_projects_failed() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("source.m4a"), b"source").unwrap();
    let mut req = request(&temp, "20260811_220000");
    req.wait_for_processing = true;
    req.stall_timeout = Duration::from_secs(10);
    req.poll_interval = Duration::from_millis(1);
    let generation = admit(&req);

    let outcome = import_audio_with_seams(
        req.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(120.0)),
            slice: |_: &Path, output: &Path, _: f64, _: f64| {
                fs::write(output, b"audio").unwrap();
                fs::write(
                    output.with_extension("jsonl"),
                    format!(
                        "{{\"_solstone_processing\":{}}}\n",
                        json!({"schema": "solstone.processing.v1", "state": "failed", "attempts": 3})
                    ),
                )
                .unwrap();
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await;
    assert_eq!(
        created(outcome.as_ref().unwrap())
            .processing
            .failed_segments
            .len(),
        1
    );

    finish_audio_attempt(&req.journal_root, &req.import_id, generation, &outcome);
    let projection = project_import_result(&req.journal_root, &req.import_id);
    assert_eq!(projection.status, ProjectionStatus::Failed);
}

/// A stalled segment reads `running` while it processes, and the import heals to `success`
/// when its transcript lands.
///
/// The importer stops waiting after a fixed time, and on a slow computer a recording takes
/// longer than that to transcribe. That stall used to be recorded `unconfirmed` and stay that
/// way after the transcript arrived: "this import couldn't be confirmed as finished" over a
/// finished import. The CLI still exits non-zero for a stall; the owner's view follows the
/// segment.
#[tokio::test]
async fn a_stalled_segment_reads_running_then_heals_when_its_transcript_lands() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("source.m4a"), b"source").unwrap();
    let mut req = request(&temp, "20260811_230000");
    req.wait_for_processing = true;
    req.stall_timeout = Duration::from_millis(2);
    req.poll_interval = Duration::from_millis(1);
    let generation = admit(&req);

    let outcome = fake_import(req.clone(), 120.0, None, Rc::new(RefCell::new(Vec::new()))).await;
    let created = created(outcome.as_ref().unwrap());
    assert_eq!(created.processing.stalled_segments.len(), 1);

    finish_audio_attempt(&req.journal_root, &req.import_id, generation, &outcome);
    let projection = project_import_result(&req.journal_root, &req.import_id);
    assert_eq!(
        projection.status,
        ProjectionStatus::Running,
        "a stall is still processing, so it reads neither failed nor unconfirmed"
    );

    // The queued importer then exits non-zero. Its settle reads the record as written and
    // must not open a second, failed attempt over an import that is still processing.
    let before = read_import_metadata(&req.journal_root, &req.import_id).unwrap();
    assert!(
        !solstone_core_import::settle_exited_import(&req.journal_root, &req.import_id, 1, now_ms())
            .unwrap(),
        "the settle leaves the importer's own outcome alone"
    );
    assert_eq!(
        get_attempt_facts(&read_import_metadata(&req.journal_root, &req.import_id).unwrap()),
        get_attempt_facts(&before)
    );

    // The transcript lands after the importer stopped waiting.
    write_analyzed_processing_record(&created.files_created[0].with_extension("jsonl"));
    let projection = project_import_result(&req.journal_root, &req.import_id);
    assert_eq!(projection.status, ProjectionStatus::Success);
    assert_eq!(projection.error, None);
}

/// A recording whose language isn't offered yet can wait for months, so its import finishes as soon
/// as it is filed. Its original stays, because its words are still to come. In any other language
/// the import waits for the words.
#[tokio::test]
async fn an_import_is_done_with_a_recording_that_waits_for_its_language() {
    use solstone_core_journal_config::speech_language::SpeechLanguageOrigin;
    use solstone_core_system::speech_routing::{
        bind_intent_at_admission, hash_raw_file, unit_for_segment_raw,
    };
    for (language, waits) in [("ja", true), ("te", false)] {
        let temp = TempDir::new().unwrap();
        let source = temp.path().join("source.m4a");
        fs::write(&source, b"source").unwrap();
        let mut req = request(&temp, "20260811_233000");
        req.wait_for_processing = true;
        req.stall_timeout = Duration::from_millis(200);
        req.poll_interval = Duration::from_millis(1);
        fs::create_dir_all(req.journal_root.join("config")).unwrap();
        fs::write(
            req.journal_root.join("config/journal.json"),
            json!({"identity": {"language": language}}).to_string(),
        )
        .unwrap();
        let generation = admit(&req);
        let mut meta =
            solstone_core_import::read_import_metadata(&req.journal_root, &req.import_id).unwrap();
        solstone_core_import::originals::record_new_import(&mut meta);
        solstone_core_import::write_import_metadata(&req.journal_root, &req.import_id, &meta)
            .unwrap();
        solstone_core_import::originals::capture_choice(&req.journal_root, &req.import_id, "audio")
            .unwrap();

        let journal = req.journal_root.clone();
        let outcome = import_audio_with_seams(
            req.clone(),
            AudioImportSeams {
                probe: |_: &Path| Ok(probed(120.0)),
                slice: |_: &Path, output: &Path, _: f64, _: f64| {
                    fs::write(output, b"audio").unwrap();
                    Ok(())
                },
                // The transcriber binds each recording to its language, then puts it off.
                emit_observing: move |filed: &ObservingSegment| {
                    let segment = journal
                        .join("chronicle")
                        .join(&filed.day)
                        .join(&filed.stream)
                        .join(&filed.segment);
                    let raw = "imported_audio.m4a";
                    let digest = hash_raw_file(&segment.join(raw)).unwrap();
                    bind_intent_at_admission(
                        &journal,
                        &unit_for_segment_raw(
                            &filed.day,
                            &filed.stream,
                            &filed.segment,
                            raw,
                            false,
                        )
                        .unwrap(),
                        raw,
                        &digest.sha256,
                        digest.size,
                        language,
                        SpeechLanguageOrigin::JournalFollow,
                    )
                    .unwrap();
                },
                wait: native_processing_wait,
            },
        )
        .await;
        let filed = created(outcome.as_ref().unwrap()).files_created[0].clone();
        finish_audio_attempt(&req.journal_root, &req.import_id, generation, &outcome);
        let projection = project_import_result(&req.journal_root, &req.import_id);
        let expected = if waits {
            ProjectionStatus::Success
        } else {
            ProjectionStatus::Running
        };
        assert_eq!(projection.status, expected);

        solstone_core_import::audio_originals::plan(
            &req.journal_root,
            &req.import_id,
            generation,
            &source,
            &[(filed.clone(), 0)],
        )
        .unwrap();
        solstone_core_import::audio_originals::finish(&req.journal_root, &req.import_id).unwrap();
        assert!(filed.is_file(), "a recording without its words is kept");

        let run = solstone_core_import_host::cli_argv::audio_import_cli_run(outcome);
        assert_eq!(run.exit_code, i32::from(!waits), "{}", run.stderr);
    }
}

// --- A video file imports its audio for the transcriber -------------------------------
//
// The importer accepts mp4, mov and webm and keeps only their audio stream. It used to name
// the chunk after its source (`imported_audio.mp4`), and the observer picks a handler from the
// extension, so an audio-only chunk went to the video handler, which cannot decode it: the
// owner saw "failed" and got neither frames nor a transcript.

use solstone_core_import_host::audio::import_audio;
use solstone_core_processing_record::{expected_handler, vocab};

fn video_fixture(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/import_video_audio")
        .join(name)
}

fn chunk_extension_of(outcome: &AudioImportOutcome) -> String {
    let files = &created(outcome).files_created;
    assert_eq!(files.len(), 1, "a one-second source makes one chunk");
    files[0]
        .extension()
        .and_then(|extension| extension.to_str())
        .expect("chunk has an extension")
        .to_owned()
}

/// Every chunk names the transcriber as its handler, whatever container it was cut from.
#[tokio::test]
async fn every_chunk_is_named_for_the_transcriber_whatever_its_source_container() {
    use ffmpeg_next::codec::Id;
    for (source, codec, expected) in [
        ("clip.mp4", Id::AAC, "m4a"),
        ("clip.MP4", Id::AAC, "m4a"),
        ("clip.mp4", Id::MP3, "mp3"),
        ("clip.webm", Id::OPUS, "ogg"),
        ("clip.webm", Id::VORBIS, "ogg"),
        ("clip.mov", Id::ALAC, "m4a"),
        ("clip.mov", Id::FLAC, "flac"),
        // An audio source keeps its own container, as it always has.
        ("memo.m4a", Id::AAC, "m4a"),
        ("memo.wav", Id::PCM_S16LE, "wav"),
        ("memo.opus", Id::OPUS, "opus"),
    ] {
        let temp = TempDir::new().unwrap();
        let mut req = request(&temp, "20260811_120000");
        req.source_media = temp.path().join(source);
        let emitted = Rc::new(RefCell::new(Vec::new()));
        let sink = emitted.clone();
        let outcome = import_audio_with_seams(
            req,
            AudioImportSeams {
                probe: move |_: &Path| {
                    Ok(AudioSourceProbe {
                        duration_seconds: 1.0,
                        audio_codec: Some(codec),
                    })
                },
                slice: |_: &Path, output: &Path, _: f64, _: f64| {
                    fs::write(output, b"audio").map_err(|error| AudioSliceError::InputUnreadable {
                        detail: error.to_string(),
                    })
                },
                emit_observing: move |segment: &ObservingSegment| {
                    sink.borrow_mut().push(segment.clone());
                },
                wait: native_processing_wait,
            },
        )
        .await
        .unwrap_or_else(|error| panic!("{source} ({codec:?}) imports: {error}"));

        let extension = chunk_extension_of(&outcome);
        assert_eq!(extension, expected, "{source} ({codec:?})");
        assert_eq!(
            expected_handler(&extension),
            Some(vocab::HANDLER_TRANSCRIBE),
            "{source} ({codec:?}) is routed to the transcriber"
        );
        assert_eq!(
            emitted.borrow()[0].files,
            vec![format!("imported_audio.{expected}")],
            "the observing event names the file the observer will route"
        );
    }
}

/// Audio no audio-only container takes by stream copy is refused before anything is written,
/// rather than filed under a video extension the transcriber never sees.
#[tokio::test]
async fn video_audio_with_no_audio_container_is_refused_before_any_segment() {
    for codec in [
        ffmpeg_next::codec::Id::PCM_S16LE,
        ffmpeg_next::codec::Id::PCM_S16BE,
        ffmpeg_next::codec::Id::EAC3,
    ] {
        refused_before_any_segment(codec).await;
    }
}

async fn refused_before_any_segment(codec: ffmpeg_next::codec::Id) {
    let temp = TempDir::new().unwrap();
    let mut req = request(&temp, "20260811_120000");
    req.source_media = temp.path().join("clip.mov");
    let sliced = Rc::new(Cell::new(false));
    let slice_seen = sliced.clone();
    let result = import_audio_with_seams(
        req.clone(),
        AudioImportSeams {
            probe: |_: &Path| {
                Ok(AudioSourceProbe {
                    duration_seconds: 1.0,
                    audio_codec: Some(codec),
                })
            },
            slice: move |_: &Path, _: &Path, _: f64, _: f64| {
                slice_seen.set(true);
                Ok(())
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await;
    assert!(
        matches!(result, Err(ImportError::AudioInputUnreadable { .. })),
        "{codec:?} is refused"
    );
    assert!(!sliced.get(), "nothing was cut for {codec:?}");
    assert!(
        !req.journal_root.join("chronicle").exists(),
        "no segment directory was allocated"
    );
}

/// The real probe and remux, on synthetic one-second clips: H.264 with AAC in MP4 and VP8 with
/// Opus in WebM each leave one audio-only chunk whose extension the transcriber claims, and
/// H.264 with PCM in QuickTime, which no audio-only container takes by stream copy, is refused
/// with nothing written.
///
/// The clips are generated, not recorded: `ffmpeg -f lavfi -i testsrc=size=32x32:rate=2:
/// duration=1 -f lavfi -i sine=frequency=440:duration=1`, encoded as each name says, with
/// metadata stripped.
#[tokio::test]
async fn a_real_video_file_imports_an_audio_only_chunk_the_transcriber_claims() {
    for (name, expected) in [("clip-aac.mp4", "m4a"), ("clip-opus.webm", "ogg")] {
        let temp = TempDir::new().unwrap();
        let source = temp.path().join(name);
        fs::copy(video_fixture(name), &source).unwrap();
        let mut req = request(&temp, "20260811_120000");
        req.source_media = source;
        let outcome = import_audio(req)
            .await
            .unwrap_or_else(|error| panic!("{name} imports: {error}"));

        let extension = chunk_extension_of(&outcome);
        assert_eq!(extension, expected, "{name}");
        assert_eq!(
            expected_handler(&extension),
            Some(vocab::HANDLER_TRANSCRIBE),
            "{name} is routed to the transcriber"
        );
        ffmpeg_next::init().unwrap();
        let chunk = ffmpeg_next::format::input(&created(&outcome).files_created[0])
            .unwrap_or_else(|error| panic!("{name} chunk opens: {error}"));
        let kinds: Vec<_> = chunk
            .streams()
            .map(|stream| stream.parameters().medium())
            .collect();
        assert_eq!(
            kinds,
            vec![ffmpeg_next::media::Type::Audio],
            "{name} chunk carries its audio and nothing else"
        );
    }

    let temp = TempDir::new().unwrap();
    let source = temp.path().join("clip-pcm.mov");
    fs::copy(video_fixture("clip-pcm.mov"), &source).unwrap();
    let mut req = request(&temp, "20260811_120000");
    req.source_media = source;
    let result = import_audio(req.clone()).await;
    assert!(
        matches!(result, Err(ImportError::AudioInputUnreadable { .. })),
        "PCM in QuickTime is refused"
    );
    assert!(
        !req.journal_root.join("chronicle").exists(),
        "and nothing is written for it"
    );
}

#[tokio::test]
async fn preview_matches_published_coordinates_across_midnight_dst_and_collisions() {
    use solstone_core_import::size::Recording;
    for (stamp, duration) in [
        ("20261011_235800", 600.1),
        ("20260308_015800", 901.0),
        ("20261101_015800", 4200.1),
    ] {
        let temp = TempDir::new().unwrap();
        let mut req = request(&temp, stamp);
        req.base_timestamp = DateTime::strptime("%Y%m%d_%H%M%S", stamp).unwrap();
        req.day = stamp[..8].to_owned();
        fs::create_dir_all(req.journal_root.join("config")).unwrap();
        fs::write(
            req.journal_root.join("config/journal.json"),
            br#"{"identity":{"timezone":"America/Denver"}}"#,
        )
        .unwrap();
        fs::write(&req.source_media, b"audio source").unwrap();
        // A real destination collision must shift both the planner and writer.
        let occupied = req
            .journal_root
            .join("chronicle")
            .join(&req.day)
            .join(&req.stream)
            .join(format!("{}_300", &stamp[9..]));
        fs::create_dir_all(&occupied).unwrap();
        fs::write(occupied.join("owner.txt"), b"keep").unwrap();
        let before = solstone_core_import::snapshot::fingerprint(&req.journal_root).unwrap();
        let preview =
            solstone_core_import_host::audio::preview_with_probe(&req, probed(duration)).unwrap();
        assert_eq!(
            before,
            solstone_core_import::snapshot::fingerprint(&req.journal_root).unwrap(),
            "preview writes nothing"
        );
        let outcome = fake_import(
            req.clone(),
            duration,
            None,
            Rc::new(RefCell::new(Vec::new())),
        )
        .await
        .unwrap();
        let actual = outcome
            .created()
            .segments
            .iter()
            .map(|segment| Recording {
                day: segment.day.clone(),
                stream: segment.stream.clone(),
                segment: segment.segment.clone(),
            })
            .collect();
        assert_eq!(preview.recordings, actual, "{stamp}");
        assert_eq!(fs::read(occupied.join("owner.txt")).unwrap(), b"keep");
    }
}

#[test]
fn preview_refuses_a_nonexistent_local_audio_start() {
    let temp = TempDir::new().unwrap();
    let mut req = request(&temp, "20260308_023000");
    req.base_timestamp = DateTime::strptime("%Y%m%d_%H%M%S", "20260308_023000").unwrap();
    fs::create_dir_all(req.journal_root.join("config")).unwrap();
    fs::write(
        req.journal_root.join("config/journal.json"),
        br#"{"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();
    assert!(solstone_core_import_host::audio::preview_with_probe(&req, probed(1.0)).is_err());
}

#[tokio::test]
async fn utc_metadata_keeps_the_second_repeated_hour_for_audio_chunks() {
    let temp = TempDir::new().unwrap();
    let mut req = request(&temp, "20261101_015800");
    req.base_timestamp = DateTime::strptime("%Y%m%d_%H%M%S", "20261101_015800").unwrap();
    req.day = "20261101".into();
    fs::create_dir_all(req.journal_root.join("config")).unwrap();
    fs::write(
        req.journal_root.join("config/journal.json"),
        br#"{"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();
    fs::write(
        &req.source_media,
        include_bytes!("../../solstone-core-import/tests/fixtures/creation-fold.m4a"),
    )
    .unwrap();
    let stamp = solstone_core_import::detect_creation(
        &req.source_media,
        None,
        &solstone_core_time::zone("America/Denver").unwrap(),
    )
    .unwrap();
    req.source_instant = stamp.source_instant();
    let preview =
        solstone_core_import_host::audio::preview_with_probe(&req, probed(301.0)).unwrap();
    let expected = ["015800_300", "020300_1"];
    assert_eq!(
        preview
            .recordings
            .iter()
            .map(|row| row.segment.as_str())
            .collect::<Vec<_>>(),
        expected
    );
    let saved = fake_import(req, 301.0, None, Rc::new(RefCell::new(Vec::new())))
        .await
        .unwrap();
    assert_eq!(
        saved
            .created()
            .segments
            .iter()
            .map(|row| row.segment.as_str())
            .collect::<Vec<_>>(),
        expected
    );
}

/// A computer without a GPU can take longer than the fixed floor to transcribe one segment.
/// The wait grows with the audio still owed, so a segment that lands after the floor but
/// inside that window is finished work, not a stall.
#[tokio::test]
async fn a_slow_segment_inside_its_audio_window_is_not_a_stall() {
    let temp = TempDir::new().unwrap();
    let mut req = request(&temp, "slow");
    req.wait_for_processing = true;
    req.stall_timeout = Duration::from_millis(20);
    req.stall_audio_factor = 0.05;
    req.poll_interval = Duration::from_millis(5);
    let finish_late = async {
        let sidecar = loop {
            if let Some(segment) = read_audio_import_record(&req.journal_root, &req.import_id)
                .ok()
                .flatten()
                .and_then(|record| record.created_segments.into_iter().next())
            {
                break segment.file_path.with_extension("jsonl");
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        };
        // Well past the floor, well inside 20 ms + 0.05 x 30 s of audio.
        tokio::time::sleep(Duration::from_millis(300)).await;
        write_analyzed_processing_record(&sidecar);
    };
    let import = fake_import(req.clone(), 30.0, None, Rc::new(RefCell::new(Vec::new())));
    let (outcome, ()) = tokio::join!(import, finish_late);
    let outcome = outcome.unwrap();
    assert!(created(&outcome).processing.stalled_segments.is_empty());
    assert!(created(&outcome).processing.failed_segments.is_empty());
}

#[test]
fn an_unreadable_audio_file_is_refused_in_one_plain_sentence() {
    let temp = TempDir::new().unwrap();
    let req = request(&temp, "unreadable");
    fs::write(&req.source_media, b"not an audio file").unwrap();
    let message = preview(&req).unwrap_err().to_string();
    assert!(
        message.starts_with("could not read audio input "),
        "{message}"
    );
    assert!(!message.contains('{'), "no internal dump: {message}");
}

#[test]
fn mid_loop_work_stop_and_non_tolerated_slice_error_with_tolerated_drop_roll_back_and_retry_cleanly()
 {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    for abort_mode in ["work_stop", "non_tolerated_slice"] {
        let temp = TempDir::new().unwrap();
        let req = request(
            &temp,
            &format!("20260811_12000{}", usize::from(abort_mode == "work_stop")),
        );
        let parent = req
            .journal_root
            .join("chronicle")
            .join(&req.day)
            .join(&req.stream);

        let stop = solstone_core_import::WorkStop::new();
        let _guard = solstone_core_import::WorkStopGuard::install(&stop);
        let stop_for_slice = stop.clone();

        // 1200 s = 4 chunks:
        // - work_stop: chunk 0 OK, chunk 1 OK, chunk 2 tolerated drop + request stop -> chunk 3 hits top-of-loop `!work_continues()`.
        // - non_tolerated_slice: chunk 0 OK, chunk 1 tolerated drop (non-contiguous index), chunk 2 OK -> chunk 3 fails EACCES.
        let expected_dropped = if abort_mode == "work_stop" { 2 } else { 1 };
        let err = rt
            .block_on(import_audio_with_seams(
                req.clone(),
                AudioImportSeams {
                    probe: |_: &Path| Ok(probed(1200.0)),
                    slice: move |_: &Path, output: &Path, start: f64, _: f64| {
                        let chunk = (start / 300.0) as u64;
                        if chunk == expected_dropped {
                            if abort_mode == "work_stop" {
                                stop_for_slice.request();
                            }
                            return Err(AudioSliceError::Remux {
                                error: ffmpeg_next::Error::InvalidData,
                            });
                        }
                        match chunk {
                            0..=2 => {
                                fs::write(output, format!("chunk{chunk}")).unwrap();
                                Ok(())
                            }
                            3 => Err(AudioSliceError::Remux {
                                error: ffmpeg_next::Error::Other {
                                    errno: ffmpeg_next::error::EACCES,
                                },
                            }),
                            _ => unreachable!(),
                        }
                    },
                    emit_observing: |_: &ObservingSegment| {},
                    wait: native_processing_wait,
                },
            ))
            .unwrap_err();
        drop(_guard);

        assert!(
            matches!(err, ImportError::AudioSliceRejected { chunk_index: 3, .. }),
            "{abort_mode}: unexpected {err:?}"
        );
        if abort_mode == "work_stop" {
            assert!(err.to_string().contains("import stopped"), "{err}");
        }

        // Both prior chunks must be rolled back; only persistent *.lock files remain.
        let remaining_dirs: Vec<String> = fs::read_dir(&parent)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            remaining_dirs.is_empty(),
            "{abort_mode}: leftover segment dirs {remaining_dirs:?}"
        );
        let remaining_locks: Vec<String> = fs::read_dir(&parent)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_name()
                    .to_str()
                    .is_some_and(|name| name.ends_with(".lock"))
            })
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            !remaining_locks.is_empty(),
            "{abort_mode}: persistent *.lock files must remain intact"
        );

        let record = read_audio_import_record(&req.journal_root, &req.import_id)
            .unwrap()
            .expect("aborted audio-import.json must be persisted");
        assert!(
            record.created_segments.is_empty(),
            "{abort_mode}: created_segments must be empty after clean rollback"
        );
        assert_eq!(record.dropped_chunks.len(), 1, "{abort_mode}");
        assert_eq!(
            record.dropped_chunks[0].index, expected_dropped,
            "{abort_mode}"
        );
        assert_eq!(record.abort.as_ref().unwrap().chunk_index, Some(3));
        assert!(
            !req.journal_root
                .join("chronicle")
                .join(&req.day)
                .join("health/stream.updated")
                .exists(),
            "{abort_mode}: clean rollback must not touch stream.updated"
        );

        // Retrying allocates exact canonical keys with zero +1s collision duplicates.
        let retry = rt
            .block_on(fake_import(
                request(&temp, &format!("retry-{abort_mode}")),
                1200.0,
                None,
                Rc::new(RefCell::new(Vec::new())),
            ))
            .unwrap();
        let keys: Vec<&str> = created(&retry)
            .segments
            .iter()
            .map(|s| s.segment.as_str())
            .collect();
        assert_eq!(
            keys,
            vec!["120000_300", "120500_300", "121000_300", "121500_300"],
            "{abort_mode}: retry must reuse canonical keys without +1s bumps"
        );
    }
}

#[cfg(unix)]
#[test]
fn mid_loop_custody_publish_failure_rolls_back_current_and_prior_chunks_on_unix() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let temp = TempDir::new().unwrap();
    let req = request(&temp, "20260811_120100");
    let parent = req
        .journal_root
        .join("chronicle")
        .join(&req.day)
        .join(&req.stream);

    let stop = solstone_core_import::WorkStop::new();
    let _guard = solstone_core_import::WorkStopGuard::install(&stop);
    let stop_for_slice = stop.clone();

    let err = rt
        .block_on(import_audio_with_seams(
            req.clone(),
            AudioImportSeams {
                probe: |_: &Path| Ok(probed(600.0)),
                slice: move |_: &Path, output: &Path, start: f64, _: f64| {
                    fs::write(output, b"audio-bytes").unwrap();
                    // Cancel right after chunk 1 writes its slice so audio_custody::publish fails.
                    if start >= 300.0 {
                        stop_for_slice.request();
                    }
                    Ok(())
                },
                emit_observing: |_: &ObservingSegment| {},
                wait: native_processing_wait,
            },
        ))
        .unwrap_err();
    drop(_guard);

    assert!(
        matches!(err, ImportError::AudioSegmentDirectory { .. }),
        "{err:?}"
    );
    assert!(
        !parent.join("120000_300").exists(),
        "chunk 0 must be rolled back"
    );
    assert!(
        !parent.join("120500_300").exists(),
        "chunk 1 must be rolled back"
    );
    let record = read_audio_import_record(&req.journal_root, &req.import_id)
        .unwrap()
        .unwrap();
    assert!(record.created_segments.is_empty());
    assert_eq!(record.abort.as_ref().unwrap().chunk_index, Some(1));

    let retry = rt
        .block_on(fake_import(
            request(&temp, "20260811_120101"),
            600.0,
            None,
            Rc::new(RefCell::new(Vec::new())),
        ))
        .unwrap();
    let keys: Vec<&str> = created(&retry)
        .segments
        .iter()
        .map(|s| s.segment.as_str())
        .collect();
    assert_eq!(keys, vec!["120000_300", "120500_300"]);
}

#[tokio::test]
async fn mid_loop_rollback_preserves_replaced_and_owner_deleted_segments_and_excludes_from_import_trash()
 {
    for mutation in ["replaced", "owner_deleted"] {
        let temp = TempDir::new().unwrap();
        let req = request(&temp, "20260811_120200");
        let parent = req
            .journal_root
            .join("chronicle")
            .join(&req.day)
            .join(&req.stream);
        let chunk0 = parent.join("120000_300");
        let chunk1 = parent.join("120500_300");

        let chunk1_for_slice = chunk1.clone();
        let backup = temp.path().join("moved-chunk1");
        let err = import_audio_with_seams(
            req.clone(),
            AudioImportSeams {
                probe: |_: &Path| Ok(probed(900.0)),
                slice: move |_: &Path, output: &Path, start: f64, _: f64| {
                    let idx = (start / 300.0) as u64;
                    match idx {
                        0 | 1 => {
                            fs::write(output, b"audio").unwrap();
                            Ok(())
                        }
                        2 => {
                            // Mutate chunk 1 before chunk 2 aborts; chunk 0 stays untouched control.
                            if mutation == "replaced" {
                                fs::rename(&chunk1_for_slice, &backup).unwrap();
                                fs::create_dir(&chunk1_for_slice).unwrap();
                                fs::write(chunk1_for_slice.join("owner.txt"), b"keep").unwrap();
                            } else {
                                fs::write(chunk1_for_slice.join("tombstone.json"), b"{}").unwrap();
                            }
                            Err(AudioSliceError::Remux {
                                error: ffmpeg_next::Error::Other {
                                    errno: ffmpeg_next::error::EACCES,
                                },
                            })
                        }
                        _ => unreachable!(),
                    }
                },
                emit_observing: |_: &ObservingSegment| {},
                wait: native_processing_wait,
            },
        )
        .await
        .unwrap_err();
        assert!(matches!(
            err,
            ImportError::AudioSliceRejected { chunk_index: 2, .. }
        ));

        // Control chunk 0 was rolled back cleanly; mutated chunk 1 stays intact on disk.
        assert!(
            !chunk0.exists(),
            "{mutation}: untouched control chunk 0 must be rolled back"
        );
        assert!(
            chunk1.is_dir(),
            "{mutation}: mutated chunk 1 must stay intact"
        );
        if mutation == "replaced" {
            assert_eq!(fs::read(chunk1.join("owner.txt")).unwrap(), b"keep");
        } else {
            assert!(chunk1.join("tombstone.json").is_file());
        }

        // audio-import.json must exclude mutated chunk 1 so import_trash never claims owner data.
        let record = read_audio_import_record(&req.journal_root, &req.import_id)
            .unwrap()
            .unwrap();
        assert!(
            record.created_segments.is_empty(),
            "{mutation}: not-ours chunk 1 must be excluded from created_segments"
        );
        let abort_reason = &record.abort.as_ref().unwrap().reason;
        assert!(
            abort_reason.contains("rollback skipped"),
            "{mutation}: abort.reason should note skipped chunk 1: {abort_reason}"
        );
        let things =
            solstone_core_import::import_trash::import_things(&req.journal_root, &req.import_id)
                .unwrap();
        assert!(
            things.segments.is_empty(),
            "{mutation}: import_trash must never claim owner-mutated chunk 1: {:?}",
            things.segments
        );
        assert!(
            !req.journal_root
                .join("chronicle")
                .join(&req.day)
                .join("health/stream.updated")
                .exists(),
            "{mutation}: no surviving owned segments -> stream.updated untouched"
        );
    }
}

#[tokio::test]
async fn mid_loop_rollback_still_ours_failure_keeps_surviving_segment_and_bumps_its_day_across_midnight()
 {
    let temp = TempDir::new().unwrap();
    let mut req = request(&temp, "20260811_235500");
    // Chunk 0: 2026-08-11 23:55 (day 20260811); Chunk 1: 2026-08-12 00:00 (day 20260812); Chunk 2 aborts.
    req.base_timestamp = DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T23:55:00").unwrap();
    let day0_chunk = req
        .journal_root
        .join("chronicle/20260811/import.audio/235500_300");
    let day1_chunk = req
        .journal_root
        .join("chronicle/20260812/import.audio/000000_300");
    let held_lock = Rc::new(RefCell::new(None));
    let held_lock_for_slice = Rc::clone(&held_lock);
    let day1_for_slice = day1_chunk.clone();

    let err = import_audio_with_seams(
        req.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(900.0)),
            slice: move |_: &Path, output: &Path, start: f64, _: f64| {
                let idx = (start / 300.0) as u64;
                match idx {
                    0 | 1 => {
                        fs::write(output, b"audio").unwrap();
                        Ok(())
                    }
                    2 => {
                        // Hold the segment lock on day1's chunk so its rollback times out (StillOursFailed).
                        *held_lock_for_slice.borrow_mut() = Some(
                            solstone_core_segment::output_attempt::SegmentMutation::acquire(
                                &day1_for_slice,
                                solstone_core_journal_io::LockOptions::default(),
                            )
                            .unwrap(),
                        );
                        Err(AudioSliceError::Remux {
                            error: ffmpeg_next::Error::Other {
                                errno: ffmpeg_next::error::EACCES,
                            },
                        })
                    }
                    _ => unreachable!(),
                }
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await
    .unwrap_err();
    held_lock.borrow_mut().take();

    assert!(matches!(
        err,
        ImportError::AudioSliceRejected { chunk_index: 2, .. }
    ));
    assert!(!day0_chunk.exists(), "day 0 chunk rolled back cleanly");
    assert!(day1_chunk.is_dir(), "locked day 1 chunk survived");

    let record = read_audio_import_record(&req.journal_root, &req.import_id)
        .unwrap()
        .unwrap();
    assert_eq!(record.created_segments.len(), 1);
    assert_eq!(record.created_segments[0].day, "20260812");
    assert_eq!(record.created_segments[0].key, "000000_300");
    assert!(
        record
            .abort
            .as_ref()
            .unwrap()
            .reason
            .contains("rollback left"),
        "abort.reason must note failed cleanup: {}",
        record.abort.as_ref().unwrap().reason
    );
    assert!(
        !req.journal_root
            .join("chronicle/20260811/health/stream.updated")
            .exists(),
        "day 0 has no surviving segments"
    );
    assert!(
        req.journal_root
            .join("chronicle/20260812/health/stream.updated")
            .is_file(),
        "day 1 has a surviving segment and must have stream.updated bumped"
    );
}

#[tokio::test]
async fn mid_loop_abort_with_unwritable_imports_still_rolls_back_and_preserves_primary_error() {
    let temp = TempDir::new().unwrap();
    let req = request(&temp, "20260811_120300");
    fs::create_dir_all(&req.journal_root).unwrap();
    // Place a regular file at `imports` so write_aborted_audio_import_record fails.
    fs::write(req.journal_root.join("imports"), b"blocker").unwrap();

    let err = import_audio_with_seams(
        req.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(600.0)),
            slice: |_: &Path, output: &Path, start: f64, _: f64| {
                if start == 0.0 {
                    fs::write(output, b"audio").unwrap();
                    Ok(())
                } else {
                    Err(AudioSliceError::Remux {
                        error: ffmpeg_next::Error::Other {
                            errno: ffmpeg_next::error::EACCES,
                        },
                    })
                }
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await
    .unwrap_err();

    assert!(
        matches!(err, ImportError::AudioSliceRejected { chunk_index: 1, .. }),
        "unwritable imports/ must not mask the primary AudioSliceRejected error: {err:?}"
    );
    assert!(
        !req.journal_root
            .join("chronicle/20260811/import.audio/120000_300")
            .exists(),
        "chunk 0 must still be rolled back when abort record persistence fails"
    );
}

#[tokio::test]
async fn mid_loop_rollback_of_reclaimed_folder_empties_contents_and_keeps_folder_standing() {
    let temp = TempDir::new().unwrap();
    let req = request(&temp, "20260811_120400");
    let parent = req
        .journal_root
        .join("chronicle")
        .join(&req.day)
        .join(&req.stream);
    let reclaimed_dir = parent.join("120000_300");
    fs::create_dir_all(&reclaimed_dir).unwrap();
    fs::write(reclaimed_dir.join("tombstone.json"), b"{}").unwrap();

    let err = import_audio_with_seams(
        req.clone(),
        AudioImportSeams {
            probe: |_: &Path| Ok(probed(600.0)),
            slice: |_: &Path, output: &Path, start: f64, _: f64| {
                if start == 0.0 {
                    fs::write(output, b"audio").unwrap();
                    Ok(())
                } else {
                    Err(AudioSliceError::Remux {
                        error: ffmpeg_next::Error::Other {
                            errno: ffmpeg_next::error::EACCES,
                        },
                    })
                }
            },
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        },
    )
    .await
    .unwrap_err();
    assert!(matches!(
        err,
        ImportError::AudioSliceRejected { chunk_index: 1, .. }
    ));

    // Reclaimed folder stays standing, with audio and custody files removed.
    assert!(reclaimed_dir.is_dir());
    let non_lock_entries: Vec<String> = fs::read_dir(&reclaimed_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.ends_with(".lock"))
        .collect();
    assert!(
        non_lock_entries.is_empty(),
        "reclaimed folder must be emptied of audio/custody on rollback: {non_lock_entries:?}"
    );
    let record = read_audio_import_record(&req.journal_root, &req.import_id)
        .unwrap()
        .unwrap();
    assert!(record.created_segments.is_empty());
}

#[tokio::test]
async fn audio_publication_failure_keeps_raw_original_and_stop_projects_interrupted() {
    // 1. Failed publication record write -> Unconfirmed / publication, and audio_originals::finish
    // keeps the raw original on disk rather than releasing it.
    {
        let temp = TempDir::new().unwrap();
        let source = temp.path().join("source.m4a");
        fs::write(&source, b"source").unwrap();
        let req = request(&temp, "20261213_050001");
        let generation = admit(&req);
        let mut meta =
            solstone_core_import::read_import_metadata(&req.journal_root, &req.import_id).unwrap();
        solstone_core_import::originals::record_new_import(&mut meta);
        solstone_core_import::write_import_metadata(&req.journal_root, &req.import_id, &meta)
            .unwrap();
        solstone_core_import::originals::capture_choice(&req.journal_root, &req.import_id, "audio")
            .unwrap();
        assert_eq!(
            solstone_core_import::originals::captured_choice(&req.journal_root, &req.import_id),
            Some(false)
        );
        let outcome =
            fake_import(req.clone(), 120.0, None, Rc::new(RefCell::new(Vec::new()))).await;
        let created_out = created(outcome.as_ref().unwrap());
        let raw_chunk = created_out.files_created[0].clone();
        assert!(raw_chunk.is_file(), "chunk written before publication");
        write_analyzed_processing_record(&raw_chunk.with_extension("jsonl"));

        // Obstruct imported.json so publish_with_operations returns Err after mutating journal,
        // then clear the obstruction to read the recorded attempt with no imported.json on disk.
        let imported_obstruction = req
            .journal_root
            .join("imports")
            .join(&req.import_id)
            .join("imported.json");
        fs::create_dir_all(&imported_obstruction).unwrap();
        finish_audio_attempt(&req.journal_root, &req.import_id, generation, &outcome);
        fs::remove_dir(&imported_obstruction).unwrap();

        let projection = project_import_result(&req.journal_root, &req.import_id);
        assert_eq!(projection.status, ProjectionStatus::Unconfirmed);
        assert_eq!(projection.error_stage.as_deref(), Some("publication"));

        solstone_core_import::audio_originals::plan(
            &req.journal_root,
            &req.import_id,
            generation,
            &source,
            &[(raw_chunk.clone(), 0)],
        )
        .unwrap();
        assert!(
            solstone_core_import::read_import_metadata(&req.journal_root, &req.import_id)
                .unwrap()
                .get("audio_originals_v1")
                .is_none(),
            "audio_originals::plan must reject non-stalled Unconfirmed/publication attempt at eligible()"
        );
        solstone_core_import::audio_originals::finish(&req.journal_root, &req.import_id).unwrap();
        assert!(
            raw_chunk.is_file(),
            "audio_originals::finish must not release raw audio when publication write failed"
        );
    }

    // 2. !work_continues() at finish_audio_attempt -> Unconfirmed / interrupted.
    {
        let temp = TempDir::new().unwrap();
        fs::write(temp.path().join("source.m4a"), b"source").unwrap();
        let req = request(&temp, "20261213_050002");
        let generation = admit(&req);
        let outcome =
            fake_import(req.clone(), 120.0, None, Rc::new(RefCell::new(Vec::new()))).await;
        let stop = solstone_core_import::WorkStop::new();
        stop.request();
        {
            let _guard = solstone_core_import::WorkStopGuard::install(&stop);
            finish_audio_attempt(&req.journal_root, &req.import_id, generation, &outcome);
        }
        let projection = project_import_result(&req.journal_root, &req.import_id);
        assert_eq!(projection.status, ProjectionStatus::Unconfirmed);
        assert_eq!(projection.error_stage.as_deref(), Some("interrupted"));
    }
}
