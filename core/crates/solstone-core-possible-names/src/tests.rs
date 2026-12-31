// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::*;

const SEGMENT: &str = "chronicle/20261024/default/090000_300";

struct Fixture {
    root: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let fixture = Self { root };
        for facet in ["alpha", "beta"] {
            fs::create_dir_all(fixture.path().join("facets").join(facet)).unwrap();
        }
        fixture.entity("friar", "Friar", &["alpha"]);
        fixture.entity("ana", "Ana Lima", &["beta"]);
        fs::create_dir_all(fixture.segment()).unwrap();
        fs::write(
            fixture.segment().join("audio.jsonl"),
            "{\"raw\":\"audio.flac\"}\n\
             {\"start\":\"00:00:01\",\"speaker\":1,\"text\":\"ask Fryer to call anna\"}\n\
             not json\n\
             {\"start\":\"00:00:02\",\"speaker\":2,\"text\":\"misheard\",\"corrected\":\"Fryer again\"}\n",
        )
        .unwrap();
        fixture
    }

    fn path(&self) -> &Path {
        self.root.path()
    }

    fn segment(&self) -> PathBuf {
        self.path().join(SEGMENT)
    }

    fn entity(&self, id: &str, name: &str, facets: &[&str]) {
        let dir = self.path().join("entities").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("entity.json"),
            json!({"id": id, "name": name, "aka": ["Fryer"]}).to_string(),
        )
        .unwrap();
        for facet in facets {
            self.link(facet, id, false);
        }
    }

    fn link(&self, facet: &str, id: &str, detached: bool) {
        let link = self
            .path()
            .join("facets")
            .join(facet)
            .join("entities")
            .join(id);
        fs::create_dir_all(&link).unwrap();
        fs::write(
            link.join("entity.json"),
            json!({"entity_id": id, "detached": detached}).to_string(),
        )
        .unwrap();
    }

    fn identity(&self, id: &str, value: serde_json::Value) {
        fs::write(
            self.path().join("entities").join(id).join("entity.json"),
            value.to_string(),
        )
        .unwrap();
    }

    fn save(&self, entries: Vec<SidecarEntry>) {
        let sidecar = Sidecar::new(
            "test-1",
            SidecarSource {
                file: "audio.jsonl".to_owned(),
                sha256: source_sha256(&self.segment(), "audio.jsonl").unwrap(),
            },
            "rev",
            1_700_000_000_000,
            entries,
        );
        write(&self.segment(), &sidecar).unwrap();
    }

    fn live(&self, viewer: &Viewer) -> Vec<String> {
        live_entries(self.path(), &self.segment(), viewer)
            .into_iter()
            .map(|entry| format!("{}:{}", entry.index, entry.name))
            .collect()
    }
}

fn entry(sentence: u64, start: usize, heard: &str, id: &str, name: &str) -> SidecarEntry {
    SidecarEntry {
        sentence,
        start_byte: start,
        end_byte: start + heard.len(),
        heard: heard.to_owned(),
        entity_id: id.to_owned(),
        name: name.to_owned(),
    }
}

fn standard_entries() -> Vec<SidecarEntry> {
    vec![
        entry(1, 4, "Fryer", "friar", "Friar"),
        entry(1, 18, "anna", "ana", "Ana Lima"),
        entry(2, 0, "Fryer", "friar", "Friar"),
    ]
}

fn facets(names: &[&str]) -> Viewer {
    Viewer::Agent {
        facets: names
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<BTreeSet<_>>(),
        entities: true,
    }
}

#[test]
fn the_writer_publishes_what_the_reader_reads_and_refuses_off_contract_files() {
    let fixture = Fixture::new();
    assert!(read(&fixture.segment()).unwrap().is_none());
    fixture.save(standard_entries());
    let sidecar = read(&fixture.segment()).unwrap().unwrap();
    assert_eq!(sidecar.schema, POSSIBLE_NAMES_SCHEMA);
    assert_eq!(sidecar.entries, standard_entries());
    let on_disk: serde_json::Value =
        serde_json::from_slice(&fs::read(sidecar_path(&fixture.segment())).unwrap()).unwrap();
    assert_eq!(on_disk["source"]["file"], "audio.jsonl");
    assert_eq!(on_disk["entries"][0]["heard"], "Fryer");

    let mut wrong = sidecar.clone();
    wrong.entries[0].heard = "Fry".to_owned();
    assert!(matches!(
        write(&fixture.segment(), &wrong),
        Err(WriteError::Invalid(_))
    ));
    let mut wrong = sidecar.clone();
    wrong.source.file = "../audio.jsonl".to_owned();
    assert!(matches!(
        write(&fixture.segment(), &wrong),
        Err(WriteError::Invalid(_))
    ));
    let mut wrong = sidecar;
    wrong.source.sha256 = "ABC".to_owned();
    assert!(matches!(
        write(&fixture.segment(), &wrong),
        Err(WriteError::Invalid(_))
    ));
    assert!(source_sha256(&fixture.segment(), "talents/possible_names.json").is_err());

    fs::write(
        sidecar_path(&fixture.segment()),
        json!({"schema": "other"}).to_string(),
    )
    .unwrap();
    assert!(matches!(
        read(&fixture.segment()),
        Err(ReadError::Malformed(_))
    ));
    assert!(fixture.live(&Viewer::Owner).is_empty());
}

#[test]
fn valid_entries_are_live_for_the_owner_and_for_agents_who_see_a_facet() {
    let fixture = Fixture::new();
    fixture.save(standard_entries());
    assert_eq!(
        fixture.live(&Viewer::Owner),
        ["0:Friar", "1:Ana Lima", "2:Friar"]
    );
    assert_eq!(fixture.live(&facets(&["alpha"])), ["0:Friar", "2:Friar"]);
    assert_eq!(fixture.live(&facets(&["beta"])), ["1:Ana Lima"]);
    assert!(fixture.live(&facets(&[])).is_empty());
    assert!(fixture.live(&facets(&["gamma"])).is_empty());

    let entries = live_entries(fixture.path(), &fixture.segment(), &Viewer::Owner);
    let labels = transcript_labels(&entries).unwrap();
    assert_eq!(labels.file, "audio.jsonl");
    assert_eq!(
        labels.statements.get(&1).unwrap(),
        &vec![(9, "Friar".to_owned()), (22, "Ana Lima".to_owned())]
    );
    assert_eq!(
        labels.statements.get(&2).unwrap(),
        &vec![(5, "Friar".to_owned())]
    );
    assert!(transcript_labels(&[]).is_none());

    assert_eq!(
        indexed_entry(&entries, 1, "possible name: Ana Lima").map(|entry| entry.index),
        Some(1)
    );
    // A chunk indexed from an older list no longer stands for this entry.
    assert!(indexed_entry(&entries, 1, "possible name: Friar").is_none());
    assert!(indexed_entry(&entries, 7, "possible name: Friar").is_none());
}

#[test]
fn changed_transcript_bytes_hide_every_entry() {
    let fixture = Fixture::new();
    fixture.save(standard_entries());
    let transcript = fixture.segment().join("audio.jsonl");
    let mut bytes = fs::read(&transcript).unwrap();
    bytes.extend_from_slice(b"{\"start\":\"00:00:03\",\"text\":\"later\"}\n");
    fs::write(&transcript, bytes).unwrap();
    assert!(fixture.live(&Viewer::Owner).is_empty());
    fs::remove_file(&transcript).unwrap();
    assert!(fixture.live(&Viewer::Owner).is_empty());
}

#[test]
fn an_entry_whose_words_moved_is_hidden_alone() {
    let fixture = Fixture::new();
    let mut entries = standard_entries();
    // Statement 2 renders `corrected`, so `text` offsets name nothing there.
    entries.push(entry(2, 0, "mishe", "friar", "Friar"));
    entries.push(entry(9, 0, "Fryer", "friar", "Friar"));
    entries.push(entry(1, 5, "Fryer", "friar", "Friar"));
    fixture.save(entries);
    assert_eq!(
        fixture.live(&Viewer::Owner),
        ["0:Friar", "1:Ana Lima", "2:Friar"]
    );
}

#[test]
fn rename_block_detach_merge_and_delete_hide_that_entity_only() {
    let fixture = Fixture::new();
    fixture.save(standard_entries());
    let only_ana = ["1:Ana Lima"];

    fixture.identity("friar", json!({"id": "friar", "name": "Friar Tuck"}));
    assert_eq!(fixture.live(&Viewer::Owner), only_ana);

    fixture.identity(
        "friar",
        json!({"id": "friar", "name": "Friar", "blocked": true}),
    );
    assert_eq!(fixture.live(&Viewer::Owner), only_ana);

    fixture.identity("friar", json!({"id": "friar", "name": "Friar"}));
    assert_eq!(fixture.live(&Viewer::Owner).len(), 3);

    fixture.link("alpha", "friar", true);
    assert_eq!(fixture.live(&Viewer::Owner), only_ana);
    // Attached elsewhere, an agent that sees only the detached facet loses it.
    fixture.link("beta", "friar", false);
    assert_eq!(fixture.live(&Viewer::Owner).len(), 3);
    assert!(fixture.live(&facets(&["alpha"])).is_empty());
    fs::remove_dir_all(fixture.path().join("facets/beta/entities/friar")).unwrap();
    fixture.link("alpha", "friar", false);

    // A merge records the id before anything is removed.
    fs::write(
        fixture.path().join("entities/retired.json"),
        json!({"ids": {"friar": {"state": "merged", "dir": "friar", "successor": "ana"}}})
            .to_string(),
    )
    .unwrap();
    assert_eq!(fixture.live(&Viewer::Owner), only_ana);
    fs::remove_file(fixture.path().join("entities/retired.json")).unwrap();

    fs::remove_dir_all(fixture.path().join("entities/friar")).unwrap();
    assert_eq!(fixture.live(&Viewer::Owner), only_ana);
}

/// The name shown on `heard`, chosen for someone saved as `saved`, once they are
/// called `now` and go by `aka`.
fn shown_after_a_rename(heard: &str, saved: &str, now: &str, aka: &[&str]) -> Option<String> {
    let fixture = Fixture::new();
    fs::write(
        fixture.segment().join("audio.jsonl"),
        format!(
            "{}\n",
            json!({"start": "00:00:01", "speaker": 1, "text": format!("ask {heard} now")})
        ),
    )
    .unwrap();
    fixture.entity("jen", saved, &["alpha"]);
    fixture.save(vec![entry(1, 4, heard, "jen", saved)]);
    assert_eq!(fixture.live(&Viewer::Owner), [format!("0:{saved}")]);
    fixture.identity("jen", json!({"id": "jen", "name": now, "aka": aka}));
    let entries = live_entries(fixture.path(), &fixture.segment(), &Viewer::Owner);
    entries.into_iter().next().map(|entry| entry.name)
}

#[test]
fn a_possible_name_follows_a_rename_while_the_words_still_fit() {
    for (heard, saved, now, aka) in [
        ("Fryer", "Friar", "Friar Tuck", &["Fryer"] as &[&str]),
        // The name it had is now another name of theirs.
        ("Friar", "Friar", "Friar Tuck", &["Friar"]),
        ("Jenifer Smyth", "Jennifer Smyth", "Jennifer Smith", &[]),
        ("Keatsbey", "Keatsby", "Keatsbie", &[]),
    ] {
        let shown = shown_after_a_rename(heard, saved, now, aka);
        assert_eq!(shown.as_deref(), Some(now), "{heard}");
    }
}

#[test]
fn a_possible_name_goes_when_a_rename_leaves_nothing_the_words_fit() {
    for (heard, saved, now, aka) in [
        // Heard as another name, which was dropped.
        ("Fryer", "Friar", "Friar Tuck", &[] as &[&str]),
        ("Jennifer Smyth", "Jen Smith", "Jennifer Smith", &[]),
        // The name itself was the mistake, however it was written down.
        ("Katesby", "Katesby", "Keatsby", &[]),
        ("KATESBY", "Katesby", "Keatsby", &[]),
        ("Kates-by", "Katesby", "Keatsby", &[]),
        ("Anna", "Ana Lima", "Bea Moss", &[]),
    ] {
        assert_eq!(
            shown_after_a_rename(heard, saved, now, aka),
            None,
            "{heard}"
        );
    }
}

#[test]
fn search_keeps_a_renamed_row_and_gives_the_name_they_have_now() {
    let fixture = Fixture::new();
    fixture.save(standard_entries());
    fixture.identity(
        "friar",
        json!({"id": "friar", "name": "Friar Tuck", "aka": ["Fryer"]}),
    );
    let live = LiveSegments::new(fixture.path(), Viewer::Owner);
    let path = format!("{SEGMENT}/{POSSIBLE_NAMES_RELATIVE_PATH}");
    let found = |content: &str| live.indexed(&path, 0, content).map(|entry| entry.name);
    // The row holds the name it was indexed with.
    let shown = found(&possible_name_label("Friar"));
    assert_eq!(shown.as_deref(), Some("Friar Tuck"));
    assert_eq!(found(&possible_name_label("Someone")), None);
}

#[test]
fn indexed_paths_name_their_segment() {
    let root = Path::new("/journal");
    assert_eq!(
        segment_dir_for_indexed_path(
            root,
            "20261024/default/090000_300/talents/possible_names.json"
        ),
        Some(root.join(SEGMENT))
    );
    assert_eq!(
        segment_dir_for_indexed_path(
            root,
            "chronicle/20261024/default/090000_300/talents/possible_names.json"
        ),
        Some(root.join(SEGMENT))
    );
    for rel in [
        "20261024/default/090000_300/talents/screen_text.md",
        "20261024/../090000_300/talents/possible_names.json",
        "20261024/talents/possible_names.json",
    ] {
        assert_eq!(segment_dir_for_indexed_path(root, rel), None, "{rel}");
    }
}

#[test]
fn candidates_are_the_entities_a_reader_admits_with_their_relationships() {
    let fixture = Fixture::new();
    fixture.entity("gone", "Gone", &["alpha"]);
    fixture.entity("hidden", "Hidden", &["alpha"]);
    fixture.identity(
        "hidden",
        json!({"id": "hidden", "name": "Hidden", "blocked": true}),
    );
    fixture.entity("loose", "Loose", &[]);
    fixture.entity("cut", "Cut", &["beta"]);
    fixture.link("beta", "cut", true);
    fixture.identity(
        "ana",
        json!({"id": "ana", "name": "Ana Lima", "type": "Person", "aka": ["Ana", " ", 3, "A. Lima"]}),
    );
    fixture.link("alpha", "ana", false);
    fs::write(
        fixture.path().join("facets/beta/entities/ana/entity.json"),
        json!({"entity_id": "ana", "description": "Runs the lab"}).to_string(),
    )
    .unwrap();
    fs::write(
        fixture.path().join("entities/retired.json"),
        json!({"ids": {"gone": {"state": "deleted", "dir": "gone"}}}).to_string(),
    )
    .unwrap();

    let candidates = load_candidate_entities(fixture.path()).unwrap();
    assert_eq!(
        candidates
            .iter()
            .map(|entity| entity.entity_id.as_str())
            .collect::<Vec<_>>(),
        // An id kept from a delete doesn't hide its entity once it's back.
        ["ana", "friar", "gone"]
    );
    let ana = &candidates[0];
    assert_eq!(ana.name, "Ana Lima");
    assert_eq!(ana.entity_type, "Person");
    assert_eq!(ana.aka, ["Ana", "A. Lima"]);
    assert_eq!(
        ana.facets,
        BTreeMap::from([
            ("alpha".to_owned(), String::new()),
            ("beta".to_owned(), "Runs the lab".to_owned()),
        ])
    );
    assert_eq!(candidates[1].entity_type, "");
}

#[test]
fn the_addressed_transcript_is_audio_or_the_only_speech_file() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(SEGMENT);
    fs::create_dir_all(&dir).unwrap();
    assert_eq!(speech_transcript(&dir), None);
    fs::write(dir.join("screen.jsonl"), "{}\n").unwrap();
    fs::write(dir.join("mic_audio.jsonl"), "{}\n").unwrap();
    assert_eq!(speech_transcript(&dir).as_deref(), Some("mic_audio.jsonl"));
    fs::write(dir.join("sys_audio.jsonl"), "{}\n").unwrap();
    assert_eq!(speech_transcript(&dir), None);
    fs::write(dir.join("audio.jsonl"), "{}\n").unwrap();
    assert_eq!(speech_transcript(&dir).as_deref(), Some("audio.jsonl"));

    let chat = root
        .path()
        .join("chronicle/20261024/import.chatgpt/090000_300");
    fs::create_dir_all(&chat).unwrap();
    fs::write(chat.join("conversation_transcript.jsonl"), "{}\n").unwrap();
    assert_eq!(speech_transcript(&chat), None);
}

#[test]
fn an_agent_without_the_entities_category_is_shown_none() {
    let fixture = Fixture::new();
    fixture.save(standard_entries());
    assert_eq!(fixture.live(&facets(&["alpha", "beta"])).len(), 3);
    let without = Viewer::Agent {
        facets: ["alpha", "beta"].map(str::to_owned).into(),
        entities: false,
    };
    assert!(fixture.live(&without).is_empty());
    let registry = Registry::new(fixture.path());
    assert!(!registry.admits("friar", "Friar", &without));
    assert!(registry.admits("friar", "Friar", &facets(&["alpha"])));
    assert!(registry.admits("friar", "Friar", &Viewer::Owner));
}

#[test]
fn a_label_that_only_repeats_its_words_is_not_shown_beside_them() {
    let entry = |heard: &str, name: &str| LiveEntry {
        index: 0,
        file: "audio.jsonl".to_owned(),
        sentence: 1,
        start_byte: 0,
        end_byte: heard.len(),
        heard: heard.to_owned(),
        entity_id: "e".to_owned(),
        name: name.to_owned(),
        saved_name: name.to_owned(),
    };
    for (heard, name) in [
        ("ChatGPT", "ChatGPT"),
        ("Chat GPT", "ChatGPT"),
        ("open-ai", "OpenAI"),
        ("Élan", "élan"),
    ] {
        assert!(repeats_heard(&entry(heard, name)), "{heard}");
        assert!(
            transcript_labels(&[entry(heard, name)]).is_none(),
            "{heard}"
        );
    }
    let shown = transcript_labels(&[entry("ChatGPT", "ChatGPT"), entry("Fryer", "Friar")]).unwrap();
    assert_eq!(
        shown.statements.get(&1).unwrap(),
        &vec![(5, "Friar".to_owned())]
    );
}

#[test]
fn principal_entity_is_excluded_from_candidates_and_admits_but_retained_in_names_another() {
    let fixture = Fixture::new();
    fixture.entity("owner", "Avery Quinn", &["alpha"]);
    fixture.identity(
        "owner",
        json!({"id": "owner", "name": "Avery Quinn", "type": "Person", "is_principal": true}),
    );

    let candidates = load_candidate_entities(fixture.path()).unwrap();
    assert!(
        !candidates.iter().any(|entity| entity.entity_id == "owner"),
        "principal entity must not enter candidate entities: {candidates:?}"
    );
    assert!(candidates.iter().any(|entity| entity.entity_id == "friar"));

    let registry = Registry::new(fixture.path());
    assert!(!registry.admits("owner", "Avery Quinn", &Viewer::Owner));
    assert!(!registry.admits("owner", "Avery Quinn", &facets(&["alpha"])));
    assert!(registry.admits("friar", "Friar", &Viewer::Owner));
    // Principal names stay visible to names_another so another entity's possible
    // name does not rewrite words that already name the owner.
    assert!(registry.names_another("Avery Quinn", "friar"));
    assert!(registry.names_another("avery quinn", "ana"));
    assert!(!registry.names_another("Avery Quinn", "owner"));

    // Sidecar entries targeting the principal entity are hidden by live_entries.
    let mut entries = standard_entries();
    entries.push(entry(1, 4, "Fryer", "owner", "Avery Quinn"));
    fixture.save(entries);
    assert_eq!(
        fixture.live(&Viewer::Owner),
        ["0:Friar", "1:Ana Lima", "2:Friar"]
    );
}

/// Glows: one voice transcript, chosen by the glow module's selection.
#[cfg(feature = "glow-dev")]
mod glow {
    use std::fs;
    use std::path::Path;

    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use solstone_core_segment::glow::{fixture_frames, runs};

    use super::super::*;
    use super::{Fixture, entry};

    const PCM: [u8; 3200] = [3; 3200];

    /// A transcript file: a header naming `raw`, then `rows`.
    fn gtext(dir: &Path, name: &str, raw: &str, record: Value, rows: &[Value]) {
        let mut text = format!("{}\n", json!({"raw": raw, "_solstone_processing": record}));
        for row in rows {
            text.push_str(&format!("{row}\n"));
        }
        fs::write(dir.join(name), text).unwrap();
    }

    fn transcribed(size: usize) -> Value {
        json!({"schema": "solstone.processing.v1", "handler": "transcribe", "state": "analyzed", "input_size": size})
    }

    fn spoken(start: &str, sentence: u64, text: &str) -> Value {
        json!({"start": start, "speaker": 1, "sentence_id": sentence, "text": text})
    }

    /// One clip whose first row has no words and whose second names Fryer.
    fn single_clip(root: &Path) -> std::path::PathBuf {
        let dir = runs::voice_fixture(root, &[(0, &PCM)], &[], false);
        gtext(
            &dir,
            "glow-0.gtext",
            "glow-0.gwav",
            transcribed(3244),
            &[
                spoken("00:00:00", 1, ""),
                spoken("00:00:01", 2, "Fryer, can you call"),
            ],
        );
        dir
    }

    /// Rewrite the published manifest and the digest its event binds.
    fn republish(dir: &Path, edit: impl FnOnce(&mut Value)) {
        let mut manifest: Value =
            serde_json::from_slice(&fs::read(dir.join("glow.json")).unwrap()).unwrap();
        edit(&mut manifest);
        let bytes = manifest.to_string();
        let mut event: Value =
            serde_json::from_slice(fs::read(dir.join("events.jsonl")).unwrap().trim_ascii_end())
                .unwrap();
        for file in event["files"].as_array_mut().unwrap() {
            if file["written"] == "glow.json" {
                file["size"] = json!(bytes.len());
                file["sha256"] = json!(format!("{:x}", Sha256::digest(bytes.as_bytes())));
            }
        }
        fs::write(dir.join("glow.json"), bytes).unwrap();
        fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
    }

    #[test]
    fn a_glow_with_one_voice_clip_addresses_its_transcript() {
        let root = tempfile::tempdir().unwrap();
        let dir = single_clip(root.path());
        assert_eq!(find_speech_transcript(&dir).as_deref(), Ok("glow-0.gtext"));
        assert_eq!(speech_transcript(&dir).as_deref(), Some("glow-0.gtext"));
        // Transcript pages and health still read only audio transcript names.
        assert!(!solstone_core_format::content::speech_transcript_name(
            "glow-0.gtext"
        ));
    }

    #[test]
    fn a_glow_with_a_frame_addresses_only_its_voice_transcript() {
        let root = tempfile::tempdir().unwrap();
        let dir = fixture_frames(
            root.path(),
            &[("voice", 0, b"voice"), ("front", 250, b"frame")],
        );
        gtext(
            &dir,
            "glow-1.gtext",
            "glow-1.gframe",
            json!({"schema": "solstone.processing.v1", "handler": "depict", "state": "analyzed", "input_size": 5}),
            &[json!({"text": "Ada Lovelace at a desk"})],
        );
        assert_eq!(find_speech_transcript(&dir), Err(NoSpeechTranscript::None));
        gtext(
            &dir,
            "glow-0.gtext",
            "glow-0.gwav",
            transcribed(5),
            &[spoken("00:00:00", 1, "hello")],
        );
        assert_eq!(find_speech_transcript(&dir).as_deref(), Ok("glow-0.gtext"));
    }

    #[test]
    fn a_glow_with_separate_voice_clips_is_skipped_with_its_own_reason() {
        let root = tempfile::tempdir().unwrap();
        let dir = runs::voice_fixture(root.path(), &[(0, &PCM), (5000, &PCM)], &[], false);
        for index in 0..2 {
            gtext(
                &dir,
                &format!("glow-{index}.gtext"),
                &format!("glow-{index}.gwav"),
                transcribed(3244),
                &[spoken("00:00:00", 1, "hello")],
            );
        }
        let missing = find_speech_transcript(&dir).unwrap_err();
        assert_eq!(missing, NoSpeechTranscript::GlowVoiceClips);
        assert_eq!(missing.reason(), "glow_voice_clips");
        assert_eq!(NoSpeechTranscript::None.reason(), "no_transcript");
    }

    #[test]
    fn joined_parts_address_the_run_only_once_it_is_accepted() {
        let root = tempfile::tempdir().unwrap();
        let dir = runs::voice_fixture(root.path(), &[(0, &PCM), (100, &PCM)], &[], false);
        // An earlier reading of the first part alone is not the run.
        gtext(
            &dir,
            "glow-0.gtext",
            "glow-0.gwav",
            transcribed(3244),
            &[spoken("00:00:00", 1, "partial")],
        );
        assert_eq!(find_speech_transcript(&dir), Err(NoSpeechTranscript::None));
        let proof = runs::voice_run(&dir.join("glow-0.gwav")).unwrap().proof;
        let mut record = transcribed(3244);
        record[runs::RUN] = proof;
        record["state"] = json!("failed");
        gtext(&dir, "glow-run-0.gtext", "glow-0.gwav", record.clone(), &[]);
        assert_eq!(find_speech_transcript(&dir), Err(NoSpeechTranscript::None));
        record["state"] = json!("analyzed");
        gtext(
            &dir,
            "glow-run-0.gtext",
            "glow-0.gwav",
            record,
            &[spoken("00:00:00", 1, "the whole run")],
        );
        assert_eq!(
            find_speech_transcript(&dir).as_deref(),
            Ok("glow-run-0.gtext")
        );
    }

    #[test]
    fn a_typed_only_glow_has_no_transcript() {
        let root = tempfile::tempdir().unwrap();
        let dir = fixture_frames(root.path(), &[]);
        republish(&dir, |manifest| {
            manifest["text"] = json!("call Fryer about the garden");
            manifest["text_at_ms"] = json!(1000);
        });
        assert!(solstone_core_segment::glow::load(&dir).is_some());
        assert_eq!(find_speech_transcript(&dir), Err(NoSpeechTranscript::None));
    }

    #[test]
    fn an_unpublished_glow_never_falls_through_to_its_files() {
        let root = tempfile::tempdir().unwrap();
        let dir = single_clip(root.path());
        fs::write(dir.join("audio.jsonl"), "{\"start\":\"00:00:01\"}\n").unwrap();
        assert_eq!(find_speech_transcript(&dir).as_deref(), Ok("glow-0.gtext"));
        for receipt in fs::read_dir(root.path().join("config/glow/received")).unwrap() {
            fs::remove_file(receipt.unwrap().path()).unwrap();
        }
        assert!(solstone_core_segment::glow::load(&dir).is_none());
        assert_eq!(find_speech_transcript(&dir), Err(NoSpeechTranscript::None));
    }

    #[test]
    fn a_sidecar_on_a_glow_transcript_is_written_and_read_while_it_holds() {
        let fixture = Fixture::new();
        let dir = single_clip(fixture.path());
        let sidecar = Sidecar::new(
            "test-1",
            SidecarSource {
                file: "glow-0.gtext".to_owned(),
                sha256: source_sha256(&dir, "glow-0.gtext").unwrap(),
            },
            "rev",
            1,
            vec![entry(2, 0, "Fryer", "friar", "Friar")],
        );
        write(&dir, &sidecar).unwrap();
        let live = live_entries(fixture.path(), &dir, &Viewer::Owner);
        assert_eq!(live.len(), 1);
        assert_eq!(
            (
                live[0].file.as_str(),
                live[0].sentence,
                live[0].heard.as_str()
            ),
            ("glow-0.gtext", 2, "Fryer")
        );

        // An unrelated file is never a source: the writer refuses it and the
        // reader shows nothing for one written around the writer.
        for file in ["glow-0.gframe", "glow.json", "glow-0.gfaces", "notes.gtext"] {
            let mut wrong = sidecar.clone();
            wrong.source.file = file.to_owned();
            assert!(
                matches!(write(&dir, &wrong), Err(WriteError::Invalid(_))),
                "{file}"
            );
            assert!(source_sha256(&dir, file).is_err(), "{file}");
        }
        let mut wrong = serde_json::to_value(&sidecar).unwrap();
        wrong["source"]["file"] = json!("glow.json");
        fs::write(sidecar_path(&dir), wrong.to_string()).unwrap();
        assert!(live_entries(fixture.path(), &dir, &Viewer::Owner).is_empty());

        // Once the glow is no longer published its entries stop showing.
        write(&dir, &sidecar).unwrap();
        assert_eq!(live_entries(fixture.path(), &dir, &Viewer::Owner).len(), 1);
        for receipt in fs::read_dir(fixture.path().join("config/glow/received")).unwrap() {
            fs::remove_file(receipt.unwrap().path()).unwrap();
        }
        assert!(live_entries(fixture.path(), &dir, &Viewer::Owner).is_empty());
    }
}
