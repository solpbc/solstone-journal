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
    describe_collections: Mutex<Vec<String>>,
    requested_collections: Mutex<Vec<String>>,
    requested_urls: Mutex<Vec<String>>,
    throttle_older: std::sync::atomic::AtomicBool,
    blob_available: std::sync::atomic::AtomicBool,
    blob_unreachable: std::sync::atomic::AtomicBool,
    blob_timeouts: Mutex<Vec<std::time::Duration>>,
    disconnect_on_page: Mutex<Option<std::path::PathBuf>>,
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
            describe_collections: Mutex::new(vec![
                "app.bsky.feed.post".into(),
                "app.bsky.graph.follow".into(),
            ]),
            requested_collections: Mutex::new(Vec::new()),
            requested_urls: Mutex::new(Vec::new()),
            throttle_older: Default::default(),
            blob_available: Default::default(),
            blob_unreachable: Default::default(),
            blob_timeouts: Default::default(),
            disconnect_on_page: Default::default(),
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
        self.requested_urls
            .lock()
            .unwrap()
            .push(request.url.clone());
        // The host keeps files somewhere else, and answers with where.
        if request.url.contains("getBlob") {
            return Err(SsrfFetchError::Redirect);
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
            json!({"did":self.identity.did,"collections":self.describe_collections.lock().unwrap().clone()})
        } else if request.url.contains("com.atproto.repo.getRecord") {
            json!({"uri":format!("at://{}/site.standard.publication/press",self.identity.did),"value":{"$type":"site.standard.publication","url":"https://example.org","name":"Test Press"}})
        } else {
            assert!(request.url.contains("listRecords"));
            if let Some(root) = self.disconnect_on_page.lock().unwrap().take() {
                store::disconnect(&root, &self.identity.did).unwrap();
            }
            let requested = Kind::ALL
                .iter()
                .flat_map(|k| k.collections().iter().copied())
                .find(|c| request.url.contains(&format!("collection={c}")));
            if let Some(c) = requested {
                self.requested_collections
                    .lock()
                    .unwrap()
                    .push(c.to_owned());
            }
            let all = self.pages.lock().unwrap();
            let rows = all
                .iter()
                .filter(|r| {
                    requested.is_some_and(|c| {
                        r["value"]["$type"] == c
                            || r["uri"]
                                .as_str()
                                .is_some_and(|uri| uri.contains(&format!("/{c}/")))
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

    fn send_following_redirects(
        &self,
        request: &HttpRequest,
        max_hops: usize,
    ) -> std::result::Result<HttpResponse, SsrfFetchError> {
        use std::sync::atomic::Ordering;
        self.requested_urls
            .lock()
            .unwrap()
            .push(request.url.clone());
        assert!(request.url.contains("getBlob") && max_hops > 0);
        self.blob_timeouts.lock().unwrap().push(request.timeout);
        if self.blob_unreachable.load(Ordering::Relaxed) {
            return Err(SsrfFetchError::Connect);
        }
        let blob = [CAPTIONS, PHOTO, VIDEO, SECOND_PHOTO]
            .into_iter()
            .find(|bytes| request.url.ends_with(&blob_cid(bytes)))
            .filter(|_| self.blob_available.load(Ordering::Relaxed));
        Ok(HttpResponse {
            status: if blob.is_some() { 200 } else { 404 },
            headers: vec![],
            body: blob.unwrap_or_default().to_vec(),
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
    let indexed_days = |uri: &str| {
        use solstone_core_indexer_store::{
            open_index_reader,
            todo::{DrainOptions, drain},
        };
        assert_eq!(
            drain(
                root,
                DrainOptions {
                    force: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .failed,
            0
        );
        let index = open_index_reader(root).unwrap();
        let stream = format!("{}{}", landing::PREFIX, identity_key(uri));
        index
            .prepare("SELECT DISTINCT day FROM chunks WHERE stream=? ORDER BY day")
            .unwrap()
            .query_map([stream], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
    };
    assert_eq!(
        indexed_days(original["uri"].as_str().unwrap()),
        ["20260501"]
    );
    let mut edited = original.clone();
    edited["cid"] = json!("v3");
    edited["value"]["text"] = json!("revised passage");
    edited["value"]["createdAt"] = json!("2026-05-03T12:00:00Z");
    *pds.head.lock().unwrap() = "second".into();
    *pds.pages.lock().unwrap() = vec![reply.clone(), edited.clone()];
    pds.run(root).unwrap();
    assert_eq!(read(&edited)["text"], "revised passage");
    assert_eq!(indexed_days(edited["uri"].as_str().unwrap()), ["20260503"]);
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
const PHOTO: &[u8] = include_bytes!("../../tests/fixtures/creation-photo.png");
const VIDEO: &[u8] = include_bytes!("../../tests/fixtures/creation-video.mp4");
const SECOND_PHOTO: &[u8] = include_bytes!("../../../../fixtures/import_image.png");

fn blob_cid(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    cid::Cid::new_v1(
        0x55,
        cid::multihash::Multihash::<64>::wrap(0x12, &Sha256::digest(bytes)).unwrap(),
    )
    .to_string()
}
fn blob(bytes: &[u8], mime: &str) -> Value {
    json!({"$type":"blob","ref":{"$link":blob_cid(bytes)},"mimeType":mime,"size":bytes.len()})
}
#[test]
fn selected_history_media_throttling_and_current_replay() {
    use std::sync::atomic::Ordering;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let pds = Pds::new("did:plc:fixturepublisher");
    let date = "2026-12-08T18:10:00Z";
    let source = |kind: Kind, key: &str, mut value: Value| {
        let collection = kind.collections()[0];
        value["$type"] = json!(collection);
        json!({"uri":format!("at://{}/{collection}/{key}",pds.identity.did),"cid":format!("fixture-{key}"),"value":value})
    };
    let first = pds.post("one", "first", "An independent observatory", date);
    let mut quoted = pds.post(
        "two",
        "second",
        "Solar transit field notes",
        "2026-12-09T12:00:00Z",
    );
    let target = json!({"uri":first["uri"],"cid":"first"});
    quoted["value"]["embed"] = json!({"$type":"app.bsky.embed.recordWithMedia","record":{"record":target},"media":{"$type":"app.bsky.embed.images","images":[
        {"alt":"Transit at sunrise","image":blob(PHOTO, "image/png")},
        {"alt":"The second observation","image":blob(SECOND_PHOTO, "image/png")}] }});
    quoted["value"]["reply"] = json!({"parent":target,"root":target});
    let mut silent = pds.post("silent", "silent-version", "", "2026-12-08T16:00:00Z");
    silent["value"]["embed"] = json!({"$type":"app.bsky.embed.video","video":blob(VIDEO,"video/mp4"),"captions":[{"lang":"en","file":blob(CAPTIONS,"text/vtt")}]});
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
    *pds.pages.lock().unwrap() = vec![
        quoted.clone(),
        first.clone(),
        silent,
        article,
        short,
        like,
        repost,
    ];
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
            params![pds.identity.did, Kind::Post.collections()[0]],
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
    assert_eq!(account["counts"]["post"], 4);
    assert_eq!(account["counts"]["article"], 2);
    assert_eq!(account["counts"]["like"], 1);
    assert_eq!(account["counts"]["repost"], 1);
    assert_eq!(account["counts"]["media_missing"], 4);
    pds.blob_available.store(true, Ordering::Relaxed);
    pds.run(root).unwrap();
    assert_eq!(
        store::status(root).unwrap()["accounts"][0]["counts"]["media_missing"],
        0
    );
    let received: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM media WHERE state='received'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(received, 4);
    let (id,day,key): (String,String,String) = db.query_row("SELECT items.id,day,segment FROM items JOIN media ON media.item=items.id WHERE mime='text/vtt'",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
    let media_post =
        reader::segment(root, &day, &format!("{}{id}", landing::PREFIX), &key).unwrap();
    let caption = &media_post["attachments"][1];
    assert_eq!(caption["lang"], "en");
    assert_eq!(caption["state"], "ready");
    assert_eq!(
        caption["caption"],
        "[00:00:00.000 – 00:00:01.000] A sample caption"
    );

    let article_id = identity_key(&format!(
        "at://{}/site.standard.document/article",
        pds.identity.did
    ));
    let (article_day, article_segment): (String, String) = db
        .query_row(
            "SELECT day, segment FROM items WHERE id=?",
            [&article_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let article_dir = solstone_core_segment::SegmentDir::resolve(
        root,
        &article_day,
        &article_segment,
        &format!("{}{article_id}", landing::PREFIX),
    )
    .unwrap();
    let text = std::fs::read_to_string(article_dir.path().join(landing::PASSAGE)).unwrap();
    assert!(text.contains("https://example.org/orbits"));

    let count = || {
        db.query_row("SELECT COUNT(*) FROM items", [], |r| r.get::<_, i64>(0))
            .unwrap()
    };
    assert_eq!(count(), 8);
    if std::env::var_os("SOLSTONE_KEEP_BLUESKY_TEST_FIXTURE").is_some() {
        println!("synthetic journal fixture: {}", tmp.keep().display());
        return;
    }
    let item = identity_key(quoted["uri"].as_str().unwrap());
    let (day, key): (String, String) = db
        .query_row("SELECT day,segment FROM items WHERE id=?", [&item], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    let stream = format!("{}{item}", landing::PREFIX);
    let segment = solstone_core_segment::SegmentDir::resolve(root, &day, &key, &stream).unwrap();
    let before = reader::segment(root, &day, &stream, &key).unwrap();
    assert_eq!(before["attachments"][0]["alt"], "Transit at sunrise");
    assert_eq!(before["attachments"][1]["alt"], "The second observation");
    quoted["value"]["embed"] = json!({"$type":"app.bsky.embed.record","record":target});
    quoted["cid"] = json!("edited-gallery");
    *pds.head.lock().unwrap() = "gallery-edit".into();
    let mut rows = pds.pages.lock().unwrap();
    let current = rows.iter_mut().find(|r| r["uri"] == quoted["uri"]).unwrap();
    *current = quoted;
    drop(rows);
    pds.run(root).unwrap();
    let after = reader::segment(root, &day, &stream, &key).unwrap();
    assert!(after["attachments"].as_array().unwrap().is_empty());
    assert!(std::fs::read_dir(segment.path()).unwrap().all(|e| {
        let name = e.unwrap().file_name();
        !name.to_str().is_some_and(|n| {
            solstone_core_format::content::segment_items::parse_raw_attachment_name(n).is_some()
        })
    }));
    assert_eq!(count(), 8);
}

#[test]
fn an_attachment_that_fails_for_a_day_is_not_called_arriving_and_still_comes_in() {
    use std::sync::atomic::Ordering;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let pds = Pds::new("did:plc:unreachable");
    let mut post = pds.post("one", "first", "Low sun", "2026-12-08T18:10:00Z");
    post["value"]["embed"] = json!({"$type":"app.bsky.embed.images","images":[
        {"alt":"Low sun","image":blob(PHOTO, "image/png")}]});
    *pds.pages.lock().unwrap() = vec![post.clone()];
    let selection = Selection {
        kinds: [Kind::Post].into_iter().collect(),
        since: None,
        future_only: false,
    };
    store::confirm(root, &pds.identity, selection).unwrap();
    let counts = || {
        let counts = store::status(root).unwrap()["accounts"][0]["counts"].clone();
        ["media_pending", "media_failing", "media_missing"]
            .map(|field| counts[field].as_i64().unwrap())
    };
    let tries = || pds.blob_timeouts.lock().unwrap().len();
    assert_eq!(counts(), [0, 0, 0]);
    pds.blob_unreachable.store(true, Ordering::Relaxed);
    pds.run(root).unwrap();
    // The database as an earlier version left it, with a file tried just now.
    store::open(root)
        .unwrap()
        .execute("ALTER TABLE media DROP COLUMN failing_since", [])
        .unwrap();
    assert_eq!(counts(), [1, 0, 0]);
    let before = tries();
    pds.run(root).unwrap();
    assert_eq!(tries(), before + 1, "the next check asks for it");
    assert_eq!(counts(), [1, 0, 0]);

    let shown = || {
        let id = identity_key(post["uri"].as_str().unwrap());
        let (day, key) = item_coord(root, &id);
        reader::segment(root, &day, &format!("{}{id}", landing::PREFIX), &key).unwrap()
            ["attachments"][0]["state"]
            .clone()
    };
    assert_eq!(shown(), "pending");

    let a_day_passes = || {
        store::open(root)
            .unwrap()
            .execute(
                "UPDATE media SET failing_since=failing_since-90000,last_try=last_try-90000",
                [],
            )
            .unwrap();
    };
    a_day_passes();
    assert_eq!(counts(), [1, 0, 0], "it takes a second failure to say so");
    pds.run(root).unwrap();
    assert_eq!(counts(), [0, 1, 0]);
    assert_eq!(shown(), "missing");

    // From then on it is asked for once a day.
    let before = tries();
    pds.run(root).unwrap();
    assert_eq!(tries(), before);
    a_day_passes();
    pds.blob_unreachable.store(false, Ordering::Relaxed);
    pds.blob_available.store(true, Ordering::Relaxed);
    pds.run(root).unwrap();
    assert_eq!(tries(), before + 1);
    assert_eq!(counts(), [0, 0, 0]);
    assert_eq!(shown(), "pending", "it is here, and waits to be read");
}

#[test]
fn one_check_asks_for_every_attachment_and_gives_a_large_one_longer() {
    use std::sync::atomic::Ordering;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let pds = Pds::new("did:plc:manypictures");
    let mut rows = Vec::new();
    for n in 0..70 {
        let mut post = pds.post(
            &format!("p{n}"),
            &format!("v{n}"),
            "Low sun",
            &format!("2026-12-08T18:{:02}:{:02}Z", n / 60, n % 60),
        );
        post["value"]["embed"] = json!({"$type":"app.bsky.embed.images","images":[
            {"alt":"Low sun","image":blob(PHOTO, "image/png")}]});
        rows.push(post);
    }
    rows[0]["value"]["embed"]["images"][0]["image"]["size"] = json!(90_000_000);
    *pds.pages.lock().unwrap() = rows;
    let selection = Selection {
        kinds: [Kind::Post].into_iter().collect(),
        since: None,
        future_only: false,
    };
    store::confirm(root, &pds.identity, selection).unwrap();
    pds.blob_unreachable.store(true, Ordering::Relaxed);
    pds.run(root).unwrap();
    let mut timeouts = pds.blob_timeouts.lock().unwrap().clone();
    timeouts.sort();
    assert_eq!(timeouts.len(), 70);
    assert!(timeouts[69] >= timeouts[0] + std::time::Duration::from_secs(60));
}

#[test]
fn future_selection_widens_across_collections_and_follows_the_proved_did() {
    let journal = tempfile::tempdir().unwrap();
    let root = journal.path();
    let mut pds = Pds::new("did:plc:publisher");
    let did = pds.identity.did.clone();
    let choice = Selection {
        kinds: [Kind::Post, Kind::Article].into_iter().collect(),
        future_only: true,
        since: None,
    };
    store::confirm(root, &pds.identity, choice).unwrap();
    pds.run(root).unwrap();
    solstone_core_journal_config_write::mutate_journal_config(root, Default::default(), |config| {
        config.insert("processing".to_string(), json!({"backfill_paused":true}));
        solstone_core_journal_config_write::JournalConfigMutation {
            changed: true,
            value: (),
        }
    })
    .unwrap();
    let date = jiff::Timestamp::now().to_string();
    let article = json!({"uri":format!("at://{did}/site.standard.document/shared"),"cid":"article-v1","value":{"$type":"site.standard.document","title":"Transit report","textContent":"An independent measurement","publishedAt":date}});
    let old = pds.post(
        "shared",
        "post-v1",
        "From the archive",
        "2020-02-11T02:03:04Z",
    );
    let like = json!({"uri":format!("at://{did}/app.bsky.feed.like/shared"),"cid":"like-v1","value":{"$type":"app.bsky.feed.like","createdAt":date,"subject":{"uri":old["uri"],"cid":"post-v1"}}});
    *pds.pages.lock().unwrap() = vec![article.clone(), old.clone(), like];
    *pds.head.lock().unwrap() = "new".into();
    pds.run(root).unwrap();
    let account = || store::status(root).unwrap()["accounts"][0].clone();
    assert_eq!(account()["counts"]["article"], 1);
    assert_eq!(account()["counts"]["post"], 0);
    assert_eq!(account()["counts"]["like"], 0);
    store::select(
        root,
        &did,
        Selection {
            kinds: Kind::ALL.into_iter().collect(),
            since: None,
            future_only: false,
        },
    )
    .unwrap();
    pds.identity.handle = Some("renamed.example".into());
    pds.identity.pds = "https://new.example".into();
    pds.run(root).unwrap();
    pds.run(root).unwrap();
    let a = account();
    assert_eq!(a["did"], did);
    assert_eq!(a["handle"], "renamed.example");
    assert_eq!(a["pds"], "https://new.example");
    assert_eq!(a["counts"]["post"], 1);
    assert_eq!(a["counts"]["article"], 1);
    assert_eq!(a["counts"]["like"], 1);
    let mut invalid = old.clone();
    invalid["uri"] = json!(format!("at://{did}/app.bsky.feed.post/unreadable"));
    invalid["value"]["createdAt"] = json!("unknown");
    pds.pages.lock().unwrap().push(invalid);
    *pds.head.lock().unwrap() = "partial".into();
    pds.run(root).unwrap();
    assert_eq!(account()["phase"], "partial");
    assert_eq!(account()["counts"]["unreadable"], 1);
    store::select(
        root,
        &did,
        Selection {
            kinds: [Kind::Article].into_iter().collect(),
            since: None,
            future_only: false,
        },
    )
    .unwrap();
    pds.run(root).unwrap();
    assert_eq!(account()["counts"]["unreadable"], 0);
    assert_eq!(account()["phase"], "current");
    store::select(
        root,
        &did,
        Selection {
            kinds: Kind::ALL.into_iter().collect(),
            since: None,
            future_only: false,
        },
    )
    .unwrap();
    let new = pds.post("after", "v1", "Arrived after disconnect", &date);
    pds.pages.lock().unwrap().insert(0, new);
    *pds.head.lock().unwrap() = "disconnect".into();
    *pds.disconnect_on_page.lock().unwrap() = Some(root.into());
    assert_eq!(pds.run(root), Err(Error::Changed));
    let a = account();
    assert_eq!(a["phase"], "disconnected");
    assert_eq!(a["counts"]["post"], 1);
}

fn utc_journal() -> tempfile::TempDir {
    let journal = tempfile::tempdir().unwrap();
    solstone_core_journal_config_write::mutate_journal_config(
        journal.path(),
        Default::default(),
        |config| {
            config.insert("identity".to_string(), json!({"timezone": "UTC"}));
            solstone_core_journal_config_write::JournalConfigMutation {
                changed: true,
                value: (),
            }
        },
    )
    .unwrap();
    journal
}

fn stream_health_generation(root: &Path, day: &str) -> u64 {
    match solstone_core_journal_io::read_health_marker(
        root,
        day,
        solstone_core_journal_io::HealthMarkerKind::Stream,
    )
    .unwrap()
    {
        solstone_core_journal_io::HealthMarkerState::Versioned { marker, .. } => marker.generation,
        _ => 0,
    }
}

fn seed_single_post(root: &Path, did: &str, key: &str, date: &str) -> (Pds, Value, String, String) {
    let pds = Pds::new(did);
    let selection = Selection {
        kinds: [Kind::Post].into_iter().collect(),
        since: None,
        future_only: false,
    };
    store::confirm(root, &pds.identity, selection).unwrap();
    let row = pds.post(key, "v1", "initial text", date);
    *pds.pages.lock().unwrap() = vec![row.clone()];
    pds.run(root).unwrap();
    let id = identity_key(row["uri"].as_str().unwrap());
    let stream = format!("{}{id}", landing::PREFIX);
    (pds, row, id, stream)
}

fn item_coord(root: &Path, id: &str) -> (String, String) {
    let db = store::open(root).unwrap();
    db.query_row("SELECT day, segment FROM items WHERE id=?", [id], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })
    .unwrap()
}

#[test]
fn relocation_recovery_repairs_stale_tail_and_restamps_events() {
    let journal = utc_journal();
    let root = journal.path();
    let (pds, mut row, id, stream) =
        seed_single_post(root, "did:plc:alice", "post1", "2026-05-01T12:00:00Z");
    let (old_day, old_segment) = item_coord(root, &id);
    let old_dir =
        solstone_core_segment::SegmentDir::resolve(root, &old_day, &old_segment, &stream).unwrap();
    let dest_day = "20260503";
    let dest_segment = "120000_1";
    let dest_dir =
        solstone_core_segment::SegmentDir::resolve(root, dest_day, dest_segment, &stream).unwrap();

    // Simulate a crash immediately after directory move: old moved to dest with
    // stale events.jsonl while streams/<stream>.json and SQLite items still point
    // at (old_day, old_segment, seq = 1).
    std::fs::write(
        old_dir.path().join("events.jsonl"),
        format!("{{\"day\":\"{old_day}\",\"segment\":\"{old_segment}\",\"event\":\"sense\"}}\n"),
    )
    .unwrap();
    std::fs::create_dir_all(dest_dir.path().parent().unwrap()).unwrap();
    std::fs::rename(old_dir.path(), dest_dir.path()).unwrap();

    row["cid"] = json!("v2");
    row["value"]["text"] = json!("edited after move");
    row["value"]["createdAt"] = json!("2026-05-03T12:00:00Z");
    *pds.head.lock().unwrap() = "second".into();
    *pds.pages.lock().unwrap() = vec![row];

    pds.run(root).unwrap();

    assert_eq!(
        item_coord(root, &id),
        (dest_day.to_string(), dest_segment.to_string())
    );
    let state: Value = serde_json::from_slice(
        &std::fs::read(root.join("streams").join(format!("{stream}.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(state["last_day"], dest_day);
    assert_eq!(state["last_segment"], dest_segment);
    assert_eq!(state["seq"], 1);
    let events = std::fs::read_to_string(dest_dir.path().join("events.jsonl")).unwrap();
    assert!(events.contains(&format!("\"day\":\"{dest_day}\"")));
    assert!(events.contains(&format!("\"segment\":\"{dest_segment}\"")));
}

#[test]
fn a_post_with_an_offloaded_video_keeps_its_place_until_the_video_is_back() {
    let journal = utc_journal();
    let root = journal.path();
    let (pds, mut row, id, stream) =
        seed_single_post(root, "did:plc:alice", "post1", "2026-05-01T12:00:00Z");
    let old = item_coord(root, &id);
    let ledger = solstone_core_retention::archive_catalog::ledger_path(root, &old.0);
    std::fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    let archived = json!({"event_kind":"offload","time":1,"day":old.0,"stream":stream,
        "segment":old.1,"snapshot_id":"snapshot","files":[{"name":format!("social_{id}_screen.mp4"),
        "bytes":7,"sha256":"a".repeat(64)}]});
    std::fs::write(&ledger, format!("{archived}\n")).unwrap();

    row["cid"] = json!("v2");
    row["value"]["text"] = json!("edited with a later date");
    row["value"]["createdAt"] = json!("2026-05-03T12:00:00Z");
    let other = pds.post("post2", "v1", "another post", "2026-05-02T12:00:00Z");
    let other_id = identity_key(other["uri"].as_str().unwrap());
    *pds.head.lock().unwrap() = "second".into();
    *pds.pages.lock().unwrap() = vec![row, other];
    pds.run(root).unwrap();
    assert_eq!(item_coord(root, &id), old);
    let db = store::open(root).unwrap();
    let removed: bool = db
        .query_row("SELECT removed FROM items WHERE id=?", [&id], |r| r.get(0))
        .unwrap();
    assert!(!removed);
    assert!(!root.join("chronicle").join("20260503").exists());
    // The rest of the account still comes in.
    assert_eq!(item_coord(root, &other_id).0, "20260502");

    let restored = json!({"event_kind":"restore","time":2,"day":old.0,"stream":stream,
        "segment":old.1});
    std::fs::write(&ledger, format!("{archived}\n{restored}\n")).unwrap();
    *pds.head.lock().unwrap() = "third".into();
    pds.run(root).unwrap();
    assert_eq!(item_coord(root, &id).0, "20260503");
}

#[test]
fn relocation_events_failure_rolls_back_enqueues_move_and_recovers_on_retry() {
    use solstone_core_indexer_store::todo::{DrainOptions, drain, inspect};

    // Part 1: move-branch events.jsonl failure rolls back items, still enqueues
    // search and bumps mutated day health markers, keeps failing while the
    // obstacle persists, and converges once cleared.
    let journal = utc_journal();
    let root = journal.path();
    let (pds, mut row, id, stream) =
        seed_single_post(root, "did:plc:alice", "events1", "2026-05-01T12:00:00Z");
    let (old_day, old_segment) = item_coord(root, &id);
    let old_dir =
        solstone_core_segment::SegmentDir::resolve(root, &old_day, &old_segment, &stream).unwrap();
    let dest_day = "20260503";
    let dest_segment = "120000_1";
    let dest_dir =
        solstone_core_segment::SegmentDir::resolve(root, dest_day, dest_segment, &stream).unwrap();
    let old_key = format!("{old_day}/{stream}/{old_segment}");
    let dest_key = format!("{dest_day}/{stream}/{dest_segment}");

    drain(
        root,
        DrainOptions {
            force: true,
            ..Default::default()
        },
    )
    .unwrap();
    let old_gen_before = stream_health_generation(root, &old_day);
    let dest_gen_before = stream_health_generation(root, dest_day);

    // A directory at events.jsonl causes read/rewrite failure on both Unix and Windows.
    std::fs::create_dir(old_dir.path().join("events.jsonl")).unwrap();

    row["cid"] = json!("v2");
    row["value"]["text"] = json!("moved with blocked events");
    row["value"]["createdAt"] = json!("2026-05-03T12:00:00Z");
    *pds.head.lock().unwrap() = "second".into();
    *pds.pages.lock().unwrap() = vec![row];

    // Attempt 1: directory moves, events rewrite fails -> Error::Storage, items stays on old_day.
    assert_eq!(pds.run(root), Err(Error::Storage));
    assert!(!old_dir.path().exists());
    assert!(dest_dir.path().is_dir());
    assert_eq!(
        item_coord(root, &id),
        (old_day.clone(), old_segment.clone())
    );
    let pending = inspect(root).unwrap();
    assert!(
        pending.keys.contains(&old_key),
        "old path queued: {:?}",
        pending.keys
    );
    assert!(
        pending.keys.contains(&dest_key),
        "dest path queued: {:?}",
        pending.keys
    );
    assert!(stream_health_generation(root, &old_day) > old_gen_before);
    assert!(stream_health_generation(root, dest_day) > dest_gen_before);

    // Attempt 2: obstacle still present at dest/events.jsonl -> still fails closed.
    assert_eq!(pds.run(root), Err(Error::Storage));
    assert_eq!(
        item_coord(root, &id),
        (old_day.clone(), old_segment.clone())
    );

    // Clear obstacle and leave a valid stale events.jsonl for Attempt 3 to restamp.
    std::fs::remove_dir(dest_dir.path().join("events.jsonl")).unwrap();
    std::fs::write(
        dest_dir.path().join("events.jsonl"),
        format!("{{\"day\":\"{old_day}\",\"segment\":\"{old_segment}\",\"event\":\"sense\"}}\n"),
    )
    .unwrap();

    // Attempt 3: succeeds, restamps events.jsonl, commits items.
    pds.run(root).unwrap();
    assert_eq!(
        item_coord(root, &id),
        (dest_day.to_string(), dest_segment.to_string())
    );
    let events = std::fs::read_to_string(dest_dir.path().join("events.jsonl")).unwrap();
    assert!(events.contains(&format!("\"day\":\"{dest_day}\"")));
    assert!(events.contains(&format!("\"segment\":\"{dest_segment}\"")));

    // Part 2: simulated crash right after move_directory (no prior enqueue or
    // health bump, stale stream record) where recovery hits an events obstacle
    // must STILL repair the stale stream tail, enqueue [old, dest], and bump
    // both days' stream health markers before returning Err(Error::Storage).
    let journal2 = utc_journal();
    let root2 = journal2.path();
    let (pds2, mut row2, id2, stream2) =
        seed_single_post(root2, "did:plc:bob", "events2", "2026-05-01T12:00:00Z");
    let (old_day2, old_segment2) = item_coord(root2, &id2);
    let old_dir2 =
        solstone_core_segment::SegmentDir::resolve(root2, &old_day2, &old_segment2, &stream2)
            .unwrap();
    let dest_dir2 =
        solstone_core_segment::SegmentDir::resolve(root2, dest_day, dest_segment, &stream2)
            .unwrap();
    let old_key2 = format!("{old_day2}/{stream2}/{old_segment2}");
    let dest_key2 = format!("{dest_day}/{stream2}/{dest_segment}");

    drain(
        root2,
        DrainOptions {
            force: true,
            ..Default::default()
        },
    )
    .unwrap();
    let old_gen2_before = stream_health_generation(root2, &old_day2);
    let dest_gen2_before = stream_health_generation(root2, dest_day);

    std::fs::create_dir(old_dir2.path().join("events.jsonl")).unwrap();
    std::fs::create_dir_all(dest_dir2.path().parent().unwrap()).unwrap();
    std::fs::rename(old_dir2.path(), dest_dir2.path()).unwrap();

    row2["cid"] = json!("v2");
    row2["value"]["createdAt"] = json!("2026-05-03T12:00:00Z");
    *pds2.head.lock().unwrap() = "second".into();
    *pds2.pages.lock().unwrap() = vec![row2];

    assert_eq!(pds2.run(root2), Err(Error::Storage));
    assert_eq!(
        item_coord(root2, &id2),
        (old_day2.clone(), old_segment2.clone())
    );
    let state2: Value = serde_json::from_slice(
        &std::fs::read(root2.join("streams").join(format!("{stream2}.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(state2["last_day"], dest_day);
    assert_eq!(state2["last_segment"], dest_segment);
    let pending2 = inspect(root2).unwrap();
    assert!(
        pending2.keys.contains(&old_key2),
        "old path queued: {:?}",
        pending2.keys
    );
    assert!(
        pending2.keys.contains(&dest_key2),
        "dest path queued: {:?}",
        pending2.keys
    );
    assert!(stream_health_generation(root2, &old_day2) > old_gen2_before);
    assert!(stream_health_generation(root2, dest_day) > dest_gen2_before);
}

#[test]
fn relocation_rejects_ahead_or_malformed_stream_record_on_move_and_recovery() {
    use solstone_core_indexer_store::todo::{DrainOptions, drain, inspect};

    let journal = utc_journal();
    let root = journal.path();
    let (pds, mut row, id, stream) =
        seed_single_post(root, "did:plc:alice", "ahead", "2026-05-01T12:00:00Z");
    let (old_day, old_segment) = item_coord(root, &id);
    let dest_day = "20260503";
    let dest_segment = "120000_1";
    let old_key = format!("{old_day}/{stream}/{old_segment}");
    let dest_key = format!("{dest_day}/{stream}/{dest_segment}");
    let record_path = root.join("streams").join(format!("{stream}.json"));

    // Bump streams/<stream>.json to seq = 2 while segment stream.json has seq = 1.
    let mut record: Value = serde_json::from_slice(&std::fs::read(&record_path).unwrap()).unwrap();
    record["seq"] = json!(2);
    std::fs::write(&record_path, serde_json::to_vec(&record).unwrap()).unwrap();

    row["cid"] = json!("v2");
    row["value"]["createdAt"] = json!("2026-05-03T12:00:00Z");
    *pds.head.lock().unwrap() = "second".into();
    *pds.pages.lock().unwrap() = vec![row];

    // Attempt 1 (move branch): RecordAhead must fail instead of being masked by publish().
    assert_eq!(pds.run(root), Err(Error::Storage));
    assert_eq!(
        item_coord(root, &id),
        (old_day.clone(), old_segment.clone())
    );

    // Clear queue & sample health markers before Attempt 2 (recovery branch).
    drain(
        root,
        DrainOptions {
            force: true,
            ..Default::default()
        },
    )
    .unwrap();
    let old_gen_before = stream_health_generation(root, &old_day);
    let dest_gen_before = stream_health_generation(root, dest_day);

    // Attempt 2 (recovery branch, still RecordAhead): must fail, enqueue [old, dest],
    // bump both health markers, and keep items uncommitted.
    assert_eq!(pds.run(root), Err(Error::Storage));
    assert_eq!(
        item_coord(root, &id),
        (old_day.clone(), old_segment.clone())
    );
    let pending = inspect(root).unwrap();
    assert!(
        pending.keys.contains(&old_key),
        "old path queued: {:?}",
        pending.keys
    );
    assert!(
        pending.keys.contains(&dest_key),
        "dest path queued: {:?}",
        pending.keys
    );
    assert!(stream_health_generation(root, &old_day) > old_gen_before);
    assert!(stream_health_generation(root, dest_day) > dest_gen_before);

    // Attempt 3 (recovery branch, malformed stream record): must also fail closed.
    std::fs::write(&record_path, b"{not json").unwrap();
    assert_eq!(pds.run(root), Err(Error::Storage));
    assert_eq!(item_coord(root, &id), (old_day, old_segment));
}

#[test]
fn relocation_validates_marker_before_mutating_and_respects_owner_deleted_dest() {
    // Subcase A: invalid old/stream.json (seq = 0 and mismatched stream) fails
    // without moving old.
    let journal = utc_journal();
    let root = journal.path();
    let (pds, mut row, id, stream) =
        seed_single_post(root, "did:plc:alice", "marker1", "2026-05-01T12:00:00Z");
    let (old_day, old_segment) = item_coord(root, &id);
    let old_dir =
        solstone_core_segment::SegmentDir::resolve(root, &old_day, &old_segment, &stream).unwrap();
    let dest_day = "20260503";
    let dest_segment = "120000_1";
    let dest_dir =
        solstone_core_segment::SegmentDir::resolve(root, dest_day, dest_segment, &stream).unwrap();

    row["cid"] = json!("v2");
    row["value"]["createdAt"] = json!("2026-05-03T12:00:00Z");
    *pds.head.lock().unwrap() = "second".into();
    *pds.pages.lock().unwrap() = vec![row.clone()];

    for bad_marker in [
        json!({"stream": &stream, "seq": 0}),
        json!({"stream": "import.bluesky.other", "seq": 1}),
    ] {
        std::fs::write(
            old_dir.path().join("stream.json"),
            serde_json::to_vec(&bad_marker).unwrap(),
        )
        .unwrap();
        assert_eq!(pds.run(root), Err(Error::Storage));
        assert!(old_dir.path().is_dir(), "old directory must remain unmoved");
        assert!(!dest_dir.path().exists());
    }

    // Subcase B: invalid dest/stream.json on post-move recovery fails WITHOUT
    // modifying stale dest/events.jsonl and leaves items uncommitted.
    let stale_events =
        format!("{{\"day\":\"{old_day}\",\"segment\":\"{old_segment}\",\"event\":\"sense\"}}\n");
    std::fs::write(old_dir.path().join("events.jsonl"), &stale_events).unwrap();
    std::fs::create_dir_all(dest_dir.path().parent().unwrap()).unwrap();
    std::fs::rename(old_dir.path(), dest_dir.path()).unwrap();

    for bad_marker in [
        json!({"stream": &stream, "seq": 0}),
        json!({"stream": "import.bluesky.other", "seq": 1}),
    ] {
        std::fs::write(
            dest_dir.path().join("stream.json"),
            serde_json::to_vec(&bad_marker).unwrap(),
        )
        .unwrap();
        assert_eq!(pds.run(root), Err(Error::Storage));
        assert_eq!(
            std::fs::read_to_string(dest_dir.path().join("events.jsonl")).unwrap(),
            stale_events,
            "invalid marker must fail before mutating events.jsonl"
        );
        assert_eq!(
            item_coord(root, &id),
            (old_day.clone(), old_segment.clone())
        );
    }

    // Subcase C: owner-deleted destination while old is live returns Ok(()),
    // leaves old unmoved, keeps account phase "current", and keeps upstream_state "live".
    let journal2 = utc_journal();
    let root2 = journal2.path();
    let (pds2, mut row2, id2, stream2) =
        seed_single_post(root2, "did:plc:carol", "del1", "2026-05-01T12:00:00Z");
    let (old_day2, old_segment2) = item_coord(root2, &id2);
    let old_dir2 =
        solstone_core_segment::SegmentDir::resolve(root2, &old_day2, &old_segment2, &stream2)
            .unwrap();
    let dest_dir2 =
        solstone_core_segment::SegmentDir::resolve(root2, dest_day, dest_segment, &stream2)
            .unwrap();
    std::fs::create_dir_all(dest_dir2.path()).unwrap();
    std::fs::write(
        dest_dir2.path().join("tombstone.json"),
        b"{\"deleted\":true}",
    )
    .unwrap();

    row2["cid"] = json!("v2");
    row2["value"]["createdAt"] = json!("2026-05-03T12:00:00Z");
    *pds2.head.lock().unwrap() = "second".into();
    *pds2.pages.lock().unwrap() = vec![row2.clone()];

    pds2.run(root2).unwrap();
    assert!(old_dir2.path().is_dir());
    assert_eq!(
        item_coord(root2, &id2),
        (old_day2.clone(), old_segment2.clone())
    );
    assert_eq!(
        store::status(root2).unwrap()["accounts"][0]["phase"],
        "current"
    );
    assert_eq!(
        reader::segment(root2, &old_day2, &stream2, &old_segment2).unwrap()["upstream_state"],
        "live"
    );

    // Subcase D: owner-deleted destination on post-move recovery returns Ok(())
    // without modifying dest/events.jsonl.
    let stale_events2 =
        format!("{{\"day\":\"{old_day2}\",\"segment\":\"{old_segment2}\",\"event\":\"sense\"}}\n");
    std::fs::remove_dir_all(dest_dir2.path()).unwrap();
    std::fs::write(old_dir2.path().join("events.jsonl"), &stale_events2).unwrap();
    std::fs::create_dir_all(dest_dir2.path().parent().unwrap()).unwrap();
    std::fs::rename(old_dir2.path(), dest_dir2.path()).unwrap();
    std::fs::write(
        dest_dir2.path().join("tombstone.json"),
        b"{\"deleted\":true}",
    )
    .unwrap();

    *pds2.head.lock().unwrap() = "third".into();
    *pds2.pages.lock().unwrap() = vec![row2];

    pds2.run(root2).unwrap();
    assert_eq!(
        std::fs::read_to_string(dest_dir2.path().join("events.jsonl")).unwrap(),
        stale_events2
    );
}

#[test]
fn owner_preview_reads_settled_thumbnail_from_resolved_segment() {
    use std::sync::atomic::Ordering;

    let journal = utc_journal();
    let root = journal.path();
    let pds = Pds::new("did:plc:preview");
    pds.blob_available.store(true, Ordering::Relaxed);
    let mut post = pds.post("img1", "v1", "Photo post", "2026-05-01T12:00:00Z");
    post["value"]["embed"] = json!({
        "$type": "app.bsky.embed.images",
        "images": [{"alt": "Sample", "image": blob(PHOTO, "image/png")}]
    });
    *pds.pages.lock().unwrap() = vec![post.clone()];
    store::confirm(
        root,
        &pds.identity,
        Selection {
            kinds: [Kind::Post].into_iter().collect(),
            since: None,
            future_only: false,
        },
    )
    .unwrap();
    pds.run(root).unwrap();

    let id = identity_key(post["uri"].as_str().unwrap());
    let media_id = identity_key(&format!(
        "{}#{}",
        post["uri"].as_str().unwrap(),
        blob_cid(PHOTO)
    ));
    let (day, segment) = item_coord(root, &id);
    let stream = format!("{}{id}", landing::PREFIX);
    let dir = solstone_core_segment::SegmentDir::resolve(root, &day, &segment, &stream).unwrap();
    let item_dir = dir.path().join("items").join(&media_id);
    std::fs::create_dir_all(&item_dir).unwrap();
    std::fs::write(item_dir.join("image_transcript.md"), "A sample image").unwrap();
    let preview_bytes = vec![0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10];
    std::fs::write(item_dir.join("preview.jpg"), &preview_bytes).unwrap();

    assert_eq!(
        super::super::media::owner_preview(root, &media_id),
        Some(preview_bytes.clone())
    );
    let pending = solstone_core_indexer_store::todo::inspect(root).unwrap();
    assert!(
        pending
            .keys
            .contains(&format!("{day}/{stream}/{segment}/{}", landing::PASSAGE)),
        "non-relocating publish must enqueue search hint across root spellings: {:?}",
        pending.keys
    );

    #[cfg(unix)]
    {
        let alias_holder = tempfile::tempdir().unwrap();
        let alias = alias_holder.path().join("journal-alias");
        std::os::unix::fs::symlink(root, &alias).unwrap();
        let resolved_via_alias =
            solstone_core_segment::SegmentDir::resolve(&alias, &day, &segment, &stream).unwrap();
        assert!(!resolved_via_alias.path().starts_with(&alias));
        assert_eq!(
            super::super::media::owner_preview(&alias, &media_id),
            Some(preview_bytes)
        );
        assert!(reader::segment(&alias, &day, &stream, &segment).is_some());
        assert!(
            solstone_core_indexer_store::scan::publication_path_is_indexable(
                &alias,
                &resolved_via_alias.path().join(landing::PASSAGE),
            )
        );
    }
}

#[test]
fn legacy_transient_host_faults_heal_to_retrying_while_storage_stays_attention() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let identity = ResolvedIdentity {
        did: "did:plc:healtest".into(),
        handle: Some("heal.bsky.social".into()),
        pds: "https://pds.example".into(),
    };
    let selection = Selection {
        kinds: [Kind::Post].into_iter().collect(),
        since: None,
        future_only: false,
    };
    store::confirm(root, &identity, selection).unwrap();
    let db = store::open(root).unwrap();

    for legacy_code in ["host_migration_failed", "unreadable_records"] {
        db.execute(
            "UPDATE accounts SET phase='needs_attention', error=? WHERE did=?",
            rusqlite::params![legacy_code, identity.did],
        )
        .unwrap();
        let snap = store::status(root).unwrap();
        let acct = &snap["accounts"][0];
        assert_eq!(acct["phase"], "retrying");
        assert_eq!(acct["state"], "on");
        assert!(matches!(
            store::catalog(root).unwrap(),
            store::CatalogState::Connected
        ));
    }

    db.execute(
        "UPDATE accounts SET phase='needs_attention', error='storage' WHERE did=?",
        rusqlite::params![identity.did],
    )
    .unwrap();
    let storage_snap = store::status(root).unwrap();
    assert_eq!(storage_snap["accounts"][0]["phase"], "needs_attention");
    assert_eq!(storage_snap["accounts"][0]["state"], "needs_attention");
    assert!(matches!(
        store::catalog(root).unwrap(),
        store::CatalogState::Attention
    ));
}

#[test]
fn reconcile_coalesces_drain_across_posts_and_media_and_handles_partial_and_empty_runs() {
    use crate::publish::{
        CreatedSegment, NativePublicationOperations, PublicationOperations, QueueFileOutcome,
    };
    use solstone_core_segment::{StreamAdvance, UnboundStreamAdvanceError};
    use std::sync::atomic::Ordering;

    struct RecordingOps {
        drains: Mutex<Vec<String>>,
    }
    impl PublicationOperations for RecordingOps {
        fn advance_stream(
            &self,
            journal: &Path,
            segment: &CreatedSegment,
        ) -> std::result::Result<StreamAdvance, UnboundStreamAdvanceError> {
            NativePublicationOperations.advance_stream(journal, segment)
        }
        fn enqueue_path(
            &self,
            journal: &Path,
            path: &Path,
        ) -> std::result::Result<QueueFileOutcome, String> {
            NativePublicationOperations.enqueue_path(journal, path)
        }
        fn touch_stream_health_marker(
            &self,
            journal: &Path,
            day: &str,
        ) -> std::result::Result<(), String> {
            NativePublicationOperations.touch_stream_health_marker(journal, day)
        }
        fn touch_body_marker(&self, journal: &Path, day: &str) -> std::result::Result<(), String> {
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

    let journal = utc_journal();
    let root = journal.path();
    let pds = Pds::new("did:plc:coalesce");
    let selection = Selection {
        kinds: [Kind::Post].into_iter().collect(),
        since: None,
        future_only: false,
    };
    store::confirm(root, &pds.identity, selection.clone()).unwrap();

    let mut post_with_media = pds.post("p1", "c1", "First post", "2026-12-08T12:00:00Z");
    post_with_media["value"]["embed"] = json!({
        "$type": "app.bsky.embed.images",
        "images": [
            {"alt": "One", "image": blob(PHOTO, "image/png")},
            {"alt": "Two", "image": blob(SECOND_PHOTO, "image/png")}
        ]
    });
    let post2 = pds.post("p2", "c2", "Second post", "2026-12-10T12:00:00Z");
    let post3 = pds.post("p3", "c3", "Third post", "2026-12-09T12:00:00Z");
    *pds.pages.lock().unwrap() = vec![post_with_media, post2, post3];
    pds.blob_available.store(true, Ordering::Relaxed);

    let run_recording = |ops: &RecordingOps| -> Result<()> {
        let mut db = store::open(root)?;
        let (generation, selection) = store::current(&db, &pds.identity.did)?;
        reconcile_with_operations(
            root,
            &mut db,
            &Repository {
                http: &pds,
                identity: &pds.identity,
            },
            generation,
            &selection,
            ops,
        )
    };

    // 1. Mid-sync throttle error after page 1 publishes 1 post still flushes 1 drain via Drop,
    // before media::fetch runs.
    pds.throttle_older.store(true, Ordering::Relaxed);
    let partial_ops = RecordingOps {
        drains: Mutex::new(Vec::new()),
    };
    assert_eq!(run_recording(&partial_ops), Err(Error::Limited));
    assert_eq!(*partial_ops.drains.lock().unwrap(), ["20261208"]);
    let count_received = || -> i64 {
        store::open(root)
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM media WHERE state='received'",
                [],
                |r| r.get(0),
            )
            .unwrap()
    };
    assert_eq!(count_received(), 0);

    // 2. Remaining 2 posts + 2 images publish in one sync and coalesce to exactly 1 drain (max day).
    let full_ops = RecordingOps {
        drains: Mutex::new(Vec::new()),
    };
    run_recording(&full_ops).unwrap();
    assert_eq!(*full_ops.drains.lock().unwrap(), ["20261210"]);
    assert_eq!(count_received(), 2);

    // 3. Media-only fetch pass routes through deferred ops independently of post landing.
    let mut deferred_media_post = pds.post("p4", "c4", "Fourth post", "2026-12-07T12:00:00Z");
    deferred_media_post["value"]["embed"] = json!({
        "$type": "app.bsky.embed.images",
        "images": [
            {"alt": "Three", "image": blob(PHOTO, "image/png")}
        ]
    });
    pds.pages.lock().unwrap().insert(0, deferred_media_post);
    *pds.head.lock().unwrap() = "head-2".into();
    pds.blob_available.store(false, Ordering::Relaxed);
    let post_only_ops = RecordingOps {
        drains: Mutex::new(Vec::new()),
    };
    run_recording(&post_only_ops).unwrap();
    assert_eq!(*post_only_ops.drains.lock().unwrap(), ["20261207"]);
    assert_eq!(count_received(), 2);

    pds.blob_available.store(true, Ordering::Relaxed);
    let media_only_ops = RecordingOps {
        drains: Mutex::new(Vec::new()),
    };
    run_recording(&media_only_ops).unwrap();
    assert_eq!(*media_only_ops.drains.lock().unwrap(), ["20261207"]);
    assert_eq!(count_received(), 3);

    // 4. Re-sync with zero new items or pending media emits zero drains.
    let noop_ops = RecordingOps {
        drains: Mutex::new(Vec::new()),
    };
    run_recording(&noop_ops).unwrap();
    assert!(noop_ops.drains.lock().unwrap().is_empty());
}

#[test]
fn whitewind_multi_collection_sync_migration_coexistence_visibility_and_permissions() {
    use super::super::repository::{STANDARD_DOCUMENT_COLLECTION, WHITEWIND_ENTRY_COLLECTION};
    use solstone_core_format::content::AdmittedCategory;
    use solstone_core_format::content::kinds::{agent_indexed_permission, segment_file_permission};
    use solstone_core_removals::{Action, Surface, Unit};

    let journal = utc_journal();
    let root = journal.path();
    let pds = Pds::new("did:plc:writer01");
    let did = pds.identity.did.clone();
    *pds.describe_collections.lock().unwrap() = vec![
        STANDARD_DOCUMENT_COLLECTION.into(),
        WHITEWIND_ENTRY_COLLECTION.into(),
        "app.bsky.graph.follow".into(),
    ];

    let std_uri = format!("at://{did}/{STANDARD_DOCUMENT_COLLECTION}/sharedkey1");
    let ww_shared_uri = format!("at://{did}/{WHITEWIND_ENTRY_COLLECTION}/sharedkey1");
    let ww_tid_uri = format!("at://{did}/{WHITEWIND_ENTRY_COLLECTION}/3n464genj2222");
    let ww_url_uri = format!("at://{did}/{WHITEWIND_ENTRY_COLLECTION}/unlisted1");
    let ww_author_uri = format!("at://{did}/{WHITEWIND_ENTRY_COLLECTION}/author1");
    let ww_pub_draft_uri = format!("at://{did}/{WHITEWIND_ENTRY_COLLECTION}/pubdraft1");
    let ww_draft_uri = format!("at://{did}/{WHITEWIND_ENTRY_COLLECTION}/draft1");

    let std_row = json!({
        "uri": std_uri,
        "cid": "cid-std-1",
        "value": {
            "$type": STANDARD_DOCUMENT_COLLECTION,
            "title": "Standard Note",
            "textContent": "Body in Standard.site",
            "publishedAt": "2026-12-08T12:00:00Z"
        }
    });
    let mut ww_shared_row = json!({
        "uri": ww_shared_uri,
        "cid": "cid-ww-1",
        "value": {
            "$type": WHITEWIND_ENTRY_COLLECTION,
            "title": "WhiteWind Note",
            "content": "Initial WhiteWind body",
            "createdAt": "2026-12-08T13:00:00Z",
            "visibility": "public",
            "isDraft": false
        }
    });
    let ww_tid_row = json!({
        "uri": ww_tid_uri,
        "cid": "cid-ww-tid",
        "value": {
            "$type": WHITEWIND_ENTRY_COLLECTION,
            "subtitle": "TID fallback deck",
            "content": "Untitled omitted visibility body"
        }
    });
    let non_public_rows = vec![
        json!({
            "uri": ww_url_uri,
            "cid": "cid-url",
            "value": {"$type": WHITEWIND_ENTRY_COLLECTION, "content": "Unlisted", "createdAt": "2026-12-08T14:00:00Z", "visibility": "url"}
        }),
        json!({
            "uri": ww_author_uri,
            "cid": "cid-author",
            "value": {"$type": WHITEWIND_ENTRY_COLLECTION, "content": "Private", "createdAt": "2026-12-08T14:05:00Z", "visibility": "author"}
        }),
        json!({
            "uri": ww_pub_draft_uri,
            "cid": "cid-pubdraft",
            "value": {"$type": WHITEWIND_ENTRY_COLLECTION, "content": "Public draft", "createdAt": "2026-12-08T14:10:00Z", "visibility": "public", "isDraft": true}
        }),
        json!({
            "uri": ww_draft_uri,
            "cid": "cid-draft",
            "value": {"$type": WHITEWIND_ENTRY_COLLECTION, "content": "Draft", "createdAt": "2026-12-08T14:15:00Z", "isDraft": true}
        }),
    ];

    let mut initial = vec![std_row.clone(), ww_shared_row.clone(), ww_tid_row.clone()];
    initial.extend(non_public_rows.clone());
    *pds.pages.lock().unwrap() = initial;

    let selection = Selection {
        kinds: [Kind::Article].into_iter().collect(),
        since: None,
        future_only: false,
    };
    store::confirm(root, &pds.identity, selection).unwrap();
    pds.run(root).unwrap();

    // 1. Both collections synced, unsupported excludes WhiteWind, non-public excluded cleanly.
    let acct = store::status(root).unwrap()["accounts"][0].clone();
    assert_eq!(acct["phase"], "current");
    assert_eq!(acct["counts"]["article"], 3);
    assert_eq!(acct["counts"]["unreadable"], 0);
    let unsupported: Vec<&str> = acct["unsupported_collections"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|u| u["collection"].as_str())
        .collect();
    assert_eq!(unsupported, ["app.bsky.graph.follow"]);

    let db = store::open(root).unwrap();
    let total_items = || {
        db.query_row("SELECT COUNT(*) FROM items", [], |r| r.get::<_, i64>(0))
            .unwrap()
    };
    assert_eq!(total_items(), 3);

    // Re-sync with unchanged head adds zero duplicates.
    pds.run(root).unwrap();
    assert_eq!(total_items(), 3);

    // Same DID + rkey coexist with distinct IDs and collection kinds.
    let std_id = identity_key(&std_uri);
    let ww_id = identity_key(&ww_shared_uri);
    let ww_tid_id = identity_key(&ww_tid_uri);
    assert_ne!(std_id, ww_id);
    let item_kind = |id: &str| -> String {
        db.query_row("SELECT kind FROM items WHERE id=?", [id], |r| r.get(0))
            .unwrap()
    };
    assert_eq!(item_kind(&std_id), STANDARD_DOCUMENT_COLLECTION);
    assert_eq!(item_kind(&ww_id), WHITEWIND_ENTRY_COLLECTION);
    assert_eq!(item_kind(&ww_tid_id), WHITEWIND_ENTRY_COLLECTION);

    let read_seg = |id: &str| {
        let (day, seg) = item_coord(root, id);
        let stream = format!("{}{id}", landing::PREFIX);
        reader::segment(root, &day, &stream, &seg)
    };
    assert_eq!(
        read_seg(&std_id).unwrap()["collection"],
        STANDARD_DOCUMENT_COLLECTION
    );
    assert_eq!(
        read_seg(&ww_id).unwrap()["collection"],
        WHITEWIND_ENTRY_COLLECTION
    );
    assert_eq!(
        read_seg(&ww_tid_id).unwrap()["published_at"],
        "2026-12-08T15:00:00Z"
    );

    // MCP permission boundary: WhiteWind indexed files map to Social, and raw social.json fails closed.
    let (ww_day, ww_seg) = item_coord(root, &ww_id);
    let ww_stream = format!("{}{ww_id}", landing::PREFIX);
    for rel in [
        format!("{ww_day}/{ww_stream}/{ww_seg}/social_transcript.md"),
        format!("{ww_day}/{ww_stream}/{ww_seg}/items/{ww_id}/image_transcript.md"),
    ] {
        assert_eq!(
            agent_indexed_permission(None, &rel),
            Some(AdmittedCategory::Social),
            "{rel} must map to AdmittedCategory::Social"
        );
        assert_eq!(segment_file_permission(&rel), AdmittedCategory::Social);
    }
    let snapshot_rel = format!("{ww_day}/{ww_stream}/{ww_seg}/social.json");
    assert_eq!(agent_indexed_permission(None, &snapshot_rel), None);
    assert_eq!(
        segment_file_permission(&snapshot_rel),
        AdmittedCategory::Social
    );

    // 2. Edit, Trash, suppression on resync, and Trash restore isolate WhiteWind from Standard.site.
    ww_shared_row["cid"] = json!("cid-ww-2");
    ww_shared_row["value"]["content"] = json!("Edited WhiteWind body");
    *pds.head.lock().unwrap() = "head-edit".into();
    *pds.pages.lock().unwrap() = vec![std_row.clone(), ww_shared_row.clone(), ww_tid_row.clone()];
    pds.run(root).unwrap();
    assert_eq!(
        read_seg(&ww_id).unwrap()["body_text"],
        "Edited WhiteWind body"
    );
    assert_eq!(
        read_seg(&std_id).unwrap()["body_text"],
        "Body in Standard.site"
    );

    let (ww_day, ww_seg) = item_coord(root, &ww_id);
    let held = crate::segment_trash::trash_segment(
        root,
        &solstone_core_indexer_store::RetentionIndex::new(root),
        &crate::made_from::MadeFromIt::new(),
        Unit::Segment {
            day: ww_day.clone(),
            stream: ww_stream.clone(),
            segment: ww_seg.clone(),
        },
        solstone_core_retention::layout::segment_rel(&ww_day, &ww_stream, &ww_seg),
        Action::SegmentDelete,
        Surface::Cli,
    )
    .unwrap()
    .0;
    *pds.head.lock().unwrap() = "head-trashed".into();
    pds.run(root).unwrap();
    assert!(
        read_seg(&ww_id).is_none(),
        "trashed WhiteWind stays suppressed"
    );
    assert_eq!(
        read_seg(&std_id).unwrap()["body_text"],
        "Body in Standard.site",
        "trashing WhiteWind never disturbs coexisting Standard.site item"
    );

    crate::trash_kinds::with_kinds(root, |k| {
        solstone_core_trash::attach(root, k, &held.id, Action::Recover, Surface::Cli)
    })
    .unwrap();
    pds.run(root).unwrap();
    assert_eq!(
        read_seg(&ww_id).unwrap()["body_text"],
        "Edited WhiteWind body"
    );

    // 3. Public WhiteWind flipped to visibility: "author" or deleted upstream marks removed_upstream
    //    without deleting local memory or touching Standard.site.
    let mut ww_now_private = ww_shared_row.clone();
    ww_now_private["cid"] = json!("cid-ww-3");
    ww_now_private["value"]["visibility"] = json!("author");
    *pds.head.lock().unwrap() = "head-private-and-deleted".into();
    *pds.pages.lock().unwrap() = vec![std_row.clone(), ww_now_private];
    pds.run(root).unwrap();
    assert_eq!(
        read_seg(&ww_id).unwrap()["upstream_state"],
        "removed_upstream"
    );
    assert_eq!(
        read_seg(&ww_id).unwrap()["body_text"],
        "Edited WhiteWind body"
    );
    assert_eq!(
        read_seg(&ww_tid_id).unwrap()["upstream_state"],
        "removed_upstream"
    );
    assert_eq!(read_seg(&std_id).unwrap()["upstream_state"], "live");

    // 4. Previously unreadable WhiteWind record turning non-public clears unreadable row
    //    directly in Pass::apply (before finished && stable end-of-pass sweep runs).
    let broken_uri = format!("at://{did}/{WHITEWIND_ENTRY_COLLECTION}/broken1");
    let broken_row = json!({
        "uri": broken_uri,
        "cid": "cid-broken-1",
        "value": {"$type": WHITEWIND_ENTRY_COLLECTION, "createdAt": "2026-12-09T10:00:00Z"}
    });
    *pds.head.lock().unwrap() = "head-broken".into();
    *pds.pages.lock().unwrap() = vec![std_row.clone(), broken_row];
    pds.run(root).unwrap();
    assert_eq!(
        store::status(root).unwrap()["accounts"][0]["counts"]["unreadable"],
        1
    );
    assert_eq!(
        store::status(root).unwrap()["accounts"][0]["phase"],
        "partial"
    );

    let cleared_row = json!({
        "uri": broken_uri,
        "cid": "cid-broken-2",
        "value": {
            "$type": WHITEWIND_ENTRY_COLLECTION,
            "content": "Moved to author-only",
            "createdAt": "2026-12-09T10:00:00Z",
            "visibility": "author"
        }
    });
    let page2_ww_row = json!({
        "uri": format!("at://{did}/{WHITEWIND_ENTRY_COLLECTION}/page2keep"),
        "cid": "cid-page2-keep",
        "value": {
            "$type": WHITEWIND_ENTRY_COLLECTION,
            "title": "Second Page Entry",
            "content": "Keeps pass open across two pages",
            "createdAt": "2026-12-09T11:00:00Z",
            "visibility": "public"
        }
    });
    *pds.head.lock().unwrap() = "head-cleared".into();
    *pds.pages.lock().unwrap() = vec![std_row.clone(), cleared_row, page2_ww_row];
    // Throttle page 2 (`cursor=older`) so page 1 applies `cleared_row` as Ok(None) while the
    // pass stays unfinished (`finished == 0`), preventing Pass::next's end-of-pass sweep.
    pds.throttle_older
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(pds.run(root), Err(Error::Limited));
    let mid_pass_finished: i64 = db
        .query_row(
            "SELECT finished FROM pages WHERE did=?1 AND kind=?2",
            params![did, WHITEWIND_ENTRY_COLLECTION],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        mid_pass_finished, 0,
        "WhiteWind pass must remain unfinished when throttled on page 2"
    );
    assert_eq!(
        store::status(root).unwrap()["accounts"][0]["counts"]["unreadable"],
        0,
        "Pass::apply Ok(None) must clear unreadable row immediately without waiting for end-of-pass sweep"
    );
    // Finish page 2 and confirm the account converges to current.
    pds.run(root).unwrap();
    assert_eq!(
        store::status(root).unwrap()["accounts"][0]["counts"]["unreadable"],
        0
    );
    assert_eq!(
        store::status(root).unwrap()["accounts"][0]["phase"],
        "current"
    );

    // 5. Already-connected account migration pickup, pre-change social.json backwards compat, and `since` cutoff.
    let mig_journal = utc_journal();
    let mig_root = mig_journal.path();
    let mig_pds = Pds::new("did:plc:migrated01");
    let mig_did = mig_pds.identity.did.clone();
    *mig_pds.head.lock().unwrap() = "stable-head".into();
    *mig_pds.describe_collections.lock().unwrap() = vec![
        STANDARD_DOCUMENT_COLLECTION.into(),
        WHITEWIND_ENTRY_COLLECTION.into(),
    ];
    let mig_selection = Selection {
        kinds: [Kind::Article].into_iter().collect(),
        since: Some("2026-12-01T00:00:00Z".into()),
        future_only: false,
    };
    let legacy_std_uri = format!("at://{mig_did}/{STANDARD_DOCUMENT_COLLECTION}/legacy1");
    let legacy_std_row = json!({
        "uri": legacy_std_uri,
        "cid": "cid-legacy-1",
        "value": {
            "$type": STANDARD_DOCUMENT_COLLECTION,
            "title": "Legacy Standard",
            "textContent": "Old Standard body",
            "publishedAt": "2026-12-05T10:00:00Z"
        }
    });
    *mig_pds.pages.lock().unwrap() = vec![legacy_std_row];
    store::confirm(mig_root, &mig_pds.identity, mig_selection).unwrap();
    mig_pds.run(mig_root).unwrap();

    // Overwrite landed social.json to mimic pre-change format (no `collection` or `$type` field)
    // and remove the WhiteWind row from `pages` while pinning Standard.site's epoch/head.
    let legacy_id = identity_key(&legacy_std_uri);
    let (legacy_day, legacy_seg) = item_coord(mig_root, &legacy_id);
    let legacy_stream = format!("{}{legacy_id}", landing::PREFIX);
    let legacy_dir = solstone_core_segment::SegmentDir::resolve(
        mig_root,
        &legacy_day,
        &legacy_seg,
        &legacy_stream,
    )
    .unwrap();
    std::fs::write(
        legacy_dir.path().join(landing::SNAPSHOT),
        serde_json::to_vec(&json!({
            "uri": legacy_std_uri,
            "cid": "cid-legacy-1",
            "did": mig_did,
            "handle": "fixture.example",
            "kind": "article",
            "time": "2026-12-05T10:00:00Z",
            "value": {
                "title": "Legacy Standard",
                "textContent": "Old Standard body",
                "publishedAt": "2026-12-05T10:00:00Z"
            }
        }))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        reader::segment(mig_root, &legacy_day, &legacy_stream, &legacy_seg).unwrap()["collection"],
        STANDARD_DOCUMENT_COLLECTION
    );
    assert_eq!(
        reader::search_summary(
            mig_root,
            &format!(
                "chronicle/{legacy_day}/{legacy_stream}/{legacy_seg}/{}",
                landing::PASSAGE
            ),
        )
        .unwrap()["collection"],
        STANDARD_DOCUMENT_COLLECTION
    );

    let mig_db = store::open(mig_root).unwrap();
    mig_db
        .execute(
            "DELETE FROM pages WHERE did=?1 AND kind=?2",
            params![mig_did, WHITEWIND_ENTRY_COLLECTION],
        )
        .unwrap();
    mig_db
        .execute(
            "UPDATE pages SET cursor=NULL, epoch=7, head='stable-head', finished=1 WHERE did=?1 AND kind=?2",
            params![mig_did, STANDARD_DOCUMENT_COLLECTION],
        )
        .unwrap();

    // Add one post-since and one pre-since WhiteWind article while keeping `head` unchanged!
    let ww_after_uri = format!("at://{mig_did}/{WHITEWIND_ENTRY_COLLECTION}/aftersince");
    let ww_before_uri = format!("at://{mig_did}/{WHITEWIND_ENTRY_COLLECTION}/beforesince");
    mig_pds.pages.lock().unwrap().push(json!({
        "uri": ww_after_uri,
        "cid": "cid-ww-after",
        "value": {
            "$type": WHITEWIND_ENTRY_COLLECTION,
            "title": "After Since",
            "content": "Picked up automatically",
            "createdAt": "2026-12-06T10:00:00Z"
        }
    }));
    mig_pds.pages.lock().unwrap().push(json!({
        "uri": ww_before_uri,
        "cid": "cid-ww-before",
        "value": {
            "$type": WHITEWIND_ENTRY_COLLECTION,
            "title": "Before Since",
            "content": "Excluded by since cutoff",
            "createdAt": "2026-11-15T10:00:00Z"
        }
    }));
    mig_pds.requested_collections.lock().unwrap().clear();

    mig_pds.run(mig_root).unwrap();

    let requested = mig_pds.requested_collections.lock().unwrap().clone();
    assert!(
        requested.iter().any(|c| c == WHITEWIND_ENTRY_COLLECTION),
        "expected WhiteWind collection fetch on migration pickup: {requested:?}"
    );
    assert!(
        !requested.iter().any(|c| c == STANDARD_DOCUMENT_COLLECTION),
        "finished Standard.site collection must not be re-fetched when head is unchanged: {requested:?}"
    );
    let (std_cursor, std_epoch, std_head, std_finished): (
        Option<String>,
        i64,
        Option<String>,
        i64,
    ) = mig_db
        .query_row(
            "SELECT cursor, epoch, head, finished FROM pages WHERE did=?1 AND kind=?2",
            params![mig_did, STANDARD_DOCUMENT_COLLECTION],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(std_cursor, None);
    assert_eq!(std_epoch, 7);
    assert_eq!(std_head.as_deref(), Some("stable-head"));
    assert_eq!(std_finished, 1);

    let ww_finished: i64 = mig_db
        .query_row(
            "SELECT finished FROM pages WHERE did=?1 AND kind=?2",
            params![mig_did, WHITEWIND_ENTRY_COLLECTION],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(ww_finished, 1);
    assert_eq!(
        store::status(mig_root).unwrap()["accounts"][0]["counts"]["article"],
        2
    );
    let ww_after_id = identity_key(&ww_after_uri);
    let (after_day, after_seg) = item_coord(mig_root, &ww_after_id);
    assert_eq!(
        reader::segment(
            mig_root,
            &after_day,
            &format!("{}{ww_after_id}", landing::PREFIX),
            &after_seg,
        )
        .unwrap()["title"],
        "After Since"
    );
    let ww_before_id = identity_key(&ww_before_uri);
    assert_eq!(
        mig_db
            .query_row(
                "SELECT COUNT(*) FROM items WHERE id=?",
                [&ww_before_id],
                |r| r.get::<_, i64>(0),
            )
            .unwrap(),
        0,
        "since cutoff must exclude older WhiteWind articles"
    );
}

#[test]
fn whitewind_blobs_ogp_isolation_and_reader_projection() {
    use super::super::repository::WHITEWIND_ENTRY_COLLECTION;
    use std::sync::atomic::Ordering;

    let journal = utc_journal();
    let root = journal.path();
    let pds = Pds::new("did:plc:blobwriter");
    let did = pds.identity.did.clone();
    pds.blob_available.store(true, Ordering::Relaxed);
    *pds.describe_collections.lock().unwrap() = vec![WHITEWIND_ENTRY_COLLECTION.into()];

    let pdf_cid = blob_cid(b"%PDF-1.4 synthetic");
    let uri = format!("at://{did}/{WHITEWIND_ENTRY_COLLECTION}/3blobentry001");
    let row = json!({
        "uri": uri,
        "cid": "cid-blob-1",
        "value": {
            "$type": WHITEWIND_ENTRY_COLLECTION,
            "title": "Field Log",
            "subtitle": "Notes from the ridge",
            "description": "   ",
            "site": "https://hijack.example",
            "path": "/should-not-become-canonical",
            "content": "## Observations\n\nClear sky at dawn.",
            "createdAt": "2026-12-08T18:10:00Z",
            "visibility": "public",
            "ogp": {
                "url": "https://whtwnd.com/ogp/never-fetch.png",
                "width": 1200,
                "height": 630
            },
            "blobs": [
                {
                    "name": "diagram-v2.png",
                    "blobref": blob(PHOTO, "image/png")
                },
                {
                    "name": "legacy-scan.png",
                    "encoding": "image/png",
                    "blobref": {
                        "ref": {"$link": blob_cid(SECOND_PHOTO)},
                        "size": SECOND_PHOTO.len(),
                        "original": {"$type": "blob"}
                    }
                },
                {
                    "name": "appendix.pdf",
                    "blobref": {
                        "$type": "blob",
                        "ref": {"$link": pdf_cid},
                        "mimeType": "application/pdf",
                        "size": 18
                    }
                }
            ]
        }
    });
    *pds.pages.lock().unwrap() = vec![row];
    store::confirm(
        root,
        &pds.identity,
        Selection {
            kinds: [Kind::Article].into_iter().collect(),
            since: None,
            future_only: false,
        },
    )
    .unwrap();
    pds.run(root).unwrap();

    // Never contact whtwnd.com, hijack.example, site.standard.publication, or fetch unsupported PDF CID.
    let urls = pds.requested_urls.lock().unwrap().clone();
    assert!(urls.iter().all(|u| !u.contains("whtwnd.com")), "{urls:?}");
    assert!(
        urls.iter().all(|u| !u.contains("hijack.example")),
        "{urls:?}"
    );
    assert!(
        urls.iter()
            .all(|u| !u.contains("site.standard.publication")),
        "{urls:?}"
    );
    assert!(urls.iter().all(|u| !u.contains(&pdf_cid)), "{urls:?}");

    let id = identity_key(&uri);
    let (day, segment) = item_coord(root, &id);
    let stream = format!("{}{id}", landing::PREFIX);
    let dir = solstone_core_segment::SegmentDir::resolve(root, &day, &segment, &stream).unwrap();

    // Both supported image blobs fetched via getBlob with keep_original: false.
    let db = store::open(root).unwrap();
    let received_images: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM media WHERE item=? AND state='received' AND mime='image/png'",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(received_images, 2);
    let unsupported_count: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM media WHERE item=? AND state='unsupported' AND mime='application/pdf'",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(unsupported_count, 1);

    for bytes in [PHOTO, SECOND_PHOTO] {
        let media_id = identity_key(&format!("{uri}#{}", blob_cid(bytes)));
        let input_path = dir
            .path()
            .join("items")
            .join(&media_id)
            .join(solstone_core_format::content::segment_items::INPUT_FILE);
        let input: Value = serde_json::from_slice(&std::fs::read(&input_path).unwrap()).unwrap();
        assert_eq!(input["keep_original"], false);
        assert_eq!(input["mime"], "image/png");
    }

    // Reader segment & search_summary projection.
    let seg_json = reader::segment(root, &day, &stream, &segment).unwrap();
    assert_eq!(seg_json["item_kind"], "article");
    assert_eq!(seg_json["collection"], WHITEWIND_ENTRY_COLLECTION);
    assert_eq!(seg_json["title"], "Field Log");
    assert_eq!(seg_json["description"], "Notes from the ridge");
    assert!(seg_json["canonical_url"].is_null());
    assert!(seg_json["publication_name"].is_null());
    let source_url = seg_json["source_url"].as_str().unwrap();
    assert!(source_url.contains("com.atproto.repo.getRecord"));
    assert!(source_url.contains("collection=com.whtwnd.blog.entry"));
    assert!(!source_url.contains("whtwnd.com"));
    assert!(!source_url.contains("hijack.example"));

    let attachments = seg_json["attachments"].as_array().unwrap();
    assert_eq!(attachments.len(), 3);
    for att in attachments {
        assert_eq!(att["kind"], "image");
        assert!(
            att["alt"].is_null(),
            "blob filename must never be copied into alt: {att}"
        );
    }
    assert_eq!(attachments[0]["state"], "pending");
    assert_eq!(attachments[1]["state"], "pending");
    assert_eq!(attachments[2]["state"], "unsupported");

    let summary = reader::search_summary(
        root,
        &format!("chronicle/{day}/{stream}/{segment}/{}", landing::PASSAGE),
    )
    .unwrap();
    assert_eq!(summary["item_kind"], "article");
    assert_eq!(summary["collection"], WHITEWIND_ENTRY_COLLECTION);
    assert_eq!(summary["source_url"], source_url);
}

#[test]
fn saved_likes_review_moves_only_unchanged_choices_and_recovers_the_displayed_group() {
    use crate::bluesky::likes::{self, Choice, Review};
    let journal = utc_journal();
    let root = journal.path();
    let did = "did:plc:alice";
    let pds = Pds::new(did);
    let selection = Selection {
        kinds: Kind::ALL.into_iter().collect(),
        since: None,
        future_only: false,
    };
    let like = |actor: &str, n: u32| json!({"uri":format!("at://{actor}/app.bsky.feed.like/{n}"),"cid":format!("like-{n}"),"value":{"$type":"app.bsky.feed.like","createdAt":format!("2026-01-{n:02}T01:02:03Z"),"subject":{"uri":format!("at://did:plc:bob/app.bsky.feed.post/{n}"),"cid":"post-v1"}}});
    for server in [&pds, &Pds::new("did:plc:bob")] {
        store::confirm(root, &server.identity, selection.clone()).unwrap();
        *server.pages.lock().unwrap() = (1..=5)
            .map(|n| like(&server.identity.did, n))
            .chain([server.post("keep", "p", "kept", "2026-01-02T01:02:03Z")])
            .collect();
        server.run(root).unwrap();
    }
    let db = store::open(root).unwrap();
    db.execute(
        "UPDATE items SET removed=1 WHERE did=? AND cid='like-1'",
        [did],
    )
    .unwrap();
    let review = Review::open(root, did.into()).unwrap();
    let page = review
        .page(root, Some("20260102"), Some("20260103"), 0)
        .unwrap();
    assert_eq!(page["start"], 2);
    assert_eq!(page["end"], 4);
    assert_eq!(
        page["rows"][0]["target"],
        like(did, 3)["value"]["subject"]["uri"]
    );
    let choose = |exceptions| Choice {
        start: 0,
        end: 5,
        all: true,
        exceptions,
    };
    for bad in [vec![0, 0], vec![5], (0..5).collect()] {
        assert_eq!(review.confirm(root, choose(bad)), Err(Error::Invalid));
    }
    pds.pages.lock().unwrap().push(like(did, 6));
    *pds.head.lock().unwrap() = "later".into();
    pds.run(root).unwrap();
    store::disconnect(root, did).unwrap();
    review.confirm(root, choose(vec![0])).unwrap();
    assert_eq!(review.confirm(root, choose(vec![])), Err(Error::Busy));
    db.execute(
        "UPDATE items SET cid='replacement' WHERE did=? AND cid='like-4'",
        [did],
    )
    .unwrap();
    let stream = format!(
        "{}{}",
        landing::PREFIX,
        identity_key(like(did, 3)["uri"].as_str().unwrap())
    );
    landing::trash_changed(root, &stream, true).unwrap();
    landing::trash_changed(root, &stream, false).unwrap();
    likes::resume(root).unwrap();
    let job = || likes::status(&db, did).unwrap().unwrap();
    assert_eq!(job()["done"], 2, "{}", job());
    assert_eq!(job()["skipped"], 2);
    let held = || {
        db.prepare("SELECT cid FROM items WHERE held=1 ORDER BY cid")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
    };
    assert_eq!(held(), ["like-1", "like-2"]);
    db.execute(
        "UPDATE like_moves SET state='waiting' WHERE state='moved'",
        [],
    )
    .unwrap();
    likes::resume(root).unwrap();
    assert_eq!(solstone_core_trash::list(root).unwrap().len(), 2);
    let independent = solstone_core_trash::list(root).unwrap().remove(0);
    crate::trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::attach(
            root,
            kinds,
            &independent.id,
            solstone_core_removals::Action::Recover,
            solstone_core_removals::Surface::Cli,
        )
    })
    .unwrap();
    assert_eq!(job()["done"], 1);
    assert_eq!(job()["total"], 3);
    assert_eq!(likes::recover(root, did, "other"), Err(Error::Changed));
    let operation = job()["operation"].as_str().unwrap().to_string();
    likes::recover(root, did, &operation).unwrap();
    likes::resume(root).unwrap();
    assert_eq!(job()["done"], 1);
    assert!(held().is_empty());
    assert!(solstone_core_trash::list(root).unwrap().is_empty());
    let review = Review::open(root, did.into()).unwrap();
    review
        .confirm(
            root,
            Choice {
                start: 0,
                end: 6,
                all: false,
                exceptions: vec![5],
            },
        )
        .unwrap();
    likes::resume(root).unwrap();
    assert_eq!(likes::recover(root, did, &operation), Err(Error::Changed));
    let item = solstone_core_trash::list(root).unwrap().pop().unwrap();
    let swept = crate::trash_kinds::sweep(
        root,
        item.erase_at().unwrap() + jiff::SignedDuration::from_secs(2),
    );
    assert!(swept.failed.is_empty(), "{swept:?}");
    assert!(likes::status(&db, did).unwrap().is_none());
    assert_eq!(
        db.query_row("SELECT count(*) FROM like_moves", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    store::confirm(root, &pds.identity, selection).unwrap();
    pds.pages.lock().unwrap().push(like(did, 7));
    *pds.head.lock().unwrap() = "again".into();
    pds.run(root).unwrap();
    assert_eq!(
        Review::open(root, did.into())
            .unwrap()
            .page(root, None, None, 0)
            .unwrap()["end"],
        6
    );
}

#[cfg(feature = "full-tests")]
#[test]
fn saved_likes_resume_after_sync_and_validate_published_moves_on_sweep() {
    use crate::bluesky::likes::{self, Choice, Review};
    use solstone_core_removals::{Action, Surface, Unit};
    use solstone_core_trash as trash;
    let journal = utc_journal();
    let root = journal.path();
    let did = "did:plc:alice";
    let server = Pds::new(did);
    store::confirm(
        root,
        &server.identity,
        Selection {
            kinds: [Kind::Like].into_iter().collect(),
            future_only: false,
            since: None,
        },
    )
    .unwrap();
    *server.pages.lock().unwrap()=(1..=3).map(|n|json!({"uri":format!("at://{did}/app.bsky.feed.like/{n}"),"cid":format!("like-{n}"),"value":{"$type":"app.bsky.feed.like","createdAt":format!("2026-01-0{n}T01:02:03Z"),"subject":{"uri":"at://did:plc:bob/app.bsky.feed.post/test","cid":"post"}}})).collect();
    server.run(root).unwrap();
    store::disconnect(root, did).unwrap();
    Review::open(root, did.into())
        .unwrap()
        .confirm(
            root,
            Choice {
                start: 0,
                end: 3,
                all: true,
                exceptions: vec![],
            },
        )
        .unwrap();
    let db = store::open(root).unwrap();
    let op = likes::status(&db, did).unwrap().unwrap()["operation"]
        .as_str()
        .unwrap()
        .to_string();
    let location = root.join("health/daily-location-admission.lock");
    let _ = std::fs::remove_file(&location);
    std::fs::create_dir_all(&location).unwrap();
    assert!(likes::resume(root).is_err());
    let stalled = likes::status(&db, did).unwrap().unwrap();
    assert_eq!(stalled["stalled"], true);
    assert_eq!(stalled["left"], 3);
    std::fs::remove_dir(&location).unwrap();
    likes::retry(root, &op).unwrap();
    let mut replacement = None;
    for n in 1..=2 {
        let id = identity_key(&format!("at://{did}/app.bsky.feed.like/{n}"));
        let stream = format!("{}{id}", landing::PREFIX);
        let (day, segment) = item_coord(root, &id);
        let path = solstone_core_retention::layout::segment_rel(&day, &stream, &segment);
        let trash_id: String = db
            .query_row("SELECT trash_id FROM like_moves WHERE id=?", [&id], |r| {
                r.get(0)
            })
            .unwrap();
        let item = trash::Item {
            id: trash_id,
            state: trash::State::Detaching,
            schema: trash::SCHEMA,
            action: Action::SegmentDelete,
            unit: Unit::Segment {
                day,
                stream,
                segment,
            },
            surface: Surface::Cli,
            paths: vec![path.clone()],
            bytes: 0,
            operation: Some(op.clone()),
            trashed_at: jiff::Timestamp::now().to_string(),
            erase_at: "2099-01-01T00:00:00Z".into(),
            refs: vec![],
            needs: vec![],
            label: None,
            pending: None,
            linked: false,
            stretch: None,
            settled_at: None,
        };
        let dir = root.join(trash::TRASH_DIR).join(&item.id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("item.json"), serde_json::to_vec(&item).unwrap()).unwrap();
        if n == 1 {
            let file = root.join(&path).join(landing::SNAPSHOT);
            let mut value: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
            value["cid"] = json!("replacement");
            std::fs::write(&file, serde_json::to_vec(&value).unwrap()).unwrap();
            replacement = Some(file);
        }
    }
    let swept = crate::trash_kinds::sweep(root, jiff::Timestamp::now());
    assert_eq!(swept.resumed, 1, "{swept:?}");
    assert_eq!(swept.failed.len(), 1);
    let while_locked = |path: std::path::PathBuf, seconds| {
        let lock = solstone_core_journal_io::hold_lock(path, Default::default()).unwrap();
        std::thread::scope(|scope| {
            let run = scope.spawn(|| likes::resume(root));
            std::thread::sleep(Duration::from_secs(seconds));
            assert!(!run.is_finished());
            drop(lock);
            run.join().unwrap().unwrap();
        });
    };
    let sync = solstone_core_journal_io::hold_lock(
        root.join("imports/bluesky-source").join(identity_key(did)),
        Default::default(),
    )
    .unwrap();
    std::thread::scope(|scope| {
        scope.spawn(move || {
            std::thread::sleep(Duration::from_secs(6));
            drop(sync);
        });
        while_locked(root.join(trash::TRASH_DIR).join("trash"), 17);
    });
    assert!(replacement.unwrap().is_file());
    assert_eq!(trash::list(root).unwrap().len(), 2);
    likes::recover(root, did, &op).unwrap();
    let job = || likes::status(&db, did).unwrap().unwrap();
    let recovery: String = db
        .query_row("SELECT recovery FROM like_jobs WHERE did=?", [did], |r| {
            r.get(0)
        })
        .unwrap();
    let first = trash::list(root).unwrap().remove(0);
    crate::trash_kinds::with_kinds(root, |k| {
        trash::attach_in(
            root,
            k,
            &first.id,
            Action::Recover,
            Surface::Cli,
            &solstone_core_removals::OperationId::recorded(recovery),
        )
    })
    .unwrap();
    assert_eq!(job()["done"], 1);
    while_locked(root.join("health/daily-location-admission"), 11);
    assert_eq!(job()["done"], 2);
    assert!(trash::list(root).unwrap().is_empty());
}

#[test]
fn saved_likes_group_replays_unsettled_files_after_source_rollback() {
    use crate::bluesky::likes::{self, Choice, Review};
    use solstone_core_trash as trash;
    for fail_at in [None, Some(1), Some(0)] {
        let journal = utc_journal();
        let root = journal.path();
        let did = "did:plc:alice";
        let server = Pds::new(did);
        store::confirm(
            root,
            &server.identity,
            Selection {
                kinds: [Kind::Like].into_iter().collect(),
                future_only: false,
                since: None,
            },
        )
        .unwrap();
        *server.pages.lock().unwrap() = (1..=4).map(|n| json!({
            "uri": format!("at://{did}/app.bsky.feed.like/{n}"), "cid": format!("like-{n}"),
            "value": {"$type":"app.bsky.feed.like","createdAt":format!("2026-01-01T01:02:0{n}Z"),
                "subject":{"uri":"at://did:plc:bob/app.bsky.feed.post/test","cid":"post"}}
        })).collect();
        server.run(root).unwrap();
        store::disconnect(root, did).unwrap();
        Review::open(root, did.into())
            .unwrap()
            .confirm(
                root,
                Choice {
                    start: 0,
                    end: 4,
                    all: true,
                    exceptions: vec![0],
                },
            )
            .unwrap();
        let db = store::open(root).unwrap();
        let status = || likes::status(&db, did).unwrap().unwrap();
        let op = status()["operation"].as_str().unwrap().to_owned();
        let count = |sql| db.query_row(sql, [], |row| row.get::<_, i64>(0)).unwrap();
        let sibling: String = db
            .query_row(
                "SELECT id FROM items WHERE id NOT IN (SELECT id FROM like_moves)",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let (day, segment) = item_coord(root, &sibling);
        let sibling = root
            .join("chronicle")
            .join(day)
            .join(format!("{}{sibling}", landing::PREFIX))
            .join(segment)
            .join(landing::SNAPSHOT);
        let original = std::fs::read(&sibling).unwrap();
        let expected = db
            .prepare("SELECT id FROM like_moves")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .map(|id| {
                let id = id.unwrap();
                let (day, segment) = item_coord(root, &id);
                format!(
                    "{day}/{}{id}/{segment}/social_transcript.md",
                    landing::PREFIX
                )
            })
            .collect::<std::collections::BTreeSet<_>>();
        for held in [1, 0] {
            // Drop fixture import hints so only this change can satisfy the assertion.
            let todo = root.join("indexer/todo");
            let old = root.join(format!("before-{held}"));
            std::fs::rename(&todo, &old).unwrap();
            if held == 0 {
                likes::recover(root, did, &op).unwrap();
            }
            if fail_at == Some(held) {
                // Abort on the second change. Only the grouped path can
                // leave all three files moved and zero source rows changed.
                db.execute_batch(&format!(
                    "CREATE TRIGGER stop_second AFTER UPDATE OF held ON items
                     WHEN NEW.held={held} AND (SELECT count(*) FROM items WHERE held={held}
                         AND id IN (SELECT id FROM like_moves))=2
                     BEGIN SELECT RAISE(ABORT,'source unavailable'); END;"
                ))
                .unwrap();
                assert!(likes::resume(root).is_err());
                assert_eq!(status()["stalled"], true);
                assert_eq!(status()["done"], 0);
                assert_eq!(
                    count("SELECT count(*) FROM items WHERE held"),
                    3 * (1 - held)
                );
                let moving = trash::moving(root).unwrap();
                assert_eq!(moving.len(), 3);
                for item in moving {
                    assert_eq!(
                        item.state,
                        if held == 1 {
                            trash::State::Detaching
                        } else {
                            trash::State::Attaching
                        }
                    );
                    assert_eq!(
                        root.join(&item.paths[0]).join(landing::SNAPSHOT).is_file(),
                        held == 0
                    );
                }
                db.execute_batch("DROP TRIGGER stop_second").unwrap();
                likes::retry(root, &op).unwrap();
                let swept = crate::trash_kinds::sweep(root, jiff::Timestamp::now());
                assert!(swept.failed.is_empty(), "{swept:?}");
            }
            likes::resume(root).unwrap();
            assert_eq!(status()["done"], 3);
            assert!(trash::moving(root).unwrap().is_empty());
            assert_eq!(count("SELECT count(*) FROM items WHERE held"), 3 * held);
            assert_eq!(
                count("SELECT sum(revision) FROM like_changes"),
                3 * (2 - held)
            );
            assert_eq!(std::fs::read(&sibling).unwrap(), original);
            let asks: Value = serde_json::from_slice(
                &std::fs::read(root.join("health/owner-asks.json")).unwrap(),
            )
            .unwrap();
            let groups = asks["asks"].as_object().unwrap();
            assert_eq!(groups.len() as i64, 2 - held);
            assert!(
                groups
                    .values()
                    .all(|ask| ask["items"].as_array().unwrap().len() == 3)
            );
            let events = std::fs::read_dir(root.join("config/removals"))
                .unwrap()
                .flatten()
                .filter(|e| e.path().extension().is_some_and(|v| v == "json"))
                .count();
            assert_eq!(events as i64, 3 * (2 - held));
            let hints = std::fs::read_dir(&todo)
                .unwrap()
                .flatten()
                .filter_map(|e| {
                    serde_json::from_slice::<Value>(&std::fs::read(e.path()).ok()?).ok()
                })
                .filter_map(|v| v["key"].as_str().map(str::to_owned))
                .filter(|s| s.ends_with("/social_transcript.md"))
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(hints, expected);
        }
    }
}
