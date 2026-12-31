// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The fingerprint of one
//! recording's speaker evidence. Generated words are shown as stored: a change
//! to who spoke regenerates them rather than hiding them.

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

/// Keys earlier development builds wrote beside generated words. They carry
/// no words of their own and never leave the journal.
const LEGACY_BOOKKEEPING: [&str; 2] = ["_speech_inputs", "_heard_owner"];

/// Whether `key` is bookkeeping an earlier development build wrote beside
/// generated words.
fn is_bookkeeping_key(key: &str) -> bool {
    LEGACY_BOOKKEEPING.contains(&key)
}

/// Drop that bookkeeping from a generated record and from each of its
/// participation entries.
pub fn strip_bookkeeping(row: &mut Map<String, Value>) {
    row.retain(|key, _| !is_bookkeeping_key(key));
    if let Some(parts) = row.get_mut("participation").and_then(Value::as_array_mut) {
        for part in parts.iter_mut().filter_map(Value::as_object_mut) {
            part.retain(|key, _| !is_bookkeeping_key(key));
        }
    }
}

/// The fingerprint of one recording's speaker evidence, keyed by where it
/// sits in the journal. Any byte change to its speaker label file, the
/// owner's line answers or its voice-bearing audio changes it. `None` when
/// the recording cannot be read.
pub fn segment_version(root: &Path, dir: &Path) -> Option<String> {
    let key = super::who_spoke::relative_segment_path(root, dir)?
        .to_str()?
        .replace('\\', "/");
    let mut digest = Sha256::new();
    digest.update(b"matched-speech-v1\0");
    if let Some(version) = super::who_spoke::derivation_version(dir).ok()? {
        digest.update(key.as_bytes());
        digest.update([0]);
        digest.update(version.as_bytes());
    }
    Some(format!("{:x}", digest.finalize()))
}

#[cfg(test)]
mod tests {
    /// Where each folder sits under the journal. Windows spells the same folder
    /// with and without its verbatim prefix depending on how it was found, so
    /// tests compare places rather than raw paths.
    fn places(dirs: &[PathBuf]) -> Vec<String> {
        dirs.iter()
            .map(|dir| solstone_core_journal_io::paths::segment_origin(dir))
            .collect()
    }

    fn found_places(found: ActivitySegment) -> Option<Vec<String>> {
        match found {
            ActivitySegment::Folders(dirs) => Some(places(&dirs)),
            _ => None,
        }
    }

    use super::*;
    use serde_json::json;
    use solstone_core_segment::activity::{
        ActivitySegment, activity_recordings, activity_segment, activity_segment_dir,
        named_stream_recordings,
    };
    use std::path::PathBuf;

    fn recording(root: &Path, rel: &str, labels: &Value) -> PathBuf {
        let dir = root.join("chronicle/20261204").join(rel);
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        std::fs::write(
            dir.join("audio.jsonl"),
            r#"{"start":"00:00:00","text":"Hello"}"#,
        )
        .unwrap();
        std::fs::write(dir.join("talents/speaker_labels.json"), labels.to_string()).unwrap();
        dir
    }

    fn meeting(segments: &[&str]) -> Map<String, Value> {
        json!({
            "activity":"meeting",
            "segments":segments,
            "title":"Call with the guest",
            "story":{"talent":"conversation","body":"A guest promised to call"},
            "participation":[{"source":"voice","name":"guest"}]
        })
        .as_object()
        .unwrap()
        .clone()
    }

    fn labels() -> Value {
        json!({"labels":[{"sentence_id":1,"speaker":"guest","method":"acoustic","confidence":"high"}]})
    }

    /// A permission check a superuser passes anyway cannot fail, so the test
    /// says it was skipped where the run's log shows it: straight to the
    /// process's stderr, which the test harness does not capture.
    #[cfg(unix)]
    fn skipped_as_superuser(test: &str) {
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr(),
            "SKIPPED {test}: running with permission to list any folder, so the unreadable case is not exercised"
        );
    }

    #[test]
    fn legacy_bookkeeping_is_stripped_from_a_record_and_its_participants() {
        let mut row = json!({
            "title":"Call",
            "_speech_inputs":{"title":"abc","_heard_owner":true},
            "_heard_owner":true,
            "participation":[{"name":"guest","_speech_inputs":"abc"},"not an object"]
        })
        .as_object()
        .unwrap()
        .clone();
        strip_bookkeeping(&mut row);
        assert_eq!(
            Value::Object(row),
            json!({"title":"Call","participation":[{"name":"guest"},"not an object"]})
        );
        assert!(!is_bookkeeping_key("_source_body"));
    }

    #[test]
    fn any_change_to_a_recordings_speaker_evidence_changes_its_version() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path(), "watch/090000_300", &labels());
        let archive = |name| {
            let mut zip =
                zip::ZipWriter::new(std::fs::File::create(dir.join("audio.npz")).unwrap());
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.finish().unwrap();
        };
        archive("encoder.npy");
        let before = segment_version(root.path(), &dir);
        assert!(before.is_some());
        assert_eq!(segment_version(root.path(), &dir), before);
        // The encoder replaced at the same path and size.
        let archive_len = std::fs::metadata(dir.join("audio.npz")).unwrap().len();
        archive("retired.npy");
        assert_eq!(
            std::fs::metadata(dir.join("audio.npz")).unwrap().len(),
            archive_len
        );
        let retired = segment_version(root.path(), &dir);
        assert_ne!(retired, before);
        // A metadata-only rewrite of the label file.
        let mut rewritten = labels();
        rewritten["attribution_policy"] = json!(2);
        std::fs::write(
            dir.join("talents/speaker_labels.json"),
            rewritten.to_string(),
        )
        .unwrap();
        assert_ne!(segment_version(root.path(), &dir), retired);
        // A folder outside the journal has no place in it.
        let outside = tempfile::tempdir().unwrap();
        assert_eq!(segment_version(outside.path(), &dir), None);
    }

    #[test]
    fn an_activity_naming_no_stream_finds_its_recording_in_a_named_stream() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path(), "phone/090000_300", &labels());
        let row = meeting(&["090000_300"]);
        assert_eq!(
            activity_segment_dir(root.path(), "20261204", &row, "090000_300"),
            ActivitySegment::Folders(vec![dir.clone()])
        );
        assert_eq!(
            activity_recordings(root.path(), "20261204", &row),
            Some(vec![dir])
        );
    }

    #[test]
    fn a_recording_directly_under_the_day_reads_as_before() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path(), "090000_300", &labels());
        // The same key in a named stream does not displace the day's own folder.
        recording(root.path(), "phone/090000_300", &labels());
        let row = meeting(&["090000_300"]);
        assert_eq!(
            found_places(activity_segment_dir(
                root.path(),
                "20261204",
                &row,
                "090000_300"
            )),
            Some(places(std::slice::from_ref(&dir)))
        );
        let found = activity_recordings(root.path(), "20261204", &row);
        assert_eq!(
            found.as_deref().map(places),
            Some(places(std::slice::from_ref(&dir)))
        );

        // Nor does a stream folder that cannot be listed.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let other = root.path().join("chronicle/20261204/phone");
            std::fs::set_permissions(&other, std::fs::Permissions::from_mode(0o000)).unwrap();
            // Permissions do not bind a superuser; the check needs a real failure.
            let listable = std::fs::read_dir(&other).is_ok();
            let after = activity_recordings(root.path(), "20261204", &row);
            std::fs::set_permissions(&other, std::fs::Permissions::from_mode(0o755)).unwrap();
            if listable {
                skipped_as_superuser("a_recording_directly_under_the_day_reads_as_before");
            } else {
                assert_eq!(after, found);
            }
        }
    }

    #[test]
    fn a_key_in_two_named_streams_reads_both_and_never_a_body_window() {
        let root = tempfile::tempdir().unwrap();
        let laptop = recording(root.path(), "laptop/090000_300", &labels());
        let phone = recording(root.path(), "phone/090000_300", &labels());
        let summary = recording(root.path(), "phone/090000_300_summary", &labels());
        // A body window and a Strava tile sort first by name and hold the same key.
        for (rel, file) in [
            ("import.apple_health/090000_300", "body.jsonl"),
            ("import.strava/090000_300", "workout.json"),
        ] {
            let other = root.path().join("chronicle/20261204").join(rel);
            std::fs::create_dir_all(&other).unwrap();
            std::fs::write(other.join(file), "{}\n").unwrap();
        }
        let row = meeting(&["090000_300"]);
        let all = vec![laptop.clone(), phone, summary];
        assert_eq!(
            found_places(activity_segment_dir(
                root.path(),
                "20261204",
                &row,
                "090000_300"
            )),
            Some(places(&all))
        );
        assert_eq!(
            places(&named_stream_recordings(
                root.path(),
                "20261204",
                "090000_300"
            )),
            places(&all)
        );
        // A row that names its stream reads only that stream.
        let mut named = row.clone();
        named.insert("stream".into(), json!("laptop"));
        assert_eq!(
            activity_recordings(root.path(), "20261204", &named)
                .as_deref()
                .map(places),
            Some(places(&[laptop]))
        );
    }

    #[test]
    fn each_key_of_a_row_reads_its_own_folder() {
        let root = tempfile::tempdir().unwrap();
        let direct = recording(root.path(), "090000_300", &labels());
        let named = recording(root.path(), "phone/090500_300", &labels());
        let row = meeting(&["090000_300", "090500_300"]);
        assert_eq!(
            activity_recordings(root.path(), "20261204", &row)
                .as_deref()
                .map(places),
            Some(places(&[direct, named]))
        );
    }

    #[test]
    fn a_key_no_folder_holds_has_no_recording() {
        let root = tempfile::tempdir().unwrap();
        let present = recording(root.path(), "phone/090000_300", &labels());
        for row in [
            meeting(&["093000_300"]),
            meeting(&["090000_300", "093000_300"]),
        ] {
            assert_eq!(
                activity_segment_dir(root.path(), "20261204", &row, "093000_300"),
                ActivitySegment::NoEvidence
            );
        }
        // Nor one whose named stream no longer holds it, or is not there at all.
        let mut named = meeting(&["093000_300"]);
        for stream in ["phone", "tablet"] {
            named.insert("stream".into(), json!(stream));
            assert_eq!(
                activity_recordings(root.path(), "20261204", &named),
                Some(Vec::new())
            );
        }
        // Nor a day with no recordings at all.
        let row = meeting(&["090000_300"]);
        assert_eq!(
            activity_recordings(root.path(), "20261203", &row),
            Some(Vec::new())
        );
        // A body record has no recording.
        let mut body = row.clone();
        body.insert(
            "source".into(),
            json!(solstone_core_format::content::BODY_RECORD_SOURCE),
        );
        assert_eq!(
            activity_segment(root.path(), "20261204", &body, "090000_300"),
            ActivitySegment::NoEvidence
        );
        assert_eq!(
            activity_recordings(root.path(), "20261204", &body),
            Some(Vec::new())
        );

        // A removed recording is still a folder, read as before.
        std::fs::remove_dir_all(&present).unwrap();
        std::fs::create_dir_all(&present).unwrap();
        std::fs::write(present.join("tombstone.json"), "{}").unwrap();
        assert_eq!(
            activity_segment_dir(root.path(), "20261204", &row, "090000_300"),
            ActivitySegment::Folders(vec![present])
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_day_whose_streams_cannot_be_listed_is_unreadable() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        recording(root.path(), "phone/090000_300", &labels());
        recording(root.path(), "laptop/091000_300", &labels());
        let stream = root.path().join("chronicle/20261204/laptop");
        std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Permissions do not bind a superuser; the check needs a real failure.
        let listable = std::fs::read_dir(&stream).is_ok();
        let row = meeting(&["090000_300"]);
        let found = activity_segment_dir(root.path(), "20261204", &row, "090000_300");
        let all = activity_recordings(root.path(), "20261204", &row);
        std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o755)).unwrap();
        if listable {
            skipped_as_superuser("a_day_whose_streams_cannot_be_listed_is_unreadable");
            return;
        }
        assert_eq!(found, ActivitySegment::Unreadable);
        assert_eq!(all, None);
    }

    #[cfg(unix)]
    #[test]
    fn a_named_stream_that_cannot_be_listed_is_unreadable() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        recording(root.path(), "phone/091000_300", &labels());
        let mut row = meeting(&["090000_300"]);
        row.insert("stream".into(), json!("phone"));
        let stream = root.path().join("chronicle/20261204/phone");
        std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Permissions do not bind a superuser; the check needs a real failure.
        let listable = std::fs::read_dir(&stream).is_ok();
        let found = activity_segment_dir(root.path(), "20261204", &row, "090000_300");
        std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o755)).unwrap();
        if listable {
            skipped_as_superuser("a_named_stream_that_cannot_be_listed_is_unreadable");
            return;
        }
        assert_eq!(found, ActivitySegment::Unreadable);
    }
}
