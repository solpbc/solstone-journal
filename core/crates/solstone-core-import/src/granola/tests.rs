// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use solstone_core_format::content::granola::legacy_id;
use std::collections::VecDeque;
const ID: &str = "not_1d3tmYTlCICgjy";
const REV: &str = "2026-11-01T09:10:00Z";
struct Fake {
    replies: VecDeque<(u16, Value)>,
    queries: Vec<(String, Vec<(&'static str, String)>)>,
}
impl Fake {
    fn new(replies: Vec<(u16, Value)>) -> Self {
        Self {
            replies: replies.into(),
            queries: Vec::new(),
        }
    }
}
impl Api for Fake {
    fn get(&mut self, path: &str, query: &[(&str, String)]) -> Result<(u16, Value), Error> {
        self.queries.push((
            path.into(),
            query
                .iter()
                .map(|(k, v)| {
                    (
                        match *k {
                            "page_size" => "page_size",
                            "updated_after" => "updated_after",
                            "cursor" => "cursor",
                            "include" => "include",
                            _ => panic!("unexpected parameter"),
                        },
                        v.clone(),
                    )
                })
                .collect(),
        ));
        Ok(self.replies.pop_front().expect("unexpected API request"))
    }
}
fn note(revision: &str) -> Value {
    // The documented Get Note shape, with the documented example note ID.
    json!({"id":ID,"title":"planning","created_at":"2026-11-01T08:58:00Z","updated_at":revision,"deleted_at":null,"web_url":"https://notes.granola.ai/d/f3e45e0f-24cc-480b-9a6c-8b1f5e3d7a2c","summary_text":"agreed a date","summary_markdown":null,"private_notes_text":"ask about funding","private_notes_markdown":null,"attendees":[{"name":"Robin","email":"r@example.org"}],"calendar_event":{"event_title":"weekly planning","scheduled_start_time":"2026-11-01T08:55:00Z"},"transcript":[{"text":"First words.","start_time":"2026-11-01T08:58:00Z","end_time":"2026-11-01T08:58:01Z","speaker":{"source":"microphone","attribution":"me"}},{"text":"Second words.","start_time":"2026-11-01T09:01:00Z","end_time":"2026-11-01T09:01:02Z","speaker":{"source":"microphone","diarization_label":"Speaker A"}}]})
}
fn page(revision: &str) -> Value {
    json!({"notes":[{"id":ID,"updated_at":revision,"deleted_at":null}],"hasMore":false,"cursor":null})
}
fn root() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("imports")).unwrap();
    fs::create_dir(root.path().join("config")).unwrap();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();
    root
}
fn connected_root() -> tempfile::TempDir {
    let root = root();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Denver"},"granola":{"api_key":"test-granola-key"}}"#,
    )
    .unwrap();
    root
}
fn now() -> jiff::Timestamp {
    instant("2026-11-02T10:00:00Z").unwrap()
}
fn output(root: &Path) -> PathBuf {
    let s = state(root).unwrap();
    directory(root, ID, &s.notes[ID]).unwrap().join(OUTPUT)
}
fn good(_: &Path, _: &str, _: &Placement, _: &Path) -> Result<(), Error> {
    Ok(())
}
fn run_once(root: &Path, note: Value, revision: &str) -> Result<(), Error> {
    sync_with(
        root,
        &mut Fake::new(vec![(200, page(revision)), (200, note)]),
        &mut good,
    )
}

#[test]
fn case_distinct_remote_ids_have_distinct_meetings_on_every_filesystem() {
    let root = root();
    let other_id = ID.to_ascii_lowercase();
    let mut other = note(REV);
    other["id"] = json!(other_id);
    other["transcript"][0]["text"] = json!("A different meeting.");
    let listing = json!({"notes":[{"id":ID,"updated_at":REV},{"id":other_id,"updated_at":REV}],"hasMore":false});
    sync_with(
        root.path(),
        &mut Fake::new(vec![(200, listing), (200, note(REV)), (200, other)]),
        &mut good,
    )
    .unwrap();
    let saved = state(root.path()).unwrap();
    assert_eq!(saved.notes.len(), 2);
    let first = directory(root.path(), ID, &saved.notes[ID])
        .unwrap()
        .join(OUTPUT);
    let second = directory(root.path(), &other_id, &saved.notes[&other_id])
        .unwrap()
        .join(OUTPUT);
    assert_ne!(
        stream(ID).to_ascii_lowercase(),
        stream(&other_id).to_ascii_lowercase()
    );
    assert!(fs::read_to_string(&first).unwrap().contains("First words."));
    assert!(
        fs::read_to_string(&second)
            .unwrap()
            .contains("A different meeting.")
    );
    assert_eq!(legacy_id(ID), Some(ID.into()));
    assert_ne!(legacy_id(ID), legacy_id(&other_id));
}

#[test]
fn edits_replace_one_meeting_and_null_transcripts_preserve_it() {
    let root = connected_root();
    run_once(root.path(), note(REV), REV).unwrap();
    let output = output(root.path());
    let first = fs::read(&output).unwrap();
    let s = state(root.path()).unwrap();
    let p = &s.notes[ID];
    assert_eq!(p.day, "20261101");
    assert_eq!(p.segment, "015800_182");
    let rows = fs::read_to_string(&output).unwrap();
    assert!(rows.contains("Granola: me"));
    assert!(!rows.contains("\"You\""));
    let revision = "2026-11-02T09:30:00Z";
    let mut changed = note(revision);
    changed["summary_text"] = json!("a revised date");
    changed["transcript"][0]["text"] = json!("Changed words.");
    run_once(root.path(), changed, revision).unwrap();
    assert_eq!(output, super::tests::output(root.path()));
    assert_ne!(first, fs::read(&output).unwrap());
    assert_eq!(state(root.path()).unwrap().notes.len(), 1);
    let prior = fs::read(&output).unwrap();
    let watermark = state(root.path()).unwrap().watermark;
    let mut unavailable = note("2026-11-03T09:30:00Z");
    unavailable["transcript"] = Value::Null;
    assert_eq!(
        run_once(root.path(), unavailable, "2026-11-03T09:30:00Z"),
        Err(Error::Transcript)
    );
    assert_eq!(fs::read(&output).unwrap(), prior);
    assert_eq!(state(root.path()).unwrap().watermark, watermark);
    // Transient missing-transcript failures do not raise red `needs_attention`.
    let calm = status(root.path()).unwrap();
    assert!(calm["attention"].is_null());
    assert!(calm["attention_code"].is_null());
    assert_eq!(catalog_summary(root.path()), (true, None));
    assert!(!needs_attention(root.path()));
    // The edit stayed one meeting, and the failure kept it.
    assert_eq!(calm["meetings"], 1);
    let mut unchanged = Fake::new(vec![(200, page(revision))]);
    sync_with(root.path(), &mut unchanged, &mut good).unwrap();
    assert!(unchanged.replies.is_empty());
    let settled = status(root.path()).unwrap();
    assert!(settled["attention"].is_null());
    assert!(settled["attention_code"].is_null());
}

#[test]
fn transient_errors_heal_legacy_state_and_preserve_prior_actionable_faults() {
    let root = connected_root();
    // Legacy journal with persisted transient error heals cleanly on read.
    let mut legacy = state(root.path()).unwrap();
    legacy.error = Some(Error::Unavailable.message().to_owned());
    save(root.path(), &legacy).unwrap();
    let healed = status(root.path()).unwrap();
    assert!(healed["attention"].is_null());
    assert!(healed["attention_code"].is_null());
    assert_eq!(catalog_summary(root.path()), (true, None));
    assert!(!needs_attention(root.path()));

    // Actionable key fault surfaces and stays intact across a subsequent transient error.
    let mut bad_key = Fake::new(vec![(401, json!({}))]);
    assert_eq!(
        sync_with(root.path(), &mut bad_key, &mut good),
        Err(Error::Key)
    );
    let key_attn = status(root.path()).unwrap();
    assert_eq!(key_attn["attention_code"], "key");
    assert!(key_attn["attention"].is_string());
    assert_eq!(catalog_summary(root.path()), (true, Some("key".to_owned())));

    let mut transient = Fake::new(vec![(503, json!({}))]);
    assert_eq!(
        sync_with(root.path(), &mut transient, &mut good),
        Err(Error::Unavailable)
    );
    let still_key = status(root.path()).unwrap();
    assert_eq!(still_key["attention_code"], "key");
    assert!(still_key["attention"].is_string());
}
#[test]
fn a_failed_publication_retries_the_same_placement_and_remote_deletion_keeps_it() {
    let root = root();
    let mut fail = |_: &Path, _: &str, _: &Placement, _: &Path| Err(Error::Storage);
    let mut api = Fake::new(vec![(200, page(REV)), (200, note(REV))]);
    assert_eq!(
        sync_with(root.path(), &mut api, &mut fail),
        Err(Error::Storage)
    );
    let path = output(root.path());
    assert!(path.is_file());
    assert!(state(root.path()).unwrap().watermark.is_none());
    assert!(state(root.path()).unwrap().notes[ID].revision.is_none());
    run_once(root.path(), note(REV), REV).unwrap();
    assert_eq!(path, output(root.path()));
    let before = fs::read(&path).unwrap();
    let mut deleted = page("2026-11-03T09:30:00Z");
    deleted["notes"][0]["deleted_at"] = json!("2026-11-03T09:30:00Z");
    sync_with(root.path(), &mut Fake::new(vec![(200, deleted)]), &mut good).unwrap();
    assert_eq!(fs::read(&path).unwrap(), before);
}
#[test]
fn all_pages_and_large_transcripts_are_consumed_before_advancing() {
    let root = root();
    let mut oversized = note(REV);
    let turns = oversized["transcript"].take();
    let mut api = Fake::new(vec![
        (200, json!({"notes":[],"hasMore":true,"cursor":"next"})),
        (200, page(REV)),
        (413, Value::Null),
        (200, oversized),
        (
            200,
            json!({"transcript":[],"hasMore":true,"cursor":"turns"}),
        ),
        (
            200,
            json!({"transcript":turns,"hasMore":false,"cursor":null}),
        ),
    ]);
    sync_with(root.path(), &mut api, &mut good).unwrap();
    assert!(api.replies.is_empty());
    assert_eq!(api.queries[1].1.last().unwrap(), &("cursor", "next".into()));
    let mut next = Fake::new(vec![(
        200,
        json!({"notes":[],"hasMore":false,"cursor":null}),
    )]);
    sync_with(root.path(), &mut next, &mut good).unwrap();
    // An empty first page supplies no server clock boundary, so the next run revisits history.
    assert!(!next.queries[0].1.iter().any(|(k, _)| *k == "updated_after"));
    sync_with(
        root.path(),
        &mut Fake::new(vec![(200, page(REV))]),
        &mut good,
    )
    .unwrap();
    let mut incremental = Fake::new(vec![(
        200,
        json!({"notes":[],"hasMore":false,"cursor":null}),
    )]);
    sync_with(root.path(), &mut incremental, &mut good).unwrap();
    assert!(
        incremental.queries[0]
            .1
            .iter()
            .any(|(k, v)| *k == "updated_after" && v == "2026-11-01T09:08:00.000Z")
    );
    let old = state(root.path()).unwrap().watermark;
    for status in [401, 403, 429, 503] {
        let result = sync_with(
            root.path(),
            &mut Fake::new(vec![(status, Value::Null)]),
            &mut good,
        );
        assert!(result.is_err());
        assert_eq!(state(root.path()).unwrap().watermark, old);
        assert!(output(root.path()).is_file());
    }
}
#[test]
fn owner_removal_wins_an_interrupted_publication_and_reconnect() {
    let root = root();
    let mut remove = |_: &Path, _: &str, _: &Placement, output: &Path| {
        fs::write(output.parent().unwrap().join("tombstone.json"), "{}").unwrap();
        fs::remove_file(output).unwrap();
        Err(Error::Storage)
    };
    assert_eq!(
        sync_with(
            root.path(),
            &mut Fake::new(vec![(200, page(REV)), (200, note(REV))]),
            &mut remove
        ),
        Err(Error::Storage)
    );
    let path = output(root.path());
    run_once(root.path(), note(REV), REV).unwrap();
    assert!(!path.exists());
    assert!(path.parent().unwrap().join("tombstone.json").exists());
    {
        let _held = hold(root.path()).unwrap();
        set_key(root.path(), Some("grn_test_personal_key")).unwrap();
    }
    assert!(state(root.path()).unwrap().watermark.is_none());
    sync_with(
        root.path(),
        &mut Fake::new(vec![(200, page(REV))]),
        &mut good,
    )
    .unwrap();
    assert!(!path.exists());
    assert!(
        !fs::read_to_string(root.path().join(STATE))
            .unwrap()
            .contains("grn_test_personal_key")
    );
    assert!(
        !status(root.path())
            .unwrap()
            .to_string()
            .contains("grn_test_personal_key")
    );
    // A meeting the owner removed is not counted as one the journal keeps.
    assert_eq!(status(root.path()).unwrap()["meetings"], 0);
}
#[test]
fn old_exact_ids_are_untouched_but_equal_titles_and_times_do_not_dedupe() {
    let root = root();
    let old = root
        .path()
        .join("chronicle/20261101/import.granola/015800_300");
    fs::create_dir_all(&old).unwrap();
    let bytes = r#"{"imported":{"id":"f3e45e0f-24cc-480b-9a6c-8b1f5e3d7a2c"}}
{"start":"01:58:00","text":"prior content"}
"#;
    fs::write(old.join("conversation_transcript.jsonl"), bytes).unwrap();
    run_once(root.path(), note(REV), REV).unwrap();
    assert_eq!(
        fs::read_to_string(old.join("conversation_transcript.jsonl")).unwrap(),
        bytes
    );
    assert!(!output(root.path()).exists());
    let mut distinct = note(REV);
    distinct["web_url"] = json!("https://notes.granola.ai/d/a-different-id");
    let new_id = "not_2d3tmYTlCICgjy";
    distinct["id"] = json!(new_id);
    let mut listing = page(REV);
    listing["notes"][0]["id"] = json!(new_id);
    sync_with(
        root.path(),
        &mut Fake::new(vec![(200, listing), (200, distinct)]),
        &mut good,
    )
    .unwrap();
    let s = state(root.path()).unwrap();
    assert!(
        directory(root.path(), new_id, &s.notes[new_id])
            .unwrap()
            .join(OUTPUT)
            .is_file()
    );
}
#[test]
fn production_publication_and_thinking_reader_expose_all_source_content() {
    let root = root();
    let mut api = Fake::new(vec![(200, page(REV)), (200, note(REV))]);
    sync_with(root.path(), &mut api, &mut publish).unwrap();
    let (text, _) = solstone_core_transcripts::cluster(
        root.path(),
        "20261101",
        &solstone_core_transcripts::Sources {
            transcripts: true,
            percepts: false,
            talents: solstone_core_transcripts::TalentSource::Disabled,
            voices: None,
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        },
    );
    for expected in [
        "First words.",
        "Second words.",
        "agreed a date",
        "ask about funding",
        "weekly planning",
        "r@example.org",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
    assert!(!text.contains("You:"));
}

#[test]
fn a_disconnect_prevents_the_live_transport_from_making_its_next_request() {
    let root = root();
    {
        let _held = hold(root.path()).unwrap();
        set_key(root.path(), Some("grn_test_transport_key")).unwrap();
    }
    let mut api = LiveApi::new(root.path().to_path_buf(), "grn_test_transport_key".into());
    set_key(root.path(), None).unwrap();
    assert_eq!(api.get("/v1/notes", &[]), Err(Error::Stopped));
}
#[test]
fn malformed_turns_do_not_overwrite_a_meeting() {
    let root = root();
    run_once(root.path(), note(REV), REV).unwrap();
    let path = output(root.path());
    let prior = fs::read(&path).unwrap();
    let mut bad = note("2026-11-03T09:30:00Z");
    bad["transcript"][0]["end_time"] = json!("not a date");
    assert_eq!(
        run_once(root.path(), bad, "2026-11-03T09:30:00Z"),
        Err(Error::Response)
    );
    assert_eq!(fs::read(&path).unwrap(), prior);
}

#[test]
fn a_note_without_spoken_turns_is_ready_for_thinking() {
    let root = root();
    let mut summary_only = note(REV);
    summary_only["transcript"] = json!([]);
    run_once(root.path(), summary_only, REV).unwrap();
    let saved = state(root.path()).unwrap();
    let p = &saved.notes[ID];
    let status = solstone_core_system_health::read_segment_data_state(
        root.path(),
        &p.day,
        &p.segment,
        Some(&stream(ID)),
        now(),
    );
    assert!(solstone_core_system_health::segment_fully_sensed(&status));
    assert_eq!(status.0.get("audio").map(String::as_str), Some("analyzed"));
    let (text, _) = solstone_core_transcripts::cluster(
        root.path(),
        "20261101",
        &solstone_core_transcripts::Sources {
            transcripts: true,
            percepts: false,
            talents: solstone_core_transcripts::TalentSource::Disabled,
            voices: None,
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        },
    );
    assert!(text.contains("agreed a date"));
    assert!(!text.contains("First words."));
}

#[test]
fn catalog_state_handles_setting_up_disconnected_and_corrupt_disconnected() {
    // Connected with no completed last_sync -> SettingUp.
    let fresh_connected = connected_root();
    assert_eq!(
        catalog_state(fresh_connected.path()),
        (CatalogState::SettingUp, None)
    );
    assert!(!needs_attention(fresh_connected.path()));

    // After first sync with kept meeting: Connected -> disconnect -> Disconnected.
    run_once(fresh_connected.path(), note(REV), REV).unwrap();
    assert_eq!(
        catalog_state(fresh_connected.path()),
        (CatalogState::Connected, None)
    );
    set_key(fresh_connected.path(), None).unwrap();
    assert_eq!(
        catalog_state(fresh_connected.path()),
        (CatalogState::Disconnected, None)
    );
    assert!(!needs_attention(fresh_connected.path()));

    // Disconnected with corrupt state file fails calm as Available (needs_attention == false).
    fs::write(fresh_connected.path().join(STATE), b"{corrupt").unwrap();
    assert_eq!(
        catalog_state(fresh_connected.path()),
        (CatalogState::Available, None)
    );
    assert!(!needs_attention(fresh_connected.path()));
}

const OTHER: &str = "not_2d3tmYTlCICgjy";
/// Made to the meeting while it is in the trash.
const MISSED: &str = "2026-11-01T10:00:00Z";
const LATER: &str = "2026-11-01T11:00:00Z";
const NEXT: &str = "2026-11-02T09:30:00Z";

fn edited(revision: &str, words: &str) -> Value {
    let mut note = note(revision);
    note["transcript"][0]["text"] = json!(words);
    note
}
fn nothing_new() -> (u16, Value) {
    (200, json!({"notes":[],"hasMore":false}))
}
fn by_id(api: &Fake) -> usize {
    let path = format!("/v1/notes/{ID}");
    api.queries.iter().filter(|(p, _)| *p == path).count()
}
/// Sync through the shipped publisher and say how often the meeting was asked for
/// by its ID. Every reply given has to be used.
fn asked(root: &Path, replies: Vec<(u16, Value)>) -> (Result<(), Error>, usize) {
    let mut api = Fake::new(replies);
    let result = sync_with(root, &mut api, &mut publish);
    assert!(api.replies.is_empty());
    (result, by_id(&api))
}
fn words(root: &Path) -> String {
    fs::read_to_string(output(root)).unwrap()
}
fn marked(root: &Path) -> bool {
    state(root).unwrap().notes[ID].removed
}
fn from_transcripts() -> solstone_core_removals::Surface {
    solstone_core_removals::Surface::Web {
        page: solstone_core_removals::Page::Transcripts,
    }
}
fn trash(root: &Path) -> String {
    let placement = &state(root).unwrap().notes[ID];
    let (item, _) = crate::segment_trash::trash_segment(
        root,
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
        solstone_core_removals::Unit::Segment {
            day: placement.day.clone(),
            stream: stream(ID),
            segment: placement.segment.clone(),
        },
        format!(
            "chronicle/{}/{}/{}",
            placement.day,
            stream(ID),
            placement.segment
        ),
        solstone_core_removals::Action::SegmentDelete,
        from_transcripts(),
    )
    .unwrap();
    item.id
}
fn recover(root: &Path, item: &str) {
    crate::trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::attach(
            root,
            kinds,
            item,
            solstone_core_removals::Action::Recover,
            from_transcripts(),
        )
    })
    .unwrap();
}
/// A meeting in the trash whose edit a sync met there, with the watermark well past it.
fn edited_in_the_trash() -> (tempfile::TempDir, String) {
    let root = root();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"setup":{"completed_at":1700000000000},"identity":{"timezone":"America/Denver"}}"#,
    )
    .unwrap();
    asked(root.path(), vec![(200, page(REV)), (200, note(REV))])
        .0
        .unwrap();
    let item = trash(root.path());
    let mut other = note(LATER);
    other["id"] = json!(OTHER);
    other["web_url"] = json!("https://notes.granola.ai/d/a-different-id");
    let listing = json!({"notes":[{"id":ID,"updated_at":MISSED},{"id":OTHER,"updated_at":LATER}],"hasMore":false});
    asked(
        root.path(),
        vec![
            (200, listing),
            (200, edited(MISSED, "Missed words.")),
            (200, other),
        ],
    )
    .0
    .unwrap();
    assert!(!output(root.path()).exists());
    assert!(marked(root.path()));
    assert_eq!(
        state(root.path()).unwrap().watermark.as_deref(),
        Some("2026-11-01T10:58:00.000Z")
    );
    (root, item)
}

#[test]
fn a_recovered_meeting_gets_the_edit_it_missed_and_the_ones_after_it() {
    let (root, item) = edited_in_the_trash();
    let root = root.path();
    // Still in the trash: not asked for.
    assert_eq!(asked(root, vec![nothing_new()]), (Ok(()), 0));
    let place = output(root);
    recover(root, &item);
    assert!(words(root).contains("First words."));

    let missed = (200, edited(MISSED, "Missed words."));
    assert_eq!(asked(root, vec![nothing_new(), missed]), (Ok(()), 1));
    assert_eq!(output(root), place);
    assert!(words(root).contains("Missed words."));
    assert_eq!(status(root).unwrap()["meetings"], 2);
    let segments = solstone_core_segment::list_stream_segments(root, "20261101", &stream(ID));
    assert_eq!(segments.unwrap().len(), 1);
    assert_eq!(asked(root, vec![nothing_new()]), (Ok(()), 0));

    let next = vec![(200, page(NEXT)), (200, edited(NEXT, "Next words."))];
    assert_eq!(asked(root, next), (Ok(()), 1));
    assert!(words(root).contains("Next words."));
}

#[test]
fn an_erased_meeting_is_never_asked_for_or_written_again() {
    let (root, item) = edited_in_the_trash();
    let root = root.path();
    crate::trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::erase(
            root,
            kinds,
            &item,
            solstone_core_removals::Action::Erase,
            from_transcripts(),
        )
    })
    .unwrap();
    let place = output(root);
    let folder = place.parent().unwrap();
    assert_eq!(asked(root, vec![(200, page(NEXT))]), (Ok(()), 0));
    {
        let _held = hold(root).unwrap();
        set_key(root, Some("grn_test_personal_key")).unwrap();
    }
    assert_eq!(asked(root, vec![(200, page(NEXT))]), (Ok(()), 0));
    // A late file beside the marker doesn't bring it back.
    fs::write(&place, "{}").unwrap();
    assert_eq!(asked(root, vec![(200, page(NEXT))]), (Ok(()), 0));
    fs::remove_file(&place).unwrap();
    // The same without its marker, and then without its folder.
    fs::remove_file(folder.join("tombstone.json")).unwrap();
    assert_eq!(asked(root, vec![(200, page(NEXT))]), (Ok(()), 0));
    fs::remove_dir_all(folder).unwrap();
    assert_eq!(asked(root, vec![(200, page(NEXT))]), (Ok(()), 0));
    assert!(!folder.exists());
    assert!(marked(root));
}

#[test]
fn a_recovered_meeting_waits_for_an_answer_without_holding_back_the_listing() {
    let (root, item) = edited_in_the_trash();
    let root = root.path();
    recover(root, &item);
    let mut no_transcript = note(MISSED);
    no_transcript["transcript"] = Value::Null;
    // Granola also answers 404 for a note it is still processing.
    for unusable in [(404, Value::Null), (200, no_transcript)] {
        assert_eq!(asked(root, vec![nothing_new(), unusable]), (Ok(()), 1));
        assert!(marked(root));
        assert!(words(root).contains("First words."));
    }
    let listing =
        json!({"notes":[{"id":OTHER,"updated_at":NEXT,"deleted_at":NEXT}],"hasMore":false});
    assert_eq!(
        asked(root, vec![(200, listing), (503, Value::Null)]),
        (Err(Error::Unavailable), 1)
    );
    assert_eq!(
        state(root).unwrap().watermark.as_deref(),
        Some("2026-11-02T09:28:00.000Z")
    );
    let missed = (200, edited(MISSED, "Missed words."));
    assert_eq!(asked(root, vec![nothing_new(), missed]), (Ok(()), 1));
    assert!(words(root).contains("Missed words."));
}

#[test]
fn a_removed_meeting_whose_folder_cannot_be_read_does_not_stop_the_sync() {
    let (root, _) = edited_in_the_trash();
    let root = root.path();
    let mut damaged = state(root).unwrap();
    damaged.notes.get_mut(ID).unwrap().segment = "../elsewhere".into();
    save(root, &damaged).unwrap();
    assert_eq!(asked(root, vec![nothing_new()]), (Ok(()), 0));
    assert!(marked(root));
}

#[test]
fn a_recovered_meeting_with_nothing_to_catch_up_on_stays_as_it_came_back() {
    let mut deleted = edited(MISSED, "Missed words.");
    deleted["deleted_at"] = json!(MISSED);
    for answer in [note(REV), deleted] {
        let (root, item) = edited_in_the_trash();
        let root = root.path();
        recover(root, &item);
        let before = words(root);
        assert_eq!(asked(root, vec![nothing_new(), (200, answer)]), (Ok(()), 1));
        assert_eq!(words(root), before);
        assert!(!marked(root));
        assert_eq!(asked(root, vec![nothing_new()]), (Ok(()), 0));
    }
}

#[test]
fn a_meeting_trashed_again_while_it_is_asked_for_is_not_written() {
    struct TrashedDuring<'a>(Fake, &'a Path);
    impl Api for TrashedDuring<'_> {
        fn get(&mut self, path: &str, query: &[(&str, String)]) -> Result<(u16, Value), Error> {
            if path != "/v1/notes" {
                trash(self.1);
            }
            self.0.get(path, query)
        }
    }
    let (root, item) = edited_in_the_trash();
    let root = root.path();
    recover(root, &item);
    let replies = vec![nothing_new(), (200, edited(MISSED, "Missed words."))];
    let mut api = TrashedDuring(Fake::new(replies), root);
    sync_with(root, &mut api, &mut publish).unwrap();
    assert_eq!(by_id(&api.0), 1);
    assert!(!output(root).exists());
    assert!(marked(root));
}

#[test]
fn sync_with_operations_coalesces_run_and_catch_up_recovered_and_handles_partial_and_empty() {
    use crate::publish::{
        CreatedSegment, NativePublicationOperations, PublicationOperations, QueueFileOutcome,
    };
    use solstone_core_segment::{StreamAdvance, UnboundStreamAdvanceError};
    use std::sync::Mutex;

    struct RecordingOps {
        drains: Mutex<Vec<String>>,
    }
    impl PublicationOperations for RecordingOps {
        fn advance_stream(
            &self,
            journal: &Path,
            segment: &CreatedSegment,
        ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
            NativePublicationOperations.advance_stream(journal, segment)
        }
        fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<QueueFileOutcome, String> {
            NativePublicationOperations.enqueue_path(journal, path)
        }
        fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
            NativePublicationOperations.touch_stream_health_marker(journal, day)
        }
        fn touch_body_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
            NativePublicationOperations.touch_body_marker(journal, day)
        }
        fn emit_observed(&self, _: &Path, _: Option<&str>, _: &str, _: &str, _: &str) {}
        fn emit_enrichment_ready(
            &self,
            _: &Path,
            _: Option<&str>,
            _: &str,
            _: &str,
            _: &[String],
            _: u64,
        ) {
        }
        fn emit_drain(&self, _: &Path, _: Option<&str>, day: &str) {
            self.drains.lock().unwrap().push(day.to_owned());
        }
    }

    // 1. Seed a trashed-and-recovered meeting, then sync with 2 new meetings in `run`
    // plus the recovered meeting in `catch_up_recovered`: must emit exactly 1 drain total.
    let (root_dir, item) = edited_in_the_trash();
    let root = root_dir.path();
    recover(root, &item);

    let id2 = "not_8d3tmYTlCICgjy";
    let id3 = "not_9d3tmYTlCICgjy";
    let mut note2 = note("2026-11-04T09:10:00Z");
    note2["id"] = json!(id2);
    note2["web_url"] = json!("https://notes.granola.ai/d/8d3tm-coalesce-2");
    note2["created_at"] = json!("2026-11-04T15:00:00Z");
    note2["transcript"][0]["start_time"] = json!("2026-11-04T15:00:00Z");
    note2["transcript"][0]["end_time"] = json!("2026-11-04T15:01:00Z");
    note2["transcript"][1]["start_time"] = json!("2026-11-04T15:02:00Z");
    note2["transcript"][1]["end_time"] = json!("2026-11-04T15:03:00Z");

    let mut note3 = note("2026-11-03T09:10:00Z");
    note3["id"] = json!(id3);
    note3["web_url"] = json!("https://notes.granola.ai/d/9d3tm-coalesce-3");
    note3["created_at"] = json!("2026-11-03T15:00:00Z");
    note3["transcript"][0]["start_time"] = json!("2026-11-03T15:00:00Z");
    note3["transcript"][0]["end_time"] = json!("2026-11-03T15:01:00Z");
    note3["transcript"][1]["start_time"] = json!("2026-11-03T15:02:00Z");
    note3["transcript"][1]["end_time"] = json!("2026-11-03T15:03:00Z");

    let listing = json!({
        "notes": [
            {"id": id2, "updated_at": "2026-11-04T09:10:00Z", "deleted_at": null},
            {"id": id3, "updated_at": "2026-11-03T09:10:00Z", "deleted_at": null}
        ],
        "hasMore": false,
        "cursor": null
    });
    let ops = RecordingOps {
        drains: Mutex::new(Vec::new()),
    };
    let mut api = Fake::new(vec![
        (200, listing),
        (200, note2),
        (200, note3),
        (200, edited(MISSED, "Recovered words.")),
    ]);
    sync_with_operations(root, &mut api, &ops).unwrap();
    assert_eq!(*ops.drains.lock().unwrap(), ["20261104"]);
    assert!(!marked(root));
    assert!(words(root).contains("Recovered words."));
    let saved = state(root).unwrap();
    assert_eq!(saved.notes[id2].day, "20261104");
    assert_eq!(saved.notes[id3].day, "20261103");

    // 2. Empty sync emits 0 drains.
    let noop_ops = RecordingOps {
        drains: Mutex::new(Vec::new()),
    };
    let mut empty_api = Fake::new(vec![nothing_new()]);
    sync_with_operations(root, &mut empty_api, &noop_ops).unwrap();
    assert!(noop_ops.drains.lock().unwrap().is_empty());

    // 3. Partial error after 1 note publishes still emits 1 drain via Drop.
    let id4 = "not_4d3tmYTlCICgjy";
    let id5 = "not_5d3tmYTlCICgjy";
    let mut note4 = note("2026-11-05T09:10:00Z");
    note4["id"] = json!(id4);
    note4["web_url"] = json!("https://notes.granola.ai/d/4d3tm-coalesce-4");
    note4["created_at"] = json!("2026-11-05T15:00:00Z");
    note4["transcript"][0]["start_time"] = json!("2026-11-05T15:00:00Z");
    note4["transcript"][0]["end_time"] = json!("2026-11-05T15:01:00Z");
    note4["transcript"][1]["start_time"] = json!("2026-11-05T15:02:00Z");
    note4["transcript"][1]["end_time"] = json!("2026-11-05T15:03:00Z");
    let partial_listing = json!({
        "notes": [
            {"id": id4, "updated_at": "2026-11-05T09:10:00Z", "deleted_at": null},
            {"id": id5, "updated_at": "2026-11-06T09:10:00Z", "deleted_at": null}
        ],
        "hasMore": false,
        "cursor": null
    });
    let partial_ops = RecordingOps {
        drains: Mutex::new(Vec::new()),
    };
    let mut partial_api = Fake::new(vec![
        (200, partial_listing),
        (200, note4),
        (503, json!({"error": "down"})),
    ]);
    assert_eq!(
        sync_with_operations(root, &mut partial_api, &partial_ops),
        Err(Error::Unavailable)
    );
    assert_eq!(*partial_ops.drains.lock().unwrap(), ["20261105"]);
}
