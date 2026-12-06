// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sense runs before speaker attribution. What it wrote is shown as stored
//! on every reader of its fields, whatever attribution later says about who
//! spoke.

use super::*;
use crate::ExecutionContext;
use serde_json::json;
use std::collections::BTreeMap;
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
    fs::create_dir_all(segment.join("talents")).unwrap();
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
        "entities": [{
            "type": "Person",
            "name": "Ada",
            "role": "attendee",
            "source": "transcript",
            "context": "Walked through the garden plan.",
            "level": "high"
        }],
        "facets": [{"facet": "work", "activity": "Garden planning call", "level": "high"}],
        "speculative_facet": null,
        "meeting_detected": true,
        "speakers": [],
        "recommend": {"screen_record": false, "speaker_attribution": false},
        "topics": ["garden"],
        "quotes": []
    })
}

impl Fixture {
    /// Sense as the scheduler runs it: prepared, then written by its writer.
    fn run_sense(&self) {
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
            "Sense wrote {written:?}"
        );
    }

    /// Publish the Markdown companions that `write_sense_and_change` writes
    /// beside `talents/sense.json` in production.
    fn publish_markdown(&self) {
        let talents = self.segment.join("talents");
        fs::write(
            talents.join("activity.md"),
            "Planning when the garden beds go in",
        )
        .unwrap();
        fs::write(
            talents.join("sense.md"),
            "# Sense Entities\n\n- Person — Ada (role=attendee, source=transcript) — Walked through the garden plan.\n",
        )
        .unwrap();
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

    fn owner_answer(&self) {
        use sha2::{Digest, Sha256};
        fs::write(
            self.segment.join("talents/owner_line_labels.json"),
            json!({"version": 1, "entries": [{
                "source": "audio",
                "sentence_id": 1,
                "start": "00:00:01",
                "text_sha256": format!("{:x}", Sha256::digest(b"Let's walk through the garden plan.")),
                "speaker": "Ada",
                "set_at": "2026-12-04T09:05:00Z"
            }]})
            .to_string(),
        )
        .unwrap();
    }

    fn saved(&self) -> Map<String, Value> {
        serde_json::from_slice(&fs::read(self.segment.join("talents/sense.json")).unwrap()).unwrap()
    }

    /// What each reader of Sense shows: the transcript page and talent
    /// input, the Experiences prefilter, and Work stories.
    fn read(&self) -> Readers {
        let journal = &self.context.journal;
        let projected = solstone_core_transcripts::segment_talent_text(&self.segment, None)
            .unwrap()
            .into_iter()
            .map(|p| (p.key, p.text))
            .collect();
        let artifacts = crate::experiences::prefilter::read_segment_artifacts(
            journal,
            DAY,
            self.stream
                .unwrap_or(solstone_core_journal_io::DEFAULT_STREAM),
            KEY,
            "work",
        );
        let story = read_report(&self.segment.join("talents/sense.json"), true, Some("work"));
        Readers {
            projected,
            prefilter: artifacts.facet_activity,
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
    projected: BTreeMap<String, String>,
    prefilter: String,
    story: Option<String>,
}

impl Readers {
    fn shows_everything(&self) -> bool {
        let keys: Vec<&str> = self.projected.keys().map(String::as_str).collect();
        keys == ["activity", "sense"]
            && self.projected["activity"].contains("Planning when the garden beds go in")
            && self.projected["sense"].contains("Ada")
            && self.projected["sense"].contains("(role=attendee, source=transcript)")
            && self.prefilter == "Garden planning call"
            && self.story.as_deref() == Some("Garden planning call")
    }
}

fn label(sentence_id: u64, name: &str, confidence: &str) -> Value {
    if confidence == "high" {
        json!({"sentence_id": sentence_id, "speaker": name, "confidence": "high", "method": "acoustic", "attribution_policy": 2})
    } else {
        json!({"sentence_id": sentence_id, "speaker": null, "candidate": name, "confidence": confidence, "method": "acoustic", "attribution_policy": 2})
    }
}

#[test]
fn sense_is_shown_as_stored_through_every_speaker_change() {
    for stream in [Some("phone"), None] {
        let f = fixture(stream);
        // Written before attribution judged anyone in the recording.
        f.run_sense();
        assert!(
            solstone_core_transcripts::segment_talent_text(&f.segment, None)
                .unwrap()
                .is_empty(),
            "{stream:?}: bare sense.json without Markdown companions does not project"
        );
        f.publish_markdown();
        assert!(
            !f.saved().contains_key("_speech_inputs") && !f.saved().contains_key("_heard_owner"),
            "{stream:?}: Sense saves no speaker bookkeeping: {:?}",
            f.saved()
        );
        let shown = f.read();
        assert!(
            shown.shows_everything(),
            "{stream:?}: before attribution {shown:?}"
        );
        f.attribute();
        let shown = f.read();
        assert!(
            shown.shows_everything(),
            "{stream:?}: after attribution {shown:?}"
        );
        let matched = label(1, "Ada", "high");
        type Change<'a> = (&'a str, Box<dyn Fn() + 'a>);
        let changes: [Change; 6] = [
            (
                "Ada matched on line 1",
                Box::new(|| {
                    f.labels(json!({"attribution_policy": 2, "labels": [matched.clone()]}))
                }),
            ),
            (
                "a suggestion",
                Box::new(|| {
                    f.labels(json!({"attribution_policy": 2, "labels": [matched.clone(), label(2, "Bob", "medium")]}))
                }),
            ),
            (
                "a metadata rewrite",
                Box::new(|| {
                    f.labels(json!({"labels": [matched.clone()], "attribution_policy": 2, "generated_at": "2026-12-04T10:00:00Z"}))
                }),
            ),
            ("an owner answer", Box::new(|| f.owner_answer())),
            (
                "line 1 demoted",
                Box::new(|| {
                    f.labels(
                        json!({"attribution_policy": 2, "labels": [label(1, "Ada", "medium")]}),
                    )
                }),
            ),
            (
                "the transcript changed",
                Box::new(|| {
                    fs::write(
                        f.segment.join("audio.jsonl"),
                        r#"{"start":"00:00:01","text":"Something else was said.","speaker":1}"#,
                    )
                    .unwrap();
                }),
            ),
        ];
        for (change, apply) in changes {
            apply();
            let shown = f.read();
            assert!(shown.shows_everything(), "{stream:?} {change}: {shown:?}");
        }
    }
}

#[test]
fn bookkeeping_an_earlier_build_left_in_sense_is_not_shown() {
    use solstone_core_format::content::{Family, produce_chunks};

    let f = fixture(Some("phone"));
    let mut stored = sense_output();
    stored["_speech_inputs"] = json!({"v": "old", "activity_summary": "old"});
    stored["_heard_owner"] = json!(true);
    let stored_text = stored.to_string();
    let sense_path = f.segment.join("talents/sense.json");
    fs::write(&sense_path, &stored_text).unwrap();
    f.publish_markdown();

    let shown = f.read();
    assert!(shown.shows_everything(), "{shown:?}");

    for (facet, expected) in [
        (Some("work"), "Garden planning call"),
        (None, "Planning when the garden beds go in"),
    ] {
        let report = read_report(&sense_path, true, facet);
        assert_eq!(
            report
                .fields
                .get("activity_summary")
                .and_then(Value::as_str),
            Some(expected)
        );
        assert!(!report.fields.contains_key("_speech_inputs"));
        assert!(!report.fields.contains_key("_heard_owner"));
    }

    let produced = produce_chunks(
        Family::Sense,
        &format!("{DAY}/phone/{KEY}/talents/sense.json"),
        &stored_text,
    );
    assert_eq!(produced.chunks.len(), 1);
    let content = &produced.chunks[0].content;
    assert!(
        content.contains("Planning when the garden beds go in"),
        "{content}"
    );
    for forbidden in ["_speech_inputs", "_heard_owner", "old"] {
        assert!(
            !content.contains(forbidden),
            "leaked {forbidden}: {content}"
        );
    }
}
