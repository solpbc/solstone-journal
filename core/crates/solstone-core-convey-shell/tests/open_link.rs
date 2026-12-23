// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `GET /app/open/<t>`: what a journal link opens, and what it says when it
//! can't.

use std::fs;
use std::path::Path;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use solstone_core_convey_shell::open_link::open_link_router;
use solstone_core_convey_shell::router;
use solstone_core_journal_link::{Place, seal};
use tempfile::{TempDir, tempdir};
use tower::ServiceExt;

const DAY: &str = "20260901";
const WORK: &str = "a0000000-0000-4000-8000-000000000001";
const HOME: &str = "a0000000-0000-4000-8000-000000000002";
const NOT_OPENED: &str = "this link can't be opened here.";
const ABSENT: &str = "it isn't in your journal.";

fn write_file(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().expect("parent exists")).expect("parent created");
    fs::write(path, content).expect("file written");
}

fn write_json(path: &Path, value: &Value) {
    write_file(path, &format!("{value}\n"));
}

fn write_root_key(journal: &Path, hex_byte: &str) {
    write_file(
        &journal.join("link/root.key"),
        &format!("{}\n", hex_byte.repeat(32)),
    );
}

fn segment(journal: &Path, day: &str, stream: Option<&str>, key: &str) {
    let mut dir = journal.join("chronicle").join(day);
    if let Some(stream) = stream {
        dir = dir.join(stream);
    }
    write_file(&dir.join(key).join("audio.jsonl"), "{\"start\":0.0}\n");
}

fn person(journal: &Path, id: &str, extra: Value) {
    let mut identity = json!({"id": id, "name": id, "type": "Person"});
    identity
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().cloned().unwrap_or_default());
    write_json(
        &journal.join("entities").join(id).join("entity.json"),
        &identity,
    );
}

/// A journal with one of each kind of place, and its own key.
fn journal() -> TempDir {
    let temp = tempdir().unwrap();
    let root = temp.path();
    write_root_key(root, "0f");
    segment(root, DAY, Some("desk"), "100000_300");
    segment(root, DAY, Some("phone"), "100000_300");
    segment(root, DAY, None, "110000_300");
    write_json(&root.join("facets/work/facet.json"), &json!({"id": WORK}));
    write_json(&root.join("facets/home/facet.json"), &json!({"id": HOME}));
    write_file(
        &root.join(format!("facets/work/activities/{DAY}.jsonl")),
        &[
            json!({"id": "meeting_100000_300", "segments": ["100000_300"]}),
            json!({"id": "walk_1", "hidden": true}),
            json!({"id": "plan_1", "source": "anticipated"}),
            json!({"id": "owner_made_1", "source": "user"}),
        ]
        .iter()
        .map(|row| format!("{row}\n"))
        .collect::<String>(),
    );
    person(root, "benvolio_montague", json!({}));
    person(root, "tybalt_capulet", json!({"blocked": true}));
    temp
}

fn day(day: &str) -> Place {
    Place::Day {
        day: day.to_owned(),
    }
}

fn recording(stream: &str, segment: &str) -> Place {
    Place::Recording {
        day: DAY.to_owned(),
        stream: stream.to_owned(),
        segment: segment.to_owned(),
    }
}

fn activity(facet: &str, id: &str) -> Place {
    Place::Activity {
        facet: facet.to_owned(),
        day: DAY.to_owned(),
        id: id.to_owned(),
    }
}

fn person_place(id: &str) -> Place {
    Place::Person { id: id.to_owned() }
}

async fn get(app: axum::Router, path: &str) -> (StatusCode, String, Option<String>) {
    let request = Request::builder().uri(path).body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let location = response
        .headers()
        .get(header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (
        status,
        String::from_utf8_lossy(&bytes).into_owned(),
        location,
    )
}

async fn open(journal: &Path, link: &str) -> (StatusCode, String, Option<String>) {
    get(
        open_link_router(journal.to_path_buf()),
        &format!("/app/open/{link}"),
    )
    .await
}

async fn opens_to(journal: &Path, place: &Place, moment: &str) -> String {
    let link = format!("{}{moment}", seal(journal, place).unwrap());
    let (status, body, location) = open(journal, &link).await;
    assert_eq!(status, StatusCode::FOUND, "{place:?}{moment}: {body}");
    location.expect("a redirect names its place")
}

/// The whole page, so two refusals can be compared for sameness.
async fn refuses(journal: &Path, place: &Place) -> (StatusCode, String) {
    let (status, body, location) = open(journal, &seal(journal, place).unwrap()).await;
    assert_eq!(location, None, "{place:?}");
    (status, body)
}

async fn is_absent(journal: &Path, place: &Place) {
    let (status, body) = refuses(journal, place).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{place:?}");
    assert!(body.contains(ABSENT), "{place:?}: {body}");
}

#[tokio::test]
async fn each_kind_of_place_opens_its_own_page() {
    let journal = journal();
    let root = journal.path();
    assert_eq!(
        opens_to(root, &recording("desk", "100000_300"), "").await,
        format!("/app/transcripts/{DAY}?stream=desk#100000_300")
    );
    // A segment key is unique only within a stream: the link names which.
    assert_eq!(
        opens_to(root, &recording("phone", "100000_300"), "").await,
        format!("/app/transcripts/{DAY}?stream=phone#100000_300")
    );
    assert_eq!(
        opens_to(root, &recording("_default", "110000_300"), "").await,
        format!("/app/transcripts/{DAY}?stream=_default#110000_300")
    );
    assert_eq!(
        opens_to(root, &activity("work", "meeting_100000_300"), "").await,
        format!("/app/activities/{DAY}?facet=work#work/meeting_100000_300")
    );
    // One the owner made has no recording, and still opens.
    assert_eq!(
        opens_to(root, &activity("work", "owner_made_1"), "").await,
        format!("/app/activities/{DAY}?facet=work#work/owner_made_1")
    );
    assert_eq!(
        opens_to(root, &person_place("benvolio_montague"), "").await,
        "/app/entities/#benvolio_montague"
    );
}

#[tokio::test]
async fn a_day_opens_on_its_activities_or_else_its_recordings() {
    let journal = journal();
    let root = journal.path();
    assert_eq!(
        opens_to(root, &day(DAY), "").await,
        format!("/app/activities/{DAY}")
    );
    segment(root, "20260902", Some("desk"), "090000_300");
    assert_eq!(
        opens_to(root, &day("20260902"), "").await,
        "/app/transcripts/20260902"
    );
    is_absent(root, &day("20260903")).await;
    is_absent(root, &day("20260931")).await;
    // A day whose only activity is hidden is no more there than an empty one.
    write_file(
        &root.join("facets/work/activities/20260904.jsonl"),
        &format!("{}\n", json!({"id": "nap_1", "hidden": true})),
    );
    assert_eq!(
        refuses(root, &day("20260904")).await,
        refuses(root, &day("20260903")).await
    );
}

#[tokio::test]
async fn a_moment_inside_the_recording_cues_it_and_any_other_is_dropped() {
    let journal = journal();
    let root = journal.path();
    let place = recording("desk", "100000_300");
    let plain = format!("/app/transcripts/{DAY}?stream=desk#100000_300");
    for (moment, cue) in [
        ("~100000", Some("100000")),
        ("~100212", Some("100212")),
        ("~100500", Some("100500")),
    ] {
        assert_eq!(
            opens_to(root, &place, moment).await,
            format!("{plain}/transcript/{}", cue.unwrap()),
            "{moment}"
        );
    }
    // Outside the recording, not a time, not six digits: the recording
    // still opens, without a cue.
    for moment in [
        "~095959",
        "~100501",
        "~250000",
        "~1002",
        "~10021299",
        "~abcdef",
        "~",
    ] {
        assert_eq!(opens_to(root, &place, moment).await, plain, "{moment}");
    }
    // A moment means nothing on any other kind of place.
    assert_eq!(
        opens_to(root, &person_place("benvolio_montague"), "~100212").await,
        "/app/entities/#benvolio_montague"
    );
}

#[tokio::test]
async fn hidden_deleted_and_absent_places_give_one_page() {
    let journal = journal();
    let root = journal.path();
    let absent = refuses(root, &activity("work", "never_was")).await;
    assert_eq!(absent.0, StatusCode::NOT_FOUND);
    assert!(absent.1.contains(ABSENT));
    assert!(
        absent
            .1
            .contains(r#"<a href="/" id="link-action">open your journal</a>"#)
    );

    // An activity the owner hid, a retired plan, a facet that isn't there.
    assert_eq!(refuses(root, &activity("work", "walk_1")).await, absent);
    assert_eq!(refuses(root, &activity("work", "plan_1")).await, absent);
    assert_eq!(
        refuses(root, &activity("nowhere", "meeting_100000_300")).await,
        absent
    );
    // A person the owner hid, and one who was never there.
    assert_eq!(refuses(root, &person_place("tybalt_capulet")).await, absent);
    assert_eq!(refuses(root, &person_place("nobody")).await, absent);
    // A recording under another stream, on another day, or never made.
    assert_eq!(
        refuses(root, &recording("laptop", "100000_300")).await,
        absent
    );
    assert_eq!(
        refuses(root, &recording("desk", "120000_300")).await,
        absent
    );
    // A recording the owner deleted, whatever is still on disk.
    write_file(
        &root.join(format!("chronicle/{DAY}/desk/100000_300/tombstone.json")),
        "{}\n",
    );
    assert_eq!(
        refuses(root, &recording("desk", "100000_300")).await,
        absent
    );
    // The page names nothing about the place.
    for word in ["walk_1", "tybalt", "desk", "work", DAY] {
        assert!(!absent.1.contains(word), "{word}");
    }
}

#[tokio::test]
async fn a_renamed_or_merged_facet_is_followed_to_where_its_activities_are() {
    let journal = journal();
    let root = journal.path();
    const GONE: &str = "a0000000-0000-4000-8000-000000000009";
    const STALE: &str = "a0000000-0000-4000-8000-000000000007";
    write_json(
        &root.join("facets/retired.json"),
        &json!({"names": {
            // `job` was renamed to `work`.
            "job": {"state": "renamed", "successor": WORK},
            // `errands` was merged into a facet that was later merged into `work`.
            "errands": {"state": "merged", "successor": GONE},
            "chores": {"state": "merged", "id": GONE, "successor": WORK},
            "trashed": {"state": "deleted"},
            // A stale record of the same id that names itself sorts first and
            // is passed over for the one that leads on.
            "aardvark": {"state": "renamed", "id": STALE, "successor": STALE},
            "started": {"state": "merged", "successor": STALE},
            "zebra": {"state": "merged", "id": STALE, "successor": WORK},
            // A record that leads only to itself opens nothing, and ends.
            "loop": {"state": "merged", "id": "a0000000-0000-4000-8000-000000000008",
                     "successor": "a0000000-0000-4000-8000-000000000008"},
        }}),
    );
    let landed = format!("/app/activities/{DAY}?facet=work#work/meeting_100000_300");
    for facet in ["job", "errands", "chores", "started"] {
        assert_eq!(
            opens_to(root, &activity(facet, "meeting_100000_300"), "").await,
            landed,
            "{facet}"
        );
        // Following a facet shows no more than the facet itself would.
        is_absent(root, &activity(facet, "walk_1")).await;
    }
    is_absent(root, &activity("trashed", "meeting_100000_300")).await;
    is_absent(root, &activity("loop", "meeting_100000_300")).await;
}

#[tokio::test]
async fn a_merged_person_is_followed_to_who_they_became() {
    let journal = journal();
    let root = journal.path();
    write_json(
        &root.join("entities/retired.json"),
        &json!({"ids": {
            "ben": {"state": "merged", "dir": "ben", "successor": "benvolio"},
            "benvolio": {"state": "merged", "dir": "benvolio", "successor": "benvolio_montague"},
            "ty": {"state": "merged", "dir": "ty", "successor": "tybalt_capulet"},
            "erased": {"state": "deleted", "dir": "erased"},
        }}),
    );
    for id in ["ben", "benvolio"] {
        assert_eq!(
            opens_to(root, &person_place(id), "").await,
            "/app/entities/#benvolio_montague",
            "{id}"
        );
    }
    // Merged into someone the owner hid, or erased outright.
    is_absent(root, &person_place("ty")).await;
    is_absent(root, &person_place("erased")).await;
}

#[tokio::test]
async fn text_this_journal_did_not_seal_gets_one_page_and_changes_nothing() {
    let journal = journal();
    let root = journal.path();
    let other = tempdir().unwrap();
    write_root_key(other.path(), "1e");
    let foreign = seal(other.path(), &day(DAY)).unwrap();
    let own = seal(root, &day(DAY)).unwrap();
    let mut altered = own.clone().into_bytes();
    altered[10] = if altered[10] == b'A' { b'B' } else { b'A' };
    let altered = String::from_utf8(altered).unwrap();

    let (status, expected, location) = open(root, &foreign).await;
    assert_eq!((status, location), (StatusCode::NOT_FOUND, None));
    assert!(expected.contains(NOT_OPENED));
    assert!(expected.contains("it may be for another journal, or the link may have changed."));
    assert!(expected.contains(r#"<a href="/" id="link-action">open your journal</a>"#));
    // It never says whose link it is.
    assert!(!expected.contains(ABSENT));

    let long = "A".repeat(513);
    for link in [
        altered.as_str(),
        "AQ",
        "not-a-link",
        long.as_str(),
        &format!("{foreign}~100212"),
        &format!("{own}.{own}"),
        // The moment is what follows the last `~`: the rest is not base64url.
        &format!("{own}~x~100212"),
        &format!("~{own}"),
        "~100212",
        "%3Cscript%3E",
        "%22%3E%3Cscript%3E",
    ] {
        let (status, body, location) = open(root, link).await;
        assert_eq!((status, location), (StatusCode::NOT_FOUND, None), "{link}");
        assert_eq!(body, expected, "{link}");
    }

    // A journal that never sealed anything opens nothing, and opening made
    // it no key.
    let fresh = tempdir().unwrap();
    let (status, body, _) = open(fresh.path(), &own).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, expected);
    assert_eq!(fs::read_dir(fresh.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn a_key_that_cant_be_read_says_so_and_offers_the_same_link_again() {
    let journal = journal();
    let root = journal.path();
    let link = seal(root, &recording("desk", "100000_300")).unwrap();
    let other = tempdir().unwrap();
    fs::create_dir_all(other.path().join("link")).unwrap();
    fs::write(other.path().join("link/root.key"), "damaged").unwrap();

    let (status, body, location) = open(other.path(), &format!("{link}~100212")).await;
    assert_eq!(
        (status, location),
        (StatusCode::INTERNAL_SERVER_ERROR, None)
    );
    assert!(body.contains("your journal couldn't check this source."));
    assert!(body.contains(&format!(
        r#"<a href="/app/open/{link}~100212" id="link-action">try again</a>"#
    )));
    // Text that could never be a link is refused before the key is read,
    // so nothing from the request reaches the page.
    let (status, body, _) = open(other.path(), "%22%3E%3Cscript%3Ealert(1)%3C%2Fscript%3E").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains(NOT_OPENED));
    assert!(!body.contains("script"), "{body}");
    // A moment that wasn't one is not carried into the page.
    let (_, body, _) = open(other.path(), &format!("{link}~nope")).await;
    assert!(body.contains(&format!(r#"<a href="/app/open/{link}" id="link-action">"#)));
    assert_eq!(
        fs::read_to_string(other.path().join("link/root.key")).unwrap(),
        "damaged"
    );
}

#[tokio::test]
async fn opening_a_link_writes_nothing() {
    fn listing(dir: &Path, out: &mut Vec<(String, u64)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let meta = entry.metadata().unwrap();
            if meta.is_dir() {
                listing(&entry.path(), out);
            } else {
                out.push((entry.path().display().to_string(), meta.len()));
            }
        }
    }
    let journal = journal();
    let root = journal.path();
    let links: Vec<String> = [
        day(DAY),
        recording("desk", "100000_300"),
        activity("work", "meeting_100000_300"),
        activity("work", "walk_1"),
        person_place("benvolio_montague"),
        person_place("nobody"),
    ]
    .iter()
    .map(|place| seal(root, place).unwrap())
    .collect();
    let mut before = Vec::new();
    listing(root, &mut before);
    before.sort();
    for link in &links {
        open(root, link).await;
        open(root, &format!("{link}~100212")).await;
    }
    open(root, "not-a-link").await;
    let mut after = Vec::new();
    listing(root, &mut after);
    after.sort();
    assert_eq!(before, after);
}

/// The route is one of the dashboard's own: it answers through the whole
/// shell router, with a redirect that stays on this journal.
#[tokio::test]
async fn the_shell_router_serves_it_with_a_relative_redirect() {
    let journal = journal();
    let root = journal.path();
    write_json(
        &root.join("config/journal.json"),
        &json!({
            "setup": {"completed_at": 1_700_000_000_000i64},
            "identity": {"name": "Test Owner", "timezone": "UTC"}
        }),
    );
    let link = seal(root, &recording("desk", "100000_300")).unwrap();
    let (status, _, location) = get(
        router(root.to_path_buf()),
        &format!("/app/open/{link}~100212"),
    )
    .await;
    assert_eq!(status, StatusCode::FOUND);
    assert_eq!(
        location.as_deref(),
        Some(format!("/app/transcripts/{DAY}?stream=desk#100000_300/transcript/100212").as_str())
    );
    let (status, body, _) = get(router(root.to_path_buf()), "/app/open/not-a-link").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains(NOT_OPENED));
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The published vector, `tests/fixtures/journal-link-vector.json`, is what
/// the app builders test against. Every link in it does what it says on a
/// copy of the fixture journal, which holds the key that sealed them.
#[tokio::test]
async fn the_fixture_journal_opens_the_published_vector() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures");
    let vector: Value = serde_json::from_str(
        &fs::read_to_string(fixtures.join("journal-link-vector.json")).unwrap(),
    )
    .unwrap();
    let journal = tempdir().unwrap();
    copy_tree(&fixtures.join("journal"), journal.path());
    assert_eq!(
        fs::read_to_string(journal.path().join("link/root.key"))
            .unwrap()
            .trim(),
        vector["sealed_by"]["root_key_hex"].as_str().unwrap()
    );

    let links = vector["links"].as_array().unwrap();
    assert!(links.len() >= 13);
    for row in links {
        let id = row["id"].as_str().unwrap();
        let link = row["t"].as_str().unwrap();
        let (status, body, location) = open(journal.path(), link).await;
        assert_eq!(
            u64::from(status.as_u16()),
            row["status"].as_u64().unwrap(),
            "{id}"
        );
        assert_eq!(location.as_deref(), row["location"].as_str(), "{id}");
        if let Some(reason) = row["reason"].as_str() {
            assert!(body.contains(reason), "{id}: {body}");
        }
        // What an app checks before it asks the journal: `<sealed>` or
        // `<sealed>~HHMMSS`, base64url, at most 512 characters.
        let (sealed, moment) = link
            .split_once('~')
            .map_or((link, None), |(s, m)| (s, Some(m)));
        let in_grammar = !sealed.is_empty()
            && sealed.len() <= 512
            && sealed
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
            && moment.is_none_or(|m| m.len() == 6 && m.bytes().all(|b| b.is_ascii_digit()));
        assert_eq!(in_grammar, row["app_grammar"].as_bool().unwrap(), "{id}");
    }
    // The good links were sealed by another implementation of the same
    // construction; this journal seals the same text.
    assert_eq!(
        seal(journal.path(), &day("20260305")).as_deref(),
        links[0]["t"].as_str()
    );
}

/// The key has leaked: someone can seal any text a link's grammar allows.
/// It still opens only what the journal itself lists.
#[tokio::test]
async fn a_forged_place_reaches_nothing_the_journal_doesnt_list() {
    let journal = journal();
    let root = journal.path();
    // A scratch folder that looks like a facet, as a facet merge leaves.
    write_json(
        &root.join("facets/.scratch/facet.json"),
        &json!({"id": HOME}),
    );
    write_file(
        &root.join(format!("facets/.scratch/activities/{DAY}.jsonl")),
        &format!("{}\n", json!({"id": "meeting_100000_300"})),
    );
    for place in [
        activity(".scratch", "meeting_100000_300"),
        activity("work.", "meeting_100000_300"),
        recording("desk", "100000_300.bak"),
        person_place("retired.json"),
        person_place(".trash"),
        day("chronicle"),
    ] {
        is_absent(root, &place).await;
    }
}

/// A stream that can't be read is said of its own recordings, never that they
/// aren't there, and leaves another stream's opening as they did.
#[cfg(unix)]
#[tokio::test]
async fn a_stream_that_cant_be_read_stops_only_its_own_links() {
    use std::os::unix::fs::PermissionsExt;
    let journal = journal();
    let root = journal.path();
    let (desk, phone) = (
        recording("desk", "100000_300"),
        recording("phone", "100000_300"),
    );
    let whole = opens_to(root, &desk, "").await;
    let shut = root.join(format!("chronicle/{DAY}/phone"));
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(fs::read_dir(&shut).is_err(), "run without root");
    let (kept, said) = (opens_to(root, &desk, "").await, refuses(root, &phone).await);
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(kept, whole);
    assert_eq!(said.0, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!said.1.contains(ABSENT), "{}", said.1);
    opens_to(root, &phone, "").await;
    let shut = root.join("chronicle");
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
    let said = refuses(root, &desk).await;
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(said.0, StatusCode::INTERNAL_SERVER_ERROR, "{}", said.1);
}

/// A link opens nothing before the journal is set up: the route is behind
/// the dashboard's session gate like every page it leads to.
#[tokio::test]
async fn a_journal_that_isnt_set_up_sends_a_link_to_setup() {
    let journal = journal();
    let root = journal.path();
    let link = seal(root, &recording("desk", "100000_300")).unwrap();
    let (status, _, location) = get(router(root.to_path_buf()), &format!("/app/open/{link}")).await;
    assert!(status.is_redirection(), "{status}");
    assert!(
        location
            .as_deref()
            .is_some_and(|to| to.starts_with("/init")),
        "{location:?}"
    );
}

#[tokio::test]
async fn journal_links_body_members_open_the_current_dashboard_anchor_and_hidden_groups_refuse() {
    use solstone_core_format::content::body_records::{BodyRow, RowKind, encode_rows, recorder_id};
    let journal = journal();
    let root = journal.path();
    write_json(
        &root.join("imports/.apple_health-zone.json"),
        &json!({"zone":"UTC"}),
    );
    let mut records = String::new();
    for (id, stream, key, by) in [
        ("body_a", "import.apple_health", "a", "Synthetic Watch"),
        ("body_b", "import.oura", "b", "Synthetic Ring"),
    ] {
        let mut row = BodyRow::new(
            RowKind::Experience,
            key.into(),
            stream.strip_prefix("import.").unwrap(),
            "running",
            "Running".into(),
        );
        row.experience = Some("workout".into());
        row.start = Some("2026-09-01 07:00:00 +0000".into());
        row.end = Some("2026-09-01 07:40:00 +0000".into());
        row.by = Some(by.into());
        write_file(
            &root.join(format!("chronicle/{DAY}/{stream}/070000_3600/body.jsonl")),
            &encode_rows(std::slice::from_ref(&row)),
        );
        records.push_str(&format!(
            "{}\n",
            json!({
                "id":id, "source":"body", "activity":"workout",
                "account":{"key":format!("{stream}\u{1f}{key}"), "start":row.start, "end":row.end,
                    "type":"running", "recorder":recorder_id(stream, Some(by))},
            })
        ));
    }
    write_file(
        &root.join(format!("facets/work/activities/{DAY}.jsonl")),
        &records,
    );
    let dashboard = || {
        solstone_core_facets_web::routes(
            root.to_path_buf(),
            solstone_core_facets_web::Clock::owner(root),
        )
    };
    let (status, body, _) = get(
        dashboard(),
        &format!("/app/activities/api/day/{DAY}/view?facet=work"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let view: Value = serde_json::from_str(&body).unwrap();
    let shown = view["items"].as_array().unwrap();
    assert_eq!(shown.len(), 1, "{view}");
    assert_eq!(shown[0]["id"], "body_a");
    for id in ["body_a", "body_b"] {
        assert_eq!(
            opens_to(root, &activity("work", id), "").await,
            format!("/app/activities/{DAY}?facet=work#work/body_a")
        );
    }
    // An owner edit can move the group's anchor without invalidating a link
    // printed for either member.
    let mut rows: Vec<Value> = records
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    rows[1]["title"] = json!("My run");
    rows[1]["edits"] = json!([{"actor":"owner:test", "fields":["title"]}]);
    write_file(
        &root.join(format!("facets/work/activities/{DAY}.jsonl")),
        &rows
            .iter()
            .map(|row| format!("{row}\n"))
            .collect::<String>(),
    );
    assert_eq!(
        opens_to(root, &activity("work", "body_a"), "").await,
        format!("/app/activities/{DAY}?facet=work#work/body_b")
    );
    rows[0]["hidden"] = json!(true);
    write_file(
        &root.join(format!("facets/work/activities/{DAY}.jsonl")),
        &rows
            .iter()
            .map(|row| format!("{row}\n"))
            .collect::<String>(),
    );
    for id in ["body_a", "body_b"] {
        let sealed = seal(root, &activity("work", id)).unwrap();
        let (status, body, location) = open(root, &sealed).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert!(location.is_none());
        assert!(body.contains(ABSENT));
    }
}

/// Exercise the complete tool-to-dashboard boundary on the published fixture,
/// rather than accepting a seal that merely decrypts into a plausible place.
#[cfg(unix)]
#[tokio::test]
async fn journal_links_from_fixture_tools_open_their_places() {
    use solstone_core_mcp_endpoint::run_mcp_probe;
    use solstone_core_mcp_endpoint::{PermissionStore, ReadPermission};
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures");
    let journal = tempdir().unwrap();
    let root = journal.path();
    copy_tree(&fixtures.join("journal"), root);
    // The dashboard fixture predates facet UUIDs. Give this test copy
    // registered identities so the agent boundary can discover its facets.
    let mut declarations = fs::read_dir(root.join("facets"))
        .unwrap()
        .map(|entry| entry.unwrap().path().join("facet.json"))
        .filter(|path| path.is_file())
        .collect::<Vec<_>>();
    declarations.sort();
    for (index, path) in declarations.iter().enumerate() {
        let mut declaration: Value =
            serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        declaration["id"] = json!(format!("a0000000-0000-4000-8000-{:012}", index + 1));
        write_json(path, &declaration);
    }
    // The saved quote points to the first spoken line of the activity.
    let quote =
        "Okay Juliet, I have got the repo set up. Private GitHub, encrypted with our shared key.";
    write_json(
        &root.join("reflections/weekly/20260301.json"),
        &json!({
            "version":1, "week":{"start":"20260301", "end":"20260307"},
            "days": (1..=7).map(|day| json!({"day":format!("202603{day:02}"), "state":"nothing_shared"})).collect::<Vec<_>>(),
            "memories":[], "said":[{"id":"s1", "key":"s1", "day":"20260305", "quote":quote,
                "source":{"kind":"activity", "uri":"sol://facets/verona/activities/20260305#engineering_220000_300",
                    "speech_file":"20260305/default/220000_300/audio.jsonl","sentence_id":1}}],
        }),
    );
    PermissionStore::open(root)
        .set_permission(
            "bearer:link-fixture",
            ReadPermission::default_whole_journal(),
        )
        .unwrap();
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    let probe = |tool, args: Value| {
        run_mcp_probe(root, "bearer:link-fixture", tool, &args)
            .unwrap_or_else(|error| panic!("{tool} {args}: {error:?}"))
    };
    let week_args = json!({"week":"20260301"});
    assert!(
        probe("get_week", week_args.clone())["said"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    write_json(
        &root.join("chronicle/20260305/default/220000_300/talents/speaker_labels.json"),
        &json!({"labels":[{"sentence_id":1,"speaker":"romeo_montague","method":"user_confirmed"}]}),
    );
    let activities = probe("list_activities", json!({"day":"20260305", "limit":100}));
    let transcripts = probe("list_transcripts", json!({"day":"20260304"}));
    let first = &transcripts["transcripts"][0];
    let mut calls = vec![
        ("list_activities", activities.clone()),
        (
            "list_entities",
            probe("list_entities", json!({"limit":100})),
        ),
        ("list_transcripts", transcripts.clone()),
        (
            "get_transcript",
            probe("get_transcript", json!({"reference":first["reference"]})),
        ),
        (
            "get_transcript_span",
            probe(
                "get_transcript",
                json!({"reference":transcripts["span_reference"]}),
            ),
        ),
        (
            "search",
            probe(
                "search",
                json!({"query":"prototype", "day":"20260305", "limit":100}),
            ),
        ),
        ("get_week", probe("get_week", week_args)),
    ];
    let week = &calls
        .iter()
        .find(|(name, _)| *name == "get_week")
        .unwrap()
        .1;
    assert!(!week["activities"].as_array().unwrap().is_empty(), "{week}");
    assert_eq!(week["said"].as_array().unwrap().len(), 1, "{week}");
    assert_eq!(week["days"].as_array().unwrap().len(), 7, "{week}");
    calls.push((
        "get_activity_sources",
        probe(
            "get_activity_sources",
            json!({"reference":activities["activities"][0]["reference"]}),
        ),
    ));
    let searched = &calls.iter().find(|(name, _)| *name == "search").unwrap().1;
    calls.push((
        "fetch",
        probe(
            "fetch",
            json!({"reference":searched["results"].as_array().unwrap().iter()
                .find(|hit| hit["segments"].as_array().is_some_and(|items| !items.is_empty()))
                .expect("fixture search has a recording source")["reference"]}),
        ),
    ));
    fn links(value: &Value, out: &mut Vec<String>) {
        match value {
            Value::Object(fields) => {
                if let Some(link) = fields.get("link").and_then(Value::as_str) {
                    out.push(link.to_owned());
                }
                for child in fields.values() {
                    links(child, out);
                }
            }
            Value::Array(items) => {
                for item in items {
                    links(item, out);
                }
            }
            _ => {}
        }
    }
    for (tool, value) in calls {
        let mut found = Vec::new();
        links(&value, &mut found);
        assert!(!found.is_empty(), "{tool}: {value}");
        for link in &found {
            let sealed = link.strip_prefix("https://go.solstone.app/j#").unwrap();
            let place = solstone_core_journal_link::open(root, sealed).unwrap();
            let (status, body, location) = open(root, sealed).await;
            // Every admitted weekly date gets a day link. These three dates
            // are absent in the published fixture, so A3 answers honestly.
            if let Place::Day { day } = &place
                && ["20260301", "20260302", "20260303"].contains(&day.as_str())
            {
                assert_eq!(status, StatusCode::NOT_FOUND, "{tool} {place:?}: {body}");
                assert!(location.is_none());
                assert!(body.contains(ABSENT));
                continue;
            }
            assert_eq!(status, StatusCode::FOUND, "{tool} {place:?}: {body}");
            let location = location.unwrap();
            match place {
                Place::Activity { facet, day, id } => assert_eq!(
                    location,
                    format!("/app/activities/{day}?facet={facet}#{facet}/{id}")
                ),
                Place::Recording {
                    day,
                    stream,
                    segment,
                } => assert_eq!(
                    location,
                    format!("/app/transcripts/{day}?stream={stream}#{segment}")
                ),
                Place::Person { id } => assert_eq!(location, format!("/app/entities/#{id}")),
                Place::Day { day } => assert!(
                    location == format!("/app/activities/{day}")
                        || location == format!("/app/transcripts/{day}")
                ),
            }
            println!("journal-link-proof {tool}: {} {location}", status.as_u16());
        }
        println!("journal-link-proof {tool}: {} links", found.len());
    }
}

#[cfg(unix)]
#[tokio::test]
async fn calendar_links_from_search_and_fetch_open_quiet_and_future_days() {
    use sha2::{Digest, Sha256};
    use solstone_core_mcp_endpoint::{PermissionStore, ReadPermission, ReadScope, run_mcp_probe};

    const GOLDEN: &str = include_str!("../../../fixtures/calendar_notes/golden.jsonl");
    let golden = |idx: usize| GOLDEN.lines().nth(idx).unwrap();

    let journal = tempdir().unwrap();
    let root = journal.path();
    write_json(
        &root.join("config/journal.json"),
        &json!({
            "setup": {"completed_at": 1_700_000_000_000i64},
            "identity": {"name": "Test Owner", "timezone": "America/Denver"}
        }),
    );
    write_json(
        &root.join("streams/phone_calendar.json"),
        &json!({
            "name": "phone_calendar", "kind": "observer", "host": null, "platform": null,
            "created_at": 0, "last_day": null, "last_segment": null, "seq": 1,
            "cid": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "source": "calendar",
        }),
    );

    let write_calendar = |day: &str, segment: &str, lines: &[&str]| {
        let dir = root
            .join("chronicle")
            .join(day)
            .join("phone_calendar")
            .join(segment);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("stream.json"),
            r#"{"stream":"phone_calendar","prev_day":null,"prev_segment":null,"seq":1}"#,
        )
        .unwrap();
        let mut bytes = lines.join("\n").into_bytes();
        bytes.push(b'\n');
        fs::write(
            dir.join(format!("calendar_{:x}.jsonl", Sha256::digest(&bytes))),
            bytes,
        )
        .unwrap();
    };

    // 1. Quiet past event day (20261027): recorded on 20261019, NO chronicle/20261027 and NO facet activities.
    // 2. Future event day (20300612): recorded on 20261020, NO chronicle/20300612 and NO facet activities.
    // 3. Removed event day (20261028): added on 20261019, removed on 20261020, NO chronicle/20261028.
    let future_event = golden(0)
        .replace(
            "6CF25C80-68D2-44D9-B52C-6CAD5BEC8C10",
            "11111111-1111-4111-8111-111111111111",
        )
        .replace("2026-10-19T09:42:00-06:00", "2026-10-20T09:42:00-06:00")
        .replace("2026-10-27T10:00:00-06:00", "2030-06-12T10:00:00-06:00")
        .replace("2026-10-27T11:00:00-06:00", "2030-06-12T11:00:00-06:00")
        .replace("design review", "summer offsite");
    let removed_add = golden(0)
        .replace(
            "6CF25C80-68D2-44D9-B52C-6CAD5BEC8C10",
            "22222222-2222-4222-8222-222222222222",
        )
        .replace("2026-10-27T10:00:00-06:00", "2026-10-28T10:00:00-06:00")
        .replace("2026-10-27T11:00:00-06:00", "2026-10-28T11:00:00-06:00")
        .replace("design review", "cancelled sync");
    let removed_tombstone = golden(4)
        .replace(
            "6CF25C80-68D2-44D9-B52C-6CAD5BEC8C10",
            "22222222-2222-4222-8222-222222222222",
        )
        .replace("2026-10-22T08:05:12-06:00", "2026-10-20T12:00:00-06:00")
        .replace("design review", "cancelled sync");

    write_calendar("20261019", "094000_300", &[golden(0), &removed_add]);
    write_calendar(
        "20261020",
        "094000_300",
        &[&future_event, &removed_tombstone],
    );

    assert!(!root.join("chronicle/20261027").exists());
    assert!(!root.join("chronicle/20261028").exists());
    assert!(!root.join("chronicle/20300612").exists());

    let report = solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");

    let conn = "bearer:calendar-links";
    PermissionStore::open(root)
        .set_permission(
            conn,
            ReadPermission {
                categories: vec!["calendar".to_owned()],
                scope: ReadScope::WholeJournal,
            },
        )
        .unwrap();

    // Every calendar hit from kind=["calendar"] and unfiltered search carries a resolvable link.
    for args in [
        json!({"query": "design", "kind": ["calendar"], "limit": 10}),
        json!({"query": "design", "limit": 10}),
    ] {
        let searched = run_mcp_probe(root, conn, "search", &args).unwrap();
        let hits = searched["results"].as_array().unwrap();
        assert_eq!(hits.len(), 2, "{args}: {searched}");

        let mut refs = Vec::new();
        for hit in hits {
            let link = hit["link"]
                .as_str()
                .unwrap_or_else(|| panic!("missing link on search hit: {hit}"));
            let sealed = link.strip_prefix("https://go.solstone.app/j#").unwrap();
            let place = solstone_core_journal_link::open(root, sealed).unwrap();
            let hit_day = hit["date"].as_str().unwrap();
            assert_eq!(
                place,
                Place::Day {
                    day: hit_day.to_owned()
                }
            );

            let (status, body, location) = open(root, sealed).await;
            assert_eq!(status, StatusCode::FOUND, "{hit_day}: {body}");
            if hit["calendar"]["version"] == "latest" {
                assert_eq!(location.as_deref(), Some("/app/activities/20261027"));
            } else {
                assert_eq!(location.as_deref(), Some("/app/transcripts/20261019"));
            }

            // Single fetch carries the same link and resolves identically.
            let fetched =
                run_mcp_probe(root, conn, "fetch", &json!({"reference": hit["reference"]}))
                    .unwrap();
            assert_eq!(fetched["link"].as_str(), Some(link), "{fetched}");
            refs.push(hit["reference"].clone());
        }

        // Batch fetch carries the same links on every item.
        let batched = run_mcp_probe(root, conn, "fetch", &json!({"references": refs})).unwrap();
        let items = batched["items"].as_array().unwrap();
        assert_eq!(items.len(), 2, "{batched}");
        for (item, hit) in items.iter().zip(hits.iter()) {
            assert_eq!(item["result"]["link"], hit["link"], "{item}");
        }
    }

    // A future scheduled event day with no chronicle dir and no facet activities resolves 302 to /app/activities/<day>.
    let future_sealed = seal(root, &day("20300612")).unwrap();
    let (status, body, location) = open(root, &future_sealed).await;
    assert_eq!(status, StatusCode::FOUND, "future calendar day: {body}");
    assert_eq!(location.as_deref(), Some("/app/activities/20300612"));

    // A removed event's empty day stays absent (404).
    is_absent(root, &day("20261028")).await;
}
