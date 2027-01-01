// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a recording does while the hosted speech service says it is overloaded.
//!
//! The service answered, so the recording is fine and so is its route. That
//! answer adds no attempt, and nothing sends the recording again by itself for
//! [`REST`]. The rest reads only the answer already saved in the recording's own
//! record. It saves nothing, so it cannot extend itself.

use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use solstone_core_processing_record::{read_processing_record_header, vocab};

use crate::TranscribeError;

/// The hosted service answered a transcription with 429, 503 or 504.
pub(crate) const REASON: &str = "hosted_transcribe_backpressure";

/// The least time between automatic sends of one recording after an overload.
const REST: SignedDuration = SignedDuration::from_mins(5);

/// The attempt count to save with a failure that isn't the recording's: an
/// overload, or a Parakeet that isn't up yet. It never exhausts a recording
/// that still had tries, and never gives tries back to one that is held.
pub(crate) fn attempts_after(prior: i64, held: bool) -> i64 {
    if held {
        prior.max(vocab::FAILED_ATTEMPT_BOUND)
    } else {
        prior.min(vocab::FAILED_ATTEMPT_BOUND - 1)
    }
}

pub(crate) fn still_waiting() -> TranscribeError {
    TranscribeError::ConfidentialDeferred {
        reason: REASON.to_owned(),
        detail: "the hosted speech service was overloaded less than five minutes ago".into(),
    }
}

/// Whether an attempt nobody asked for should leave this recording alone for now.
pub(crate) fn is_resting(
    journal: &Path,
    audio: &Path,
    input_size: u64,
    input_sha256: Option<&str>,
    now: Timestamp,
) -> bool {
    let output = solstone_core_segment::glow::output(audio);
    let Some(record) = read_processing_record_header(&output) else {
        return false;
    };
    if record["schema"] != vocab::SCHEMA
        || record["handler"] != vocab::HANDLER_TRANSCRIBE
        || record["state"] != vocab::STATE_FAILED
        || record["reason_code"] != REASON
        || !same_input(&record, input_size, input_sha256)
    {
        return false;
    }
    let Some(answered) = record["attempted_at"]
        .as_str()
        .and_then(|at| at.parse::<Timestamp>().ok())
    else {
        return false;
    };
    let age = now.duration_since(answered);
    if age.is_negative() || age >= REST {
        return false;
    }
    !day_asked_between(journal, audio, answered, now)
}

fn same_input(record: &Value, input_size: u64, input_sha256: Option<&str>) -> bool {
    match (record["input_sha256"].as_str(), input_sha256) {
        (Some(saved), Some(current)) => saved == current,
        _ => record["input_size"].as_u64() == Some(input_size),
    }
}

/// Whether the owner asked for this recording's day after the service answered.
/// A request dated in the future would otherwise lift every rest until then.
fn day_asked_between(journal: &Path, audio: &Path, answered: Timestamp, now: Timestamp) -> bool {
    let Some(day) = crate::stage::day_from_path(audio) else {
        return false;
    };
    solstone_core_system::work_intent::read(journal)
        .ok()
        .and_then(|days| days.get(&day)?.asked_at_ms)
        .is_some_and(|asked| asked > answered.as_millisecond() && asked <= now.as_millisecond())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;
    use solstone_core_journal_io::durability::{ArtifactId, artifact};

    use super::*;

    const SHA: &str = "aa";

    struct Fixture {
        _root: tempfile::TempDir,
        journal: PathBuf,
        audio: PathBuf,
        answered: Timestamp,
    }

    impl Fixture {
        fn new(change: impl FnOnce(&mut Value)) -> Self {
            let root = tempfile::tempdir().unwrap();
            let journal = root.path().to_path_buf();
            let segment = journal
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("120000_60");
            std::fs::create_dir_all(&segment).unwrap();
            let audio = segment.join("audio.wav");
            let mut record = json!({
                "schema": vocab::SCHEMA, "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_FAILED, "reason_code": REASON, "attempts": 0,
                "input_size": 5, "input_sha256": SHA, "attempted_at": "2026-08-12T12:00:00Z"
            });
            change(&mut record);
            std::fs::write(
                audio.with_extension("jsonl"),
                format!("{}\n", json!({"_solstone_processing": record})),
            )
            .unwrap();
            Self {
                _root: root,
                journal,
                audio,
                answered: "2026-08-12T12:00:00Z".parse().unwrap(),
            }
        }

        fn rests_after(&self, milliseconds: i64) -> bool {
            let now = self.answered + SignedDuration::from_millis(milliseconds);
            is_resting(&self.journal, &self.audio, 5, Some(SHA), now)
        }

        fn ask_for_the_day(&self, milliseconds_after_the_answer: i64) {
            solstone_core_system::work_intent::register(&self.journal, "20260812", false).unwrap();
            let path = self.journal.join(artifact(ArtifactId::WorkIntent).path);
            let mut store: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            store["days"]["20260812"]["asked_at_ms"] =
                json!(self.answered.as_millisecond() + milliseconds_after_the_answer);
            std::fs::write(&path, store.to_string()).unwrap();
        }
    }

    #[test]
    fn an_overload_never_moves_a_recording_across_the_held_line() {
        for (prior, held, expected) in [
            (0, false, 0),
            (1, false, 1),
            (2, false, 2),
            // A local wait can pass the bound and stay eligible.
            (3, false, 2),
            (1000, false, 2),
            // Damaged audio is held after one failure.
            (1, true, 3),
            (3, true, 3),
            (7, true, 7),
        ] {
            assert_eq!(attempts_after(prior, held), expected, "{prior} held={held}");
        }
    }

    #[test]
    fn the_rest_lasts_five_minutes_from_the_answer() {
        let fixture = Fixture::new(|_| {});
        for (milliseconds, rests) in [
            (-1, false),
            (0, true),
            (299_999, true),
            (300_000, false),
            (86_400_000, false),
        ] {
            assert_eq!(
                fixture.rests_after(milliseconds),
                rests,
                "{milliseconds} ms"
            );
        }
    }

    #[test]
    fn only_the_saved_overload_of_the_same_recording_rests() {
        for (field, value) in [
            ("schema", json!("solstone.processing.v0")),
            ("handler", json!("describe")),
            ("state", json!("analyzed")),
            ("reason_code", json!("hosted_transcribe_unreachable")),
            ("reason_code", json!("local_endpoint_unreachable")),
            ("input_sha256", json!("bb")),
            ("attempted_at", json!("not a time")),
            ("attempted_at", Value::Null),
        ] {
            let fixture = Fixture::new(|record| record[field] = value.clone());
            assert!(!fixture.rests_after(1_000), "{field}={value}");
        }
        // Without a saved digest, or on a phone, the size decides.
        let fixture = Fixture::new(|record| record["input_sha256"] = Value::Null);
        assert!(fixture.rests_after(1_000));
        let now = fixture.answered + SignedDuration::from_secs(1);
        assert!(!is_resting(
            &fixture.journal,
            &fixture.audio,
            6,
            Some(SHA),
            now
        ));
        assert!(is_resting(&fixture.journal, &fixture.audio, 5, None, now));
        assert!(!is_resting(&fixture.journal, &fixture.audio, 6, None, now));
    }

    #[test]
    fn only_a_day_request_made_since_the_answer_lifts_the_rest() {
        for (asked, rests) in [(-1, true), (0, true), (1, false), (10_000, false)] {
            let fixture = Fixture::new(|_| {});
            fixture.ask_for_the_day(asked);
            assert_eq!(fixture.rests_after(10_000), rests, "asked {asked} ms after");
        }
        // A clock that was ahead must not send on every pass until it is reached.
        let fixture = Fixture::new(|_| {});
        fixture.ask_for_the_day(10_001);
        assert!(fixture.rests_after(10_000));
        // A store that cannot be read proves no request.
        std::fs::write(
            fixture.journal.join(artifact(ArtifactId::WorkIntent).path),
            "{",
        )
        .unwrap();
        assert!(fixture.rests_after(10_000));
    }
}
