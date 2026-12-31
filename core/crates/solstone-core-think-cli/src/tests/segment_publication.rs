// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use solstone_core_cortex_client::{CortexRequest, WaitForUsesReport};
use solstone_core_format::content::{
    AdmittedCategory, Family, IndexDisposition, ScopeBasis, resolve_spec,
};
use solstone_core_indexer_store::db::open_index;

use super::*;
use crate::context::{CortexBoundary, IndexBoundary, ThinkContext};
use crate::run_log::RunLogWriter;
use crate::segment::{EarlierLists, save_sense_and_change, write_sense_and_change};

fn drain_and_stored_chunk_facet_ids(
    journal: &Path,
    path: &str,
) -> Result<Option<Vec<String>>, solstone_core_indexer_store::StoreError> {
    solstone_core_indexer_store::todo::drain(journal, Default::default()).unwrap();
    let conn = open_index(journal)?;
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM chunk_classification WHERE path=?)",
        [path],
        |row| row.get(0),
    )?;
    if !exists {
        return Ok(None);
    }
    let mut stmt = conn.prepare(
        "SELECT facet_id FROM chunk_classification_facets WHERE path=? ORDER BY facet_id",
    )?;
    let ids = stmt
        .query_map([path], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(ids))
}

const DAY: &str = "20260813";
const NOW: i64 = 1_786_615_200_000;

#[test]
fn transaction_publication_keeps_merchant_in_summary_and_entities_only() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();
    let segment = context.day_dir.join("lunchmoney.123").join("120000_300");
    let talents = segment.join("talents");
    fs::create_dir_all(&talents).unwrap();
    let sense = serde_json::json!({"density":"active","content_type":"transactions","activity_summary":"",
        "facets":[{"facet":"work","level":"medium","activity":""}],
        "entities":[{"name":"Cedar Cafe","type":"Company","role":"mentioned","facet":"work"}]});
    fs::write(
        segment.join("transaction_rows.jsonl"),
        r#"{"payee":"CEDAR CAFE"}"#,
    )
    .unwrap();
    fs::write(segment.join("transaction_summary.md"), "Cedar Cafe").unwrap();
    fs::write(talents.join("sense.json"), sense.to_string()).unwrap();
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    let mut publish = || {
        write_sense_and_change(
            &context,
            &mut log,
            "120000_300",
            Some("lunchmoney.123"),
            &segment,
            sense.as_object().unwrap(),
        )
    };
    publish().unwrap();
    assert!(
        fs::read_to_string(talents.join("facets.json"))
            .unwrap()
            .contains("work")
    );
    for name in ["activity.md", "sense.md", "topics.md"] {
        assert!(!talents.join(name).exists());
    }
    // A list from before the segment held transactions goes with the next one.
    for name in ["sense.md", "sense.md.display"] {
        fs::write(talents.join(name), "earlier").unwrap();
    }
    publish().unwrap();
    for name in ["sense.md", "sense.md.display"] {
        assert!(!talents.join(name).exists(), "{name}");
    }
    fs::remove_file(segment.join("transaction_summary.md")).unwrap();
    fs::remove_file(talents.join("facets.json")).unwrap();
    assert!(publish().is_err());
    assert!(!talents.join("facets.json").exists());
}

#[test]
fn segment_publication_replaces_whatever_its_output_files_already_hold() {
    let (_journal, context) = fixture_journal();
    let segment = context.day_dir.join("default/120000_60");
    let talents = segment.join("talents");
    fs::create_dir_all(&talents).unwrap();
    // A digest file an earlier version left beside its outputs is not consulted.
    fs::write(
        talents.join(".generated-outputs.json"),
        r#"{"version":1,"files":{"sense.json":"0000000000000000000000000000000000000000000000000000000000000000"}}"#,
    )
    .unwrap();
    for filename in ["sense.json", "activity.md", "topics.md"] {
        fs::write(talents.join(filename), "written by an earlier version").unwrap();
    }
    let sense = serde_json::json!({"density":"idle","content_type":"idle","activity_summary":"generated summary","facets":[]});
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment,
        sense.as_object().unwrap(),
    )
    .unwrap();
    for filename in ["sense.json", "activity.md", "topics.md"] {
        assert_ne!(
            fs::read_to_string(talents.join(filename)).unwrap(),
            "written by an earlier version"
        );
    }
    assert_eq!(
        fs::read_to_string(talents.join("activity.md")).unwrap(),
        "generated summary"
    );
}

#[test]
fn sense_partial_projections_replace_their_notice_with_the_result() {
    let (_journal, context) = fixture_journal();
    let segment = context.day_dir.join("default/120000_60");
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    for partial in [true, false, true] {
        let mut sense = serde_json::json!({"density":"idle","content_type":"idle","activity_summary":"kept summary","entities":[{"type":"Tool","name":"Editor"}],"facets":[]});
        if partial {
            sense["partial_input"] = serde_json::json!({"dropped_entries":2});
        }
        write_sense_and_change(
            &context,
            &mut log,
            "120000_60",
            Some("default"),
            &segment,
            sense.as_object().unwrap(),
        )
        .unwrap();
        for file in ["activity.md", "sense.md", "topics.md"] {
            let text = fs::read_to_string(segment.join("talents").join(file)).unwrap();
            assert_eq!(text.contains("Left out:"), partial, "{file}: {text}");
        }
        let talents = segment.join("talents");
        let entity_path = talents.join("sense.md");
        let entity = fs::read_to_string(&entity_path).unwrap();
        let descriptor = fs::read_to_string(entity_path.with_extension("md.display")).unwrap();
        assert!(!descriptor.contains("Editor"));
        let view = solstone_core_format::stored_markdown::project_sense_file(
            &context.journal,
            &entity_path,
            entity.trim(),
            "en-XA",
        )
        .unwrap();
        assert!(view.starts_with("- Editor"));
        assert!(!view.contains("role="));
        assert_eq!(talents.join("activity.md.display").is_file(), partial);
        if partial {
            let body = fs::read_to_string(talents.join("activity.md")).unwrap();
            let shown = solstone_core_format::stored_markdown::project_file(
                &context.journal,
                &talents.join("activity.md"),
                body.trim(),
                "en-XA",
                None,
            )
            .unwrap();
            let note = solstone_core_format::stored_markdown::Message::PartialInput.render("en-XA");
            assert!(shown.starts_with(&format!("kept summary\n\n{note}")));
        }
        for file in ["sense.json", "density.json"] {
            let saved: Value =
                serde_json::from_slice(&fs::read(segment.join("talents").join(file)).unwrap())
                    .unwrap();
            assert_eq!(saved.get("partial_input").is_some(), partial, "{file}");
        }
    }
}

#[test]
fn published_topics_bind_the_exact_text_through_partial_and_empty_results() {
    use solstone_core_format::content::topics::{SENSE_INPUT_KINDS, TopicDocument};

    let (_journal, context) = fixture_journal();
    let segment = context.day_dir.join("default/120000_60");
    let path = format!("{DAY}/default/120000_60/talents/topics.md");
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    let publish = |log: &mut RunLogWriter, words: &[&str], partial: bool, topics: &[&str]| {
        let mut sense = serde_json::json!({
            "density": "active", "content_type": "social", "activity_summary": "Talked.",
            "facets": [], "topics": topics,
        });
        sense[SENSE_INPUT_KINDS] = serde_json::json!(words);
        if partial {
            sense["partial_input"] = serde_json::json!({"dropped_entries": 2});
        }
        write_sense_and_change(
            &context,
            log,
            "120000_60",
            Some("default"),
            &segment,
            sense.as_object().unwrap(),
        )
        .unwrap();
        TopicDocument::read(&context.journal, &path).unwrap()
    };
    let speech = publish(&mut log, &["transcripts"], false, &["Shared ideas"]);
    assert_eq!(speech.kinds, Some([AdmittedCategory::Transcripts].into()));
    assert!(speech.text.contains("Shared ideas"));
    let mixed = publish(
        &mut log,
        &["transcripts", "screen_text"],
        false,
        &["Shared ideas"],
    );
    assert_eq!(mixed.text, speech.text);
    assert_eq!(
        mixed.kinds,
        Some([AdmittedCategory::Transcripts, AdmittedCategory::ScreenText].into())
    );
    let partial = publish(
        &mut log,
        &["transcripts", "screen_text"],
        true,
        &["Shared ideas"],
    );
    assert!(partial.text.contains("Left out:"));
    assert_eq!(partial.kinds, mixed.kinds);
    assert!(segment.join("talents/topics.md.display").is_file());
    let empty = publish(&mut log, &["transcripts"], false, &[]);
    assert!(empty.text.is_empty());
    assert_eq!(empty.kinds, speech.kinds);
    assert!(!segment.join("talents/topics.md.display").exists());
    // An interrupted write or damaged record must not inherit the narrower set.
    fs::write(segment.join("talents/topics.md"), &mixed.text).unwrap();
    assert_eq!(
        TopicDocument::read(&context.journal, &path).unwrap().kinds,
        None
    );
}

fn fixture_journal() -> (tempfile::TempDir, ThinkContext) {
    let journal = tempfile::tempdir().unwrap();
    let config_path = journal.path().join("config/journal.json");
    fs::create_dir_all(config_path.parent().unwrap()).unwrap();
    fs::write(
        &config_path,
        r#"{"providers":{"active":{"provider":"openai","model":"test-model"}}}"#,
    )
    .unwrap();
    let day_dir = crate::day::create_day(journal.path(), DAY).unwrap();
    let context =
        ThinkContext::new(journal.path(), DAY.to_owned(), day_dir, NOW).expect("think context");
    (journal, context)
}

fn drain_and_chunk_text_contains(journal: &Path, rel_path: &str, substring: &str) -> bool {
    solstone_core_indexer_store::todo::drain(journal, Default::default()).unwrap();
    let conn = open_index(journal).expect("open index db");
    let text: Option<String> = conn
        .query_row(
            "SELECT content FROM chunks WHERE path=?",
            [rel_path],
            |row| row.get(0),
        )
        .ok();
    text.is_some_and(|t| t.contains(substring))
}

#[test]
fn actual_results_with_entities_indexes_activity_sense_md_and_sense_json() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();

    let segment_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    let lease = solstone_core_journal_io::hold_lock(
        solstone_core_indexer_store::db::db_path(&context.journal),
        Default::default(),
    )
    .unwrap();

    let sense_val = serde_json::json!({
        "density": "active",
        "content_type": "work",
        "activity_summary": "Sprint planning discussion for the new release",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": [{
            "type": "person",
            "name": "Alice Developer",
            "role": "lead",
            "source": "transcript",
            "context": "project planning"
        }]
    });

    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment_dir,
        sense_val.as_object().unwrap(),
    )
    .unwrap();
    log.finish().unwrap();

    let keys = solstone_core_indexer_store::todo::inspect(&context.journal)
        .unwrap()
        .keys;
    for name in ["activity.md", "sense.md", "sense.json"] {
        assert!(
            keys.contains(&format!("{DAY}/default/120000_60/talents/{name}")),
            "{keys:?}"
        );
    }
    assert!(!solstone_core_indexer_store::db::db_path(&context.journal).exists());
    drop(lease);

    // 1. activity.md is indexed and searchable in SQLite chunks
    let rel_activity = "20260813/default/120000_60/talents/activity.md";
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        rel_activity,
        "Sprint planning"
    ));

    // 2. sense.md is indexed and searchable in SQLite chunks
    let rel_sense_md = "20260813/default/120000_60/talents/sense.md";
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        rel_sense_md,
        "Alice Developer"
    ));

    // 3. sense.json is indexed content (agents never read it), so its
    // attempt indexes it at publication rather than waiting for the next scan
    let records = oplog_records(&context.journal, DAY, "segment");
    let sense_json_attempts: Vec<_> = records
        .iter()
        .filter(|r| {
            r["event"] == "index.enqueue"
                && r["path"]
                    .as_str()
                    .is_some_and(|p| p.ends_with("sense.json"))
        })
        .collect();
    assert!(!sense_json_attempts.is_empty());
    for attempt in sense_json_attempts {
        assert_eq!(attempt["outcome"], "queued");
    }
    let rel_sense_json = "20260813/default/120000_60/talents/sense.json";
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        rel_sense_json,
        "Sprint planning"
    ));

    // 4. A result that lists no one takes the earlier list with it, from the
    // segment and from search.
    let sense_md_path = segment_dir.join("talents/sense.md");
    let receipt_path = segment_dir.join("talents/sense.md.display");
    assert!(sense_md_path.is_file() && receipt_path.is_file());
    let empty_entity_sense = serde_json::json!({
        "density": "active",
        "content_type": "work",
        "activity_summary": "Sprint planning discussion for the new release",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": []
    });
    let mut log2 = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log2,
        "120000_60",
        Some("default"),
        &segment_dir,
        empty_entity_sense.as_object().unwrap(),
    )
    .unwrap();
    log2.finish().unwrap();
    let attempts = oplog_records(&context.journal, DAY, "segment")
        .into_iter()
        .filter(|row| row["event"] == "index.enqueue")
        .collect::<Vec<_>>();
    assert!(attempts.iter().all(|row| row["outcome"] != "failed"));
    let removal = attempts
        .iter()
        .rfind(|row| row["path"].as_str().unwrap().ends_with("sense.md"))
        .unwrap();
    assert_eq!(removal["outcome"], "queued");

    assert!(!sense_md_path.exists());
    assert!(!receipt_path.exists());
    assert!(!drain_and_chunk_text_contains(
        &context.journal,
        rel_sense_md,
        "Alice Developer"
    ));
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        rel_activity,
        "Sprint planning"
    ));
}

#[test]
fn a_result_without_a_meeting_takes_the_earlier_speakers_with_it() {
    let (_journal, context) = fixture_journal();
    let segment = context.day_dir.join("default/120000_60");
    let speakers = segment.join("talents/speakers.json");
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    let mut publish = |sense: Value| {
        write_sense_and_change(
            &context,
            &mut log,
            "120000_60",
            Some("default"),
            &segment,
            sense.as_object().unwrap(),
        )
    };
    let result = |meeting: bool, speakers: Value| {
        serde_json::json!({"density":"active","content_type":"meeting","activity_summary":"Talked.",
            "entities":[],"facets":[],"meeting_detected":meeting,"speakers":speakers})
    };
    let saved = || serde_json::from_slice::<Value>(&fs::read(&speakers).unwrap()).unwrap();
    publish(result(true, serde_json::json!(["Mina", "Tom"]))).unwrap();
    publish(result(true, serde_json::json!(["Mina"]))).unwrap();
    assert_eq!(saved(), serde_json::json!(["Mina"]));
    publish(result(false, serde_json::json!([]))).unwrap();
    assert!(!speakers.exists());
    // Nothing to remove the second time.
    publish(result(false, serde_json::json!([]))).unwrap();
    assert!(!speakers.exists());
}

#[test]
fn a_result_that_was_never_saved_leaves_the_earlier_lists() {
    let (_journal, mut context) = fixture_journal();
    let segment = context.day_dir.join("default/120000_60");
    let talents = segment.join("talents");
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    let before = serde_json::json!({"density":"active","content_type":"meeting","activity_summary":"Talked.",
        "entities":[{"type":"Person","name":"Mina"}],"facets":[],"meeting_detected":true,"speakers":["Mina"]});
    write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment,
        before.as_object().unwrap(),
    )
    .unwrap();
    let kept = ["sense.md", "speakers.json"].map(|name| fs::read(talents.join(name)).unwrap());
    let after = serde_json::json!({"density":"active","content_type":"meeting","activity_summary":"Read.",
        "entities":[],"facets":[],"meeting_detected":false,"speakers":[]});
    context.cancel_checkpoint = Arc::new(|| true);
    assert!(
        write_sense_and_change(
            &context,
            &mut log,
            "120000_60",
            Some("default"),
            &segment,
            after.as_object().unwrap(),
        )
        .is_err()
    );
    assert_eq!(
        ["sense.md", "speakers.json"].map(|name| fs::read(talents.join(name)).unwrap()),
        kept
    );
    // A result that doesn't say who or what was there says nothing about the
    // earlier lists.
    context.cancel_checkpoint = Arc::new(|| false);
    write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment,
        serde_json::json!({"density":"active","content_type":"meeting","activity_summary":"Read.","facets":[]})
            .as_object()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        ["sense.md", "speakers.json"].map(|name| fs::read(talents.join(name)).unwrap()),
        kept
    );
}

/// A result carried over from the segment before may turn out not to hold, and then
/// the model is asked. Until it answers, the earlier lists stay where they are.
#[test]
fn a_carried_over_result_leaves_the_earlier_lists_until_it_is_known_to_hold() {
    let (_journal, context) = fixture_journal();
    let segment = context.day_dir.join("default/120000_60");
    let talents = segment.join("talents");
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    let mut save = |sense: Value, earlier| {
        save_sense_and_change(
            &context,
            &mut log,
            "120000_60",
            Some("default"),
            &segment,
            sense.as_object().unwrap(),
            earlier,
        )
        .unwrap();
    };
    let listed = || {
        drain_and_chunk_text_contains(
            &context.journal,
            "20260813/default/120000_60/talents/sense.md",
            "Mina",
        )
    };
    save(
        serde_json::json!({"density":"active","content_type":"meeting","activity_summary":"Talked.",
            "entities":[{"type":"Person","name":"Mina"}],"facets":[],"meeting_detected":true,"speakers":["Mina"]}),
        EarlierLists::End,
    );
    assert!(listed());
    let carried = serde_json::json!({"density":"active","content_type":"work","activity_summary":"Read.",
        "entities":[],"facets":[],"meeting_detected":false,"continuation_of":"115900_60"});
    save(carried.clone(), EarlierLists::Keep);
    assert!(talents.join("sense.md").is_file() && talents.join("speakers.json").is_file());
    assert!(listed());
    save(carried, EarlierLists::End);
    assert!(!talents.join("sense.md").exists() && !talents.join("speakers.json").exists());
    assert!(!listed());
}

/// The next run finds no list to remove, so this one has to tell Search.
#[test]
fn search_drops_a_removed_list_even_when_the_run_stops_right_after() {
    let (_journal, mut context) = fixture_journal();
    let segment = context.day_dir.join("default/120000_60");
    let sense_md = segment.join("talents/sense.md");
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    let mut save = |context: &ThinkContext, sense: Value| {
        write_sense_and_change(
            context,
            &mut log,
            "120000_60",
            Some("default"),
            &segment,
            sense.as_object().unwrap(),
        )
    };
    let listed = |context: &ThinkContext| {
        drain_and_chunk_text_contains(
            &context.journal,
            "20260813/default/120000_60/talents/sense.md",
            "Mina",
        )
    };
    save(
        &context,
        serde_json::json!({"density":"active","content_type":"meeting","activity_summary":"Talked.",
            "entities":[{"type":"Person","name":"Mina"}],"facets":[],"meeting_detected":true,"speakers":["Mina"]}),
    )
    .unwrap();
    assert!(listed(&context));
    let gone = sense_md.clone();
    context.cancel_checkpoint = Arc::new(move || !gone.exists());
    let stopped = save(
        &context,
        serde_json::json!({"density":"active","content_type":"work","activity_summary":"Read.",
            "entities":[],"facets":[],"meeting_detected":false}),
    );
    assert!(stopped.is_err());
    assert!(!sense_md.exists());
    assert!(!listed(&context));
}

/// A look at `segment` that lists `found`, each a `(facet, type, name)`.
fn look(found: &[(&str, &str, &str)]) -> Value {
    serde_json::json!({"density":"active","content_type":"work","activity_summary":"Talked.",
        "facets":found.iter().map(|(facet, _, _)| serde_json::json!({"facet":facet,"level":"high"})).collect::<Vec<_>>(),
        "entities":found.iter().map(|(facet, kind, name)| serde_json::json!({"facet":facet,"type":kind,"name":name})).collect::<Vec<_>>()})
}

fn save_look(context: &ThinkContext, segment: &Path, sense: &Value) -> Result<Value, String> {
    let stream = segment.parent().unwrap().file_name().unwrap();
    write_sense_and_change(
        context,
        &mut RunLogWriter::open(&context.journal, DAY, "segment"),
        segment.file_name().unwrap().to_str().unwrap(),
        stream.to_str(),
        segment,
        sense.as_object().unwrap(),
    )
}

/// What detection files from a look at `segment`.
fn file_look(context: &ThinkContext, segment: &Path, found: &[(&str, &str, &str)]) {
    for (facet, kind, name) in found {
        solstone_core_facets::upsert_detection_segment(
            &context.journal,
            facet,
            DAY,
            &solstone_core_journal_io::segment_origin(segment),
            &[solstone_core_facets::DetectedEntityInput {
                entity_type: (*kind).to_owned(),
                name: (*name).to_owned(),
                description: format!("{name} came up."),
            }],
        )
        .unwrap();
    }
}

/// A journal with two facets, and two segments whose first looks both found
/// Tobias at work. The first also found him at home.
fn journal_with_tobias() -> (tempfile::TempDir, ThinkContext, [std::path::PathBuf; 2]) {
    let (journal, context) = fixture_journal();
    for (facet, title) in [("work", "Work"), ("home", "Home")] {
        solstone_core_facets::create_facet(&context.journal, facet, title, "", "", "", None)
            .unwrap();
    }
    let segments =
        ["120000_60", "130000_60"].map(|name| context.day_dir.join("default").join(name));
    let first = [TOBIAS, ("home", "Person", "Tobias Fenn")];
    for (segment, found) in segments.iter().zip([&first[..], &first[..1]]) {
        save_look(&context, segment, &look(found)).unwrap();
        file_look(&context, segment, found);
    }
    (journal, context, segments)
}

const TOBIAS: (&str, &str, &str) = ("work", "Person", "Tobias Fenn");
const MINA: (&str, &str, &str) = ("home", "Person", "Mina Okafor");

fn detected(context: &ThinkContext, facet: &str) -> Vec<Value> {
    solstone_core_facets::read_detected_entities(&context.journal, facet, DAY).unwrap()
}

fn detected_names(context: &ThinkContext, facet: &str) -> Vec<String> {
    detected(context, facet)
        .iter()
        .map(|row| row["name"].as_str().unwrap().to_owned())
        .collect()
}

fn search_finds(context: &ThinkContext, facet: &str, words: &str) -> bool {
    solstone_core_indexer_store::todo::drain(&context.journal, Default::default()).unwrap();
    open_index(&context.journal)
        .unwrap()
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM chunks WHERE path=? AND instr(content, ?))",
            [&format!("facets/{facet}/entities/{DAY}.jsonl"), words],
            |row| row.get(0),
        )
        .unwrap()
}

/// Who an earlier look found and the new one doesn't goes, from every facet and from
/// search. Another segment that found them keeps them.
#[test]
fn who_a_new_look_no_longer_finds_goes_with_the_earlier_one() {
    for found in [&[][..], &[MINA][..]] {
        let (_journal, context, segments) = journal_with_tobias();
        assert!(search_finds(&context, "home", "Tobias Fenn"));
        save_look(&context, &segments[0], &look(found)).unwrap();
        file_look(&context, &segments[0], found);
        let left: Vec<_> = found.iter().map(|(_, _, name)| *name).collect();
        assert_eq!(detected_names(&context, "home"), left);
        assert!(!search_finds(&context, "home", "Tobias Fenn"));
        assert_eq!(
            search_finds(&context, "home", "Mina Okafor"),
            !left.is_empty()
        );
        // The other segment found him too.
        let work = detected(&context, "work");
        assert_eq!(work.len(), 1);
        let other = solstone_core_journal_io::segment_origin(&segments[1]);
        assert_eq!(work[0]["segments"], serde_json::json!([other]));
        assert!(search_finds(&context, "work", "Tobias Fenn"));
        save_look(&context, &segments[1], &look(found)).unwrap();
        assert!(detected(&context, "work").is_empty());
        assert!(!search_finds(&context, "work", "Tobias Fenn"));
    }
}

/// A detection can still be filing what the earlier look found while the new one is
/// saved. What it files goes too.
#[test]
fn who_is_filed_from_the_earlier_look_while_the_new_one_is_saved_goes_too() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None).unwrap();
    let segment = context.day_dir.join("default/120000_60");
    save_look(&context, &segment, &look(&[TOBIAS])).unwrap();
    std::thread::scope(|scope| {
        let filing = solstone_core_facets::hold_facet_trust_lock(&context.journal).unwrap();
        let (saved, new_look) = std::sync::mpsc::channel();
        let (context, segment) = (&context, &segment);
        scope.spawn(move || {
            let _ = saved.send(save_look(context, segment, &look(&[])).map(drop));
        });
        // Long enough to get as far as it can without the lock.
        let early = new_look.recv_timeout(std::time::Duration::from_millis(500));
        file_look(context, segment, &[TOBIAS]);
        drop(filing);
        early.unwrap_or_else(|_| new_look.recv().unwrap()).unwrap();
    });
    assert!(detected_names(&context, "work").is_empty());
}

/// A segment looked at for the first time has nobody to take out, so it is saved
/// however long another detection takes, and what others found is left alone.
#[test]
fn a_first_look_is_saved_while_detections_are_busy() {
    let (_journal, context, segments) = journal_with_tobias();
    let first = segments[0].with_file_name("140000_60");
    std::thread::scope(|scope| {
        let _busy = solstone_core_facets::hold_facet_trust_lock(&context.journal).unwrap();
        let (saved, look_saved) = std::sync::mpsc::channel();
        let (context, first) = (&context, &first);
        scope.spawn(move || {
            let _ = saved.send(save_look(context, first, &look(&[MINA])).map(drop));
        });
        look_saved
            .recv_timeout(std::time::Duration::from_secs(30))
            .expect("the first look waited")
            .unwrap();
    });
    assert_eq!(detected_names(&context, "work"), ["Tobias Fenn"]);
}

/// What the owner wrote of someone stays whether or not a new look finds them.
#[test]
fn a_new_look_keeps_what_the_owner_wrote() {
    for found in [&[TOBIAS][..], &[][..]] {
        let (_journal, context, segments) = journal_with_tobias();
        let before = detected(&context, "work");
        let words = "Met him at the harbour.";
        solstone_core_facets::update_detected_entity(
            &context.journal,
            "work",
            DAY,
            None,
            TOBIAS.2,
            words,
        )
        .unwrap();
        for segment in &segments {
            save_look(&context, segment, &look(found)).unwrap();
            file_look(&context, segment, found);
        }
        let after = detected(&context, "work");
        assert_eq!(after.len(), 1, "{after:?}");
        assert_eq!(after[0]["id"], before[0]["id"]);
        assert_eq!(after[0]["description"], words);
        assert_eq!(after[0].get("segments").is_some(), !found.is_empty());
        assert!(search_finds(&context, "work", words));
    }
}

/// Only a whole, new look says who is no longer there.
#[test]
fn a_look_that_is_partial_or_carried_over_takes_nobody_out() {
    let (_journal, context, segments) = journal_with_tobias();
    let read = |facet: &str| {
        fs::read(
            context
                .journal
                .join(format!("facets/{facet}/entities/{DAY}.jsonl")),
        )
        .unwrap()
    };
    let before = ["work", "home"].map(read);
    let mut unsaid = look(&[]);
    unsaid.as_object_mut().unwrap().remove("entities");
    let mut partial = look(&[MINA]);
    partial["partial_input"] = serde_json::json!({"dropped_entries": 2});
    let mut carried = look(&[]);
    carried["continuation_of"] = serde_json::json!("115900_60");
    for sense in [unsaid, partial, carried] {
        save_look(&context, &segments[0], &sense).unwrap();
        assert_eq!(["work", "home"].map(read), before, "{sense}");
    }
}

/// A day's file that can't be read whole is left as it is, and the next run finishes.
#[test]
fn a_damaged_day_of_detections_is_left_as_it_is_until_it_can_be_read() {
    let (_journal, context, segments) = journal_with_tobias();
    let path = context
        .journal
        .join(format!("facets/work/entities/{DAY}.jsonl"));
    let whole = fs::read_to_string(&path).unwrap();
    let damaged = format!("{whole}{{\"type\":\"Person\",\"na");
    fs::write(&path, &damaged).unwrap();
    assert!(save_look(&context, &segments[0], &look(&[])).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), damaged);
    // Nothing is wrong with the other facet's.
    assert!(detected(&context, "home").is_empty());
    fs::write(&path, whole).unwrap();
    save_look(&context, &segments[0], &look(&[])).unwrap();
    let other = solstone_core_journal_io::segment_origin(&segments[1]);
    assert_eq!(
        detected(&context, "work")[0]["segments"],
        serde_json::json!([other])
    );
}

/// A purchase whose shop was renamed, seen again.
#[test]
fn a_purchase_seen_again_loses_only_the_name_it_no_longer_has() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None).unwrap();
    let segment = context.day_dir.join("lunchmoney.123").join("120000_300");
    fs::create_dir_all(segment.join("talents")).unwrap();
    fs::write(segment.join("transaction_rows.jsonl"), "{}").unwrap();
    fs::write(segment.join("transaction_summary.md"), "Cedar Cafe").unwrap();
    for (found, names) in [
        (["Cedar Cafe", "Fox"], ["Cedar Cafe", "Fox"]),
        (["Cedar Cafe", "Fox Books"], ["Cedar Cafe", "Fox Books"]),
    ] {
        let found = found.map(|name| ("work", "Company", name));
        let mut sense = look(&found);
        sense["content_type"] = serde_json::json!("transactions");
        fs::write(segment.join("talents/sense.json"), sense.to_string()).unwrap();
        save_look(&context, &segment, &sense).unwrap();
        file_look(&context, &segment, &found);
        assert_eq!(detected_names(&context, "work"), names);
    }
}

/// A look that ends the segment's thinking files nobody, and one that failed or was
/// left out says nothing.
#[test]
fn a_segment_run_takes_out_who_its_new_look_does_not_find() {
    let sense_talent = "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n";
    let screen = || serde_json::json!({"frame_id": 1, "timestamp": 0, "analysis": {}});
    for (ending, stays) in [
        ("redundant", false),
        ("idle", false),
        ("failed", true),
        ("skipped", true),
    ] {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, _) = segment_context(journal.path(), roots.path(), sense_talent);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        thought_predecessor(journal.path(), "090500_300");
        let segment = segment_dir(journal.path(), DAY, "091000_300");
        if ending == "redundant" {
            write_screen(&segment, screen());
        } else {
            fs::write(segment.join("imported.md"), "a few new words").unwrap();
        }
        file_look(&context, &segment, &[TOBIAS]);
        let mut sense = look(&[("work", "Person", "Mina Okafor")]);
        match ending {
            "idle" => sense["density"] = serde_json::json!("idle"),
            "failed" => {
                sense.as_object_mut().unwrap().remove("density");
            }
            _ => {}
        }
        write_sense_output(&context, "091000_300", sense);
        let skip = if ending == "skipped" {
            vec!["sense".to_owned()]
        } else {
            Vec::new()
        };
        let result = run_segment_with(
            &context,
            journal.path(),
            "091000_300",
            false,
            false,
            2,
            Some(std::time::Duration::from_secs(610)),
            &skip,
        );
        assert_eq!(result.failed, usize::from(ending == "failed"), "{ending}");
        if ending == "redundant" {
            let change: Value =
                serde_json::from_slice(&fs::read(segment.join("talents/change.json")).unwrap())
                    .unwrap();
            assert_eq!(change["change_class"], ending);
        }
        assert_eq!(!detected(&context, "work").is_empty(), stays, "{ending}");
    }
}

#[test]
fn no_input_and_retained_retry_paths_reach_write_sense_and_change() {
    // Confirmed call sites reaching write_sense_and_change: segment.rs:225 (retained routing retry) and segment.rs:240 (no-input).
    let (_journal, context) = fixture_journal();
    let segment_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("120000_60");
    fs::create_dir_all(&segment_dir).unwrap();

    let idle_sense = serde_json::json!({
        "density": "idle",
        "content_type": "idle",
        "activity_summary": "",
        "facets": []
    });

    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    let change = write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment_dir,
        idle_sense.as_object().unwrap(),
    )
    .unwrap();
    log.finish().unwrap();

    assert_eq!(change["change_class"], "idle");
    assert!(segment_dir.join("talents/activity.md").exists());
    assert!(segment_dir.join("talents/sense.json").exists());
    assert!(segment_dir.join("talents/facets.json").exists());
    assert!(segment_dir.join("talents/density.json").exists());
}

#[test]
fn later_error_on_routing_rejected_stops_before_facets_json() {
    struct FailingSink {
        buffer: Arc<Mutex<Vec<u8>>>,
    }

    impl std::io::Write for FailingSink {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            if let Ok(text) = std::str::from_utf8(buf)
                && text.contains("facet.routing_rejected")
            {
                return Err(std::io::Error::other("routing rejected sink write error"));
            }
            self.buffer.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let (_journal, context) = fixture_journal();
    let segment_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("120000_60");
    fs::create_dir_all(&segment_dir).unwrap();

    let buffer = Arc::new(Mutex::new(Vec::new()));
    let sink = FailingSink {
        buffer: buffer.clone(),
    };
    let mut log = RunLogWriter::with_sink(context.journal.join("chronicle/20260813/health"), sink);

    let sense_val = serde_json::json!({
        "density": "active",
        "content_type": "work",
        "activity_summary": "Summary before error",
        "facets": [{"facet": "unknown_facet_slug", "level": "high"}]
    });

    let result = write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment_dir,
        sense_val.as_object().unwrap(),
    );
    assert!(
        result.is_err(),
        "expected run-log finish error from log.finish()?"
    );

    let activity_path = segment_dir.join("talents/activity.md");
    assert!(activity_path.exists());
    assert_eq!(
        fs::read_to_string(&activity_path).unwrap(),
        "Summary before error"
    );

    let written = buffer.lock().unwrap().clone();
    let written_str = String::from_utf8_lossy(&written);
    assert!(written_str.contains("index.enqueue"));

    let facets_path = segment_dir.join("talents/facets.json");
    assert!(
        !facets_path.exists(),
        "facets.json must be absent when error occurs before write"
    );
}

#[test]
fn segment_reassignment_refreshes_sibling_text_and_classification() {
    let (_journal, context) = fixture_journal();

    solstone_core_facets::create_facet(
        context.journal.as_path(),
        "facet-a",
        "Facet A",
        "",
        "",
        "",
        None,
    )
    .unwrap();
    let id_a =
        solstone_core_facets::observe_facet_write_identity(context.journal.as_path(), "facet-a")
            .unwrap();

    solstone_core_facets::create_facet(
        context.journal.as_path(),
        "facet-b",
        "Facet B",
        "",
        "",
        "",
        None,
    )
    .unwrap();
    let id_b =
        solstone_core_facets::observe_facet_write_identity(context.journal.as_path(), "facet-b")
            .unwrap();

    let seg1_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("import.document")
        .join("120000_60");
    let seg1_talents = seg1_dir.join("talents");
    fs::create_dir_all(&seg1_talents).unwrap();

    let notes_path = seg1_talents.join("notes.md");
    fs::write(&notes_path, "Untouched sibling notes text").unwrap();
    let imported_path = seg1_dir.join("imported.md");
    let transcript_path = seg1_dir.join("record_transcript.md");
    fs::write(&imported_path, "Untouched imported document").unwrap();
    fs::write(&transcript_path, "Untouched imported transcript").unwrap();
    fs::write(seg1_dir.join("screen.jsonl"), "raw screen input").unwrap();

    let nested_dir = seg1_talents.join("work");
    fs::create_dir_all(&nested_dir).unwrap();
    let nested_path = nested_dir.join("nested.md");
    fs::write(&nested_path, "Nested directory text").unwrap();

    let seg2_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("import.document")
        .join("130000_60");
    let seg2_talents = seg2_dir.join("talents");
    fs::create_dir_all(&seg2_talents).unwrap();
    let seg2_other_path = seg2_talents.join("other.md");
    fs::write(&seg2_other_path, "Other segment markdown").unwrap();

    // 1. First call assigns Facet A
    let sense_a = serde_json::json!({
        "density": "active",
        "content_type": "work",
        "activity_summary": "First assignment to Facet A",
        "facets": [{"facet": "facet-a", "level": "high"}],
        "entities": []
    });
    let mut log1 = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log1,
        "120000_60",
        Some("import.document"),
        &seg1_dir,
        sense_a.as_object().unwrap(),
    )
    .unwrap();
    log1.finish().unwrap();

    // Also assign seg2 to Facet A
    let mut log_seg2 = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log_seg2,
        "130000_60",
        Some("import.document"),
        &seg2_dir,
        sense_a.as_object().unwrap(),
    )
    .unwrap();
    log_seg2.finish().unwrap();

    // Verify notes.md has Facet A
    let rel_notes = "20260813/import.document/120000_60/talents/notes.md";
    let ids_after_a = drain_and_stored_chunk_facet_ids(&context.journal, rel_notes)
        .unwrap()
        .expect("notes indexed");
    assert_eq!(ids_after_a, vec![id_a.clone()]);

    // 2. Second call assigns Facet B with entity (produces sense.md)
    let sense_b = serde_json::json!({
        "density": "active",
        "content_type": "work",
        "activity_summary": "Second assignment to Facet B",
        "facets": [{"facet": "facet-b", "level": "high"}],
        "entities": [{
            "type": "tool",
            "name": "RustCompiler",
            "role": "tool",
            "source": "transcript",
            "context": "build process"
        }]
    });
    let mut log2 = RunLogWriter::open(&context.journal, DAY, "reassign");
    write_sense_and_change(
        &context,
        &mut log2,
        "120000_60",
        Some("import.document"),
        &seg1_dir,
        sense_b.as_object().unwrap(),
    )
    .unwrap();
    log2.finish().unwrap();

    // Verify notes.md was refreshed to Facet B
    let ids_after_b = drain_and_stored_chunk_facet_ids(&context.journal, rel_notes)
        .unwrap()
        .expect("notes reindexed");
    assert_eq!(ids_after_b, vec![id_b.clone()]);

    // Verify activity.md has Facet B
    let rel_activity = "20260813/import.document/120000_60/talents/activity.md";
    let ids_activity = drain_and_stored_chunk_facet_ids(&context.journal, rel_activity)
        .unwrap()
        .expect("activity indexed");
    assert_eq!(ids_activity, vec![id_b.clone()]);

    // Verify seg2 other.md remains on Facet A
    let rel_seg2_other = "20260813/import.document/130000_60/talents/other.md";
    let ids_seg2 = drain_and_stored_chunk_facet_ids(&context.journal, rel_seg2_other)
        .unwrap()
        .expect("other indexed");
    assert_eq!(ids_seg2, vec![id_a.clone()]);

    // Verify oplog index attempts for reassign run:
    let reassign_records = oplog_records(&context.journal, DAY, "reassign");
    let attempted_paths = reassign_records
        .iter()
        .filter(|r| r["event"] == "index.enqueue")
        .map(|r| r["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    let unique_paths = attempted_paths
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        attempted_paths.len(),
        unique_paths.len(),
        "each path is attempted once"
    );
    assert_eq!(
        attempted_paths
            .iter()
            .filter(|p| p.ends_with("activity.md"))
            .count(),
        1
    );
    assert!(!attempted_paths.iter().any(|p| p.ends_with("screen.jsonl")));
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        rel_activity,
        "Second assignment"
    ));
    for path in ["imported.md", "record_transcript.md"] {
        let rel = format!("{DAY}/import.document/120000_60/{path}");
        assert_eq!(
            drain_and_stored_chunk_facet_ids(&context.journal, &rel)
                .unwrap()
                .unwrap(),
            vec![id_b.clone()]
        );
        assert_eq!(attempted_paths.iter().filter(|p| **p == rel).count(), 1);
    }

    let sense_md_attempts: Vec<_> = reassign_records
        .iter()
        .filter(|r| {
            r["event"] == "index.enqueue"
                && r["path"].as_str().is_some_and(|p| p.ends_with("sense.md"))
        })
        .collect();
    assert_eq!(
        sense_md_attempts.len(),
        1,
        "sense.md must have exactly 1 index attempt"
    );

    let nested_attempts: Vec<_> = reassign_records
        .iter()
        .filter(|r| {
            r["event"] == "index.enqueue"
                && r["path"].as_str().is_some_and(|p| p.contains("nested.md"))
        })
        .collect();
    assert_eq!(
        nested_attempts.len(),
        0,
        "nested file must not be in attempts"
    );
    let mut unchanged_log = RunLogWriter::open(&context.journal, DAY, "unchanged");
    write_sense_and_change(
        &context,
        &mut unchanged_log,
        "120000_60",
        Some("import.document"),
        &seg1_dir,
        sense_b.as_object().unwrap(),
    )
    .unwrap();
    unchanged_log.finish().unwrap();
    let unchanged_records = oplog_records(&context.journal, DAY, "unchanged");
    assert!(
        !unchanged_records
            .iter()
            .any(|r| r["event"] == "index.enqueue"
                && r["path"].as_str().is_some_and(|p| p.ends_with("notes.md")
                    || p.ends_with("imported.md")
                    || p.ends_with("record_transcript.md")))
    );
}

#[test]
fn a_later_projection_write_failure_still_indexes_earlier_saved_activity() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None).unwrap();
    let segment = context
        .journal
        .join(format!("chronicle/{DAY}/default/120000_60"));
    fs::create_dir_all(segment.join("talents/density.json")).unwrap();
    let sense = serde_json::json!({
        "density": "active",
        "activity_summary": "Activity saved before the density write fails",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": []
    });
    let mut log = RunLogWriter::open(&context.journal, DAY, "partial-projection");
    let result = write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment,
        sense.as_object().unwrap(),
    );
    assert!(
        result.is_err(),
        "the original source-publication error must remain an error"
    );
    log.finish().unwrap();
    let path = "20260813/default/120000_60/talents/activity.md";
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        path,
        "before the density write fails"
    ));
    let records = oplog_records(&context.journal, DAY, "partial-projection");
    let attempts = records
        .iter()
        .filter(|r| r["event"] == "index.enqueue" && r["path"] == path)
        .collect::<Vec<_>>();
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0]["outcome"], "queued");
}

#[test]
fn multi_path_index_failure_records_oplog_and_preserves_successful_indexes() {
    struct PartialFailingIndexBoundary {
        failing_suffix: &'static str,
    }

    impl IndexBoundary for PartialFailingIndexBoundary {
        fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<(), String> {
            if path.to_string_lossy().ends_with(self.failing_suffix) {
                Err("index failed notes".to_owned())
            } else {
                solstone_core_indexer_store::todo::enqueue_path(journal, path)
                    .map_err(|e| e.to_string())
            }
        }
    }

    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();

    let segment_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("120000_60");
    let talents = segment_dir.join("talents");
    fs::create_dir_all(&talents).unwrap();
    fs::write(talents.join("notes.md"), "Notes file content").unwrap();

    let boundary = Arc::new(PartialFailingIndexBoundary {
        failing_suffix: "notes.md",
    });
    let context = context.with_index_boundary(boundary);

    let sense_val = serde_json::json!({
        "density": "active",
        "content_type": "work",
        "activity_summary": "Summary of active work",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": []
    });

    let mut log = RunLogWriter::open(&context.journal, DAY, "multipath");
    let res = write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment_dir,
        sense_val.as_object().unwrap(),
    );
    assert!(
        res.is_ok(),
        "write_sense_and_change must return Ok despite individual path index failures"
    );
    log.finish().unwrap();

    let records = oplog_records(&context.journal, DAY, "multipath");
    let notes_attempt = records
        .iter()
        .find(|r| {
            r["event"] == "index.enqueue"
                && r["path"].as_str().is_some_and(|p| p.ends_with("notes.md"))
        })
        .expect("notes.md attempt in oplog");
    assert_eq!(notes_attempt["outcome"], "failed");
    assert_eq!(notes_attempt["cause"], "index failed notes");

    let activity_attempt = records
        .iter()
        .find(|r| {
            r["event"] == "index.enqueue"
                && r["path"]
                    .as_str()
                    .is_some_and(|p| p.ends_with("activity.md"))
        })
        .expect("activity.md attempt in oplog");
    assert_eq!(activity_attempt["outcome"], "queued");

    // Successes are in index chunks
    let rel_activity = "20260813/default/120000_60/talents/activity.md";
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        rel_activity,
        "Summary of active work"
    ));
}

#[test]
fn topics_happy_path_indexes_topics_md_with_admitted_transcripts_classification() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();

    let segment_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("120000_60");
    fs::create_dir_all(&segment_dir).unwrap();

    fs::write(
        segment_dir.join("audio.jsonl"),
        r#"{"start": 1.0, "speaker": "Alice", "text": "We decided on the unique_arch_plan_alpha roadmap."}"#,
    )
    .unwrap();

    let sense_val = serde_json::json!({
        "density": "active",
        "content_type": "meeting",
        "activity_summary": "Architecture roadmap review",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": [],
        "topics": ["unique_arch_plan_alpha roadmap"],
        "quotes": [{
            "speaker": "wrong_speaker",
            "text": "“We decided on the unique_arch_plan_alpha roadmap.”"
        }]
    });

    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment_dir,
        sense_val.as_object().unwrap(),
    )
    .unwrap();
    log.finish().unwrap();

    let rel_topics = "20260813/default/120000_60/talents/topics.md";
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        rel_topics,
        "unique_arch_plan_alpha"
    ));

    let spec = resolve_spec(rel_topics).expect("topics.md resolves to spec");
    assert_eq!(spec.family, Family::Markdown);
    assert_eq!(
        spec.disposition,
        IndexDisposition::Admitted {
            category: AdmittedCategory::Transcripts,
            basis: ScopeBasis::SegmentAssigned,
        }
    );

    let stored = std::fs::read_to_string(segment_dir.join("talents/topics.md")).unwrap();
    let stamp = solstone_core_format::stored_markdown::index_stamp(
        &context.journal,
        &segment_dir.join("talents/topics.md"),
        &stored,
    )
    .unwrap();
    let database = open_index(&context.journal).unwrap();
    let saved: String = database
        .query_row(
            "SELECT display_stamp FROM files WHERE path=?",
            [rel_topics],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stamp, saved);
    let indexed = solstone_core_format::stored_markdown::IndexedDisplay::load(
        &context.journal,
        rel_topics,
        &stamp,
        "en-XA",
        solstone_core_format::stored_markdown::DisplayUse::SearchExcerpt,
    )
    .unwrap();
    let (idx, content): (i64, String) = database
        .query_row(
            "SELECT idx,content FROM chunks WHERE path=? AND content LIKE '%Alice:%'",
            [rel_topics],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let shown = indexed.get(idx, &content).unwrap();
    assert!(shown.contains("Alice: We decided on the unique_arch_plan_alpha roadmap."));
    assert!(
        shown.contains(&solstone_core_format::stored_markdown::Message::Quotes.render("en-XA"))
    );
    // Older writers replace the mtime row when they rebuild a file.
    database
        .execute(
            "REPLACE INTO files(path,mtime) SELECT path,mtime FROM files WHERE path=?",
            [rel_topics],
        )
        .unwrap();
    let after: Option<String> = database
        .query_row(
            "SELECT display_stamp FROM files WHERE path=?",
            [rel_topics],
            |r| r.get(0),
        )
        .unwrap();
    assert!(after.is_none());
    let topics_content = fs::read_to_string(segment_dir.join("talents/topics.md")).unwrap();
    assert!(
        topics_content.contains("- Alice: We decided on the unique_arch_plan_alpha roadmap.\n")
    );
}

#[test]
fn topics_emptied_second_call_clears_file_and_removes_indexed_chunks() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();

    // Segment 1: cleared by empty topics and quotes arrays
    let seg1_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("120000_60");
    fs::create_dir_all(&seg1_dir).unwrap();
    fs::write(
        seg1_dir.join("audio.jsonl"),
        r#"{"start": 1.0, "speaker": "Alice", "text": "Distinctive alpha keyword here."}"#,
    )
    .unwrap();

    let sense_active1 = serde_json::json!({
        "density": "active",
        "content_type": "meeting",
        "activity_summary": "Active session one",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": [],
        "topics": ["distinctive_alpha_topic"],
        "quotes": [{"speaker": "Alice", "text": "Distinctive alpha keyword here."}]
    });

    let mut log1 = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log1,
        "120000_60",
        Some("default"),
        &seg1_dir,
        sense_active1.as_object().unwrap(),
    )
    .unwrap();
    log1.finish().unwrap();

    let rel_topics1 = "20260813/default/120000_60/talents/topics.md";
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        rel_topics1,
        "distinctive_alpha_topic"
    ));

    // Second call: empty topics and quotes
    let sense_empty1 = serde_json::json!({
        "density": "active",
        "content_type": "meeting",
        "activity_summary": "Now empty session",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": [],
        "topics": [],
        "quotes": []
    });

    let mut log1_empty = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log1_empty,
        "120000_60",
        Some("default"),
        &seg1_dir,
        sense_empty1.as_object().unwrap(),
    )
    .unwrap();
    log1_empty.finish().unwrap();

    let seg1_topics_text = fs::read_to_string(seg1_dir.join("talents/topics.md")).unwrap();
    assert_eq!(seg1_topics_text, "");
    assert!(!drain_and_chunk_text_contains(
        &context.journal,
        rel_topics1,
        "distinctive_alpha_topic"
    ));

    // Segment 2: cleared by empty_input_sense_output()
    let seg2_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("121000_60");
    fs::create_dir_all(&seg2_dir).unwrap();
    fs::write(
        seg2_dir.join("audio.jsonl"),
        r#"{"start": 1.0, "speaker": "Bob", "text": "Distinctive beta keyword here."}"#,
    )
    .unwrap();

    let sense_active2 = serde_json::json!({
        "density": "active",
        "content_type": "meeting",
        "activity_summary": "Active session two",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": [],
        "topics": ["distinctive_beta_topic"],
        "quotes": [{"speaker": "Bob", "text": "Distinctive beta keyword here."}]
    });

    let mut log2 = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log2,
        "121000_60",
        Some("default"),
        &seg2_dir,
        sense_active2.as_object().unwrap(),
    )
    .unwrap();
    log2.finish().unwrap();

    let rel_topics2 = "20260813/default/121000_60/talents/topics.md";
    assert!(drain_and_chunk_text_contains(
        &context.journal,
        rel_topics2,
        "distinctive_beta_topic"
    ));

    // Second call: empty_input_sense_output()
    let idle_sense = crate::segment::empty_input_sense_output();
    let mut log2_idle = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log2_idle,
        "121000_60",
        Some("default"),
        &seg2_dir,
        &idle_sense,
    )
    .unwrap();
    log2_idle.finish().unwrap();

    let seg2_topics_text = fs::read_to_string(seg2_dir.join("talents/topics.md")).unwrap();
    assert_eq!(seg2_topics_text, "");
    assert!(!drain_and_chunk_text_contains(
        &context.journal,
        rel_topics2,
        "distinctive_beta_topic"
    ));
}

#[test]
fn topics_no_prior_file_keyless_and_empty_does_not_create_file() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();

    // Case 1: Keyless sense object (no topics or quotes keys)
    let seg1_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("122000_60");
    fs::create_dir_all(&seg1_dir).unwrap();

    let keyless_sense = serde_json::json!({
        "density": "idle",
        "content_type": "idle",
        "activity_summary": "Idle interval",
        "facets": [{"facet": "work", "level": "low"}],
        "entities": []
    });

    let mut log1 = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log1,
        "122000_60",
        Some("default"),
        &seg1_dir,
        keyless_sense.as_object().unwrap(),
    )
    .unwrap();
    log1.finish().unwrap();

    assert!(!seg1_dir.join("talents/topics.md").exists());
    let records1 = oplog_records(&context.journal, DAY, "segment");
    assert!(!records1.iter().any(|r| {
        r["event"] == "index.enqueue"
            && r["path"]
                .as_str()
                .is_some_and(|p| p.ends_with("talents/topics.md"))
    }));
    assert!(
        records1
            .iter()
            .any(|r| { r["kept"] == 0 && r["dropped"] == 0 })
    );

    // Case 2: Sense object with empty topics and quotes
    let seg2_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("123000_60");
    fs::create_dir_all(&seg2_dir).unwrap();

    let empty_sense = serde_json::json!({
        "density": "idle",
        "content_type": "idle",
        "activity_summary": "Idle interval two",
        "facets": [{"facet": "work", "level": "low"}],
        "entities": [],
        "topics": [],
        "quotes": []
    });

    let mut log2 = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log2,
        "123000_60",
        Some("default"),
        &seg2_dir,
        empty_sense.as_object().unwrap(),
    )
    .unwrap();
    log2.finish().unwrap();

    assert!(!seg2_dir.join("talents/topics.md").exists());
    let records2 = oplog_records(&context.journal, DAY, "segment");
    assert!(!records2.iter().any(|r| {
        r["event"] == "index.enqueue"
            && r["path"]
                .as_str()
                .is_some_and(|p| p.ends_with("talents/topics.md"))
    }));
    assert!(
        records2
            .iter()
            .any(|r| { r["kept"] == 0 && r["dropped"] == 0 })
    );
}

#[test]
fn a_directory_in_the_optional_display_path_keeps_the_primary_english_publication() {
    let (_journal, context) = fixture_journal();
    let segment = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default/124000_60");
    let companion = segment.join("talents/topics.md.display");
    fs::create_dir_all(&companion).unwrap();
    fs::write(companion.join("fixture"), "keep").unwrap();
    let sense = serde_json::json!({
        "density":"active", "content_type":"meeting", "activity_summary":"Fixture",
        "facets":[], "entities":[], "topics":["A recorded topic"], "quotes":[]
    });
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log,
        "124000_60",
        Some("default"),
        &segment,
        sense.as_object().unwrap(),
    )
    .unwrap();
    log.finish().unwrap();
    let stored = fs::read_to_string(segment.join("talents/topics.md")).unwrap();
    assert!(
        stored.contains("## Topics") && stored.contains("A recorded topic"),
        "{stored}"
    );
    assert_eq!(
        fs::read_to_string(companion.join("fixture")).unwrap(),
        "keep"
    );
}

#[test]
fn topics_directory_collision_reports_unfinished_publication_and_logs_cause() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();

    let segment_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("124000_60");
    fs::create_dir_all(segment_dir.join("talents/topics.md")).unwrap();

    let sense_val = serde_json::json!({
        "density": "active",
        "content_type": "coding",
        "activity_summary": "Coding session with directory collision",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": [{
            "type": "Person",
            "name": "Alice Lead",
            "role": "lead",
            "source": "transcript",
            "context": "debugging"
        }],
        "topics": ["Compiler architecture"],
        "quotes": []
    });

    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    let res = write_sense_and_change(
        &context,
        &mut log,
        "124000_60",
        Some("default"),
        &segment_dir,
        sense_val.as_object().unwrap(),
    );
    assert!(res.is_err());
    log.finish().unwrap();

    assert!(segment_dir.join("talents/sense.md").is_file());
    assert!(segment_dir.join("talents/change.json").is_file());

    let records = oplog_records(&context.journal, DAY, "segment");
    let failure_record = records.iter().find(|r| {
        r["path"].as_str().is_some_and(|p| p.ends_with("topics.md"))
            && r["cause"].as_str().is_some_and(|c| !c.is_empty())
    });
    assert!(
        failure_record.is_some(),
        "expected failure record with non-empty cause"
    );

    assert!(!records.iter().any(|r| {
        r["event"] == "index.enqueue"
            && r["path"]
                .as_str()
                .is_some_and(|p| p.ends_with("talents/topics.md"))
    }));
}

#[test]
fn topics_malformed_transcript_line_preserves_valid_transcript_quotes() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();

    let segment_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("125000_60");
    fs::create_dir_all(&segment_dir).unwrap();

    fs::write(
        segment_dir.join("audio.jsonl"),
        [
            r#"{"start": 1.0, "speaker": "Dev", "text": "First valid speech line."}"#,
            "corrupt json { not valid",
            r#"{"start": 2.0, "speaker": "Dev", "text": "Second valid speech line."}"#,
        ]
        .join("\n"),
    )
    .unwrap();

    let sense_val = serde_json::json!({
        "density": "active",
        "content_type": "coding",
        "activity_summary": "Active work",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": [],
        "topics": ["Testing parser"],
        "quotes": [
            {"speaker": "Dev", "text": "First valid speech line."},
            {"speaker": "Dev", "text": "Second valid speech line."}
        ]
    });

    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log,
        "125000_60",
        Some("default"),
        &segment_dir,
        sense_val.as_object().unwrap(),
    )
    .unwrap();
    log.finish().unwrap();

    let topics_content = fs::read_to_string(segment_dir.join("talents/topics.md")).unwrap();
    assert!(topics_content.contains("- Dev: First valid speech line.\n"));
    assert!(topics_content.contains("- Dev: Second valid speech line.\n"));
}

#[test]
fn topics_keeps_recorded_speech_and_withholds_unresolved_dialogue() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();

    let segment_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("126000_60");
    fs::create_dir_all(&segment_dir).unwrap();

    fs::write(
        segment_dir.join("imported_audio.jsonl"),
        r#"{"start": 1.0, "speaker": "Host", "text": "Welcome to our recorded session."}"#,
    )
    .unwrap();
    fs::write(
        segment_dir.join("conversation_transcript.jsonl"),
        [
            r#"{"start": 2.0, "speaker": "Human", "text": "Can you inspect this log?"}"#,
            r#"{"start": 3.0, "speaker": "Assistant", "text": "The log is clean and valid."}"#,
        ]
        .join("\n"),
    )
    .unwrap();

    let sense_val = serde_json::json!({
        "density": "active",
        "content_type": "meeting",
        "activity_summary": "Mixed conversation",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": [],
        "topics": ["Session and chat"],
        "quotes": [
            {"speaker": "Host", "text": "Welcome to our recorded session."},
            {"speaker": "Human", "text": "Can you inspect this log?"},
            {"speaker": "Assistant", "text": "The log is clean and valid."}
        ]
    });

    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log,
        "126000_60",
        Some("default"),
        &segment_dir,
        sense_val.as_object().unwrap(),
    )
    .unwrap();
    log.finish().unwrap();

    let topics_content = fs::read_to_string(segment_dir.join("talents/topics.md")).unwrap();
    assert!(topics_content.contains("- Host: Welcome to our recorded session.\n"));
    assert!(!topics_content.contains("Can you inspect this log?"));
    assert!(!topics_content.contains("The log is clean and valid."));
}

#[test]
fn topics_no_speech_fixtures_retain_topics_with_empty_quotes_section() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();

    let non_speech_files = [
        // Each file holds the quoted words, so only the speech-file selector can drop them.
        (
            "seg_imported_md",
            "imported.md",
            "# Imported document\nUnmatched quote words here\n",
        ),
        (
            "seg_transcript_md",
            "event_transcript.md",
            "# Event notes\nUnmatched quote words here\n",
        ),
        (
            "seg_workout_json",
            "workout.json",
            "{\"start\": \"00:00:01\", \"text\": \"Unmatched quote words here\"}",
        ),
        ("seg_note_txt", "note.txt", "Unmatched quote words here"),
        (
            "seg_screen_jsonl",
            "display_screen.jsonl",
            "{\"start\": \"00:00:01\", \"text\": \"Unmatched quote words here\"}\n",
        ),
    ];

    for (seg_name, filename, file_content) in non_speech_files {
        let segment_dir = context
            .journal
            .join("chronicle")
            .join(DAY)
            .join("default")
            .join(seg_name);
        fs::create_dir_all(&segment_dir).unwrap();
        fs::write(segment_dir.join(filename), file_content).unwrap();

        let sense_val = serde_json::json!({
            "density": "active",
            "content_type": "coding",
            "activity_summary": format!("Summary for {seg_name}"),
            "facets": [{"facet": "work", "level": "high"}],
            "entities": [],
            "topics": [format!("Topic for {seg_name}")],
            "quotes": [
                {"speaker": "x", "text": "Unmatched quote words here"}
            ]
        });

        let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
        write_sense_and_change(
            &context,
            &mut log,
            seg_name,
            Some("default"),
            &segment_dir,
            sense_val.as_object().unwrap(),
        )
        .unwrap();
        log.finish().unwrap();

        let topics_content = fs::read_to_string(segment_dir.join("talents/topics.md")).unwrap();
        assert!(topics_content.contains(&format!("- Topic for {seg_name}\n")));
        assert!(topics_content.contains("## Quotes\n"));
        assert!(!topics_content.contains("Unmatched quote words here"));
        let quotes_section = topics_content.split("## Quotes\n").nth(1).unwrap();
        assert_eq!(quotes_section.trim(), "");
    }
}

#[test]
fn hosted_checkpoint_skips_segment_publication_and_uncancelled_twin_publishes() {
    struct TestCortex;
    impl CortexBoundary for TestCortex {
        fn dispatch(
            &self,
            _runtime: &tokio::runtime::Runtime,
            _request: &CortexRequest,
        ) -> Result<String, crate::context::DispatchFailure> {
            Ok(String::new())
        }
        fn dispatch_prepared(
            &self,
            _runtime: &tokio::runtime::Runtime,
            _request: &CortexRequest,
            _reserved: Option<&str>,
            _prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
        ) -> Result<String, crate::context::DispatchFailure> {
            Ok(String::new())
        }
        fn wait(
            &self,
            _runtime: &tokio::runtime::Runtime,
            _use_ids: &[String],
            _deadline: Option<std::time::Duration>,
        ) -> Result<WaitForUsesReport, String> {
            Ok(WaitForUsesReport {
                completed: BTreeMap::new(),
                timed_out: Vec::new(),
            })
        }
    }

    struct TestIndex {
        rescanned: Arc<AtomicUsize>,
    }
    impl IndexBoundary for TestIndex {
        fn enqueue_path(&self, _journal: &Path, _path: &Path) -> Result<(), String> {
            self.rescanned.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    let journal = tempfile::tempdir().unwrap();
    let day_dir = journal.path().join("chronicle").join(DAY);
    let segment_dir = day_dir.join("default/120000_60");
    let talents_dir = segment_dir.join("talents");
    fs::create_dir_all(&talents_dir).unwrap();
    fs::write(
        segment_dir.join("display_screen.jsonl"),
        "{\"text\":\"test\"}\n",
    )
    .unwrap();
    fs::write(talents_dir.join("sense.json"), "{\"density\":\"idle\"}").unwrap();

    let rescanned = Arc::new(AtomicUsize::new(0));
    let cancelled_context = ThinkContext::hosted(
        journal.path(),
        DAY.to_owned(),
        day_dir.clone(),
        NOW,
        journal.path().join("talents"),
        journal.path().join("apps"),
        Arc::new(TestCortex),
        Arc::new(TestIndex {
            rescanned: Arc::clone(&rescanned),
        }),
        Arc::new(|| NOW),
        None,
        Arc::new(|| true),
    );

    let publication_path = talents_dir.join("publication.json");
    assert!(!publication_path.exists());

    assert_eq!(
        crate::segment::publish_saved_outputs(&cancelled_context, &segment_dir).unwrap_err(),
        "cancelled before publication"
    );
    assert!(!publication_path.exists());
    assert_eq!(rescanned.load(Ordering::SeqCst), 0);

    let uncancelled_context = ThinkContext::hosted(
        journal.path(),
        DAY.to_owned(),
        day_dir,
        NOW,
        journal.path().join("talents"),
        journal.path().join("apps"),
        Arc::new(TestCortex),
        Arc::new(TestIndex {
            rescanned: Arc::clone(&rescanned),
        }),
        Arc::new(|| NOW),
        None,
        Arc::new(|| false),
    );

    crate::segment::publish_saved_outputs(&uncancelled_context, &segment_dir).unwrap();
    assert!(publication_path.exists());
    assert!(rescanned.load(Ordering::SeqCst) > 0);
}

#[test]
fn hosted_checkpoint_skips_activity_provenance_and_work_removal_and_uncancelled_twin_finishes() {
    struct TestCortex;
    impl CortexBoundary for TestCortex {
        fn dispatch(
            &self,
            _runtime: &tokio::runtime::Runtime,
            _request: &CortexRequest,
        ) -> Result<String, crate::context::DispatchFailure> {
            Ok(String::new())
        }
        fn dispatch_prepared(
            &self,
            _runtime: &tokio::runtime::Runtime,
            _request: &CortexRequest,
            _reserved: Option<&str>,
            _prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
        ) -> Result<String, crate::context::DispatchFailure> {
            Ok(String::new())
        }
        fn wait(
            &self,
            _runtime: &tokio::runtime::Runtime,
            _use_ids: &[String],
            _deadline: Option<std::time::Duration>,
        ) -> Result<WaitForUsesReport, String> {
            Ok(WaitForUsesReport {
                completed: BTreeMap::new(),
                timed_out: Vec::new(),
            })
        }
    }
    struct TestIndex;
    impl IndexBoundary for TestIndex {
        fn enqueue_path(&self, _journal: &Path, _path: &Path) -> Result<(), String> {
            Ok(())
        }
    }

    let journal = tempfile::tempdir().unwrap();
    let day_dir = journal.path().join("chronicle").join(DAY);
    fs::create_dir_all(&day_dir).unwrap();
    solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None).unwrap();

    let cancelled = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = Arc::clone(&cancelled);
    let cancelled_context = ThinkContext::hosted(
        journal.path(),
        DAY.to_owned(),
        day_dir.clone(),
        NOW,
        journal.path().join("talents"),
        journal.path().join("apps"),
        Arc::new(TestCortex),
        Arc::new(TestIndex),
        Arc::new(|| NOW),
        None,
        Arc::new(move || flag.load(Ordering::Acquire)),
    );

    let mut work = crate::activity_work::ActivityWork::begin(
        &cancelled_context,
        "work",
        "meeting1",
        ("hash_abc".to_owned(), Ok(None)),
        std::collections::BTreeSet::new(),
        false,
    )
    .unwrap();

    cancelled.store(true, Ordering::Release);

    let prov_path =
        crate::segment::activity_provenance_path(&cancelled_context, DAY, "work", "meeting1");
    assert!(!prov_path.exists());

    // When cancelled, finish leaves provenance unwritten and activity work file intact
    assert_eq!(
        work.finish(&cancelled_context).unwrap_err(),
        "cancelled before publication"
    );
    assert!(!prov_path.exists());
    drop(work);

    // Uncancelled twin finishes: writes provenance and deletes activity work file
    let uncancelled_context = ThinkContext::hosted(
        journal.path(),
        DAY.to_owned(),
        day_dir,
        NOW,
        journal.path().join("talents"),
        journal.path().join("apps"),
        Arc::new(TestCortex),
        Arc::new(TestIndex),
        Arc::new(|| NOW),
        None,
        Arc::new(|| false),
    );

    // Reopen existing work to verify file is intact on disk
    let mut work =
        crate::activity_work::ActivityWork::open_existing(&uncancelled_context, "work", "meeting1")
            .unwrap()
            .expect("activity work should still exist on disk");

    work.finish(&uncancelled_context).unwrap();
    drop(work);
    assert!(prov_path.exists());
    let prov_content = fs::read_to_string(&prov_path).unwrap();
    assert!(prov_content.contains("hash_abc"));

    let after_finish =
        crate::activity_work::ActivityWork::open_existing(&uncancelled_context, "work", "meeting1")
            .unwrap();
    assert!(after_finish.is_none());
}

#[test]
fn a_terminal_segment_publishes_and_indexes_its_screen_text() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();
    let segment_dir = context
        .journal
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join("120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    let frame = serde_json::json!({"timestamp": 2.0, "content": {"tmux": {
        "session": "main",
        "window": {"id": "@1", "index": 0, "name": "work"},
        "panes": [{"id": "%0", "index": 0, "active": true,
                   "content": "$ tmux show -g status-left-length\nzebraquartzmarker 40\n"}],
    }}});
    fs::write(segment_dir.join("tmux_0_screen.jsonl"), frame.to_string()).unwrap();
    let sense_val = serde_json::json!({
        "density": "active",
        "content_type": "coding",
        "activity_summary": "Terminal work",
        "facets": [{"facet": "work", "level": "high"}],
        "entities": [],
    });

    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");
    write_sense_and_change(
        &context,
        &mut log,
        "120000_60",
        Some("default"),
        &segment_dir,
        sense_val.as_object().unwrap(),
    )
    .unwrap();
    log.finish().unwrap();

    let rel = "20260813/default/120000_60/talents/screen_text.md";
    let record = fs::read_to_string(segment_dir.join("talents/screen_text.md")).unwrap();
    assert!(record.contains("zebraquartzmarker 40"), "{record}");
    // The record indexes as its provenance line and then one chunk per timed group.
    solstone_core_indexer_store::todo::drain(&context.journal, Default::default()).unwrap();
    let conn = open_index(&context.journal).expect("open index db");
    let mut statement = conn
        .prepare("SELECT content FROM chunks WHERE path=?")
        .unwrap();
    let chunks = statement
        .query_map([rel], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(
        chunks
            .iter()
            .any(|chunk| chunk.contains("zebraquartzmarker 40")),
        "{chunks:?}"
    );
    let spec = resolve_spec(rel).expect("screen text resolves to spec");
    assert_eq!(spec.family, Family::ScreenText);
}

#[test]
fn write_sense_and_change_normalizes_subject_prefixes_across_all_outputs() {
    let (_journal, context) = fixture_journal();
    solstone_core_facets::create_facet(context.journal.as_path(), "work", "Work", "", "", "", None)
        .unwrap();
    solstone_core_facets::create_facet(
        context.journal.as_path(),
        "personal",
        "Personal",
        "",
        "",
        "",
        None,
    )
    .unwrap();
    let segment = context.day_dir.join("default/120000_60");
    let talents = segment.join("talents");
    let mut log = RunLogWriter::open(&context.journal, DAY, "segment");

    let cases = [
        (
            "Reported that the owner updated the retry policy.",
            "Updated the retry policy.",
            "Reported that the user was reviewing PR comments.",
            "Reviewing PR comments.",
            "Your agent ran the test suite and fixed the warning.",
            "Your agent ran the test suite and fixed the warning.",
        ),
        (
            "The owner edited main.rs.",
            "Edited main.rs.",
            "The user asked an AI agent to inspect logs.",
            "Asked an AI agent to inspect logs.",
            "You and Maya planned the cut.",
            "You and Maya planned the cut.",
        ),
        (
            "Reported that the build passed in CI.",
            "Reported that the build passed in CI.",
            "Reported that the owner's patch landed.",
            "Reported that the owner's patch landed.",
            "Reported that your agent updated the schema.",
            "Reported that your agent updated the schema.",
        ),
    ];

    for (raw_summary, want_summary, raw_work, want_work, raw_personal, want_personal) in cases {
        let sense = serde_json::json!({
            "density": "active",
            "content_type": "coding",
            "activity_summary": raw_summary,
            "facets": [
                {"facet": "work", "level": "high", "activity": raw_work},
                {"facet": "personal", "level": "low", "activity": raw_personal},
            ],
            "entities": [],
        });
        write_sense_and_change(
            &context,
            &mut log,
            "120000_60",
            Some("default"),
            &segment,
            sense.as_object().unwrap(),
        )
        .unwrap();

        assert_eq!(
            fs::read_to_string(talents.join("activity.md")).unwrap(),
            want_summary
        );
        let saved_sense: Value =
            serde_json::from_slice(&fs::read(talents.join("sense.json")).unwrap()).unwrap();
        assert_eq!(saved_sense["activity_summary"], want_summary);
        assert_eq!(saved_sense["facets"][0]["activity"], want_work);
        assert_eq!(saved_sense["facets"][1]["activity"], want_personal);

        let saved_facets: Value =
            serde_json::from_slice(&fs::read(talents.join("facets.json")).unwrap()).unwrap();
        assert_eq!(saved_facets[0]["activity"], want_work);
        assert_eq!(saved_facets[1]["activity"], want_personal);
    }
}
