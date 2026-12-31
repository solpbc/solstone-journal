// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The speech view: who an activity's talents are told spoke each line.
//!
//! An activity's talents read its recordings with speakers named by voice.
//! The view is a digest of exactly what that naming says, line by line: the
//! entity each named line reads as, the owner's own lines included. It is
//! kept beside the activity's input fingerprint, so a change to who spoke
//! makes the activity's words out of date and they are written again. Only
//! a change to a name the talents read changes it: a label file's metadata,
//! a suggestion or a stub does not, and neither does a display name.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::VoiceNames;

/// The digest of who an activity's talents are told spoke each line of its
/// recordings, named by `voices` as the talent transcript names them. `None`
/// when no recording of the activity holds speech. A read that fails is an
/// error: a recording folder that can't be listed, or a labels file or
/// owner's answers that can't be read. A malformed file names no one, which
/// is a view like any other.
pub fn speech_view(
    journal: &Path,
    day: &str,
    activity: &Map<String, Value>,
    voices: &VoiceNames,
) -> io::Result<Option<String>> {
    let located = solstone_core_segment::activity::activity_recordings(journal, day, activity)
        .ok_or_else(|| io::Error::other("an activity recording can't be read"))?;
    if located.is_empty() {
        return Ok(None);
    }
    // Each key reads the one recording the talent transcript reads for it,
    // even where a record naming no stream finds the key in several streams.
    let stream = activity.get("stream").and_then(Value::as_str);
    let mut recordings = Vec::new();
    let keys = activity.get("segments").and_then(Value::as_array);
    for key in keys.into_iter().flatten().filter_map(Value::as_str) {
        let (segment, unread) = crate::find_segment(journal, day, key, stream);
        if unread {
            return Err(io::Error::other("a recordings folder can't be read"));
        }
        recordings.extend(segment.map(|segment| segment.path));
    }
    let mut digest = Sha256::new();
    digest.update(b"speech-view-v1\0");
    let mut speech = false;
    for dir in recordings {
        let Some(source) = crate::speaker_coordinates::speaker_label_source_or_io_error(&dir)?.0
        else {
            continue;
        };
        speech = true;
        let who = crate::who_spoke::load_who_spoke_or_io_error(&dir, Some(&source))?;
        let lines = who
            .rows
            .iter()
            .filter_map(|row| {
                let line = row.get("sentence_id")?.as_i64()?;
                Some((line, voices.named_id(row)?))
            })
            .collect::<BTreeMap<_, _>>();
        let place = solstone_core_journal_io::paths::segment_origin(&dir);
        for part in [place.as_str(), source.as_str()] {
            digest.update(part.as_bytes());
            digest.update([0]);
        }
        for (line, speaker) in lines {
            digest.update(line.to_le_bytes());
            // The owner's lines read as the owner, whatever entity holds that place.
            if speaker == voices.principal {
                digest.update([1]);
            } else {
                digest.update([2]);
                digest.update(speaker.as_bytes());
            }
            digest.update([0]);
        }
        digest.update([0xff]);
    }
    Ok(speech.then(|| format!("{:x}", digest.finalize())))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use serde_json::json;
    use solstone_core_speaker_id::owner_line_labels::{
        LineFingerprint, OwnerLineEntry, encode_owner_line_labels, owner_line_labels_path,
    };

    use super::*;

    const DAY: &str = "20261204";
    const KEY: &str = "090000_300";
    const LINES: [&str; 3] = [
        r#"{"start":"00:00:01","speaker":1,"sentence_id":1,"text":"Let us begin"}"#,
        r#"{"start":"00:00:02","speaker":2,"sentence_id":2,"text":"I will send it"}"#,
        r#"{"start":"00:00:03","speaker":3,"sentence_id":3,"text":"Sounds good"}"#,
    ];

    fn voices() -> VoiceNames {
        VoiceNames {
            principal: "owner".into(),
            owner_voice_confirmed: true,
            people: [
                ("ada".to_owned(), "Ada".to_owned()),
                ("pat".to_owned(), "Pat".to_owned()),
            ]
            .into(),
            owner_name: None,
        }
    }

    fn row(line: i64, speaker: &str, method: &str) -> Value {
        json!({"sentence_id": line, "speaker": speaker, "method": method, "confidence": "high", "attribution_policy": 2})
    }

    /// Ada matched on line 1 by voice, the owner heard on line 2, and no
    /// one named on line 3.
    fn labels() -> Value {
        json!({"labels": [row(1, "ada", "acoustic"), row(2, "owner", "owner_centroid")]})
    }

    fn recording(root: &Path) -> PathBuf {
        let dir = root.join("chronicle").join(DAY).join("phone").join(KEY);
        fs::create_dir_all(dir.join("talents")).unwrap();
        fs::write(dir.join("audio.jsonl"), LINES.join("\n") + "\n").unwrap();
        write_labels(&dir, &labels());
        dir
    }

    fn write_labels(dir: &Path, labels: &Value) {
        fs::write(dir.join("talents/speaker_labels.json"), labels.to_string()).unwrap();
    }

    fn meeting() -> Map<String, Value> {
        json!({"activity": "meeting", "stream": "phone", "segments": [KEY]})
            .as_object()
            .unwrap()
            .clone()
    }

    fn view(root: &Path) -> io::Result<Option<String>> {
        speech_view(root, DAY, &meeting(), &voices())
    }

    fn answer(dir: &Path, line: usize, speaker: Option<&str>) {
        let Value::Object(record) = serde_json::from_str(LINES[line - 1]).unwrap() else {
            unreachable!()
        };
        let entry = OwnerLineEntry {
            source: "audio".into(),
            sentence_id: line as i64,
            fingerprint: LineFingerprint::of_record(&record),
            speaker: speaker.map(str::to_owned),
            set_at: "2026-12-04T12:00:00Z".into(),
        };
        fs::write(
            owner_line_labels_path(dir),
            encode_owner_line_labels(&[entry]),
        )
        .unwrap();
    }

    #[test]
    fn a_key_in_two_streams_reads_only_the_recording_the_transcript_reads() {
        let root = tempfile::tempdir().unwrap();
        let read = recording(root.path());
        let other = root.path().join("chronicle").join(DAY).join("zz").join(KEY);
        fs::create_dir_all(other.join("talents")).unwrap();
        fs::write(other.join("audio.jsonl"), LINES.join("\n") + "\n").unwrap();
        write_labels(&other, &labels());
        let mut streamless = meeting();
        streamless.remove("stream");
        let view = || speech_view(root.path(), DAY, &streamless, &voices()).unwrap();
        let before = view();
        assert!(before.is_some());
        let reassigned = json!({"labels": [row(1, "pat", "acoustic")]});
        write_labels(&other, &reassigned);
        assert_eq!(
            view(),
            before,
            "the transcript never reads the second stream"
        );
        write_labels(&read, &reassigned);
        assert_ne!(view(), before);
    }

    #[test]
    fn metadata_suggestions_and_stubs_leave_the_view_unchanged() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path());
        let before = view(root.path()).unwrap();
        assert!(before.is_some());
        // A metadata-only rewrite of the label file.
        let mut rewritten = labels();
        rewritten["generated_at"] = json!("2026-12-05T08:00:00Z");
        rewritten["labels"][0]["similarity"] = json!(0.91);
        write_labels(&dir, &rewritten);
        assert_eq!(view(root.path()).unwrap(), before);
        // A suggestion on a line nobody was named on.
        let mut suggested = labels();
        suggested["labels"]
            .as_array_mut()
            .unwrap()
            .push(json!({"sentence_id": 3, "candidate": "pat", "method": "acoustic", "confidence": "medium", "attribution_policy": 2}));
        write_labels(&dir, &suggested);
        assert_eq!(view(root.path()).unwrap(), before);
        // A row for a line, saying nothing.
        let mut bare = labels();
        bare["labels"]
            .as_array_mut()
            .unwrap()
            .push(json!({"sentence_id": 3}));
        write_labels(&dir, &bare);
        assert_eq!(view(root.path()).unwrap(), before);
        // A display name the people know Ada by.
        let mut renamed = voices();
        renamed.people.insert("ada".into(), "Ada Lovelace".into());
        assert_eq!(
            speech_view(root.path(), DAY, &meeting(), &renamed).unwrap(),
            before
        );
    }

    #[test]
    fn a_rendered_name_added_removed_or_reassigned_changes_the_view() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path());
        let before = view(root.path()).unwrap();
        let mut seen = vec![before.clone()];
        // Line 1 demoted to a suggestion: Ada's name is removed.
        let mut demoted = labels();
        demoted["labels"][0] = json!({"sentence_id": 1, "candidate": "ada", "method": "acoustic", "confidence": "medium", "attribution_policy": 2});
        write_labels(&dir, &demoted);
        seen.push(view(root.path()).unwrap());
        // Line 1 reassigned to Pat.
        let mut reassigned = labels();
        reassigned["labels"][0] = row(1, "pat", "acoustic");
        write_labels(&dir, &reassigned);
        seen.push(view(root.path()).unwrap());
        // A name added: Pat on line 3.
        let mut added = labels();
        added["labels"]
            .as_array_mut()
            .unwrap()
            .push(row(3, "pat", "acoustic"));
        write_labels(&dir, &added);
        seen.push(view(root.path()).unwrap());
        // The owner's own answer moves line 2 from the owner to Pat.
        write_labels(&dir, &labels());
        answer(&dir, 2, Some("pat"));
        seen.push(view(root.path()).unwrap());
        let distinct = seen.iter().collect::<std::collections::BTreeSet<_>>();
        assert_eq!(distinct.len(), seen.len(), "{seen:?}");
    }

    #[test]
    fn a_transcript_change_changes_the_view_only_through_the_names_it_unbinds() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path());
        // Labels bound to the transcript's exact bytes.
        let transcript = fs::read(dir.join("audio.jsonl")).unwrap();
        let mut bound = labels();
        bound["source_sha256"] = json!(format!("{:x}", Sha256::digest(&transcript)));
        write_labels(&dir, &bound);
        let before = view(root.path()).unwrap();
        assert_eq!(before, {
            write_labels(&dir, &labels());
            view(root.path()).unwrap()
        });
        // A text-only rewrite under labels that aren't bound to the bytes.
        fs::write(
            dir.join("audio.jsonl"),
            LINES.join("\n").replace("send", "email") + "\n",
        )
        .unwrap();
        assert_eq!(view(root.path()).unwrap(), before);
        // The same rewrite under bound labels unbinds them: no one is named.
        write_labels(&dir, &bound);
        assert_ne!(view(root.path()).unwrap(), before);
    }

    #[test]
    fn an_activity_with_no_speech_has_no_view_and_one_with_no_names_has_one() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path());
        let screen = root
            .path()
            .join("chronicle")
            .join(DAY)
            .join("phone/100000_300");
        fs::create_dir_all(&screen).unwrap();
        fs::write(screen.join("screen.jsonl"), "{}\n").unwrap();
        let mut row = meeting();
        row.insert("segments".into(), json!(["100000_300"]));
        assert_eq!(
            speech_view(root.path(), DAY, &row, &voices()).unwrap(),
            None
        );
        fs::remove_file(dir.join("talents/speaker_labels.json")).unwrap();
        let unnamed = view(root.path()).unwrap();
        assert!(unnamed.is_some());
        // A stub, written when attribution skips a recording, names no one.
        solstone_core_speaker_id::labels::write_stub_labels_checked(&dir, "no_embeddings", &|| {
            Ok(())
        })
        .unwrap();
        assert!(dir.join("talents/speaker_labels.json").is_file());
        assert_eq!(view(root.path()).unwrap(), unnamed);
        // Nor does a malformed labels file.
        fs::write(dir.join("talents/speaker_labels.json"), "{").unwrap();
        assert_eq!(view(root.path()).unwrap(), unnamed);
    }

    #[test]
    fn a_labels_or_answers_read_that_fails_is_an_error() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path());
        let before = view(root.path()).unwrap();
        crate::who_spoke::LABELS_UNREADABLE.set(true);
        let failed = view(root.path());
        crate::who_spoke::LABELS_UNREADABLE.set(false);
        assert!(failed.is_err());
        assert_eq!(view(root.path()).unwrap(), before);
        // An answers path that is a folder can't be read, by anyone.
        fs::create_dir_all(owner_line_labels_path(&dir)).unwrap();
        assert!(view(root.path()).is_err());
        // Malformed answers name no one on the segment: a view, not an error.
        fs::remove_dir(owner_line_labels_path(&dir)).unwrap();
        fs::write(owner_line_labels_path(&dir), "{").unwrap();
        let malformed = view(root.path()).unwrap();
        assert!(malformed.is_some());
        assert_ne!(malformed, before);
    }
}
