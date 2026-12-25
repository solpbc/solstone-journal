// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use solstone_core_processing_record::{is_failure_exhausted, vocab};

use crate::DataState;

const ANALYZING_STALE_SECONDS: i64 = 1_800;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MarkerVerdict {
    ChunksWin,
    None,
    Corrupt,
    Stale,
    Active,
}

pub fn derive_modality_state(
    segment_path: &Path,
    modality: &str,
    has_chunks: bool,
    has_jsonl: bool,
    has_raw: bool,
    record: Option<&Value>,
    now: Timestamp,
) -> DataState {
    let marker_path = segment_path.join(format!(".analyzing_{modality}"));
    let failed_path = segment_path.join(format!(".analyze_failed_{modality}"));
    let marker = classify_marker(&marker_path, has_chunks, now);

    if record.and_then(|record| record.get("state").and_then(Value::as_str))
        == Some(vocab::STATE_FAILED)
    {
        return if record.is_some_and(is_failure_exhausted) {
            DataState::FailedFinal
        } else {
            DataState::Failed
        };
    }
    if marker == MarkerVerdict::ChunksWin {
        return DataState::Analyzed;
    }
    if record.and_then(|record| record.get("state").and_then(Value::as_str))
        == Some(vocab::STATE_EMPTY)
    {
        return DataState::Empty;
    }
    if matches!(marker, MarkerVerdict::Corrupt | MarkerVerdict::Stale) {
        return DataState::Failed;
    }
    if marker == MarkerVerdict::Active {
        return DataState::Analyzing;
    }
    if failed_path.is_file() {
        return DataState::Failed;
    }
    if has_jsonl || has_raw {
        return DataState::Pending;
    }
    DataState::Absent
}

/// Whether an analysis run asked for from the page is going now.
pub(crate) fn analysis_is_running(segment_path: &Path, modality: &str, now: Timestamp) -> bool {
    let marker = segment_path.join(format!(".analyzing_{modality}"));
    classify_marker(&marker, false, now) == MarkerVerdict::Active
}

fn classify_marker(marker_path: &Path, has_chunks: bool, now: Timestamp) -> MarkerVerdict {
    if has_chunks {
        return MarkerVerdict::ChunksWin;
    }
    if !marker_path.is_file() {
        return MarkerVerdict::None;
    }
    let Ok(contents) = fs::read_to_string(marker_path) else {
        return MarkerVerdict::Corrupt;
    };
    let Ok(Value::Object(_)) = serde_json::from_str::<Value>(&contents) else {
        return MarkerVerdict::Corrupt;
    };
    marker_verdict_from_modified(
        fs::metadata(marker_path).and_then(|metadata| metadata.modified()),
        now,
    )
}

fn marker_verdict_from_modified(
    modified: Result<SystemTime, io::Error>,
    now: Timestamp,
) -> MarkerVerdict {
    let age = modified
        .ok()
        .and_then(|modified| Timestamp::try_from(modified).ok())
        .map_or(SignedDuration::ZERO, |modified| {
            now.duration_since(modified)
        });
    if age > SignedDuration::from_secs(ANALYZING_STALE_SECONDS) {
        MarkerVerdict::Stale
    } else {
        MarkerVerdict::Active
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use jiff::Timestamp;

    use super::{MarkerVerdict, marker_verdict_from_modified};

    #[test]
    fn unreadable_marker_metadata_keeps_a_valid_marker_active() {
        assert_eq!(
            marker_verdict_from_modified(
                Err(io::Error::other("metadata unavailable")),
                Timestamp::now(),
            ),
            MarkerVerdict::Active
        );
    }

    #[test]
    fn modality_state_distinguishes_final_and_retryable_failures() {
        use std::path::Path;

        use serde_json::json;

        use super::derive_modality_state;
        use crate::DataState;

        let dummy = Path::new("/dummy");
        let now = Timestamp::now();

        for reason in ["server_not_ready", "no_port"] {
            for attempts in [3, 1000] {
                let record = json!({"state":"failed","handler":"transcribe",
                    "reason_code":reason,"attempts":attempts});
                assert_eq!(
                    derive_modality_state(dummy, "audio", true, true, true, Some(&record), now),
                    DataState::Failed
                );
            }
        }

        for (attempts, expected) in [
            (0, DataState::Failed),
            (2, DataState::Failed),
            (3, DataState::FailedFinal),
        ] {
            let record = json!({"state":"failed","handler":"transcribe",
                "reason_code":"hosted_transcribe_backpressure","attempts":attempts});
            assert_eq!(
                derive_modality_state(dummy, "audio", true, true, true, Some(&record), now),
                expected
            );
        }

        let no_audio_stream = json!({
            "state": "failed",
            "reason_code": "no_audio_stream",
            "handler": "transcribe",
            "attempts": 1,
        });
        assert_eq!(
            derive_modality_state(
                dummy,
                "audio",
                false,
                true,
                true,
                Some(&no_audio_stream),
                now
            ),
            DataState::FailedFinal
        );

        let decode_transient_attempt1 = json!({
            "state": "failed",
            "reason_code": "decode_transient",
            "handler": "transcribe",
            "attempts": 1,
        });
        assert_eq!(
            derive_modality_state(
                dummy,
                "audio",
                false,
                true,
                true,
                Some(&decode_transient_attempt1),
                now
            ),
            DataState::Failed
        );

        let decode_transient_attempt3 = json!({
            "state": "failed",
            "reason_code": "decode_transient",
            "handler": "transcribe",
            "attempts": 3,
        });
        assert_eq!(
            derive_modality_state(
                dummy,
                "audio",
                false,
                true,
                true,
                Some(&decode_transient_attempt3),
                now
            ),
            DataState::FailedFinal
        );
    }
}
