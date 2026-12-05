// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bind saved generated words to the speaker evidence their inputs could see.
//! The stamps are local. No voice vectors, source words or candidate names are stored.

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Private metadata on a generated artifact, minted only by the consuming writer.
pub const RECEIPT: &str = "_speech_inputs";
/// A receipt entry marking a generation whose input already named the owner
/// by voice before any label file did. Its words are proved only against the
/// complete evidence, label files included.
pub const HEARD_OWNER: &str = "_heard_owner";

/// Fingerprints of the voice-bearing sources a generation read. Non-speech
/// segments need no entry. An unreadable source cannot authorize a generation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpeechInputs {
    versions: BTreeMap<String, String>,
    /// Each recording's fingerprint with its speaker label files left out.
    unlabelled: BTreeMap<String, String>,
    unreadable: bool,
    legacy_risk: bool,
}

impl SpeechInputs {
    /// Compare a saved source digest without decoding label decisions. A
    /// digest match proves the complete source content is unchanged.
    pub fn segment_version(root: &Path, dir: &Path) -> Option<String> {
        Self::read_segment(root, dir, false).version()
    }

    pub fn segment(root: &Path, dir: &Path) -> Self {
        Self::read_segment(root, dir, true)
    }

    fn read_segment(root: &Path, dir: &Path, assess_risk: bool) -> Self {
        let mut result = Self::default();
        let Some(key) = super::who_spoke::relative_segment_path(root, dir).and_then(Path::to_str)
        else {
            result.unreadable = true;
            return result;
        };
        match super::who_spoke::derivation_version(dir, assess_risk) {
            Ok(Some(derivation)) => {
                let key = key.replace('\\', "/");
                result.legacy_risk = derivation.legacy_risk;
                if let Some(unlabelled) = derivation.unlabelled {
                    result.unlabelled.insert(key.clone(), unlabelled);
                }
                result.versions.insert(key, derivation.hash);
            }
            Ok(None) => {}
            Err(()) => result.unreadable = true,
        }
        result
    }

    pub fn extend(&mut self, other: Self) {
        self.unreadable |= other.unreadable;
        self.legacy_risk |= other.legacy_risk;
        self.versions.extend(other.versions);
        self.unlabelled.extend(other.unlabelled);
    }

    pub fn missing(&mut self) {
        self.unreadable = true;
    }

    pub fn version(&self) -> Option<String> {
        Self::digest(self, &self.versions)
    }

    /// The version these recordings had before any speaker was named in them,
    /// had they been read then. Words generated then saw no speaker's name.
    fn unlabelled_version(&self) -> Option<String> {
        if self.unlabelled.is_empty() {
            return None;
        }
        Self::digest(self, &self.unlabelled)
    }

    fn digest(&self, versions: &BTreeMap<String, String>) -> Option<String> {
        if self.unreadable {
            return None;
        }
        let mut digest = Sha256::new();
        digest.update(b"matched-speech-v1\0");
        for (key, value) in versions {
            digest.update(key.as_bytes());
            digest.update([0]);
            digest.update(value.as_bytes());
        }
        Some(format!("{:x}", digest.finalize()))
    }

    pub fn legacy_risk(&self) -> bool {
        self.unreadable || self.legacy_risk
    }

    pub fn voice_bearing(&self) -> bool {
        self.unreadable || !self.versions.is_empty()
    }

    /// The receipt binds both the evidence version and the exact output.
    /// Words written before attribution named anyone in these recordings, as
    /// Sense's are, saw no name it gave, so naming someone later leaves them
    /// standing. A changed recording, or a name the words were written from
    /// changing, still holds them.
    /// Not for a Sense record or any receipt map that may carry
    /// [`HEARD_OWNER`]: read those with [`Self::admits_field`].
    pub fn admits(&self, value: &Value, proof: Option<&Value>) -> bool {
        self.admits_heard(value, proof, false)
    }

    fn admits_heard(&self, value: &Value, proof: Option<&Value>, heard_owner: bool) -> bool {
        let Some(proof) = proof else {
            return !self.legacy_risk();
        };
        proof
            .as_str()
            .is_some_and(|saved| self.proving_version(saved, value, heard_owner).is_some())
    }

    /// The evidence version `saved` proves `value` against, if any.
    fn proving_version(&self, saved: &str, value: &Value, heard_owner: bool) -> Option<String> {
        [
            self.version(),
            (!heard_owner).then(|| self.unlabelled_version()).flatten(),
        ]
        .into_iter()
        .flatten()
        .find(|version| saved == Self::receipt(version, value))
    }

    /// The receipt for `new`, a value rewritten from `old` with no speaker
    /// input of its own, bound to the same evidence `proof` bound `old` to.
    /// `None` when `proof` does not admit `old`: the rewrite stays held too.
    pub fn reseal(
        &self,
        old: &Value,
        proof: &Value,
        new: &Value,
        receipts: &Map<String, Value>,
    ) -> Option<String> {
        self.proving_version(proof.as_str()?, old, heard_owner(receipts))
            .map(|version| Self::receipt(&version, new))
    }

    pub fn receipt(version: &str, value: &Value) -> String {
        let mut digest = Sha256::new();
        digest.update(version.as_bytes());
        digest.update(serde_json::to_vec(value).expect("a JSON value serializes"));
        format!("{:x}", digest.finalize())
    }

    pub fn admits_field(&self, fields: &Map<String, Value>, field: &str) -> bool {
        let receipts = fields.get(RECEIPT).and_then(Value::as_object);
        fields.get(field).is_some_and(|value| {
            self.admits_heard(
                value,
                receipts.and_then(|r| r.get(field)),
                receipts.is_some_and(heard_owner),
            )
        })
    }

    /// Redact only generated fields whose old speaker inputs cannot be proved.
    /// Use the same projection for composition, public sharing and edge indexing.
    pub fn project_activity(&self, row: &mut Map<String, Value>) {
        use solstone_core_format::content::activity_field_held;
        let own = row.get("source").and_then(Value::as_str) == Some("user");
        for field in [
            "story",
            "relations",
            "title",
            "description",
            "details",
            "topics",
        ] {
            if !(own && matches!(field, "title" | "description" | "details"))
                && !activity_field_held(row, field)
                && !self.admits_field(row, field)
            {
                row.remove(field);
            }
        }
        if activity_field_held(row, "participation") {
            return;
        }
        if let Some(parts) = row.get_mut("participation").and_then(Value::as_array_mut) {
            parts.retain(|part| {
                let Some(obj) = part.as_object() else {
                    return false;
                };
                if solstone_core_format::content::read_from_exchange(obj) {
                    return true;
                }
                if matches!(
                    obj.get("source").and_then(Value::as_str),
                    Some("screen" | "calendar" | "face" | "user")
                ) {
                    return true;
                }
                let mut unsealed = obj.clone();
                let proof = unsealed.remove(RECEIPT);
                self.admits(&Value::Object(unsealed), proof.as_ref())
            });
        }
    }

    pub fn for_activity(root: &Path, day: &str, row: &Map<String, Value>) -> Self {
        let mut result = Self::default();
        if Self::reads_no_recording(row) {
            return result;
        }
        // One reading of the day's streams serves every key of the row.
        let mut named = None;
        for key in row
            .get("segments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(key) = key.as_str() else {
                result.missing();
                continue;
            };
            match locate(root, day, row, key, &mut named) {
                ActivitySegment::Folders(dirs) => {
                    for dir in dirs {
                        result.extend(Self::segment(root, &dir));
                    }
                }
                ActivitySegment::NoEvidence => {}
                ActivitySegment::Unreadable => result.missing(),
            }
        }
        result
    }

    /// Where [`Self::for_activity`] reads one key's evidence from. A caller
    /// that weighs an activity segment by segment stays in step with the
    /// evidence its words were saved against.
    pub fn activity_segment(
        root: &Path,
        day: &str,
        row: &Map<String, Value>,
        key: &str,
    ) -> ActivitySegment {
        if Self::reads_no_recording(row) {
            return ActivitySegment::NoEvidence;
        }
        activity_segment_dir(root, day, row, key)
    }

    fn reads_no_recording(row: &Map<String, Value>) -> bool {
        solstone_core_format::content::is_body_record(row)
            || solstone_core_format::content::is_strava_reading(row)
    }
}

fn heard_owner(receipts: &Map<String, Value>) -> bool {
    receipts.get(HEARD_OWNER).and_then(Value::as_bool) == Some(true)
}

/// Where one segment key of an activity record lives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActivitySegment {
    /// The recording folders, sorted. One unless a record that names no
    /// stream finds the key in several streams. A folder may hold only a
    /// removal's tombstone.
    Folders(Vec<PathBuf>),
    /// No folder holds the key. It carries no speech claim, as before saved
    /// words were checked against their recordings.
    NoEvidence,
    /// The key, or a folder that would hold it, cannot be read.
    Unreadable,
}

/// Locate one segment key of an activity record. A record that names its
/// stream reads that stream. One that names none reads a folder directly
/// under the day exactly as before. Failing that it reads every other stream
/// that holds the key, as its story was written from: it cannot say which
/// device heard it, so any of them can hold its words back.
pub fn activity_segment_dir(
    root: &Path,
    day: &str,
    row: &Map<String, Value>,
    key: &str,
) -> ActivitySegment {
    locate(root, day, row, key, &mut None)
}

/// Every folder in a named stream of `day` that holds `key`, sorted. Read
/// failures count as none: for a reader that only keeps more words.
pub fn named_stream_recordings(root: &Path, day: &str, key: &str) -> Vec<PathBuf> {
    named_stream_folders(root, day)
        .ok()
        .and_then(|mut named| named.remove(key))
        .unwrap_or_default()
}

type NamedFolders = Result<BTreeMap<String, Vec<PathBuf>>, ()>;

fn locate(
    root: &Path,
    day: &str,
    row: &Map<String, Value>,
    key: &str,
    named: &mut Option<NamedFolders>,
) -> ActivitySegment {
    use solstone_core_journal_io::paths::DEFAULT_STREAM;
    use solstone_core_segment::{SegmentDir, segment_live, segment_removed};
    let stream = row
        .get("stream")
        .and_then(Value::as_str)
        .filter(|stream| !stream.is_empty());
    let plain =
        |part: &str| !part.is_empty() && !part.contains(['/', '\\']) && part != "." && part != "..";
    if !plain(day) || !plain(key) || !stream.is_none_or(plain) {
        return ActivitySegment::Unreadable;
    }
    let resolved = |stream: &str| {
        SegmentDir::resolve_live(root, day, key, stream)
            .map(|dir| dir.path().to_path_buf())
            .ok()
    };
    let Some(stream) = stream else {
        if segment_live(root, day, DEFAULT_STREAM, key)
            || segment_removed(root, day, DEFAULT_STREAM, key)
        {
            return resolved(DEFAULT_STREAM).map_or(ActivitySegment::Unreadable, |dir| {
                ActivitySegment::Folders(vec![dir])
            });
        }
        return match named.get_or_insert_with(|| named_stream_folders(root, day)) {
            Ok(named) => named
                .get(key)
                .cloned()
                .map_or(ActivitySegment::NoEvidence, ActivitySegment::Folders),
            Err(()) => ActivitySegment::Unreadable,
        };
    };
    match resolved(stream) {
        Some(dir) if dir.exists() => ActivitySegment::Folders(vec![dir]),
        // A stream folder that cannot be listed counts as holding the key.
        Some(_)
            if !segment_live(root, day, stream, key)
                && !segment_removed(root, day, stream, key) =>
        {
            ActivitySegment::NoEvidence
        }
        _ => ActivitySegment::Unreadable,
    }
}

/// Every recording folder in a named stream of `day`, by key, leaving out
/// body windows and Strava tiles. A folder that goes while the day is read
/// is skipped; any other read failure fails the whole reading.
fn named_stream_folders(root: &Path, day: &str) -> NamedFolders {
    use solstone_core_format::content::strava_body::STRAVA_STREAM;
    use solstone_core_format::segment::segment_key;
    use std::io::ErrorKind;
    let read = |dir: &Path| -> Result<Vec<std::fs::DirEntry>, ()> {
        match std::fs::read_dir(dir) {
            Ok(entries) => entries.map(|entry| entry.map_err(|_| ())).collect(),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(_) => Err(()),
        }
    };
    let mut found: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for entry in read(&root.join("chronicle").join(day))? {
        let path = entry.path();
        let name = entry.file_name();
        let Some(stream) = name.to_str() else {
            continue;
        };
        if !path.is_dir() || segment_key(stream).is_some() || stream == "health" {
            continue;
        }
        for segment in read(&path)? {
            let dir = segment.path();
            let Some(key) = segment.file_name().to_str().and_then(segment_key) else {
                continue;
            };
            if dir.is_dir()
                && stream != STRAVA_STREAM
                && !solstone_core_segment::is_body_only_dir(stream, &dir)
            {
                found.entry(key).or_default().push(dir);
            }
        }
    }
    for dirs in found.values_mut() {
        dirs.sort();
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn replacing_the_encoder_at_the_same_path_invalidates_a_matched_generation() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("chronicle/20261204/watch/090000_300");
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        std::fs::write(
            dir.join("audio.jsonl"),
            r#"{"start":"00:00:00","text":"Hello"}"#,
        )
        .unwrap();
        std::fs::write(dir.join("talents/speaker_labels.json"),r#"{"labels":[{"sentence_id":1,"speaker":"guest","confidence":"high","method":"acoustic","attribution_policy":2}]}"#).unwrap();
        let archive = |name| {
            let mut zip =
                zip::ZipWriter::new(std::fs::File::create(dir.join("audio.npz")).unwrap());
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.finish().unwrap();
        };
        archive("encoder.npy");
        let archive_len = std::fs::metadata(dir.join("audio.npz")).unwrap().len();
        let before = SpeechInputs::segment(root.path(), &dir);
        assert!(!before.legacy_risk());
        archive("retired.npy");
        assert_eq!(
            std::fs::metadata(dir.join("audio.npz")).unwrap().len(),
            archive_len
        );
        let after = SpeechInputs::segment(root.path(), &dir);
        assert!(after.legacy_risk());
        assert_ne!(before.version(), after.version());
    }

    #[test]
    fn old_matched_only_words_survive_but_tentative_changes_invalidate_saved_voices() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("chronicle/20261204/watch/090000_300");
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        let path = dir.join("talents/speaker_labels.json");
        let labels = |confidence| {
            json!({"labels":[{"sentence_id":1,"speaker":"guest","method":"acoustic","confidence":confidence,"attribution_policy":2}]}).to_string()
        };
        std::fs::write(&path, labels("high")).unwrap();
        let before = SpeechInputs::segment(root.path(), &dir);
        let old = json!("A guest promised to call");
        assert!(before.admits(&old, None));
        let proof = json!(SpeechInputs::receipt(&before.version().unwrap(), &old));
        std::fs::write(&path, labels("medium")).unwrap();
        let after = SpeechInputs::segment(root.path(), &dir);
        assert!(!after.admits(&old, None));
        assert!(!after.admits(&old, Some(&proof)));
        let anonymous = json!("Someone promised to call");
        let revised = json!(SpeechInputs::receipt(&after.version().unwrap(), &anonymous));
        assert!(after.admits(&anonymous, Some(&revised)));
        assert!(!after.admits(&old, Some(&revised)));
        let mut row = json!({"source":"user","title":"I wrote this","story":{"body":"old generated text"},"participation":[{"source":"voice","name":"guest"},{"source":"screen","name":"Independent"}]}).as_object().unwrap().clone();
        after.project_activity(&mut row);
        assert_eq!(row["title"], "I wrote this");
        assert!(!row.contains_key("story"));
        assert_eq!(
            row["participation"],
            json!([{"source":"screen","name":"Independent"}])
        );
    }

    #[test]
    fn prose_from_a_recording_saved_before_the_policy_keeps_its_standing_until_rejudged() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("chronicle/20261204/watch/090000_300");
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        let path = dir.join("talents/speaker_labels.json");
        let old = json!("A guest promised to call");
        let mut activity = json!({"title":"Call with the guest","story":{"body":"A guest promised to call"},"participation":[{"source":"voice","name":"guest"}]}).as_object().unwrap().clone();
        let earlier = json!({"labels":[
            {"sentence_id":1,"speaker":"guest","method":"acoustic","confidence":"high"},
            {"sentence_id":2,"speaker":"owner","method":"owner_centroid","confidence":"low"},
            {"sentence_id":3,"speaker":"guest","method":"acoustic","confidence":"medium"},
            {"sentence_id":4,"speaker":"guest","method":"structural_single_speaker","confidence":"high"},
            {"sentence_id":5,"speaker":"guest","method":"acoustic","confidence":"high","acoustic_margin_declined":true}
        ]});
        std::fs::write(&path, earlier.to_string()).unwrap();
        let kept = SpeechInputs::segment(root.path(), &dir);
        assert!(!kept.legacy_risk());
        assert!(kept.admits(&old, None));
        let unchanged = activity.clone();
        kept.project_activity(&mut activity);
        assert_eq!(activity, unchanged);

        // Once judged under the policy, a suggestion holds the old words.
        std::fs::write(
            &path,
            json!({"attribution_policy":2,"labels":[
                {"sentence_id":1,"speaker":null,"candidate":"guest","method":"acoustic","confidence":"medium","attribution_policy":2}
            ]})
            .to_string(),
        )
        .unwrap();
        let held = SpeechInputs::segment(root.path(), &dir);
        assert!(held.legacy_risk());
        assert!(!held.admits(&old, None));
        held.project_activity(&mut activity);
        assert!(!activity.contains_key("story"));
        assert!(!activity.contains_key("title"));
        assert_eq!(activity["participation"], json!([]));

        let keyless =
            json!({"sentence_id":1,"speaker":"guest","method":"acoustic","confidence":"medium"});
        for (name, labels) in [
            // A row restored without the field into a judged file.
            (
                "judged file",
                json!({"attribution_policy":2,"labels":[keyless.clone()]}),
            ),
            // Other reasons to doubt an earlier file still hold its words.
            (
                "duplicate line",
                json!({"labels":[keyless.clone(), keyless.clone()]}),
            ),
            (
                "other source",
                json!({"source":"audio","labels":[keyless.clone()]}),
            ),
        ] {
            std::fs::write(&path, labels.to_string()).unwrap();
            let held = SpeechInputs::segment(root.path(), &dir);
            assert!(held.legacy_risk(), "{name}");
            assert!(!held.admits(&old, None), "{name}");
        }
    }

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
            "description":"The guest promised to call",
            "story":{"talent":"conversation","body":"A guest promised to call"},
            "participation":[{"source":"voice","name":"guest"}]
        })
        .as_object()
        .unwrap()
        .clone()
    }

    fn earlier_labels() -> Value {
        json!({"labels":[{"sentence_id":1,"speaker":"guest","method":"acoustic","confidence":"high"}]})
    }

    fn judged_suggestion() -> Value {
        json!({"attribution_policy":2,"labels":[{"sentence_id":1,"speaker":null,"candidate":"guest","method":"acoustic","confidence":"medium","attribution_policy":2}]})
    }

    fn shown(root: &Path, day: &str, row: &Map<String, Value>) -> Map<String, Value> {
        let mut shown = row.clone();
        SpeechInputs::for_activity(root, day, row).project_activity(&mut shown);
        shown
    }

    fn stamped(root: &Path, row: &Map<String, Value>, field: &str) -> Map<String, Value> {
        let version = SpeechInputs::for_activity(root, "20261204", row)
            .version()
            .unwrap();
        let mut stamped = row.clone();
        stamped.insert(
            RECEIPT.into(),
            json!({field: SpeechInputs::receipt(&version, &row[field])}),
        );
        stamped
    }

    fn version_of(root: &Path, dirs: &[&Path]) -> Option<String> {
        let mut all = SpeechInputs::default();
        for dir in dirs {
            all.extend(SpeechInputs::segment(root, dir));
        }
        all.version()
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
    fn an_activity_naming_no_stream_keeps_its_words_from_a_named_stream_recording() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path(), "phone/090000_300", &earlier_labels());
        let row = meeting(&["090000_300"]);
        let inputs = SpeechInputs::for_activity(root.path(), "20261204", &row);
        assert!(!inputs.legacy_risk());
        assert_eq!(inputs.version(), version_of(root.path(), &[&dir]));
        assert_eq!(shown(root.path(), "20261204", &row), row);

        // Judged under the policy, a suggestion holds the words there too.
        std::fs::write(
            dir.join("talents/speaker_labels.json"),
            judged_suggestion().to_string(),
        )
        .unwrap();
        let held = shown(root.path(), "20261204", &row);
        for field in ["title", "description", "story"] {
            assert!(!held.contains_key(field), "{field}");
        }
        assert_eq!(held["participation"], json!([]));
        // Words written after that judgement carry a receipt that proves them.
        let story = stamped(root.path(), &row, "story");
        let kept = shown(root.path(), "20261204", &story);
        assert_eq!(kept["story"], row["story"]);
        assert!(!kept.contains_key("title"));
    }

    #[test]
    fn a_recording_directly_under_the_day_reads_as_before() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path(), "090000_300", &earlier_labels());
        // The same key in a named stream does not displace the day's own folder.
        recording(root.path(), "phone/090000_300", &judged_suggestion());
        let row = meeting(&["090000_300"]);
        assert_eq!(
            activity_segment_dir(root.path(), "20261204", &row, "090000_300"),
            ActivitySegment::Folders(vec![dir.clone()])
        );
        let inputs = SpeechInputs::for_activity(root.path(), "20261204", &row);
        assert_eq!(inputs.version(), version_of(root.path(), &[&dir]));
        assert_eq!(shown(root.path(), "20261204", &row), row);

        // Nor does a stream folder that cannot be listed.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let other = root.path().join("chronicle/20261204/phone");
            std::fs::set_permissions(&other, std::fs::Permissions::from_mode(0o000)).unwrap();
            // Permissions do not bind a superuser; the check needs a real failure.
            let listable = std::fs::read_dir(&other).is_ok();
            let after = SpeechInputs::for_activity(root.path(), "20261204", &row);
            std::fs::set_permissions(&other, std::fs::Permissions::from_mode(0o755)).unwrap();
            if listable {
                skipped_as_superuser("a_recording_directly_under_the_day_reads_as_before");
            } else {
                assert_eq!(after, inputs);
            }
        }
    }

    #[test]
    fn a_key_in_two_named_streams_reads_both_and_never_a_body_window() {
        let root = tempfile::tempdir().unwrap();
        let laptop = recording(root.path(), "laptop/090000_300", &earlier_labels());
        let phone = recording(root.path(), "phone/090000_300", &earlier_labels());
        let summary = recording(root.path(), "phone/090000_300_summary", &earlier_labels());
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
        assert_eq!(
            activity_segment_dir(root.path(), "20261204", &row, "090000_300"),
            ActivitySegment::Folders(vec![laptop.clone(), phone.clone(), summary.clone()])
        );
        assert_eq!(
            SpeechInputs::for_activity(root.path(), "20261204", &row).version(),
            version_of(root.path(), &[&laptop, &phone, &summary])
        );
        assert_eq!(shown(root.path(), "20261204", &row), row);

        // A suggestion in either recording holds the words.
        std::fs::write(
            phone.join("talents/speaker_labels.json"),
            judged_suggestion().to_string(),
        )
        .unwrap();
        assert!(!shown(root.path(), "20261204", &row).contains_key("story"));
        // A row that names its stream reads only that stream.
        let mut named = row.clone();
        named.insert("stream".into(), json!("laptop"));
        assert_eq!(shown(root.path(), "20261204", &named), named);
    }

    #[test]
    fn a_receipt_names_every_recording_it_was_minted_against() {
        let root = tempfile::tempdir().unwrap();
        recording(root.path(), "laptop/090000_300", &judged_suggestion());
        let row = stamped(root.path(), &meeting(&["090000_300"]), "story");
        assert!(shown(root.path(), "20261204", &row).contains_key("story"));
        // Another device's copy of the window arriving later is new evidence
        // the words were not written from: they wait to be written again.
        recording(root.path(), "phone/090000_300", &earlier_labels());
        assert!(!shown(root.path(), "20261204", &row).contains_key("story"));
    }

    #[test]
    fn each_key_of_a_row_reads_its_own_folder_and_its_fields_do_not_move_the_evidence() {
        let root = tempfile::tempdir().unwrap();
        let direct = recording(root.path(), "090000_300", &earlier_labels());
        let named = recording(root.path(), "phone/090500_300", &earlier_labels());
        let row = meeting(&["090000_300", "090500_300"]);
        assert_eq!(
            SpeechInputs::for_activity(root.path(), "20261204", &row).version(),
            version_of(root.path(), &[&direct, &named])
        );
        assert_eq!(shown(root.path(), "20261204", &row), row);

        // A row with no voice history reads the same recordings, so a voice
        // participant later written with a receipt still matches it.
        let mut work =
            json!({"activity":"work","segments":["090500_300"],"title":"Wrote the plan"})
                .as_object()
                .unwrap()
                .clone();
        let before = SpeechInputs::for_activity(root.path(), "20261204", &work);
        assert_eq!(before.version(), version_of(root.path(), &[&named]));
        let part = json!({"source":"voice","name":"guest","role":"attendee"});
        let proof = SpeechInputs::receipt(&before.version().unwrap(), &part);
        let mut sealed = part.clone();
        sealed[RECEIPT] = json!(proof);
        work.insert("participation".into(), json!([sealed]));
        let after = SpeechInputs::for_activity(root.path(), "20261204", &work);
        assert_eq!(after, before);
        assert_eq!(shown(root.path(), "20261204", &work), work);
    }

    #[test]
    fn a_recording_no_stream_holds_keeps_the_words_it_had_before_evidence_was_checked() {
        let root = tempfile::tempdir().unwrap();
        let present = recording(root.path(), "phone/090000_300", &earlier_labels());
        for row in [
            meeting(&["093000_300"]),
            meeting(&["090000_300", "093000_300"]),
        ] {
            assert_eq!(
                activity_segment_dir(root.path(), "20261204", &row, "093000_300"),
                ActivitySegment::NoEvidence
            );
            assert!(!SpeechInputs::for_activity(root.path(), "20261204", &row).legacy_risk());
            assert_eq!(shown(root.path(), "20261204", &row), row);
        }
        // So does one whose named stream no longer holds it.
        let mut named = meeting(&["093000_300"]);
        named.insert("stream".into(), json!("phone"));
        assert_eq!(shown(root.path(), "20261204", &named), named);
        // Or whose named stream folder is not there at all.
        named.insert("stream".into(), json!("tablet"));
        assert_eq!(shown(root.path(), "20261204", &named), named);
        // And a day with no recordings at all.
        let row = meeting(&["090000_300"]);
        assert_eq!(shown(root.path(), "20261203", &row), row);

        // Words a receipt bound to a recording that has since gone stay held.
        let story = stamped(root.path(), &row, "story");
        assert_eq!(
            shown(root.path(), "20261204", &story)["story"],
            row["story"]
        );
        std::fs::remove_dir_all(&present).unwrap();
        assert!(!shown(root.path(), "20261204", &story).contains_key("story"));

        // A removed recording is still a folder, read as before.
        std::fs::create_dir_all(&present).unwrap();
        std::fs::write(present.join("tombstone.json"), "{}").unwrap();
        assert_eq!(
            activity_segment_dir(root.path(), "20261204", &row, "090000_300"),
            ActivitySegment::Folders(vec![present])
        );
    }

    #[test]
    fn the_unlabelled_version_is_the_version_before_any_label_file() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("chronicle/20261204/phone/090000_300");
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        for name in ["audio.jsonl", "zoom_audio.jsonl"] {
            std::fs::write(dir.join(name), r#"{"start":"00:00:00","text":"Hello"}"#).unwrap();
        }
        let mut zip = zip::ZipWriter::new(std::fs::File::create(dir.join("audio.npz")).unwrap());
        zip.start_file("encoder.npy", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.finish().unwrap();
        let before = SpeechInputs::segment(root.path(), &dir);
        let words = json!("Someone promised to call");
        let proof = json!(SpeechInputs::receipt(&before.version().unwrap(), &words));
        // Either label file, or both, leaves the earlier evidence provable.
        let owner = solstone_core_speaker_id::owner_line_labels::owner_line_labels_path(&dir);
        let labels = dir.join("talents/speaker_labels.json");
        for written in [vec![&labels], vec![&owner], vec![&labels, &owner]] {
            for path in &written {
                std::fs::write(path, judged_suggestion().to_string()).unwrap();
            }
            let after = SpeechInputs::segment(root.path(), &dir);
            assert_ne!(after.version(), before.version());
            assert_eq!(after.unlabelled_version(), before.version());
            assert!(after.admits(&words, Some(&proof)));
            for path in &written {
                std::fs::remove_file(path).unwrap();
            }
        }
        // Words read while a label file stood are not provable without it.
        std::fs::write(&labels, earlier_labels().to_string()).unwrap();
        let labelled = SpeechInputs::segment(root.path(), &dir);
        let named = json!(SpeechInputs::receipt(&labelled.version().unwrap(), &words));
        std::fs::remove_file(&labels).unwrap();
        assert!(!SpeechInputs::segment(root.path(), &dir).admits(&words, Some(&named)));
        // A recording holding nothing but a label file has no earlier evidence.
        std::fs::remove_file(dir.join("audio.jsonl")).unwrap();
        std::fs::remove_file(dir.join("zoom_audio.jsonl")).unwrap();
        std::fs::remove_file(dir.join("audio.npz")).unwrap();
        std::fs::write(&labels, judged_suggestion().to_string()).unwrap();
        let only = SpeechInputs::segment(root.path(), &dir);
        assert!(only.version().is_some());
        assert!(only.unlabelled.is_empty());
    }

    #[test]
    fn words_that_heard_the_owner_before_labels_are_proved_only_with_the_labels() {
        let root = tempfile::tempdir().unwrap();
        let dir = recording(root.path(), "import.audio/090000_300", &earlier_labels());
        let labels = dir.join("talents/speaker_labels.json");
        std::fs::remove_file(&labels).unwrap();
        let before = SpeechInputs::segment(root.path(), &dir);
        let version = before.version().unwrap();
        let summary = json!("You promised to call");
        let sealed = |heard: bool| {
            let mut receipts = Map::new();
            receipts.insert(
                "activity_summary".into(),
                json!(SpeechInputs::receipt(&version, &summary)),
            );
            if heard {
                receipts.insert(HEARD_OWNER.into(), json!(true));
            }
            json!({"activity_summary": summary, RECEIPT: receipts})
                .as_object()
                .unwrap()
                .clone()
        };
        for heard in [false, true] {
            assert!(before.admits_field(&sealed(heard), "activity_summary"));
        }
        std::fs::write(&labels, judged_suggestion().to_string()).unwrap();
        let after = SpeechInputs::segment(root.path(), &dir);
        assert!(after.admits_field(&sealed(false), "activity_summary"));
        // Attribution may now say the owner did not say it.
        let heard = sealed(true);
        assert!(!after.admits_field(&heard, "activity_summary"));
        let receipts = heard[RECEIPT].as_object().unwrap();
        assert_eq!(
            after.reseal(
                &summary,
                &receipts["activity_summary"],
                &json!("Promised to call"),
                receipts
            ),
            None
        );
    }

    #[test]
    fn an_activity_story_written_before_any_recording_was_named_keeps_standing() {
        let root = tempfile::tempdir().unwrap();
        let unnamed = json!({"labels":[]});
        let first = recording(root.path(), "phone/090000_300", &unnamed);
        let second = recording(root.path(), "phone/090500_300", &unnamed);
        for dir in [&first, &second] {
            std::fs::remove_file(dir.join("talents/speaker_labels.json")).unwrap();
        }
        let row = stamped(
            root.path(),
            &meeting(&["090000_300", "090500_300"]),
            "story",
        );
        for dir in [&first, &second] {
            std::fs::write(
                dir.join("talents/speaker_labels.json"),
                judged_suggestion().to_string(),
            )
            .unwrap();
        }
        assert_eq!(shown(root.path(), "20261204", &row)["story"], row["story"]);
        // Written while one of them already had a label file, it is held once
        // the other is named: only all-unnamed evidence is provable later.
        std::fs::remove_file(second.join("talents/speaker_labels.json")).unwrap();
        let mixed = stamped(
            root.path(),
            &meeting(&["090000_300", "090500_300"]),
            "story",
        );
        std::fs::write(
            second.join("talents/speaker_labels.json"),
            judged_suggestion().to_string(),
        )
        .unwrap();
        assert!(!shown(root.path(), "20261204", &mixed).contains_key("story"));
    }

    #[cfg(unix)]
    #[test]
    fn a_day_whose_streams_cannot_be_listed_still_withholds() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        recording(root.path(), "phone/090000_300", &earlier_labels());
        recording(root.path(), "laptop/091000_300", &earlier_labels());
        let stream = root.path().join("chronicle/20261204/laptop");
        std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Permissions do not bind a superuser; the check needs a real failure.
        let listable = std::fs::read_dir(&stream).is_ok();
        let row = meeting(&["090000_300"]);
        let found = activity_segment_dir(root.path(), "20261204", &row, "090000_300");
        let projected = shown(root.path(), "20261204", &row);
        std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o755)).unwrap();
        if listable {
            skipped_as_superuser("a_day_whose_streams_cannot_be_listed_still_withholds");
            return;
        }
        assert_eq!(found, ActivitySegment::Unreadable);
        assert!(!projected.contains_key("story"));
    }

    #[cfg(unix)]
    #[test]
    fn a_named_stream_that_cannot_be_listed_still_withholds() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        recording(root.path(), "phone/091000_300", &earlier_labels());
        let mut row = meeting(&["090000_300"]);
        row.insert("stream".into(), json!("phone"));
        let stream = root.path().join("chronicle/20261204/phone");
        std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Permissions do not bind a superuser; the check needs a real failure.
        let listable = std::fs::read_dir(&stream).is_ok();
        let found = activity_segment_dir(root.path(), "20261204", &row, "090000_300");
        let projected = shown(root.path(), "20261204", &row);
        std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o755)).unwrap();
        if listable {
            skipped_as_superuser("a_named_stream_that_cannot_be_listed_still_withholds");
            return;
        }
        assert_eq!(found, ActivitySegment::Unreadable);
        assert!(!projected.contains_key("story"));
    }
}
