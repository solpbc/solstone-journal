// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who a page's request acts on. An entity's folder is nearly always named for
//! its id, but it can hold another one, and its name can be somebody else's id.
//! The page sends the id with the folder it showed, and the journal acts on
//! that entity or on nobody.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_entity::{entity_voiceprints_path, faceprints as fp};
use tempfile::TempDir;
use tower::ServiceExt;

const API: &str = "/app/entities/api";
const CHANGED: &str = "this changed since the page loaded. refresh the page.";

/// Every folder, the id it holds, and whose link in the facet `work` that is.
/// `a` holds `b` while `c` holds `a`; `e` holds `f`, and nobody holds `e`.
const PEOPLE: [(&str, &str, &str); 5] = [
    ("a", "b", "One Orr"),
    ("c", "a", "Two Orr"),
    ("e", "f", "Three Orr"),
    ("n", "n", "Four Orr"),
    ("t", "t", "Target"),
];
/// The three an owner opens: one named for another's id, one for nobody's, and
/// one as nearly all are.
const OPENED: [(&str, &str); 3] = [("a", "b"), ("e", "f"), ("n", "n")];

fn write(root: &Path, relative: &str, content: impl AsRef<[u8]>) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn seed(root: &Path, folder: &str, id: &str, name: &str) {
    write(
        root,
        &format!("entities/{folder}/entity.json"),
        json!({"id": id, "name": name, "type": "Person", "aka": [format!("{name} alias")]})
            .to_string(),
    );
}

fn link(root: &Path, facet: &str, folder: &str, id: &str) {
    let dir = format!("facets/{facet}/entities/link-{folder}");
    write(
        root,
        &format!("{dir}/entity.json"),
        json!({"entity_id": id, "description": format!("{folder} in {facet}")}).to_string(),
    );
    write(
        root,
        &format!("{dir}/observations.jsonl"),
        json!({"id": 1, "content": format!("a note about {folder}"), "source_day": "20260105"})
            .to_string()
            + "\n",
    );
}

/// The people above, each linked in `work`. `c` is in `home` as well, is a
/// company and has a voice, so nothing about it reads like `a`.
fn journal() -> TempDir {
    let journal = tempfile::tempdir().unwrap();
    let root = journal.path();
    for facet in ["work", "home"] {
        write(
            root,
            &format!("facets/{facet}/facet.json"),
            json!({"title": facet}).to_string(),
        );
    }
    for (folder, id, name) in PEOPLE {
        seed(root, folder, id, name);
        link(root, "work", folder, id);
    }
    link(root, "home", "c", "a");
    edit(root, "c", |record| record["type"] = json!("Company"));
    voices(root, "a", 3);
    journal
}

fn record(root: &Path, folder: &str) -> Value {
    let path = root.join(format!("entities/{folder}/entity.json"));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn edit(root: &Path, folder: &str, change: impl FnOnce(&mut Value)) {
    let mut value = record(root, folder);
    change(&mut value);
    write(
        root,
        &format!("entities/{folder}/entity.json"),
        value.to_string(),
    );
}

fn voices(root: &Path, id: &str, count: usize) {
    let items: Vec<_> = (0..count)
        .map(|sentence| solstone_core_entity::VoiceprintItem {
            embedding: vec![1.; 256],
            metadata: json!({"day": "20261112", "stream": "mic", "stream_layout": "named",
                "segment_key": "120000_300", "source": "audio", "sentence_id": sentence,
                "added_at": "2026-11-16T12:00:00Z"}),
        })
        .collect();
    let encoder = solstone_core_entity::EncoderIdentity {
        id: "test".into(),
        sha256: "a".repeat(64),
        width: 256,
    };
    solstone_core_entity::save_voiceprints_batch(root, id, &items, &encoder).unwrap();
}

async fn send(root: &Path, method: &str, uri: &str, body: Value) -> (u16, Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    // A photo isn't JSON.
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn get(root: &Path, uri: &str) -> (u16, Value) {
    send(root, "GET", uri, Value::Null).await
}

async fn post(root: &Path, uri: &str, body: Value) -> (u16, Value) {
    send(root, "POST", uri, body).await
}

/// The id and folder the page has for the entity it shows, as the page makes
/// them of the journal's own answer.
async fn shown(root: &Path, folder: &str) -> (String, String) {
    let (status, read) = get(root, &format!("{API}/journal/entity/{folder}")).await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(read["entity"]["id"], folder);
    let id = read["entity"]["entity_id"].as_str().unwrap_or(folder);
    (id.to_owned(), folder.to_owned())
}

/// The page's address for what `rest` names of the entity it shows.
fn at((id, folder): &(String, String), rest: &str) -> String {
    format!("{API}/journal/entity/{id}{rest}?folder={folder}")
}

/// Every file of the entity in `folder` and of its links, by path.
fn of(root: &Path, folder: &str) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else if path.extension().is_none_or(|extension| extension != "lock") {
                let name = path.strip_prefix(root).unwrap().to_string_lossy();
                out.insert(name.replace('\\', "/"), fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, &root.join("entities").join(folder), &mut out);
    for facet in ["work", "home"] {
        let link = root.join(format!("facets/{facet}/entities/link-{folder}"));
        walk(root, &link, &mut out);
    }
    out
}

/// Everyone but `folders`.
fn bystanders(root: &Path, folders: &[&str]) -> BTreeMap<String, Vec<u8>> {
    PEOPLE
        .iter()
        .filter(|(folder, ..)| !folders.contains(folder))
        .flat_map(|(folder, ..)| of(root, folder))
        .collect()
}

fn history(root: &Path, folder: &str) -> Vec<Value> {
    solstone_core_entity::read_visible_history(root, folder)
        .unwrap()
        .into_iter()
        .map(|event| event.value().clone())
        .collect()
}

fn detached(root: &Path, folder: &str) -> bool {
    let link = root.join(format!("facets/work/entities/link-{folder}/entity.json"));
    let link: Value = serde_json::from_slice(&fs::read(link).unwrap()).unwrap();
    link["detached"] == true
}

#[tokio::test]
async fn hide_and_unhide_change_the_entity_the_page_showed_and_no_other() {
    for (folder, id) in OPENED {
        let journal = journal();
        let root = journal.path();
        let page = shown(root, folder).await;
        assert_eq!(page.0, id);
        let others = bystanders(root, &[folder]);

        let (status, answer) = post(root, &at(&page, "/block"), json!({})).await;
        assert_eq!(status, 200, "{folder}: {answer}");
        assert_eq!(record(root, folder)["blocked"], true);
        assert!(detached(root, folder), "{folder}");

        let (status, answer) = post(root, &at(&page, "/unblock"), json!({})).await;
        assert_eq!(status, 200, "{folder}: {answer}");
        assert_ne!(record(root, folder)["blocked"], true);
        assert!(!detached(root, folder), "{folder}");

        assert_eq!(record(root, folder)["id"], id);
        assert!(!history(root, folder).is_empty(), "{folder}");
        assert_eq!(bystanders(root, &[folder]), others, "{folder}");
    }
}

#[tokio::test]
async fn a_new_name_is_for_the_entity_the_page_showed_and_no_other() {
    for (folder, id) in OPENED {
        let journal = journal();
        let root = journal.path();
        let page = shown(root, folder).await;
        let others = bystanders(root, &[folder]);
        let body = json!({"name": "New Name"});
        let (status, answer) = send(root, "PUT", &at(&page, ""), body).await;
        assert_eq!(status, 200, "{folder}: {answer}");
        let after = record(root, folder);
        assert_eq!(
            (&after["name"], &after["id"]),
            (&json!("New Name"), &json!(id))
        );
        assert_eq!(bystanders(root, &[folder]), others, "{folder}");
    }
}

#[tokio::test]
async fn trash_takes_the_entity_the_page_showed_and_recover_puts_it_back() {
    for (folder, id) in OPENED {
        let journal = journal();
        let root = journal.path();
        let page = shown(root, folder).await;
        let before = of(root, folder);
        let others = bystanders(root, &[folder]);

        let (status, preview) = get(root, &at(&page, "/delete")).await;
        assert_eq!(status, 200, "{folder}: {preview}");
        assert_eq!(
            preview,
            json!({"type": "Person", "facets": 1, "voice": false, "hidden": false}),
            "{folder}"
        );

        let (status, answer) = send(root, "DELETE", &at(&page, ""), json!({})).await;
        assert_eq!(status, 200, "{folder}: {answer}");
        let items = solstone_core_trash::list(root).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].paths,
            [
                format!("entities/{folder}"),
                format!("facets/work/entities/link-{folder}")
            ]
        );
        assert!(of(root, folder).is_empty(), "{folder}");
        assert_eq!(bystanders(root, &[folder]), others, "{folder}");

        // Sent twice, the second finds it gone and takes nobody else.
        let (status, again) = send(root, "DELETE", &at(&page, ""), json!({})).await;
        assert_eq!((status, &again["reason"]), (404, &json!("gone")), "{again}");

        let index = solstone_core_indexer_store::RetentionIndex::new(root);
        let entities = solstone_core_facets::entity_trash::Entities::new(&index);
        solstone_core_trash::attach(
            root,
            &[&entities],
            &items[0].id,
            solstone_core_removals::Action::Recover,
            solstone_core_removals::Surface::Cli,
        )
        .unwrap();
        assert_eq!(of(root, folder), before, "{folder}");
        assert_eq!(
            shown(root, folder).await,
            (id.to_owned(), folder.to_owned())
        );
        assert_eq!(bystanders(root, &[folder]), others, "{folder}");
    }
}

#[tokio::test]
async fn erase_takes_the_entity_the_page_showed_and_no_other() {
    for (folder, _) in OPENED {
        let journal = journal();
        let root = journal.path();
        let page = shown(root, folder).await;
        let others = bystanders(root, &[folder]);
        let (status, answer) = send(root, "DELETE", &at(&page, ""), json!({"erase": true})).await;
        assert_eq!(status, 200, "{folder}: {answer}");
        assert_eq!(answer, json!({"success": true, "erased": true}));
        assert!(of(root, folder).is_empty(), "{folder}");
        assert!(solstone_core_trash::list(root).unwrap().is_empty());
        assert_eq!(bystanders(root, &[folder]), others, "{folder}");
    }
}

/// `p` and `q` both hold the id `x`, and it is `p`'s.
fn share_an_id(root: &Path) {
    seed(root, "p", "x", "First");
    seed(root, "q", "x", "Second");
    let resolved = solstone_core_entity::read_identity_map(root)
        .unwrap()
        .resolved;
    assert_eq!(resolved["x"], "p");
}

#[tokio::test]
async fn a_trash_set_tells_its_entities_apart_by_their_folders() {
    let journal = journal();
    let root = journal.path();
    share_an_id(root);
    let others = bystanders(root, &["a"]);
    let second = of(root, "q");
    // `q` has no id of its own, so the page gives the one it reads there.
    let sent = [
        ("b", "a"),
        ("x", "p"),
        ("x", "q"),
        ("x", "p"),
        ("z", "gone"),
    ];
    let (status, answer) = post(
        root,
        &format!("{API}/journal/delete"),
        json!({"ids": sent.map(|(id, _)| id), "folders": sent.map(|(_, folder)| folder)}),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    let rows = |key: &str, last: &str| -> Vec<(String, String, String)> {
        answer[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                (
                    row["id"].as_str().unwrap().to_owned(),
                    row["folder"].as_str().unwrap().to_owned(),
                    row[last].as_str().unwrap_or("").to_owned(),
                )
            })
            .collect()
    };
    let row =
        |id: &str, folder: &str, last: &str| (id.to_owned(), folder.to_owned(), last.to_owned());
    assert_eq!(rows("done", ""), [row("b", "a", ""), row("x", "p", "")]);
    assert_eq!(
        rows("failed", "reason"),
        [row("x", "q", "changed"), row("z", "gone", "gone")]
    );
    assert_eq!(answer["failed"][0]["error"], CHANGED);
    assert!(of(root, "a").is_empty() && of(root, "p").is_empty());
    assert_eq!(of(root, "q"), second);
    assert_eq!(bystanders(root, &["a"]), others);

    // One folder for each id, or none at all.
    for folders in [json!([]), json!(["c", "t"])] {
        let body = json!({"ids": ["a"], "folders": folders});
        let (status, answer) = post(root, &format!("{API}/journal/delete"), body).await;
        assert_eq!((status, &answer["reason"]), (400, &json!("bad_request")));
    }
    assert_eq!(bystanders(root, &["a"]), others);
}

/// A trash or a merge the browser sends twice by itself: the first one takes
/// `p`, and its id is `q`'s by the time the second comes.
#[tokio::test]
async fn a_request_that_comes_twice_never_goes_on_to_the_next_one_of_that_id() {
    let journal = journal();
    let root = journal.path();
    share_an_id(root);
    let second = of(root, "q");
    let page = ("x".to_owned(), "p".to_owned());
    let (status, answer) = send(root, "DELETE", &at(&page, ""), json!({})).await;
    assert_eq!(status, 200, "{answer}");
    let (status, answer) = send(root, "DELETE", &at(&page, ""), json!({})).await;
    assert_eq!((status, &answer["reason"]), (404, &json!("gone")));
    assert_eq!(of(root, "q"), second);

    let journal = self::journal();
    let root = journal.path();
    share_an_id(root);
    let body = json!({"source_slug": "x", "source_folder": "p", "target_slug": "t",
        "target_folder": "t", "commit": true});
    let (status, answer) = post(root, &format!("{API}/merge"), body.clone()).await;
    assert_eq!(status, 200, "{answer}");
    let (status, answer) = post(root, &format!("{API}/merge"), body).await;
    assert_eq!(
        (status, &answer["reason_code"]),
        (404, &json!("entity_not_found"))
    );
    assert_eq!(of(root, "q"), second);
}

#[tokio::test]
async fn a_merge_joins_the_two_the_page_showed_either_way_round() {
    for (folder, id) in OPENED {
        for reversed in [false, true] {
            let journal = journal();
            let root = journal.path();
            write(
                root,
                "chronicle/20260102/080000_300/talents/speaker_labels.json",
                json!({"labels": PEOPLE.map(|(_, id, _)| json!({"speaker": id}))}).to_string(),
            );
            let mut both = [shown(root, folder).await, shown(root, "t").await];
            if reversed {
                both.reverse();
            }
            let [source, target] = &both;
            let others = bystanders(root, &[folder, "t"]);
            let body = |commit: bool| {
                json!({"source_slug": source.0, "source_folder": source.1,
                    "target_slug": target.0, "target_folder": target.1, "commit": commit})
            };

            let (status, preview) = post(root, &format!("{API}/merge"), body(false)).await;
            assert_eq!(status, 200, "{folder}: {preview}");
            assert_eq!(preview["source_id"], source.0.as_str());
            assert_eq!(preview["target_id"], target.0.as_str());
            assert_eq!(
                preview["target_identity"]["name"],
                record(root, &target.1)["name"]
            );
            // The source's name and its alias, its one note and its one label.
            assert_eq!(preview["aliases_added"], 2);
            assert_eq!(preview["notes_on_source"], 1);
            assert_eq!(preview["speaker_labels"], 1);
            assert_eq!(preview["voiceprints_added"], 0);
            assert!(root.join("entities").join(&source.1).is_dir());

            let (status, answer) = post(root, &format!("{API}/merge"), body(true)).await;
            assert_eq!(status, 200, "{folder}: {answer}");
            assert!(!root.join("entities").join(&source.1).exists());
            let events = history(root, &target.1);
            let merge = events
                .iter()
                .find(|event| event["kind"] == "merge")
                .unwrap();
            assert_eq!(merge["operation"]["source_id"], source.0.as_str());
            assert_eq!(merge["operation"]["target_id"], target.0.as_str());
            let retired: Value =
                serde_json::from_slice(&fs::read(root.join("entities/retired.json")).unwrap())
                    .unwrap();
            assert!(retired["ids"].get(&source.0).is_some(), "{retired}");
            let labels: Value = serde_json::from_slice(
                &fs::read(root.join("chronicle/20260102/080000_300/talents/speaker_labels.json"))
                    .unwrap(),
            )
            .unwrap();
            let speakers: Vec<&str> = labels["labels"]
                .as_array()
                .unwrap()
                .iter()
                .map(|label| label["speaker"].as_str().unwrap())
                .collect();
            let moved = PEOPLE.map(|(_, one, _)| if one == source.0 { &target.0 } else { one });
            assert_eq!(speakers, moved, "{folder} ({id})");
            assert_eq!(bystanders(root, &[folder, "t"]), others, "{folder}");
        }
    }
}

#[tokio::test]
async fn restore_and_history_are_the_opened_entity_s_own() {
    for (folder, id) in OPENED {
        let journal = journal();
        let root = journal.path();
        for (one, _, name) in PEOPLE {
            let uri = format!("{API}/journal/entity/{one}");
            let body = json!({"name": format!("{name} edited"), "type": record(root, one)["type"],
                "aka": []});
            assert_eq!(send(root, "PUT", &uri, body).await.0, 200);
        }
        let page = shown(root, folder).await;
        let others = bystanders(root, &[folder]);
        let version = |events: &Value| {
            events["items"][0]["version_id"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let name = record(root, folder)["name"].clone();

        let (status, own) = get(root, &at(&page, "/history")).await;
        assert_eq!(status, 200, "{own}");
        assert_eq!(own["items"][0]["identity_after"]["name"], name);
        // An id alone, as the command line and tidy-up have it, finds the same.
        let (_, by_id) = get(root, &format!("{API}/journal/entity/{id}/history")).await;
        assert_eq!(by_id["items"], own["items"], "{folder}");

        // Another's version isn't one of theirs.
        let bystander = shown(root, if folder == "a" { "c" } else { "a" }).await;
        let (_, theirs) = get(root, &at(&bystander, "/history")).await;
        let body = json!({"version_id": version(&theirs)});
        assert_eq!(post(root, &at(&page, "/restore"), body).await.0, 404);
        assert_eq!(record(root, folder)["name"], name);

        edit(root, folder, |record| {
            record["emails"] = json!(["x@example.com"])
        });
        let body = json!({"version_id": version(&own)});
        let (status, answer) = post(root, &at(&page, "/restore"), body).await;
        assert_eq!(status, 200, "{folder}: {answer}");
        assert_eq!(answer["entity"]["id"], id);
        assert_eq!(answer["entity"]["name"], name);
        assert!(record(root, folder).get("emails").is_none(), "{folder}");
        assert_eq!(history(root, folder).last().unwrap()["kind"], "restore");
        assert_eq!(bystanders(root, &[folder]), others, "{folder}");
    }
}

/// Five looks at each id, with the faces switched on.
fn faces(root: &Path, ids: &[&str]) {
    write(
        root,
        "config/journal.json",
        json!({"faces": {"enabled": true}}).to_string(),
    );
    let mut people = BTreeMap::new();
    for (person, id) in ids.iter().enumerate() {
        let faces: Vec<fp::Face> = (0..5)
            .map(|frame| {
                let mut embedding = vec![0.; 128];
                embedding[person * 8] = 0.8;
                embedding[person * 8 + frame as usize + 1] = 0.6;
                let key = fp::FaceKey {
                    day: "20261101".into(),
                    stream: "screen".into(),
                    stream_layout: "named".into(),
                    segment_key: format!("{person:02}{frame:04}_300"),
                    source_name: "screen.webm".into(),
                    frame_id: frame,
                    face_idx: 0,
                };
                let crop = format!(
                    "{}-crops/{frame}-0-test.jpg",
                    fp::accumulation::source_prefix("screen.webm")
                );
                let path = fp::crop_path(root, &key, &crop).unwrap();
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, format!("the face of {id}")).unwrap();
                fp::Face {
                    embedding,
                    metadata: fp::Metadata {
                        schema_version: 1,
                        key,
                        activities: BTreeSet::new(),
                        source: fp::Source::Anchored,
                        label_text: None,
                        quality: 0.5,
                        det_score: 1.,
                        face_w: 100.,
                        category: "meeting".into(),
                        crop: Some(crop),
                        added_at: "now".into(),
                        rejected: false,
                    },
                }
            })
            .collect();
        people.insert((*id).to_owned(), faces);
    }
    fp::reconcile(
        root,
        &json!(["work", "20261101", "meeting"]).to_string(),
        &fp::Encoder {
            id: "synthetic".into(),
            sha256: "0".repeat(64),
            width: 128,
        },
        &people,
    )
    .unwrap();
}

#[tokio::test]
async fn faces_and_the_photo_are_the_opened_entity_s() {
    for (folder, id) in OPENED {
        let journal = journal();
        let root = journal.path();
        let other = if folder == "a" { "a" } else { "b" };
        edit(root, "c", |record| record["type"] = json!("Person"));
        faces(root, &[id, other]);
        let page = shown(root, folder).await;
        let theirs = |root: &Path| of(root, if folder == "a" { "c" } else { "a" });
        let before = theirs(root);

        let (status, panel) = get(root, &at(&page, "/faces")).await;
        assert_eq!(status, 200, "{panel}");
        let rows = panel["faces"].as_array().unwrap();
        assert_eq!(rows.len(), 5, "{folder}: {panel}");
        for row in rows {
            assert_eq!(row["key"]["segment_key"].as_str().unwrap()[..2], *"00");
            assert_eq!(get(root, row["crop_url"].as_str().unwrap()).await.0, 200);
        }
        let key = json!({"key": rows[0]["key"]});
        let (status, chosen) = post(root, &at(&page, "/faces/choose"), key.clone()).await;
        assert_eq!(status, 200, "{folder}: {chosen}");
        let (_, panel) = get(root, &at(&page, "/faces")).await;
        assert_eq!(panel["state"], "confirmed", "{folder}");
        assert_eq!(get(root, &at(&page, "/photo")).await.0, 200);
        let token = json!({"token": chosen["token"]});
        assert_eq!(post(root, &at(&page, "/faces/undo"), token).await.0, 200);
        assert_eq!(post(root, &at(&page, "/faces/reject"), key).await.0, 200);
        let (_, panel) = get(root, &at(&page, "/faces")).await;
        assert_eq!(panel["faces"].as_array().unwrap().len(), 4, "{folder}");
        assert_eq!(
            post(root, &at(&page, "/faces/dismiss"), json!({})).await.0,
            200
        );
        let (_, panel) = get(root, &at(&page, "/faces")).await;
        assert_eq!(panel["state"], "dismissed", "{folder}");
        assert_eq!(theirs(root), before, "{folder}");
    }
}

#[tokio::test]
async fn voice_samples_and_the_linkedin_line_are_the_opened_entity_s() {
    for (folder, id) in OPENED {
        let journal = journal();
        let root = journal.path();
        edit(root, "c", |record| record["type"] = json!("Person"));
        voices(root, id, 1);
        let page = shown(root, folder).await;
        let theirs = fs::read(entity_voiceprints_path(root, "c").unwrap()).unwrap();
        let (status, read) = get(root, &at(&page, "/voice-samples")).await;
        assert_eq!((status, &read["total"]), (200, &json!(1)), "{folder}");
        let key = json!({"key": read["items"][0]["key"]});
        let (status, answer) = post(root, &at(&page, "/voice-samples/remove"), key).await;
        assert_eq!((status, &answer["removed"]), (200, &json!(1)), "{folder}");
        let (_, read) = get(root, &at(&page, "/voice-samples")).await;
        assert_eq!(read["total"], 0, "{folder}");
        assert_eq!(
            fs::read(entity_voiceprints_path(root, "c").unwrap()).unwrap(),
            theirs
        );

        // Only Two is connected, and then the opened one as well.
        let connection = |name: &str, title: &str| {
            let (first, last) = name.split_once(' ').unwrap();
            json!({"first": first, "last": last, "link": format!("https://www.linkedin.com/in/{title}"),
                "day": "20230105", "company": "Fen", "title": title, "exported": "20261203"})
            .to_string()
                + "\n"
        };
        let segment = "chronicle/20230105/import.linkedin/120000_299/connections.jsonl";
        write(root, segment, connection("Two Orr", "other"));
        let line = at(&page, "/linkedin");
        assert_eq!(get(root, &line).await, (200, json!({"connection": null})));
        let name = record(root, folder)["name"].as_str().unwrap().to_owned();
        write(
            root,
            segment,
            connection("Two Orr", "other") + &connection(&name, "own"),
        );
        let (_, read) = get(root, &line).await;
        assert_eq!(read["connection"]["title"], "own", "{folder}: {read}");
        let (_, answer) = post(root, &line, json!({"not_them": true})).await;
        assert_eq!(answer["connection"], Value::Null, "{folder}");
        let (_, two) = get(root, &at(&shown(root, "c").await, "/linkedin")).await;
        assert_eq!(two["connection"]["title"], "other", "{folder}");
        let (_, answer) = post(root, &line, json!({"not_them": false})).await;
        assert_eq!(answer["connection"]["title"], "own", "{folder}");
    }
}

/// What the page reads and changes for one entity, each with its body.
fn every_request() -> Vec<(&'static str, &'static str, Value)> {
    let key = json!({"key": {"day": "20261101", "stream": "screen", "stream_layout": "named",
        "segment_key": "000000_300", "source_name": "screen.webm", "frame_id": 0, "face_idx": 0}});
    vec![
        ("POST", "/block", json!({})),
        ("POST", "/unblock", json!({})),
        ("GET", "/delete", json!(null)),
        ("DELETE", "", json!({})),
        ("DELETE", "", json!({"erase": true})),
        ("PUT", "", json!({"name": "New Name"})),
        ("POST", "/restore", json!({"version_id": "v"})),
        ("GET", "/faces", json!(null)),
        ("GET", "/photo", json!(null)),
        ("POST", "/faces/choose", key.clone()),
        ("POST", "/faces/reject", key),
        ("POST", "/faces/dismiss", json!({})),
        ("POST", "/faces/undo", json!({"token": "t"})),
        ("GET", "/voice-samples", json!(null)),
        ("POST", "/voice-samples/remove", json!({"key": "k"})),
        ("GET", "/linkedin", json!(null)),
        ("POST", "/linkedin", json!({"not_them": true})),
    ]
}

#[tokio::test]
async fn an_entity_that_changed_since_the_page_read_it_is_refused_and_nothing_is_written() {
    let journal = journal();
    let root = journal.path();
    share_an_id(root);
    edit(root, "n", |record| record["blocked"] = json!(true));
    faces(root, &["b", "a", "n", "x"]);
    let everything = |root: &Path| {
        let mut all = bystanders(root, &[]);
        all.extend(of(root, "p"));
        all.extend(of(root, "q"));
        all
    };
    let before = everything(root);
    // It is another folder's id now, it is nobody's, and it is one two folders
    // hold, sent for the one that hasn't got it.
    for (id, folder) in [("a", "a"), ("e", "e"), ("x", "q"), ("q", "q"), ("t", "n")] {
        let page = (id.to_owned(), folder.to_owned());
        for (method, rest, body) in every_request() {
            let (status, answer) = send(root, method, &at(&page, rest), body).await;
            let about = format!("{method} {rest} for {id} in {folder}: {answer}");
            assert_eq!(status, 409, "{about}");
            if method == "DELETE" || rest == "/delete" {
                assert_eq!(answer["reason"], "changed", "{about}");
                assert_eq!(answer["error"], CHANGED, "{about}");
            } else if rest.starts_with("/faces") || rest == "/photo" {
                assert_eq!(answer["reason_code"], "face_action_changed", "{about}");
                assert_eq!(answer["error"], CHANGED, "{about}");
            } else {
                // The page shows what `detail` says.
                assert_eq!(answer["reason_code"], "entity_changed", "{about}");
                assert_eq!(answer["detail"], CHANGED, "{about}");
            }
        }
        for commit in [false, true] {
            for (source, target) in [((id, folder), ("t", "t")), (("t", "t"), (id, folder))] {
                let body = json!({"source_slug": source.0, "source_folder": source.1,
                    "target_slug": target.0, "target_folder": target.1, "commit": commit});
                let (status, answer) = post(root, &format!("{API}/merge"), body).await;
                assert_eq!(status, 409, "{answer}");
                assert_eq!(answer["reason_code"], "entity_changed");
                assert_eq!(answer["detail"], CHANGED);
            }
        }
        assert_eq!(everything(root), before, "{id} in {folder}");
    }
    assert!(solstone_core_trash::list(root).unwrap().is_empty());
    assert!(!root.join("entities/retired.json").exists());
}

#[tokio::test]
async fn an_entity_whose_folder_is_gone_is_not_found_also_when_its_id_is_another_s_by_now() {
    let journal = journal();
    let root = journal.path();
    let before = bystanders(root, &[]);
    // `a` is an id that folder `c` holds, and nobody holds `z`.
    for id in ["a", "z"] {
        let page = (id.to_owned(), "gone".to_owned());
        for (method, rest, body) in every_request() {
            let (status, answer) = send(root, method, &at(&page, rest), body).await;
            let about = format!("{method} {rest} for {id}: {answer}");
            if rest == "/block" || rest == "/unblock" {
                assert_eq!(status, 400, "{about}");
                assert_eq!(answer["reason_code"], "entity_operation_failed", "{about}");
            } else if rest.starts_with("/voice-samples") {
                assert_eq!(status, 500, "{about}");
            } else {
                assert_eq!(status, 404, "{about}");
            }
        }
    }
    assert_eq!(bystanders(root, &[]), before);
}

#[tokio::test]
async fn an_entity_is_never_merged_into_itself() {
    let journal = journal();
    let root = journal.path();
    let before = bystanders(root, &[]);
    for (source, target) in [
        (None, None),
        (Some("a"), None),
        (None, Some("a")),
        (Some("a"), Some("a")),
    ] {
        let body = json!({"source_slug": "b", "source_folder": source, "target_slug": "b",
            "target_folder": target, "commit": true});
        let (status, answer) = post(root, &format!("{API}/merge"), body).await;
        assert!((400..500).contains(&status), "{status}: {answer}");
        assert_eq!(bystanders(root, &[]), before);
    }
}

/// The command line, tidy-up and the speakers page send an id, and it is
/// whoever has it now.
#[tokio::test]
async fn an_id_alone_is_whoever_has_it() {
    let journal = journal();
    let root = journal.path();
    let one = of(root, "a");
    let alone = |rest: &str| format!("{API}/journal/entity/a{rest}");
    let (_, read) = get(root, &alone("/voice-samples")).await;
    assert_eq!(read["total"], 3);
    let (_, preview) = get(root, &alone("/delete")).await;
    assert_eq!(preview["facets"], 2);
    let body = json!({"source_slug": "a", "target_slug": "t"});
    let (_, preview) = post(root, &format!("{API}/merge"), body).await;
    assert_eq!(preview["notes_on_source"], 2);
    // It never falls back to a folder of that name.
    let body = json!({"source_slug": "e", "target_slug": "t"});
    assert_eq!(post(root, &format!("{API}/merge"), body).await.0, 404);
    let (status, answer) = post(root, &alone("/block"), json!({})).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(record(root, "c")["blocked"], true);
    let body = json!({"ids": ["a"]});
    let (_, answer) = post(root, &format!("{API}/journal/delete"), body).await;
    let row = answer["done"][0].as_object().unwrap();
    assert_eq!(row.keys().collect::<Vec<_>>(), ["id", "result"]);
    assert!(!root.join("entities/c").exists());
    assert_eq!(of(root, "a"), one);
}

/// A facet's routes take the id alone, and the page gives them the entity's own.
#[tokio::test]
async fn a_facet_s_link_and_note_are_those_of_the_id_the_page_sends() {
    let journal = journal();
    let root = journal.path();
    let (id, _) = shown(root, "a").await;
    let others = bystanders(root, &["a"]);
    let base = format!("{API}/work/entity/{id}");
    let content = json!({"content": "edited"});
    let (status, answer) = send(root, "PATCH", &format!("{base}/observations/1"), content).await;
    assert_eq!(status, 200, "{answer}");
    let (_, answer) = post(root, &format!("{base}/observations/1/hide"), json!({})).await;
    assert_eq!(answer["success"], true, "{answer}");
    let body = json!({"description": "lead"});
    let (status, answer) = send(root, "PUT", &format!("{base}/description"), body).await;
    assert_eq!(status, 200, "{answer}");
    let (_, read) = get(root, &format!("{API}/journal/entity/a")).await;
    assert_eq!(read["entity"]["facets"][0]["description"], "lead");
    let (status, answer) = send(root, "DELETE", &base, json!({})).await;
    assert_eq!(status, 200, "{answer}");
    assert!(detached(root, "a") && !detached(root, "c"));
    assert_eq!(bystanders(root, &["a"]), others);
}

/// Two people in one facet can have one name. A note is about the one the page
/// shows, and so is the list of notes it reads.
#[tokio::test]
async fn a_note_goes_to_the_entity_the_page_shows_when_another_has_its_name() {
    for (folder, namesake) in [("n", "t"), ("t", "n"), ("a", "c"), ("c", "a")] {
        let journal = journal();
        let root = journal.path();
        for one in [folder, namesake] {
            edit(root, one, |record| record["name"] = json!("Sam Orr"));
        }
        let (id, _) = shown(root, folder).await;
        let others = bystanders(root, &[folder]);
        let words = format!("met {folder} in spring");
        let body = json!({"entity_id": id, "name": "Sam Orr", "content": words});
        let (status, answer) = post(root, &format!("{API}/work/observe"), body).await;
        assert_eq!(
            (status, &answer["count"]),
            (200, &json!(2)),
            "{folder}: {answer}"
        );
        assert_eq!(bystanders(root, &[folder]), others, "{folder}");
        let list = format!("{API}/work/observations?entity_id={id}&order=oldest");
        let (_, page) = get(root, &list).await;
        let notes: Vec<_> = page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|note| &note["content"])
            .collect();
        assert_eq!(
            notes,
            [&json!(format!("a note about {folder}")), &json!(words)]
        );
    }
}

/// An id the facet doesn't link, or one merged or deleted, takes no note, and
/// the name sent beside it never finds someone else to take it.
#[tokio::test]
async fn a_note_for_an_id_that_can_t_take_it_is_written_nowhere() {
    let journal = journal();
    let root = journal.path();
    let (_, answer) = post(
        root,
        &format!("{API}/merge"),
        json!({"source_slug": "n",
        "source_folder": "n", "target_slug": "t", "target_folder": "t", "commit": true}),
    )
    .await;
    assert!(answer["merge_id"].is_string(), "{answer}");
    let (status, answer) = send(root, "DELETE", &at(&shown(root, "e").await, ""), json!({})).await;
    assert_eq!(status, 200, "{answer}");
    let before = bystanders(root, &[]);
    for (facet, id, code, reason) in [
        ("work", json!("n"), 409, "entity_merged"),
        ("work", json!("f"), 404, "entity_not_found"),
        ("work", json!("nobody"), 404, "entity_not_found"),
        // In the journal, and not in this facet.
        ("home", json!("b"), 404, "entity_not_found"),
        ("work", json!(""), 409, "entity_changed"),
        ("work", json!(null), 409, "entity_changed"),
    ] {
        // `Two Orr` is in both facets, so its name alone would take the note.
        let body = json!({"entity_id": id, "name": "Two Orr", "content": "lost words"});
        let (status, answer) = post(root, &format!("{API}/{facet}/observe"), body).await;
        assert_eq!(
            (status, &answer["reason_code"]),
            (code, &json!(reason)),
            "{id}: {answer}"
        );
        assert_eq!(bystanders(root, &[]), before, "{id}");
    }
    let (status, page) = get(
        root,
        &format!("{API}/home/observations?entity_id=b&name=Two%20Orr"),
    )
    .await;
    assert_eq!(
        (status, &page["total"], &page["items"]),
        (200, &json!(0), &json!([]))
    );
}

/// The facets an entity is in, as its own page says.
async fn facets_of(root: &Path, folder: &str) -> Vec<String> {
    let (_, read) = get(root, &format!("{API}/journal/entity/{folder}")).await;
    let facets = read["entity"]["facets"].as_array().unwrap();
    let live = facets.iter().filter(|facet| facet["detached"] != true);
    live.map(|facet| facet["name"].as_str().unwrap().to_owned())
        .collect()
}

/// Attaching goes by the id too. A name says only what to call a new entity.
#[tokio::test]
async fn a_facet_gets_the_entity_the_page_shows_when_another_has_its_name() {
    for (folder, namesake) in [("n", "t"), ("t", "n"), ("e", "n")] {
        for namesake_was_there in [false, true] {
            let journal = journal();
            let root = journal.path();
            for one in [folder, namesake] {
                edit(root, one, |record| record["name"] = json!("Sam Orr"));
            }
            if namesake_was_there {
                let (_, id, _) = PEOPLE.into_iter().find(|one| one.0 == namesake).unwrap();
                link(root, "home", namesake, id);
                let gone = format!("{API}/home/entity/{id}");
                let (status, answer) = send(root, "DELETE", &gone, json!({})).await;
                assert_eq!(status, 200, "{answer}");
            }
            // Notes under the name alone can be about either of them.
            let unclaimed = "facets/home/entities/sam_orr/observations.jsonl";
            write(
                root,
                unclaimed,
                json!({"id": 1, "content": "which one?"}).to_string() + "\n",
            );
            // The facet's own page of one that isn't in it says both.
            let (_, page) = get(root, &format!("{API}/home/entity/{folder}")).await;
            assert_eq!(page["entity"]["needs_attachment"], true, "{page}");
            let (id, _) = shown(root, folder).await;
            assert_eq!(page["entity"]["entity_id"], json!(id));
            let others = bystanders(root, &[folder]);
            let body = json!({"entity_id": id, "folder": folder, "type": "Person",
                "name": "Sam Orr", "description": "lead"});
            let (status, answer) = post(root, &format!("{API}/home"), body).await;
            assert_eq!(status, 201, "{folder}, {namesake}: {answer}");
            assert!(facets_of(root, folder).await.contains(&"home".to_owned()));
            assert_eq!(facets_of(root, namesake).await, ["work"]);
            assert!(root.join(unclaimed).exists(), "{folder}, {namesake}");
            assert_eq!(bystanders(root, &[folder]), others);
        }
    }
}

#[tokio::test]
async fn an_entity_that_changed_since_the_page_read_it_is_attached_nowhere() {
    let journal = journal();
    let root = journal.path();
    let before = bystanders(root, &[]);
    for (id, folder, code, reason) in [
        (json!("a"), "a", 409, "entity_changed"),
        (json!("n"), "t", 409, "entity_changed"),
        (json!("nobody"), "nowhere", 404, "entity_not_found"),
        (json!(""), "n", 409, "entity_changed"),
        (json!(null), "n", 409, "entity_changed"),
    ] {
        // Nobody has this name, so a name alone would make a new entity.
        let body =
            json!({"entity_id": id, "folder": folder, "type": "Person", "name": "Someone New"});
        let (status, answer) = post(root, &format!("{API}/home"), body).await;
        let about = format!("{id} in {folder}: {answer}");
        assert_eq!(
            (status, &answer["reason_code"]),
            (code, &json!(reason)),
            "{about}"
        );
        assert_eq!(bystanders(root, &[]), before, "{about}");
        assert!(!root.join("entities/someone_new").exists(), "{about}");
    }
    // It lost its id to another folder, and the facet's page says it has none.
    share_an_id(root);
    let (_, page) = get(root, &format!("{API}/home/entity/q")).await;
    assert_eq!(page["entity"]["entity_id"], json!(null), "{page}");
}
