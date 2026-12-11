// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::bluesky::{reader, repository::Kind, store::identity_key};
use serde_json::{Value, json};
use solstone_core_oauth::atproto_client::ResolvedIdentity;
use solstone_core_oauth::ssrf::{HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError};
use std::sync::Mutex;

struct Pds {
    identity: ResolvedIdentity,
    pages: Mutex<Vec<Value>>,
    head: Mutex<String>,
    throttle_older: std::sync::atomic::AtomicBool,
    blob_available: std::sync::atomic::AtomicBool,
}

impl Pds {
    fn new(did: &str) -> Self {
        Self {
            identity: ResolvedIdentity {
                did: did.into(),
                handle: Some("fixture.example".into()),
                pds: "https://fixture.example".into(),
            },
            pages: Mutex::new(Vec::new()),
            head: Mutex::new("first".into()),
            throttle_older: Default::default(),
            blob_available: Default::default(),
        }
    }
    fn post(&self, key: &str, cid: &str, text: &str, date: &str) -> Value {
        json!({"uri":format!("at://{}/app.bsky.feed.post/{key}",self.identity.did),"cid":cid,
            "value":{"$type":"app.bsky.feed.post","createdAt":date,"text":text}})
    }
    fn run(&self, root: &Path) -> Result<()> {
        let mut db = store::open(root)?;
        let (generation, selection) = store::current(&db, &self.identity.did)?;
        reconcile(
            root,
            &mut db,
            &Repository {
                http: self,
                identity: &self.identity,
            },
            generation,
            &selection,
        )
    }
}

impl OAuthHttpClient for Pds {
    fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
        assert!(
            request
                .headers
                .iter()
                .all(|(k, _)| !k.eq_ignore_ascii_case("authorization"))
        );
        if request.url.contains("getBlob") {
            let ok = self
                .blob_available
                .load(std::sync::atomic::Ordering::Relaxed);
            return Ok(HttpResponse {
                status: if ok { 200 } else { 404 },
                headers: vec![],
                body: if ok { CAPTIONS.to_vec() } else { vec![] },
            });
        }
        if request.url.contains("cursor=older")
            && self
                .throttle_older
                .swap(false, std::sync::atomic::Ordering::Relaxed)
        {
            return Ok(HttpResponse {
                status: 429,
                headers: vec![("retry-after".into(), "1".into())],
                body: vec![],
            });
        }
        let body = if request.url.contains("getLatestCommit") {
            json!({"cid":self.head.lock().unwrap().clone()})
        } else if request.url.contains("describeRepo") {
            json!({"did":self.identity.did,"collections":["app.bsky.feed.post","app.bsky.graph.follow"]})
        } else if request.url.contains("com.atproto.repo.getRecord") {
            json!({"uri":format!("at://{}/site.standard.publication/press",self.identity.did),"value":{"$type":"site.standard.publication","url":"https://example.org","name":"Test Press"}})
        } else {
            assert!(request.url.contains("listRecords"));
            let all = self.pages.lock().unwrap();
            let rows = all
                .iter()
                .filter(|r| {
                    Kind::ALL.iter().any(|k| {
                        request.url.contains(k.collection())
                            && r["value"]["$type"] == k.collection()
                    })
                })
                .collect::<Vec<_>>();
            if request.url.contains("cursor=older") {
                json!({"records":&rows[1..]})
            } else if rows.len() > 1 {
                json!({"records":&rows[..1],"cursor":"older"})
            } else {
                json!({"records":rows})
            }
        };
        Ok(HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: serde_json::to_vec(&body).unwrap(),
        })
    }
}

#[test]
fn trash_restores_with_intervening_edit_and_expiry_survives_reconnect() {
    use solstone_core_removals::{Action, Surface, Unit};
    let journal = tempfile::tempdir().unwrap();
    let root = journal.path();
    let pds = Pds::new("did:plc:alice");
    let selection = Selection {
        kinds: [Kind::Post].into_iter().collect(),
        since: None,
        future_only: false,
    };
    store::confirm(root, &pds.identity, selection.clone()).unwrap();
    let mut row = pds.post("held", "a", "previous", "2026-12-08T12:00:00Z");
    *pds.pages.lock().unwrap() = vec![row.clone()];
    pds.run(root).unwrap();
    let id = identity_key(row["uri"].as_str().unwrap());
    let stream = format!("{}{id}", landing::PREFIX);
    let db = store::open(root).unwrap();
    let (day, key): (String, String) = db
        .query_row("SELECT day,segment FROM items WHERE id=?", [&id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    let trash = || {
        crate::segment_trash::trash_segment(
            root,
            &solstone_core_indexer_store::RetentionIndex::new(root),
            &crate::made_from::MadeFromIt::new(),
            Unit::Segment {
                day: day.clone(),
                stream: stream.clone(),
                segment: key.clone(),
            },
            solstone_core_retention::layout::segment_rel(&day, &stream, &key),
            Action::SegmentDelete,
            Surface::Cli,
        )
        .unwrap()
        .0
    };
    let held = trash();
    row["value"]["text"] = json!("updated");
    row["cid"] = json!("b");
    *pds.head.lock().unwrap() = "updated".into();
    *pds.pages.lock().unwrap() = vec![row];
    pds.run(root).unwrap();
    assert!(reader::segment(root, &day, &stream, &key).is_none());
    crate::trash_kinds::with_kinds(root, |k| {
        solstone_core_trash::attach(root, k, &held.id, Action::Recover, Surface::Cli)
    })
    .unwrap();
    pds.run(root).unwrap();
    assert_eq!(
        reader::segment(root, &day, &stream, &key).unwrap()["text"],
        "updated"
    );
    let held = trash();
    let when = held.erase_at().unwrap() + jiff::SignedDuration::from_secs(1);
    let swept = crate::trash_kinds::sweep(root, when);
    assert!(swept.failed.is_empty(), "{swept:?}");
    store::disconnect(root, &pds.identity.did).unwrap();
    store::confirm(root, &pds.identity, selection).unwrap();
    pds.run(root).unwrap();
    assert!(reader::segment(root, &day, &stream, &key).is_none());
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM items", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        db.query_row("SELECT id FROM suppressed", [], |r| r.get::<_, String>(0))
            .unwrap(),
        id
    );
}

#[test]
fn paged_history_replay_identity_disconnect_and_removal() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let pds = Pds::new("did:plc:alice");
    let other = Pds::new("did:plc:bob");
    let selection = Selection {
        kinds: [Kind::Post].into_iter().collect(),
        since: None,
        future_only: false,
    };
    let original = pds.post(
        "first",
        "v1",
        "first fixture phrase",
        "2026-05-01T12:00:00Z",
    );
    let mut reply = pds.post(
        "next",
        "v2",
        "second fixture phrase",
        "2026-05-02T12:00:00Z",
    );
    reply["value"]["reply"] = json!({"parent":{"uri":original["uri"],"cid":"v1"},"root":{"uri":original["uri"],"cid":"v1"}});
    *pds.pages.lock().unwrap() = vec![reply.clone(), original.clone()];
    *other.pages.lock().unwrap() = vec![other.post(
        "first",
        "other",
        "independent account",
        "2026-05-01T12:00:00Z",
    )];
    for server in [&pds, &other] {
        store::confirm(root, &server.identity, selection.clone()).unwrap();
        server.run(root).unwrap();
        server.run(root).unwrap();
    }
    let db = store::open(root).unwrap();
    let count = || {
        db.query_row("SELECT COUNT(*) FROM items", [], |r| r.get::<_, i64>(0))
            .unwrap()
    };
    let read = |row: &Value| {
        let id = identity_key(row["uri"].as_str().unwrap());
        let (day, key): (String, String) = db
            .query_row("SELECT day,segment FROM items WHERE id=?", [&id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        reader::segment(root, &day, &format!("{}{id}", landing::PREFIX), &key).unwrap()
    };
    assert_eq!(count(), 3);
    let turn = read(&reply);
    assert_eq!(turn["parent"]["state"], "local_exact");
    assert_eq!(turn["thread_turns"].as_array().unwrap().len(), 2);
    let mut edited = original.clone();
    edited["cid"] = json!("v3");
    edited["value"]["text"] = json!("revised passage");
    edited["value"]["createdAt"] = json!("2026-05-03T12:00:00Z");
    *pds.head.lock().unwrap() = "second".into();
    *pds.pages.lock().unwrap() = vec![reply.clone(), edited.clone()];
    pds.run(root).unwrap();
    assert_eq!(read(&edited)["text"], "revised passage");
    assert_eq!(read(&reply)["parent"]["state"], "local_newer");
    assert!(read(&reply)["parent"]["text_preview"].is_null());
    *pds.head.lock().unwrap() = "third".into();
    *pds.pages.lock().unwrap() = vec![reply.clone()];
    pds.run(root).unwrap();
    assert_eq!(read(&original)["upstream_state"], "removed_upstream");
    store::disconnect(root, &pds.identity.did).unwrap();
    assert_eq!(pds.run(root), Err(Error::Changed));
    assert_eq!(store::accounts(root).unwrap(), [other.identity.did]);
    assert_eq!(count(), 3);
}

const CAPTIONS: &[u8] = b"WEBVTT\n\n00:00:00.000 --> 00:00:01.000\nA sample caption\n";
#[test]
fn selected_history_media_throttling_and_current_replay() {
    use sha2::{Digest, Sha256};
    use std::sync::atomic::Ordering;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let pds = Pds::new("did:plc:fixturepublisher");
    let date = "2026-12-08T18:10:00Z";
    let source = |kind: Kind, key: &str, mut value: Value| {
        value["$type"] = json!(kind.collection());
        json!({"uri":format!("at://{}/{}/{key}",pds.identity.did,kind.collection()),"cid":format!("fixture-{key}"),"value":value})
    };
    let first = pds.post("one", "first", "An independent observatory", date);
    let mut quoted = pds.post(
        "two",
        "second",
        "Solar transit field notes",
        "2026-12-09T12:00:00Z",
    );
    let cid = cid::Cid::new_v1(
        0x55,
        cid::multihash::Multihash::<64>::wrap(0x12, &Sha256::digest(CAPTIONS)).unwrap(),
    )
    .to_string();
    let target = json!({"uri":first["uri"],"cid":"first"});
    quoted["value"]["embed"] = json!({"$type":"app.bsky.embed.recordWithMedia","record":{"record":target},"media":{"$type":"app.bsky.embed.video","captions":[{"lang":"en","file":{"ref":{"$link":cid},"mimeType":"text/vtt","size":CAPTIONS.len()}}]}});
    quoted["value"]["reply"] = json!({"parent":target,"root":target});
    let article = source(
        Kind::Article,
        "article",
        json!({"site":format!("at://{}/site.standard.publication/press",pds.identity.did),"path":"/orbits","title":"Orbits","textContent":"A total solar transit","contributors":[{"did":"did:plc:writer","displayName":"Alex","role":"writer"}],"publishedAt":date}),
    );
    let short = source(
        Kind::Article,
        "metadata",
        json!({"site":"https://example.org","title":"Field index","publishedAt":date}),
    );
    let like = source(
        Kind::Like,
        "like",
        json!({"createdAt":date,"subject":target}),
    );
    let repost = source(
        Kind::Repost,
        "repost",
        json!({"createdAt":date,"subject":{"uri":"at://did:plc:another/app.bsky.feed.post/external","cid":"absent"}}),
    );
    *pds.pages.lock().unwrap() = vec![quoted.clone(), first.clone(), article, short, like, repost];
    let selection = Selection {
        kinds: Kind::ALL.into_iter().collect(),
        since: None,
        future_only: true,
    };
    store::confirm(root, &pds.identity, selection.clone()).unwrap();
    pds.run(root).unwrap();
    assert_eq!(
        store::status(root).unwrap()["accounts"][0]["phase"],
        "empty"
    );
    store::select(
        root,
        &pds.identity.did,
        Selection {
            future_only: false,
            ..selection
        },
    )
    .unwrap();
    pds.throttle_older.store(true, Ordering::Relaxed);
    assert_eq!(pds.run(root), Err(Error::Limited));
    let db = store::open(root).unwrap();
    let cursor: String = db
        .query_row(
            "SELECT cursor FROM pages WHERE did=? AND kind=?",
            params![pds.identity.did, Kind::Post.collection()],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(cursor, "older");
    // A newer post arrives while the first traversal is suspended.
    pds.pages.lock().unwrap().insert(
        0,
        pds.post("new", "third", "New after restart", "2026-12-10T12:00:00Z"),
    );
    *pds.head.lock().unwrap() = "second".into();
    pds.run(root).unwrap();
    pds.run(root).unwrap();
    let account = store::status(root).unwrap()["accounts"][0].clone();
    assert_eq!(account["counts"]["post"], 3);
    assert_eq!(account["counts"]["article"], 2);
    assert_eq!(account["counts"]["like"], 1);
    assert_eq!(account["counts"]["repost"], 1);
    assert_eq!(account["counts"]["media_missing"], 1);
    pds.blob_available.store(true, Ordering::Relaxed);
    pds.run(root).unwrap();
    assert_eq!(
        store::status(root).unwrap()["accounts"][0]["counts"]["media_missing"],
        0
    );
    assert_eq!(
        db.query_row("SELECT state FROM media", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "received"
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM items", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        7
    );
    if std::env::var_os("SOLSTONE_KEEP_BLUESKY_TEST_FIXTURE").is_some() {
        println!("synthetic journal fixture: {}", tmp.keep().display());
    }
}
