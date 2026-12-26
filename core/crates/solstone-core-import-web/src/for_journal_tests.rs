// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use solstone_core_sol_link::ca::{generate_ca, jid_from_spki};
use tempfile::TempDir;
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;
use tower::ServiceExt;

use crate::test_support::assert_refusal_in_contract;

const SAVE: &str = "/app/import/api/save";
const SAVE_PATH: &str = "/app/import/api/save-path";
const UPLOADS: &str = "/app/import/api/uploads";
const EDGE: &str = "edge-of-a-part";
const NOTE: &str = "a note that only this test has\n";

/// A journal that has taken in nothing, and the name written in its link state.
fn journal(named: bool) -> (TempDir, String) {
    let parent = fs::canonicalize(std::env::temp_dir()).unwrap();
    let dir = TempDir::new_in(parent).unwrap();
    if !named {
        return (dir, "unmarked".to_owned());
    }
    let ca = generate_ca().unwrap();
    let name = jid_from_spki(ca.spki_der()).unwrap();
    let link = dir.path().join("link");
    fs::create_dir_all(link.join("ca")).unwrap();
    fs::write(link.join("ca/cert.pem"), ca.certificate_pem()).unwrap();
    fs::write(link.join("ca/private.pem"), ca.private_key_pem()).unwrap();
    fs::write(
        link.join("state.json"),
        json!({"instance_id": name, "home_label": "a test"}).to_string(),
    )
    .unwrap();
    (dir, name)
}

fn part(head: &str, value: &[u8]) -> Vec<u8> {
    let mut bytes =
        format!("--{EDGE}\r\ncontent-disposition: form-data; {head}\r\n\r\n").into_bytes();
    bytes.extend_from_slice(value);
    bytes.extend_from_slice(b"\r\n");
    bytes
}

fn named(value: &[u8]) -> Vec<u8> {
    part("name=\"for_journal\"", value)
}

fn item() -> Vec<u8> {
    part("name=\"client_item_id\"", b"an-item")
}

fn file(value: &[u8]) -> Vec<u8> {
    part("name=\"file\"; filename=\"note.md\"", value)
}

fn form(parts: &[Vec<u8>]) -> Request<Body> {
    let mut bytes = parts.concat();
    bytes.extend_from_slice(format!("--{EDGE}--\r\n").as_bytes());
    form_of(Body::from(bytes))
}

fn form_of(body: Body) -> Request<Body> {
    Request::post(SAVE)
        .header(
            "content-type",
            format!("multipart/form-data; boundary={EDGE}"),
        )
        .body(body)
        .unwrap()
}

fn sent(address: &str, value: &Value) -> Request<Body> {
    Request::post(address)
        .header("content-type", "application/json")
        .body(Body::from(value.to_string()))
        .unwrap()
}

async fn answer(root: &Path, request: Request<Body>) -> (StatusCode, Value) {
    let response = crate::routes(root.to_path_buf())
        .oneshot(request)
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn is_refusal((status, body): &(StatusCode, Value)) -> bool {
    let refused = *status == StatusCode::CONFLICT && body["reason_code"] == "another_journal";
    if refused {
        assert_refusal_in_contract("error_response", *status, body);
        assert_refusal_in_contract("upload_error_response", *status, body);
    }
    refused
}

/// Everything that can add a file, for the journal called `name`, or for none.
fn senders(owner_file: &Path, name: Option<&str>) -> Vec<(&'static str, Request<Body>)> {
    let first = |rest: Vec<Vec<u8>>| {
        form(
            &[
                name.map(|name| vec![named(name.as_bytes())])
                    .unwrap_or_default(),
                rest,
            ]
            .concat(),
        )
    };
    let with = |mut value: Value| {
        if let Some(name) = name {
            value["for_journal"] = json!(name);
        }
        value
    };
    vec![
        ("a file", first(vec![item(), file(NOTE.as_bytes())])),
        (
            "pasted text",
            first(vec![item(), part("name=\"text\"", NOTE.as_bytes())]),
        ),
        (
            "a path",
            sent(
                SAVE_PATH,
                &with(json!({"client_item_id": "an-item", "path": owner_file})),
            ),
        ),
        (
            "an upload",
            sent(
                UPLOADS,
                &with(
                    json!({"client_item_id": "an-item", "filename": "note.md", "total_bytes": NOTE.len()}),
                ),
            ),
        ),
    ]
}

#[tokio::test]
async fn a_journal_takes_what_is_for_it_or_for_none_and_keeps_nothing_of_another_s() {
    let outside = TempDir::new().unwrap();
    let owner_file = outside.path().join("note.md");
    fs::write(&owner_file, NOTE).unwrap();
    let (_other, others_name) = journal(true);
    let kinds = senders(&owner_file, None).len();
    for has_name in [true, false] {
        for kind in 0..kinds {
            for (name, taken) in [
                ("its own", true),
                ("none", true),
                ("another's", false),
                ("the other sort", false),
            ] {
                let (dir, own) = journal(has_name);
                let value = match name {
                    "its own" => Some(own.as_str()),
                    "none" => None,
                    "another's" => Some(others_name.as_str()),
                    _ if has_name => Some("unmarked"),
                    _ => Some("Unmarked"),
                };
                let (what, request) = senders(&owner_file, value).remove(kind);
                let got = answer(dir.path(), request).await;
                let case = format!("{what}, for {name}, has a name: {has_name}: {got:?}");
                if taken {
                    assert!(got.0.is_success(), "{case}");
                    assert!(dir.path().join("imports").exists(), "{case}");
                } else {
                    assert!(is_refusal(&got), "{case}");
                    assert!(!dir.path().join("imports").exists(), "{case}");
                }
                assert!(!got.1.to_string().contains(&others_name), "{case}");
                assert!(!has_name || !got.1.to_string().contains(&own), "{case}");
            }
        }
    }
}

#[tokio::test]
async fn a_refused_file_is_read_to_its_end_before_the_answer() {
    let (dir, _) = journal(true);
    const CHUNK: usize = 64 * 1024;
    let mut chunks = vec![[named(b"unmarked"), item()].concat()];
    let mut whole = file(&vec![b'x'; 6 * 1024 * 1024]);
    whole.extend_from_slice(format!("--{EDGE}--\r\n").as_bytes());
    chunks.extend(whole.chunks(CHUNK).map(<[u8]>::to_vec));
    let total = chunks.len();
    let read = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&read);
    // The pipe holds one chunk, so each one counted but the last has been read.
    let (mut writer, reader) = tokio::io::duplex(CHUNK);
    tokio::spawn(async move {
        for chunk in chunks {
            if writer.write_all(&chunk).await.is_err() {
                return;
            }
            counter.fetch_add(1, Ordering::SeqCst);
        }
        let _ = writer.shutdown().await;
    });
    let got = answer(
        dir.path(),
        form_of(Body::from_stream(ReaderStream::new(reader))),
    )
    .await;
    assert!(is_refusal(&got), "{got:?}");
    assert_eq!(read.load(Ordering::SeqCst), total);
    assert!(!dir.path().join("imports").exists());
}

#[tokio::test]
async fn another_journal_doesn_t_answer_from_what_it_holds() {
    use sha2::{Digest, Sha256};
    let (dir, own) = journal(true);
    let staged = answer(dir.path(), form(&[item(), file(NOTE.as_bytes())])).await;
    assert!(staged.0.is_success(), "{staged:?}");
    let sha256 = Sha256::digest(NOTE.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let create = |name: &str| {
        sent(
            UPLOADS,
            &json!({"client_item_id": "an-item", "filename": "note.md", "total_bytes": NOTE.len(), "sha256": sha256, "for_journal": name}),
        )
    };
    let known = answer(dir.path(), create(&own)).await;
    assert!(
        known
            .1
            .to_string()
            .contains(staged.1["timestamp"].as_str().unwrap()),
        "it holds it: {known:?}"
    );
    let refused = answer(dir.path(), create("unmarked")).await;
    assert!(is_refusal(&refused), "{refused:?}");
    assert!(
        !refused
            .1
            .to_string()
            .contains(staged.1["timestamp"].as_str().unwrap()),
        "{refused:?}"
    );
}

#[tokio::test]
async fn a_name_that_can_t_be_one_is_refused_and_keeps_nothing() {
    let (_other, others_name) = journal(true);
    let (own_dir, own) = journal(true);
    let after = form(&[item(), file(NOTE.as_bytes()), named(others_name.as_bytes())]);
    let got = answer(own_dir.path(), after).await;
    assert!(is_refusal(&got), "after the file: {got:?}");
    let kept: Vec<_> = walk(&own_dir.path().join("imports"));
    assert!(kept.is_empty(), "after the file: {kept:?}");

    for (what, names) in [
        ("empty", vec![named(b"")]),
        ("not text", vec![named(&[0xff, 0xfe])]),
        (
            "two values",
            vec![named(own.as_bytes()), named(others_name.as_bytes())],
        ),
    ] {
        let (dir, _) = journal(true);
        let got = answer(
            dir.path(),
            form(&[names, vec![item(), file(NOTE.as_bytes())]].concat()),
        )
        .await;
        assert!(is_refusal(&got), "{what}: {got:?}");
        assert!(!dir.path().join("imports").exists(), "{what}");
    }
    for value in [json!(""), json!(7), json!(null), json!([own])] {
        let got = answer(own_dir.path(), sent(UPLOADS, &json!({"client_item_id": "an-item", "filename": "note.md", "total_bytes": 9, "for_journal": value}))).await;
        assert!(is_refusal(&got), "{value}: {got:?}");
        let got = answer(own_dir.path(), sent(SAVE_PATH, &json!({"client_item_id": "an-item", "path": "/nowhere/note.md", "for_journal": value}))).await;
        assert!(is_refusal(&got), "{value}: {got:?}");
    }
}

/// A part and a commit carry no name: another journal doesn't know the upload.
#[tokio::test]
async fn an_upload_another_journal_never_began_is_unknown_and_leaves_nothing() {
    let (dir, _) = journal(true);
    let upload = format!("{UPLOADS}/550e8400-e29b-41d4-a716-446655440000");
    let put = Request::put(format!("{upload}?offset=0"))
        .header("content-length", NOTE.len().to_string())
        .body(Body::from(NOTE))
        .unwrap();
    for request in [put, sent(&format!("{upload}/commit"), &json!({}))] {
        let what = request.uri().to_string();
        let got = answer(dir.path(), request).await;
        assert_eq!(
            (got.0, &got.1["reason_code"]),
            (StatusCode::NOT_FOUND, &json!("upload_not_found")),
            "{what}"
        );
    }
    let kept = walk(&dir.path().join("imports"));
    assert!(kept.is_empty(), "{kept:?}");
}

fn walk(directory: &Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    entries
        .flatten()
        .flat_map(|entry| {
            if entry.path().is_dir() {
                walk(&entry.path())
            } else {
                vec![entry.path()]
            }
        })
        .collect()
}
