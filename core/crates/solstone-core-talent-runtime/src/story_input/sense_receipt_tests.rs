// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sense runs before speaker attribution. What it wrote stays readable after
//! attribution judges the recording, on every reader of its fields.

use super::*;
use crate::ExecutionContext;
use serde_json::json;
use solstone_core_transcripts::derived_speech::{RECEIPT, SpeechInputs};
use std::fs;
use std::path::PathBuf;

const DAY: &str = "20261204";
const KEY: &str = "090000_300";

struct Fixture {
    _root: tempfile::TempDir,
    paths: crate::prepare::RuntimePaths,
    context: ExecutionContext,
    segment: PathBuf,
    stream: Option<&'static str>,
}

fn fixture(stream: Option<&'static str>) -> Fixture {
    let root = tempfile::tempdir().unwrap();
    let journal = root.path().join("journal");
    let talent_root = root.path().join("talents");
    let templates_dir = root.path().join("templates");
    let segment = match stream {
        Some(stream) => journal.join("chronicle").join(DAY).join(stream).join(KEY),
        None => journal.join("chronicle").join(DAY).join(KEY),
    };
    for path in [
        &talent_root,
        &templates_dir,
        &journal.join("config"),
        &segment,
    ] {
        fs::create_dir_all(path).unwrap();
    }
    let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
    for (from, to) in [
        ("talent/sense.md", talent_root.join("sense.md")),
        (
            "talent/sense.schema.json",
            talent_root.join("sense.schema.json"),
        ),
        (
            "think/templates/segment_preamble.md",
            templates_dir.join("segment_preamble.md"),
        ),
    ] {
        fs::copy(payload.join(from), to).unwrap();
    }
    fs::create_dir_all(journal.join("facets/work")).unwrap();
    fs::write(
        journal.join("facets/work/facet.json"),
        r#"{"title":"Work"}"#,
    )
    .unwrap();
    fs::write(
        journal.join("config/journal.json"),
        json!({"providers":{"active":{"provider":"test","model":"test-model"}}}).to_string(),
    )
    .unwrap();
    fs::write(
        segment.join("audio.jsonl"),
        concat!(
            r#"{"start":"00:00:01","text":"Let's walk through the garden plan.","speaker":1}"#,
            "\n",
            r#"{"start":"00:00:09","text":"The beds go in on Saturday.","speaker":2}"#,
            "\n"
        ),
    )
    .unwrap();
    // The segment page and talent input show a Sense record that a shape
    // sidecar names; the readers below read `sense.json` directly.
    fs::create_dir_all(segment.join("talents")).unwrap();
    fs::write(
        segment.join("talents/shape.json"),
        r#"{"sense.json":"Sense"}"#,
    )
    .unwrap();
    // The voice archive transcription leaves beside the transcript.
    let mut zip = zip::ZipWriter::new(fs::File::create(segment.join("audio.npz")).unwrap());
    zip.start_file("encoder.npy", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.finish().unwrap();
    Fixture {
        paths: crate::prepare::RuntimePaths {
            talent_root,
            apps_root: root.path().join("apps"),
            templates_dir,
        },
        context: ExecutionContext { journal },
        segment,
        stream,
        _root: root,
    }
}

fn sense_output() -> Value {
    json!({
        "density": "active",
        "content_type": "meeting",
        "activity_summary": "Planning when the garden beds go in",
        "entities": [],
        "facets": [{"facet": "work", "activity": "Garden planning call", "level": "high"}],
        "speculative_facet": null,
        "meeting_detected": true,
        "speakers": [],
        "recommend": {},
        "topics": ["garden"],
        "quotes": []
    })
}

impl Fixture {
    /// Sense as the scheduler runs it: prepared, then written by its writer.
    fn run_sense(&self) {
        self.run_sense_hearing_owner(false);
    }

    /// `heard`: its transcript read some lines as the owner's by voice, as an
    /// imported recording's does before attribution labels it.
    fn run_sense_hearing_owner(&self, heard: bool) {
        let mut request = json!({"name": "sense", "day": DAY, "segment": KEY});
        if let Some(stream) = self.stream {
            request["stream"] = json!(stream);
        }
        let mut prepared = crate::prepare::prepare(
            request.as_object().unwrap().clone(),
            &self.paths,
            &self.context,
            crate::prepare::PrepareMode::Execute,
        )
        .unwrap();
        prepared.speech_heard_owner |= heard;
        prepared.config.insert(
            "output_path".into(),
            json!(self.segment.join("talents/sense.json")),
        );
        let written = crate::writers::write_output_if_configured(
            &prepared,
            &self.context,
            &sense_output().to_string(),
        );
        assert!(
            self.segment.join("talents/sense.json").is_file(),
            "Sense wrote {written:?} from {:?}",
            prepared.speech_generation
        );
    }

    /// Speaker attribution as the scheduler runs it, after Sense.
    fn attribute(&self) {
        let mut request = json!({"day": DAY, "segment": KEY});
        if let Some(stream) = self.stream {
            request["stream"] = json!(stream);
        }
        let mut prepared = crate::PreparedTalent::new(
            "speaker_attribution".into(),
            request.as_object().unwrap().clone(),
        );
        let _ = crate::speaker_attribution::build(&mut prepared, &self.context);
        assert!(self.segment.join("talents/speaker_labels.json").is_file());
    }

    fn labels(&self, labels: Value) {
        fs::write(
            self.segment.join("talents/speaker_labels.json"),
            labels.to_string(),
        )
        .unwrap();
    }

    fn saved(&self) -> Map<String, Value> {
        serde_json::from_slice(&fs::read(self.segment.join("talents/sense.json")).unwrap()).unwrap()
    }

    /// What each reader of Sense shows: the transcript page and talent
    /// input, the Experiences prefilter, a share's summary, and Work stories.
    fn read(&self) -> Readers {
        let journal = &self.context.journal;
        let projected = solstone_core_transcripts::segment_talent_text(
            journal,
            &self.segment,
            Some(&|stem: &str| stem == "sense"),
            "en-US",
        )
        .unwrap()
        .into_iter()
        .map(|p| p.text)
        .collect::<String>();
        let artifacts = crate::experiences::prefilter::read_segment_artifacts(
            journal,
            DAY,
            self.stream
                .unwrap_or(solstone_core_journal_io::DEFAULT_STREAM),
            KEY,
            "work",
        );
        let (share, _) = solstone_core_facets::admitted_segment_summary(
            &self.segment,
            &SpeechInputs::segment(journal, &self.segment),
        );
        let story = read_report(
            journal,
            &self.segment.join("talents/sense.json"),
            true,
            Some("work"),
        );
        Readers {
            projected,
            prefilter: artifacts.facet_activity,
            share,
            story: story
                .fields
                .get("activity_summary")
                .and_then(Value::as_str)
                .map(str::to_owned),
        }
    }
}

#[derive(Debug)]
struct Readers {
    projected: String,
    prefilter: String,
    share: Option<String>,
    story: Option<String>,
}

impl Readers {
    fn shows_everything(&self) -> bool {
        self.projected
            .contains("Planning when the garden beds go in")
            && self.prefilter == "Garden planning call"
            && self.share.as_deref() == Some("Planning when the garden beds go in")
            && self.story.as_deref() == Some("Garden planning call")
    }

    fn shows_nothing(&self) -> bool {
        !self.projected.contains("garden")
            && self.prefilter.is_empty()
            && self.share.is_none()
            && self.story.is_none()
    }
}

fn matched(name: &str) -> Value {
    json!({"attribution_policy": 2, "labels": [
        {"sentence_id": 1, "speaker": name, "confidence": "high", "method": "acoustic", "attribution_policy": 2}
    ]})
}

fn suggested(name: &str) -> Value {
    json!({"attribution_policy": 2, "labels": [
        {"sentence_id": 1, "speaker": null, "candidate": name, "confidence": "medium", "method": "acoustic", "attribution_policy": 2}
    ]})
}

#[test]
fn sense_written_before_attribution_stays_readable_after_it() {
    for stream in [Some("phone"), None] {
        for labels in [None, Some(matched("Ada")), Some(suggested("Ada"))] {
            let f = fixture(stream);
            f.run_sense();
            assert!(
                f.saved().contains_key(RECEIPT),
                "{stream:?}: Sense carries a receipt"
            );
            let before = f.read();
            assert!(
                before.shows_everything(),
                "{stream:?}: before attribution {before:?} saved {:?}",
                f.saved()
            );
            match &labels {
                None => f.attribute(),
                Some(labels) => f.labels(labels.clone()),
            }
            let shown = f.read();
            assert!(
                shown.shows_everything(),
                "{stream:?} {labels:?}: after attribution {shown:?}"
            );
            // A recording changed since Sense read it still holds its words.
            fs::write(
                f.segment.join("audio.jsonl"),
                r#"{"start":"00:00:01","text":"Something else was said.","speaker":1}"#,
            )
            .unwrap();
            let shown = f.read();
            assert!(shown.shows_nothing(), "{stream:?} {labels:?}: {shown:?}");
        }
    }
}

#[test]
fn sense_written_from_a_name_is_held_once_the_name_becomes_a_suggestion() {
    for stream in [Some("phone"), None] {
        let f = fixture(stream);
        f.labels(matched("Ada"));
        f.run_sense();
        assert!(
            f.read().shows_everything(),
            "{stream:?}: while the name stands"
        );
        f.labels(suggested("Ada"));
        let shown = f.read();
        assert!(shown.shows_nothing(), "{stream:?}: {shown:?}");
        // Labels removed altogether are still a change from what Sense read.
        fs::remove_file(f.segment.join("talents/speaker_labels.json")).unwrap();
        let shown = f.read();
        assert!(shown.shows_nothing(), "{stream:?} unlabelled: {shown:?}");
    }
}

#[test]
fn sense_that_heard_the_owner_before_labels_is_held_once_labels_say_otherwise() {
    let f = fixture(Some("import.audio"));
    f.run_sense_hearing_owner(true);
    assert_eq!(
        f.saved()[RECEIPT][solstone_core_transcripts::derived_speech::HEARD_OWNER],
        true
    );
    assert!(f.read().shows_everything());
    f.labels(suggested("Ada"));
    let shown = f.read();
    assert!(shown.shows_nothing(), "{shown:?}");
}
