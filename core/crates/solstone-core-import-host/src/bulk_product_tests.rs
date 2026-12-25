// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::registry::{
    IndexScan,
    apple_journal_run_tests::{DescribedImage, TINY_PNG},
};
use solstone_core_import::RegistrySource;
use solstone_core_import_sources::{NullDocumentModelClient, NullPdfWorker};
use std::io::Write;
const ID: &str = "20261202_010000";
const NEXT: &str = "20261202_010001";

fn note(title: &str, words: &str, at: i64) -> Value {
    json!({"title":title,"textContent":words,"createdTimestampUsec":at,"userEditedTimestampUsec":at})
}
fn export(path: &Path, notes: &[Value], media: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let opts =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (n, note) in notes.iter().enumerate() {
        zip.start_file(format!("Takeout/Keep/{n}.json"), opts)
            .unwrap();
        zip.write_all(&serde_json::to_vec(note).unwrap()).unwrap();
        zip.start_file(format!("Takeout/Keep/{n}.html"), opts)
            .unwrap();
        zip.write_all(b"mirror").unwrap();
    }
    for (name, data) in media {
        zip.start_file(format!("Takeout/Keep/{name}"), opts)
            .unwrap();
        zip.write_all(data).unwrap();
    }
    zip.start_file("Takeout/Calendar/other.ics", opts).unwrap();
    zip.write_all(b"calendar").unwrap();
    zip.finish().unwrap();
}
fn dispatch(file: &Path, id: &str, choices: &[(&str, &str)], dry: bool) -> RegistryDispatch {
    RegistryDispatch {
        timestamp: id.into(),
        media: file.into(),
        source: RegistrySource::GoogleTakeout,
        dry_run: dry,
        json: true,
        force: false,
        owner_timestamp: None,
        fallback_timestamp: None,
        facet: Default::default(),
        listed_moves_shown: None,
        bulk_selection: choices
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}
fn invoke(journal: &Path, file: &Path, id: &str, choices: &[(&str, &str)], dry: bool) -> CliRun {
    let reindex = IndexScan {
        journal: journal.into(),
    };
    let seams = SourceSeams {
        pdf: &NullPdfWorker,
        model: &NullDocumentModelClient,
        image: &DescribedImage,
        reindex: &reindex,
    };
    let d = dispatch(file, id, choices, dry);
    super::super::run_with_seams(d, journal, &seams).0
}
fn preview(journal: &Path, file: &Path, id: &str, choices: &[(&str, &str)]) -> Value {
    let run = invoke(journal, file, id, choices, true);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    serde_json::from_str(&run.stdout).unwrap()
}
fn confirm(journal: &Path, file: &Path, id: &str, size: &Value) {
    let digest = solstone_core_import::hash_source(file).unwrap();
    put(&journal.join("imports").join(id).join("import.json"),&serde_json::to_vec(&json!({
        "timestamp":id,"source_type":"google_takeout","file_path":file,"source_hash":digest.as_str(),
        "confirmation_required":true,"preview":{"size":size}
    })).unwrap()).unwrap();
}
#[test]
fn review_counts_and_stale_selection_match_durable_publication() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    let file = tmp.path().join("upload.part");
    put(
        &journal.join("config/journal.json"),
        br#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
    let at = 1_500_000_000_000_000;
    let a = note("a", "one", at);
    let b = note("b", "two", at);
    let mut c = note("c", "three", at + 86_400_000_000);
    c["isArchived"] = json!(true);
    export(&file, &[a, b, c], &[]);
    assert!(takeout::claims_path(&file));
    let reviewed = preview(&journal, &file, ID, &[]);
    assert_eq!(reviewed["entries"], 3);
    assert_eq!(reviewed["days"], 2);
    assert_eq!(reviewed["estimated_thoughts"], 2);
    assert!(reviewed["review_lines"].to_string().contains("calendar"));
    assert!(!journal.join("chronicle").exists());
    assert_ne!(invoke(&journal, &file, ID, &[], false).exit_code, 0);
    confirm(&journal, &file, ID, &reviewed);
    assert_ne!(
        invoke(&journal, &file, ID, &[("archived", "no")], false).exit_code,
        0
    );
    assert!(!journal.join("chronicle").exists());
    let run = invoke(&journal, &file, ID, &[], false);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    let dir = journal.join("imports").join(ID);
    assert!(dir.join("imported.json").is_file());
    assert_eq!(
        fs::read_to_string(dir.join("content_manifest.jsonl"))
            .unwrap()
            .lines()
            .count(),
        3
    );
    assert!(
        fs::read_to_string(dir.join("finish.txt"))
            .unwrap()
            .contains('3')
    );
    let again = preview(&journal, &file, NEXT, &[]);
    assert_eq!(again["entries"], 0);
    assert_eq!(again["days"], 0);
    assert_eq!(again["estimated_thoughts"], 0);
    assert_eq!(again["ready"], false);
    assert_eq!(again["nothing_new"], true);
}
#[test]
fn selected_attachment_retention_after_processing_costs_no_thoughts() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    let file = tmp.path().join("export.zip");
    let mut a = note("drawing", "blue square", 1_500_000_000_000_000);
    a["attachments"] = json!([{"filePath":"picture.png","mimetype":"image/png"}]);
    export(&file, &[a], &[("picture.png", TINY_PNG)]);
    let first = preview(&journal, &file, ID, &[]);
    assert_eq!(first["ready"], true);
    confirm(&journal, &file, ID, &first);
    let run = invoke(&journal, &file, ID, &[], false);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    assert!(!journal.join("imports").join(ID).join("originals").exists());
    let choice = [("keep_attachments", "yes")];
    let second = preview(&journal, &file, NEXT, &choice);
    assert_eq!(second["ready"], true);
    assert_eq!(second["entries"], 0);
    assert_eq!(second["days"], 0);
    assert_eq!(second["estimated_thoughts"], 0);
    confirm(&journal, &file, NEXT, &second);
    let run = invoke(&journal, &file, NEXT, &choice, false);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    let digest = format!("{:x}", Sha256::digest(TINY_PNG));
    assert_eq!(
        fs::read(
            journal
                .join("imports")
                .join(NEXT)
                .join("originals")
                .join(digest)
                .join("picture.png")
        )
        .unwrap(),
        TINY_PNG
    );
    assert_eq!(
        preview(&journal, &file, "20261202_010002", &choice)["ready"],
        false
    );
}

#[test]
fn keep_voice_in_both_export_containers_decodes_and_keeps_originals_only_on_request() {
    let mut raw = b"#!AMR\n".to_vec();
    for _ in 0..25 {
        raw.push(4);
        raw.extend([0; 12]);
    }
    // Same 25 silent AMR-NB frames, wrapped by a 3GPP muxer.
    let mobile = include_bytes!("../../../fixtures/keep_voice.3gp");
    for (filename, mime, bytes) in [
        ("speech.amr", "audio/amr", raw.as_slice()),
        ("speech.3gp", "audio/3gp", mobile.as_slice()),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path().join("journal");
        let file = tmp.path().join("takeout.zip");
        let mut a = note("voice", "the words saved by Keep", 1_500_000_000_000_000);
        a["attachments"] = json!([{"filePath":filename,"mimetype":mime}]);
        export(&file, &[a], &[(filename, bytes)]);
        let choice = [("keep_attachments", "yes")];
        let size = preview(&journal, &file, ID, &choice);
        assert_eq!(size["ready"], true, "{filename}: {size}");
        assert_eq!(size["recordings"], 2);
        assert_eq!(size["days"], 1);
        confirm(&journal, &file, ID, &size);
        let run = invoke(&journal, &file, ID, &choice, false);
        assert_eq!(run.exit_code, 0, "{filename}: {}", run.stderr);
        let dir = journal.join("imports").join(ID);
        let digest = format!("{:x}", Sha256::digest(bytes));
        assert_eq!(
            fs::read(dir.join("originals").join(digest).join(filename)).unwrap(),
            bytes
        );
        let manifest: Value =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        let audio = manifest["files_created"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .find(|p| p.ends_with("imported_audio.wav"))
            .unwrap();
        assert!(
            !solstone_core_observe_audio::decode_f32_mono_bounded(Path::new(audio), 16_000)
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn identical_notes_have_multiplicity_and_an_edit_needs_an_explicit_match() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    let file = tmp.path().join("notes.zip");
    put(
        &journal.join("config/journal.json"),
        br#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
    let at = 1_500_000_000_000_000;
    let a = note("Kitchen", "green", at);
    export(&file, &[a.clone(), a.clone()], &[]);
    let first = preview(&journal, &file, ID, &[]);
    assert_eq!(first["entries"], 2);
    confirm(&journal, &file, ID, &first);
    let run = invoke(&journal, &file, ID, &[], false);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    export(&file, &[a.clone(), a.clone(), a.clone()], &[]);
    assert_eq!(preview(&journal, &file, NEXT, &[])["entries"], 1);
    let mut changed = a.clone();
    changed["textContent"] = json!("blue");
    changed["userEditedTimestampUsec"] = json!(at + 86_400_000_000);
    export(&file, &[changed], &[]);
    let separate = preview(&journal, &file, NEXT, &[]);
    let choose = separate["bulk_choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["key"].as_str().unwrap().starts_with("match_"))
        .unwrap();
    assert_eq!(choose["selected"], "separate");
    assert_eq!(choose["options"].as_array().unwrap().len(), 3);
    let selected = [(
        choose["key"].as_str().unwrap(),
        choose["options"][1]["value"].as_str().unwrap(),
    )];
    let linked = preview(&journal, &file, NEXT, &selected);
    assert_eq!(linked["entries"], separate["entries"]);
    assert_eq!(linked["days"], separate["days"]);
    assert_ne!(linked["plan_digest"], separate["plan_digest"]);
    confirm(&journal, &file, NEXT, &linked);
    let run = invoke(&journal, &file, NEXT, &selected, false);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    let manifest: Value = serde_json::from_str(
        fs::read_to_string(
            journal
                .join("imports")
                .join(NEXT)
                .join("content_manifest.jsonl"),
        )
        .unwrap()
        .trim(),
    )
    .unwrap();
    assert_eq!(manifest["date"], "20170715");
    export(&file, &[a], &[]);
    assert_eq!(
        preview(&journal, &file, "20261202_010002", &[])["entries"],
        0
    );
}

#[test]
fn a_missing_attachment_can_be_omitted_or_excluded_with_its_note() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    let file = tmp.path().join("notes.zip");
    let at = 1_500_000_000_000_000;
    let mut a = note("missing", "some words", at);
    a["isArchived"] = json!(true);
    a["attachments"] = json!([{"filePath":"missing.png","mimetype":"image/png"}]);
    export(&file, &[a, note("available", "here", at)], &[]);
    let first = preview(&journal, &file, ID, &[]);
    assert_eq!(first["ready"], false);
    assert!(first["review_lines"].to_string().contains("missing.png"));
    let exclude = preview(&journal, &file, ID, &[("archived", "no")]);
    assert_eq!(exclude["ready"], true);
    assert_eq!(exclude["entries"], 1);
    assert!(!exclude["review_lines"].to_string().contains("missing.png"));
    let partial = preview(&journal, &file, ID, &[("partial", "yes")]);
    assert_eq!(partial["ready"], true);
    assert_eq!(partial["entries"], 2);
}

#[test]
fn import_trash_restore_and_erasure_follow_note_and_attachment_receipts() {
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::{NoIndex, made_from::NothingMade};
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    let file = tmp.path().join("takeout.zip");
    let mut a = note("drawing", "a blue square", 1_500_000_000_000_000);
    a["attachments"] = json!([{"filePath":"a.png","mimetype":"image/png"}]);
    export(&file, &[a], &[("a.png", TINY_PNG)]);
    let choice = [("keep_attachments", "yes")];
    let size = preview(&journal, &file, ID, &choice);
    confirm(&journal, &file, ID, &size);
    let run = invoke(&journal, &file, ID, &choice, false);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    let imports = solstone_core_import::import_trash::Imports::new(&NoIndex, &NothingMade);
    let surface = Surface::Web { page: Page::Import };
    let receipt = journal
        .join("imports")
        .join(ID)
        .join("takeout-google_keep.json");
    let removed = imports
        .trash(&journal, ID, Action::ImportDelete, surface)
        .unwrap();
    assert!(!receipt.exists());
    assert_eq!(preview(&journal, &file, NEXT, &choice)["entries"], 1);
    solstone_core_import::trash_kinds::with_kinds(&journal, |k| {
        solstone_core_trash::attach(&journal, k, &removed.id, Action::Recover, surface)
    })
    .unwrap();
    assert!(receipt.exists());
    assert_eq!(preview(&journal, &file, NEXT, &choice)["ready"], false);
    let removed = imports
        .trash(&journal, ID, Action::ImportDelete, surface)
        .unwrap();
    solstone_core_import::trash_kinds::with_kinds(&journal, |k| {
        solstone_core_trash::erase(&journal, k, &removed.id, Action::Erase, surface)
    })
    .unwrap();
    assert!(!receipt.exists());
    assert_eq!(preview(&journal, &file, NEXT, &choice)["entries"], 1);
}

#[test]
fn interrupted_publication_recovers_and_collision_preserves_the_other_import() {
    for collision in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path().join("journal");
        let file = tmp.path().join("keep.zip");
        let at = 1_500_000_000_000_000;
        export(
            &file,
            &[
                note("first", "one", at),
                note("second", "two", at + 86_400_000_000),
            ],
            &[],
        );
        let d = dispatch(&file, ID, &[], false);
        let (plans, read) = takeout(&d, &journal).unwrap();
        let reviewed = review(&d, &journal, &plans, read).unwrap();
        confirm(&journal, &file, ID, &reviewed.size);
        let facts =
            solstone_core_import::admit_running_attempt(&journal, ID, 1, Some("google_takeout"))
                .unwrap();
        let reindex = IndexScan {
            journal: journal.clone(),
        };
        let seams = SourceSeams {
            pdf: &NullPdfWorker,
            model: &NullDocumentModelClient,
            image: &DescribedImage,
            reindex: &reindex,
        };
        let intent = prepare(&d, &journal, &seams, &plans, &reviewed, facts.generation).unwrap();
        assert_eq!(intent.outputs.len(), 2);
        let stage = payload(&journal, &intent).unwrap();
        let first = coordinate(&intent.outputs[0]).unwrap();
        let second = coordinate(&intent.outputs[1]).unwrap();
        fs::create_dir_all(journal.join(&first).parent().unwrap()).unwrap();
        fs::rename(stage.join(&first), journal.join(&first)).unwrap();
        solstone_core_import::release_attempt(&journal, ID);
        if collision {
            put(&journal.join(&second).join("other.txt"), b"other import").unwrap();
            assert_ne!(invoke(&journal, &file, ID, &[], false).exit_code, 0);
            assert_eq!(
                fs::read(journal.join(&second).join("other.txt")).unwrap(),
                b"other import"
            );
            assert!(!journal.join(&first).exists());
            assert!(file.is_file());
            assert!(!journal.join("imports").join(ID).join(INTENT).exists());
            let next = preview(&journal, &file, ID, &[]);
            assert_ne!(next["plan_digest"], reviewed.size["plan_digest"]);
            confirm(&journal, &file, ID, &next);
        }
        let run = invoke(&journal, &file, ID, &[], false);
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert_eq!(preview(&journal, &file, NEXT, &[])["entries"], 0);
    }
}

/// The import finishes, and a recording the owner deleted before the second try
/// stays deleted.
#[test]
fn an_import_whose_day_could_not_be_marked_finishes_when_it_is_tried_again() {
    use solstone_core_removals::{Action, Page, Surface, Unit};
    use solstone_core_retention::{NoIndex, Target, made_from::NothingMade};
    for deleted in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path().join("journal");
        let file = tmp.path().join("keep.zip");
        let at = 1_500_033_600_000_000;
        let notes = [
            note("first", "one", at),
            note("second", "two", at + 86_400_000_000),
        ];
        export(&file, &notes, &[]);
        let size = preview(&journal, &file, ID, &[]);
        confirm(&journal, &file, ID, &size);
        // A folder where the day's marker goes, so writing the marker fails.
        let marker = journal.join("chronicle/20170714/health/stream.updated");
        fs::create_dir_all(&marker).unwrap();
        assert_ne!(invoke(&journal, &file, ID, &[], false).exit_code, 0);
        let kept = journal.join("imports").join(ID).join(INTENT);
        let intent: Intent = serde_json::from_slice(&fs::read(&kept).unwrap()).unwrap();
        let placed = |at: usize| {
            journal
                .join(coordinate(&intent.outputs[at]).unwrap())
                .join(MARK)
                .is_file()
        };
        assert!(placed(0) && placed(1));
        if deleted {
            let out = &intent.outputs[1];
            solstone_core_retention::recording_trash::Recordings::new(&NoIndex, &NothingMade)
                .trash(
                    &journal,
                    &Target {
                        day: out.day.clone(),
                        stream: out.stream.clone(),
                        dir: out.segment.clone(),
                    },
                    Unit::Segment {
                        day: out.day.clone(),
                        stream: out.stream.clone(),
                        segment: out.segment.clone(),
                    },
                    Action::SegmentDelete,
                    Surface::Web { page: Page::Import },
                )
                .unwrap();
            assert!(!placed(1));
        }

        fs::remove_dir(&marker).unwrap();
        let run = invoke(&journal, &file, ID, &[], false);
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(!kept.exists());
        assert_eq!((placed(0), placed(1)), (true, !deleted));
        assert_eq!(
            solstone_core_import::project_import_result(&journal, ID).status,
            solstone_core_import::ProjectionStatus::Success
        );
        if !deleted {
            assert_eq!(preview(&journal, &file, NEXT, &[])["entries"], 0);
        }
    }
}

#[test]
fn staged_mixed_zip_requires_the_reviewed_token_and_releases_only_its_allocated_upload() {
    use crate::cli_argv::{CliOutcome, run_cli_with};
    use solstone_core_import::{originals, snapshot};
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let dir = journal.join("imports").join(NEXT);
    fs::create_dir_all(&dir).unwrap();
    let upload = dir.join("takeout.zip");
    export(
        &upload,
        &[note("real intake", "journal words", 1_500_000_000_000_000)],
        &[],
    );
    let other = journal.join("imports").join(ID).join("takeout.zip");
    fs::create_dir_all(other.parent().unwrap()).unwrap();
    fs::copy(&upload, &other).unwrap();
    let initial = json!({"file_path":upload, "source_hint":"google_takeout"});
    solstone_core_import::write_import_metadata(journal, NEXT, initial.as_object().unwrap())
        .unwrap();
    let snapshot = snapshot::create(journal, NEXT, &upload).unwrap();
    let media = dir.join(&snapshot.relative);
    let reviewed = preview(journal, &media, ID, &[]);
    let options = json!({"timestamp":ID,"source":"google_takeout","force":false,
        "zone":solstone_core_journal_config::owner_zone(journal).iana_name(),"keep_original":false,
        "thinking_digest":solstone_core_import::size::thinking_settings(journal).unwrap().digest});
    let hash = solstone_core_import::hash_source(&upload).unwrap();
    let mut record = json!({"source_hint":"google_takeout","file_path":upload,"source_hash":hash.as_str(),
        "preview":{"token":"test-reviewed-token","options":options,"relative":snapshot.relative,"digest":snapshot.digest,
        "size":reviewed}});
    originals::record_staged_upload(record.as_object_mut().unwrap(), &upload);
    solstone_core_import::write_import_metadata(journal, NEXT, record.as_object().unwrap())
        .unwrap();
    snapshot.persist();
    let start = |token: bool| {
        let mut args = vec![
            media.display().to_string(),
            ID.into(),
            "--source".into(),
            "google_takeout".into(),
        ];
        if token {
            args.extend(["--preview-token".into(), "test-reviewed-token".into()]);
        }
        run_cli_with(
            &args,
            journal,
            |k| (k == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".into()),
            || false,
        )
    };
    let CliOutcome::Rendered(refusal) = start(false) else {
        panic!("unreviewed start reached importer")
    };
    assert_ne!(refusal.exit_code, 0);
    assert!(!journal.join("chronicle").exists());
    let outcome = start(true);
    let CliOutcome::Registry(dispatch) = outcome else {
        panic!("reviewed start refused: {outcome:?}")
    };
    let (run, id) = super::super::run_bound(dispatch, journal);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    assert_eq!(id.as_deref(), Some(NEXT));
    assert!(dir.join("imported.json").is_file());
    assert!(other.is_file());
    assert!(!upload.exists() && !media.exists());
}

#[test]
fn shared_attachment_and_a_later_replacement_have_distinct_reviewed_work() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    let file = tmp.path().join("takeout.zip");
    let at = 1_500_000_000_000_000;
    let mut a = note("ink", "one", at);
    a["attachments"] = json!([{"filePath":"ink.png","mimetype":"image/png"}]);
    let mut b = a.clone();
    b["title"] = json!("second");
    export(&file, &[a.clone(), b], &[("ink.png", TINY_PNG)]);
    let first = preview(&journal, &file, ID, &[]);
    assert_eq!(first["entries"], 2);
    assert_eq!(first["recordings"], 2);
    confirm(&journal, &file, ID, &first);
    let run = invoke(&journal, &file, ID, &[], false);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    let mut changed = TINY_PNG.to_vec();
    changed.extend_from_slice(b"different exported bytes");
    export(&file, &[a], &[("ink.png", &changed)]);
    let edited = preview(&journal, &file, NEXT, &[]);
    assert_eq!(edited["entries"], 1);
    assert!(
        edited["bulk_choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["key"].as_str().unwrap().starts_with("match_"))
    );
}

#[test]
fn one_usable_keep_date_is_enough_and_two_unusable_dates_need_review() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("takeout.zip");
    let journal = tmp.path().join("journal");
    let mut a = note("saved", "words", 1_500_000_000_000_000);
    a["createdTimestampUsec"] = json!("unknown");
    let mut b = a.clone();
    b["userEditedTimestampUsec"] = json!(8_000_000_000_000_000_i64);
    b["isArchived"] = json!(false);
    export(&file, &[a, b], &[]);
    let size = preview(&journal, &file, ID, &[]);
    assert_eq!(size["entries"], 1);
    assert_eq!(size["days"], 1);
    assert_eq!(size["ready"], false);
    assert_eq!(
        preview(&journal, &file, ID, &[("partial", "yes")])["ready"],
        true
    );
}

#[test]
fn a_second_import_finishes_an_interrupted_one_without_repeats() {
    finishes_an_interrupted_import(false);
}

#[test]
fn a_retry_finishes_its_own_interrupted_import_and_reads_as_finished() {
    finishes_an_interrupted_import(true);
}

/// The words are held already, so nothing but the moment of each picture says
/// that the stopped import had it.
#[test]
fn an_interrupted_import_of_pictures_alone_is_not_repeated_by_a_fresh_upload() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    fs::create_dir_all(&journal).unwrap();
    let file = tmp.path().join("facebook.zip");
    let at: i64 = 1_500_000_000_000;
    let folder = "your_facebook_activity/messages/inbox/sam_1";
    let chat = json!({"participants": [{"name": "Sam Reyes"}, {"name": "Robin Vale"}],
        "title": "Sam Reyes", "messages": [
            {"sender_name": "Sam Reyes", "timestamp_ms": at + 1_200_000,
                "photos": [{"uri": format!("{folder}/photos/b.jpg")}]},
            {"sender_name": "Sam Reyes", "timestamp_ms": at + 600_000,
                "photos": [{"uri": format!("{folder}/photos/a.jpg")}]},
            {"sender_name": "Sam Reyes", "timestamp_ms": at + 60_000, "content": "yes"},
            {"sender_name": "Robin Vale", "timestamp_ms": at, "content": "Friday?"}]});
    let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
    let stored = zip::write::SimpleFileOptions::default();
    for (name, bytes) in [
        (
            "your_facebook_activity/personal_information/profile_information/profile_information.json".to_owned(),
            json!({"profile_v2": {"name": {"full_name": "Robin Vale"}}})
                .to_string()
                .into_bytes(),
        ),
        (format!("{folder}/message_1.json"), chat.to_string().into_bytes()),
        (format!("{folder}/photos/a.jpg"), b"\xff\xd8\xff\xe0 a".to_vec()),
        (format!("{folder}/photos/b.jpg"), b"\xff\xd8\xff\xe0 b".to_vec()),
    ] {
        zip.start_file(name, stored).unwrap();
        zip.write_all(&bytes).unwrap();
    }
    zip.finish().unwrap();
    const LATER: &str = "20270103_000000";
    let words = [("chats", "all"), ("pictures", "none")];
    let both = [("chats", "all"), ("pictures", "chats")];
    let zone = solstone_core_journal_config::owner_zone(&journal);
    let none = |_: &PlannedAsset| Err(std::io::Error::from(std::io::ErrorKind::NotFound));
    let ready = |id: &str, choices: &[(&str, &str)]| {
        let mut d = dispatch(&file, id, choices, false);
        d.source = RegistrySource::Facebook;
        let plans = solstone_core_import_sources::facebook::plan(
            &file,
            &journal,
            &d.bulk_selection,
            &zone,
            jiff::civil::date(2026, 12, 1),
            id,
            true,
        )
        .unwrap();
        let reviewed = review(&d, &journal, &plans, none).unwrap();
        confirm(&journal, &file, id, &reviewed.size);
        (d, plans, reviewed)
    };
    let (d, _, _) = ready(LATER, &words);
    let run = super::super::run_bound(d, &journal).0;
    assert_eq!(run.exit_code, 0, "{}", run.stderr);

    let (d, plans, reviewed) = ready(ID, &both);
    assert_eq!(reviewed.size["entries"], 2, "{}", reviewed.size);
    let facts =
        solstone_core_import::admit_running_attempt(&journal, ID, 1, Some("facebook")).unwrap();
    let reindex = IndexScan {
        journal: journal.clone(),
    };
    let seams = SourceSeams {
        pdf: &NullPdfWorker,
        model: &NullDocumentModelClient,
        image: &DescribedImage,
        reindex: &reindex,
    };
    let intent = prepare(&d, &journal, &seams, &plans, &reviewed, facts.generation).unwrap();
    let stage = payload(&journal, &intent).unwrap();
    let first = coordinate(&intent.outputs[0]).unwrap();
    fs::create_dir_all(journal.join(&first).parent().unwrap()).unwrap();
    fs::rename(stage.join(&first), journal.join(&first)).unwrap();
    solstone_core_import::release_attempt(&journal, ID);

    let (d, _, _) = ready(NEXT, &both);
    assert_ne!(super::super::run_bound(d, &journal).0.exit_code, 0);
    fn raws(dir: &Path, found: &mut Vec<Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            if entry.path().is_dir() {
                raws(&entry.path(), found);
            } else if entry.file_name().to_string_lossy().starts_with("att_") {
                found.push(fs::read(entry.path()).unwrap());
            }
        }
    }
    let mut found = Vec::new();
    raws(&journal.join("chronicle"), &mut found);
    found.sort();
    assert_eq!(found, [b"\xff\xd8\xff\xe0 a", b"\xff\xd8\xff\xe0 b"]);
    let (_, plans, _) = ready(NEXT, &both);
    assert!(plans.iter().all(|plan| plan.pictures.is_empty()));
}

fn finishes_an_interrupted_import(retry: bool) {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    let file = tmp.path().join("facebook.zip");
    let at: i64 = 1_500_000_000;
    let chat = |who: &str| {
        json!({"participants": [{"name": who}, {"name": "Robin Vale"}], "title": who,
            "messages": [{"sender_name": who, "timestamp_ms": at * 1000 + 60_000, "content": "yes"},
                {"sender_name": "Robin Vale", "timestamp_ms": at * 1000, "content": "Friday?"}]})
    };
    let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
    for (name, value) in [
        (
            "your_facebook_activity/posts/your_posts_1.json",
            json!([{"timestamp": at, "data": [{"post": "We took the ferry."}],
                "attachments": [{"data": [{"media": {"uri": "photos/ferry.jpg"}}]}]}]),
        ),
        (
            "your_facebook_activity/events/your_event_responses.json",
            json!({"event_responses_v2": {"events_joined": [
                {"name": "Harbour walk", "start_timestamp": at + 86_400}]}}),
        ),
        (
            "your_facebook_activity/personal_information/profile_information/profile_information.json",
            json!({"profile_v2": {"name": {"full_name": "Robin Vale"}}}),
        ),
        (
            "your_facebook_activity/messages/inbox/sam_1/message_1.json",
            chat("Sam Reyes"),
        ),
        (
            "your_facebook_activity/messages/inbox/dana_2/message_1.json",
            chat("Dana Fox"),
        ),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(value.to_string().as_bytes()).unwrap();
    }
    zip.start_file("photos/ferry.jpg", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"\xff\xd8\xff\xe0 a ferry").unwrap();
    zip.finish().unwrap();
    let all = [("chats", "all")];
    let mut d = dispatch(&file, ID, &all, false);
    d.source = RegistrySource::Facebook;
    let zone = solstone_core_journal_config::owner_zone(&journal);
    let today = jiff::civil::date(2026, 12, 1);
    let make = |id: &str| {
        solstone_core_import_sources::facebook::plan(
            &file,
            &journal,
            &d.bulk_selection,
            &zone,
            today,
            id,
            true,
        )
        .unwrap()
    };
    let none = |_: &PlannedAsset| Err(std::io::Error::from(std::io::ErrorKind::NotFound));
    let plans = make(ID);
    fs::create_dir_all(&journal).unwrap();
    let mut full = make(ID);
    let picture = full.iter_mut().find_map(|plan| plan.pictures.first_mut());
    picture.unwrap().size = u64::MAX / 2;
    let refused = review(&d, &journal, &full, none).unwrap();
    assert_eq!(refused.size["ready"], false);
    assert!(refused.size.to_string().contains("enough free space"));
    let reviewed = review(&d, &journal, &plans, none).unwrap();
    assert_eq!(reviewed.size["ready"], true);
    confirm(&journal, &file, ID, &reviewed.size);
    let facts =
        solstone_core_import::admit_running_attempt(&journal, ID, 1, Some("facebook")).unwrap();
    let reindex = IndexScan {
        journal: journal.clone(),
    };
    let seams = SourceSeams {
        pdf: &NullPdfWorker,
        model: &NullDocumentModelClient,
        image: &DescribedImage,
        reindex: &reindex,
    };
    let intent = prepare(&d, &journal, &seams, &plans, &reviewed, facts.generation).unwrap();
    assert_eq!(intent.outputs.len(), 4);
    let stage = payload(&journal, &intent).unwrap();
    let first = coordinate(&intent.outputs[0]).unwrap();
    let second = coordinate(&intent.outputs[1]).unwrap();
    fs::create_dir_all(journal.join(&first).parent().unwrap()).unwrap();
    fs::rename(stage.join(&first), journal.join(&first)).unwrap();
    solstone_core_import::release_attempt(&journal, ID);

    let one_picture = || {
        let mut found = 0;
        for day in fs::read_dir(journal.join("chronicle")).unwrap().flatten() {
            let stream = day.path().join("import.facebook");
            for segment in fs::read_dir(stream).into_iter().flatten().flatten() {
                found += fs::read_dir(segment.path())
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|file| file.file_name().to_string_lossy().starts_with("att_"))
                    .count();
            }
        }
        assert_eq!(found, 1);
        assert!(
            !fs::read_dir(journal.join("imports").join(ID))
                .unwrap()
                .flatten()
                .any(|entry| entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".takeout-stage"))
        );
    };
    let start = |id: &str| {
        let mut d = dispatch(&file, id, &all, false);
        d.source = RegistrySource::Facebook;
        super::super::run_bound(d, &journal).0
    };
    if retry {
        // As the import page starts it: queued after the attempt a restart cut off.
        solstone_core_import::record_queued_task(&journal, ID, "2").unwrap();
        let run = start(ID);
        assert_eq!(run.exit_code, 0, "{run:?}");
        assert!(!solstone_core_import::settle_exited_import(&journal, ID, 0, 3).unwrap());
        assert_eq!(
            solstone_core_import::project_import_result(&journal, ID).status,
            solstone_core_import::ProjectionStatus::Success
        );
        assert!(!journal.join("imports").join(ID).join(INTENT).exists());
        assert!(make(ID).iter().all(|plan| plan.items.is_empty()));
        assert!(journal.join(&first).is_dir() && journal.join(&second).is_dir());
        one_picture();
        return;
    }
    // The same export under another import id finishes the first one instead of
    // bringing the same posts in beside it.
    let mut other = dispatch(&file, NEXT, &all, false);
    other.source = RegistrySource::Facebook;
    let planned = review(&other, &journal, &make(NEXT), none).unwrap();
    assert_eq!(planned.size["entries"], 6);
    confirm(&journal, &file, NEXT, &planned.size);
    assert_ne!(start(NEXT).exit_code, 0);
    for placed in [&first, &second] {
        let stream = journal.join(placed);
        let count = fs::read_dir(stream.parent().unwrap())
            .unwrap()
            .flatten()
            .filter(|row| row.path().is_dir())
            .count();
        assert_eq!(count, 1, "{}", placed.display());
    }
    assert!(make(ID).iter().all(|plan| plan.items.is_empty()));
    assert!(journal.join(&first).is_dir() && journal.join(&second).is_dir());
    one_picture();
}

#[test]
fn youtube_confirm_replay_and_refine_a_whole_second() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("journal");
    put(
        &root.join("config/journal.json"),
        br#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
    let file = tmp.path().join("export.zip");
    let run = |id: &str, dry: bool| {
        let seams = SourceSeams {
            pdf: &NullPdfWorker,
            model: &NullDocumentModelClient,
            image: &DescribedImage,
            reindex: &IndexScan {
                journal: root.clone(),
            },
        };
        dispatch_products(
            dispatch(&file, id, &[], dry),
            &root,
            &seams,
            |d, journal| {
                let mut archive = Archive::open(&d.media).map_err(message)?;
                let plan = takeout::youtube::plan(
                    &mut archive,
                    journal,
                    &d.bulk_selection,
                    &jiff::tz::TimeZone::UTC,
                    "2026-12-01".parse().unwrap(),
                    |k, n| format!("{k:?} {n}"),
                )
                .map_err(message)?;
                Ok((vec![plan], |_: &PlannedAsset| -> io::Result<Vec<u8>> {
                    unreachable!()
                }))
            },
        )
        .0
    };
    let write = |name: &str, body: &str| {
        let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
        zip.start_file(
            format!("Takeout/YouTube and YouTube Music/history/watch-history.{name}"),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        zip.write_all(body.as_bytes()).unwrap();
        zip.finish().unwrap();
    };
    let review = |id: &str| {
        let r = run(id, true);
        assert_eq!(r.exit_code, 0, "{}", r.stderr);
        serde_json::from_str::<Value>(&r.stdout).unwrap()
    };
    let save = |id: &str, size: &Value| {
        confirm(&root, &file, id, size);
        let r = run(id, false);
        assert_eq!(r.exit_code, 0, "{}", r.stderr);
    };
    write(
        "html",
        r#"<div class="outer-cell"><div class="header-cell">YouTube</div><div class="content-cell">Watched <a href="https://www.youtube.com/watch?v=demo">Original</a><br>Jun 5, 2026, 9:00:00 PM PDT</div></div>"#,
    );
    let initial = review(ID);
    assert_eq!(initial["entries"], 1);
    assert_ne!(run(ID, false).exit_code, 0);
    assert!(!root.join("chronicle").exists());
    save(ID, &initial);
    let precise = |ms: &str, title: &str| json!({"header":"YouTube","title":format!("Watched {title}"),"titleUrl":"https://www.youtube.com/watch?v=demo","time":format!("2026-06-06T04:00:00.{ms}Z")});
    let first = precise("123", "Renamed");
    let second = precise("987", "Another");
    write("json", &json!([first]).to_string());
    let delta = review(NEXT);
    assert_eq!(delta["entries"], 0);
    assert_eq!(delta["ready"], true);
    assert!(delta["review_lines"].to_string().contains("Changed"));
    save(NEXT, &delta);
    let third = "20261202_010002";
    write("json", &json!([second]).to_string());
    let more = review(third);
    assert_eq!(more["entries"], 1);
    save(third, &more);
    let fourth = "20261202_010003";
    for rows in [json!([second]), json!([first]), json!([first, second])] {
        write("json", &rows.to_string());
        assert_eq!(review(fourth)["nothing_new"], true);
    }
    let files = fs::read_dir(root.join("chronicle/20260606/import.youtube"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .map(|path| fs::read_to_string(path.join("youtube_transcript.md")).unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(files.contains("Original") && files.contains("Another"));
    assert!(!files.contains("Renamed"));
    assert!(!takeout::claims_path(&file));
}

#[test]
fn tiktok_mixed_review_binds_choices_and_overlapping_downloads_add_only_new_rows() {
    use solstone_core_import::{originals, snapshot};
    use solstone_core_import_sources::tiktok;
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    put(
        &journal.join("config/journal.json"),
        br#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
    let seams = SourceSeams {
        pdf: &NullPdfWorker,
        model: &NullDocumentModelClient,
        image: &DescribedImage,
        reindex: &IndexScan {
            journal: journal.into(),
        },
    };
    // Use the bulk test carrier for the envelope only. The planner, stream
    // names, transaction and on-disk receipts are the ones under test.
    let run = |file: &Path, id: &str, choices: &[(&str, &str)], dry: bool| {
        dispatch_products(dispatch(file, id, choices, dry), journal, &seams, |d, j| {
            let plans = tiktok::plan(
                &d.media,
                j,
                &d.bulk_selection,
                &jiff::tz::TimeZone::UTC,
                jiff::civil::date(2026, 12, 2),
                &d.timestamp,
            )
            .map_err(message)?;
            Ok((plans, |_: &PlannedAsset| {
                Err(io::Error::other("unexpected media"))
            }))
        })
        .0
    };
    let when = "2026-10-02 09:30:00";
    let video = json!({"Date":when,"Link":"https://example.org/v"});
    let mut data = json!({
        "Profile And Settings":{"Profile Info":{"ProfileMap":{"userName":"river"}}},
        "Video":{"Videos":{"VideoList":[video]}},
        "Your Activity":{
            "Watch History":{"VideoList":[video,video]},
            "Like List":{"ItemFavoriteList":[video]},
            "Favorite Videos":{"FavoriteVideoList":[video]}
        },
        "Comment":{"Comments":{"CommentsList":[{"Date":when,"Comment":"before"}]}},
        "Direct Message":{"Direct Messages":{"ChatHistory":{
            "Chat History with sky:":[
                {"Date":"2026-10-02 09:29:00","From":"river","Content":"shared context"},
                {"Date":when,"From":"river","Content":"original"},
                {"Date":when,"From":"river","Content":"also mine"},
                {"Date":"2026-10-02 09:31:00","From":"sky","Content":"later"}],
            "Chat History with tea:":[{"Date":when,"From":"river","Content":"different chat"}]
        }}}
    });
    let bring = |id: &str, data: &Value, choices: &[(&str, &str)], expected: usize| {
        let dir = journal.join("imports").join(id);
        fs::create_dir_all(&dir).unwrap();
        let upload = dir.join("download.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&upload).unwrap());
        zip.start_file(
            "user_data_tiktok.json",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        serde_json::to_writer(&mut zip, data).unwrap();
        drop(zip.finish().unwrap());
        let initial = json!({"file_path":upload, "source_hint":"google_takeout"});
        solstone_core_import::write_import_metadata(journal, id, initial.as_object().unwrap())
            .unwrap();
        let snap = snapshot::create(journal, id, &upload).unwrap();
        let media = dir.join(&snap.relative);
        let review = |choices: &[(&str, &str)]| {
            let result = run(&media, id, choices, true);
            assert_eq!(result.exit_code, 0, "{}", result.stderr);
            serde_json::from_str::<Value>(&result.stdout).unwrap()
        };
        let confirm = |size: &Value| {
            let mut meta = json!({"timestamp":id,"source_type":"google_takeout","source_hint":"google_takeout",
                "file_path":upload,"source_hash":solstone_core_import::hash_source(&upload).unwrap().as_str(),
                "confirmation_required":true,"preview":{"size":size,"source":upload,"relative":snap.relative,"digest":snap.digest,"token":"reviewed"}});
            originals::record_staged_upload(meta.as_object_mut().unwrap(), &upload);
            put(
                &dir.join("import.json"),
                &serde_json::to_vec(&meta).unwrap(),
            )
            .unwrap();
        };
        if id == ID {
            assert_ne!(run(&media, id, choices, false).exit_code, 0);
            let pending = review(&[]);
            assert_eq!(pending["ready"], false);
            confirm(&pending);
            assert_ne!(run(&media, id, &[], false).exit_code, 0);
            let no = review(&[("chats", "none")]);
            assert_eq!(no["ready"], true);
            assert_eq!(no["entries"], 2);
            confirm(&no);
            assert_ne!(
                run(&media, id, &[("chats", "none"), ("watch", "yes")], false).exit_code,
                0
            );
            assert!(!journal.join("chronicle").exists());
        }
        let size = review(choices);
        assert_eq!(size["entries"], expected, "{size}");
        confirm(&size);
        let done = run(&media, id, choices, false);
        assert_eq!(done.exit_code, 0, "{}", done.stderr);
        assert!(!media.exists() && !upload.exists());
        assert!(dir.join("takeout-tiktok.json").is_file());
        if id == ID {
            assert!(dir.join("takeout-tiktok_messages.json").is_file());
        }
        let again = tmp.path().join("again.json");
        fs::write(&again, data.to_string()).unwrap();
        let result = run(&again, "20261202_020000", choices, true);
        assert_eq!(result.exit_code, 0, "{}", result.stderr);
        let repeat: Value = serde_json::from_str(&result.stdout).unwrap();
        assert_eq!(repeat["entries"], 0, "{repeat}");
        size
    };
    let all = [("chats", "all"), ("watch", "yes")];
    bring(ID, &data, &all, 9);
    let history =
        &mut data["Direct Message"]["Direct Messages"]["ChatHistory"]["Chat History with sky:"];
    history[1] = json!({"Date":when,"From":"sky","Content":"opposite side"});
    history[2]["Content"] = json!("edited");
    data["Comment"]["Comments"]["CommentsList"][0]["Comment"] = json!("changed");
    data["Your Activity"]["Watch History"]["VideoList"][0]["Link"] =
        json!("https://example.org/other");
    let after = bring(
        NEXT,
        &data,
        &[("chats", "all"), ("watch", "yes"), ("likes", "yes")],
        3,
    );
    assert!(after["review_lines"].as_array().unwrap().contains(&json!(
        solstone_core_cli_copy::strings(
            "journal.cli.importer.facebook.messagesedited",
            [("value", "1")]
        )
    )));
    data["Your Activity"]["Watch History"]["VideoList"] = json!([video, video, video]);
    bring(
        "20261202_010002",
        &data,
        &[("chats", "all"), ("favorites", "yes"), ("watch", "yes")],
        2,
    );
    let mut text = String::new();
    let mut streams = 0;
    for stream in fs::read_dir(journal.join("chronicle/20261002"))
        .unwrap()
        .flatten()
    {
        let name = stream.file_name();
        let chat = name
            .to_string_lossy()
            .starts_with("import.tiktok_messages.");
        if !chat && name != "import.tiktok" {
            continue;
        }
        streams += 1;
        for segment in fs::read_dir(stream.path())
            .unwrap()
            .flatten()
            .filter(|s| s.path().is_dir())
        {
            let file = if chat {
                "conversation_transcript.jsonl"
            } else {
                "social_transcript.md"
            };
            text.push_str(&fs::read_to_string(segment.path().join(file)).unwrap());
        }
    }
    assert_eq!(streams, 3);
    for phrase in [
        "shared context",
        "opposite side",
        "original",
        "also mine",
        "different chat",
        "before",
        "https://example.org/other",
    ] {
        assert_eq!(text.matches(phrase).count(), 1, "{phrase} {text}");
    }
    assert_eq!(text.matches("https://example.org/v").count(), 6);
    assert!(!text.contains("changed") && !text.contains("edited"));
    for stream in [
        "import.tiktok_messages.invalid",
        "import.unknown.0123456789ab",
    ] {
        assert!(
            coordinate(&Output {
                day: "20261002".into(),
                segment: "093000_300".into(),
                stream: stream.into(),
                files: BTreeSet::new()
            })
            .is_err()
        );
    }
}
