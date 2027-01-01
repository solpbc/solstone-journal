// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner projections. Local context expansion is not used by any agent route.
use super::{
    landing::{PASSAGE, PREFIX, SNAPSHOT},
    repository::{Kind, Record, STANDARD_DOCUMENT_COLLECTION},
    store::{self, identity_key},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use solstone_core_oauth::{atproto_client::xrpc_url, ssrf::validate_https_url};
use std::path::Path;

struct Local {
    record: Record,
    handle: Option<String>,
    pds: String,
    day: String,
    stream: String,
    segment: String,
    removed: bool,
}
impl Local {
    fn coord(&self) -> Value {
        json!({"day":self.day,"stream":self.stream,"key":self.segment})
    }
    fn account(&self) -> Value {
        json!({"did":self.record.did,"handle":self.handle})
    }
    fn display_kind(&self) -> &str {
        match self.record.kind {
            Kind::Post if self.record.value["reply"].is_object() => "reply",
            Kind::Post if quote(&self.record.value).is_some() => "quote",
            Kind::Post => "post",
            Kind::Like => "like",
            Kind::Repost => "repost",
            Kind::Article => "article",
        }
    }
    fn source_url(&self, db: &Connection) -> Option<String> {
        let r = &self.record;
        let key = r.uri.rsplit('/').next()?;
        if r.kind == Kind::Post {
            return Some(format!("https://bsky.app/profile/{}/post/{key}", r.did));
        }
        if r.collection() == STANDARD_DOCUMENT_COLLECTION
            && let Some(url) = article_url(db, &r.value)
        {
            return Some(url);
        }
        Some(xrpc_url(
            &self.pds,
            "com.atproto.repo.getRecord",
            &[
                ("repo", &r.did),
                ("collection", r.collection()),
                ("rkey", key),
            ],
        ))
    }
}
fn quote(v: &Value) -> Option<&Value> {
    let record = v.pointer("/embed/record")?;
    let target = record.get("record").unwrap_or(record);
    target.get("uri")?;
    Some(target)
}
pub(super) fn article_url(db: &Connection, v: &Value) -> Option<String> {
    let site = v["site"].as_str()?;
    let base = if site.starts_with("at://") {
        db.query_row("SELECT url FROM publications WHERE uri=?", [site], |r| {
            r.get::<_, String>(0)
        })
        .ok()?
    } else {
        site.to_string()
    };
    validate_https_url(&base).ok()?;
    let path = v["path"].as_str()?;
    if !path.starts_with('/') || path.starts_with("//") || path.contains('\\') {
        return None;
    }
    let url = format!("{}{path}", base.trim_end_matches('/'));
    validate_https_url(&url).ok()?;
    Some(url)
}
pub(super) fn like_record(
    root: &Path,
    db: &Connection,
    id: &str,
    day: &str,
    segment: &str,
) -> Option<Record> {
    let local = load(root, db, id)?;
    (local.day == day && local.segment == segment && local.record.kind == Kind::Like)
        .then_some(local.record)
}

fn load(root: &Path, db: &Connection, id: &str) -> Option<Local> {
    if !solstone_core_format::content::segment_items::valid_id(id) {
        return None;
    }
    let (day, segment, handle, pds, removed): (String, String, Option<String>, String, bool) = db
        .query_row(
            "SELECT day,segment,handle,pds,removed FROM items JOIN accounts USING(did) WHERE id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()
        .ok()??;
    let stream = format!("{PREFIX}{id}");
    let dir = solstone_core_segment::SegmentDir::resolve(root, &day, &segment, &stream).ok()?;
    if solstone_core_segment::owner_deleted(dir.path()).ok()? {
        return None;
    }
    let journal = solstone_core_journal_io::JournalRoot::open(root).ok()?;
    let rel = super::landing::relative_to_root(root, dir.path())?.join(SNAPSHOT);
    let raw = solstone_core_journal_io::read_relative_file_bounded(&journal, &rel, 2 * 1024 * 1024)
        .ok()??;
    let record: Record = serde_json::from_slice(&raw.bytes).ok()?;
    if identity_key(&record.uri) != id {
        return None;
    }
    Some(Local {
        record,
        handle,
        pds,
        day,
        stream,
        segment,
        removed,
    })
}
fn reference(root: &Path, db: &Connection, reference: &Value) -> Option<Value> {
    let uri = reference["uri"].as_str()?;
    let cid = reference["cid"].as_str()?;
    let mut value = json!({"uri":uri,"cid":cid,"state":"unavailable","author":{"did":uri.strip_prefix("at://").and_then(|s|s.split('/').next())}});
    if let Some((did, key)) = uri
        .strip_prefix("at://")
        .and_then(|s| s.split_once("/app.bsky.feed.post/"))
        && solstone_core_oauth::atproto_client::is_atproto_did(did)
        && super::repository::valid_key(key)
    {
        value["source_url"] = json!(format!("https://bsky.app/profile/{did}/post/{key}"));
    }
    if let Some(target) = load(root, db, &identity_key(uri)) {
        value["local_ref"] = target.coord();
        value["author"] = target.account();
        value["source_url"] = json!(target.source_url(db));
        if target.record.cid == cid {
            value["state"] = json!("local_exact");
            value["text_preview"] = target
                .record
                .value
                .get("text")
                .cloned()
                .unwrap_or(Value::Null);
            value["published_at"] = json!(target.record.time);
        } else {
            value["state"] = json!("local_newer");
        }
    }
    Some(value)
}
fn thread(root: &Path, db: &Connection, local: &Local) -> Vec<Value> {
    let uri = local
        .record
        .value
        .pointer("/reply/root/uri")
        .and_then(Value::as_str)
        .unwrap_or(&local.record.uri);
    let Ok(mut stmt) =
        db.prepare("SELECT id FROM items WHERE thread=? OR id=? ORDER BY day,segment,id")
    else {
        return Vec::new();
    };
    let Ok(rows) = stmt.query_map(params![uri, identity_key(uri)], |r| r.get::<_, String>(0))
    else {
        return Vec::new();
    };
    rows.flatten()
        .filter_map(|id| load(root, db, &id))
        .map(|turn| {
            let author = turn.account();
            json!({
                "uri":turn.record.uri, "day":turn.day, "published_at":turn.record.time,
                "account":author, "author":author, "text":turn.record.value["text"],
                "local_ref":turn.coord(), "is_current":turn.record.uri == local.record.uri,
            })
        })
        .collect()
}
/// The journal knows a name for an account it holds, and only a code for
/// anyone else's.
fn known_handle(db: &Connection, did: &str) -> Option<String> {
    db.query_row("SELECT handle FROM accounts WHERE did=?", [did], |r| {
        r.get::<_, Option<String>>(0)
    })
    .ok()
    .flatten()
}
/// The handle of the account `did`, when the journal holds that account.
pub fn account_handle(root: &Path, did: &str) -> Option<String> {
    known_handle(&store::reader(root).ok()??, did)
}
fn summary(local: &Local, db: &Connection) -> Value {
    let author = match local.record.kind {
        Kind::Article => local.record.value["contributors"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| matches!(c["role"].as_str(), Some("writer" | "author")))
            .and_then(|c| c["displayName"].as_str().or_else(|| c["did"].as_str()))
            .map(str::to_owned),
        Kind::Post => local.handle.clone().or(Some(local.record.did.clone())),
        Kind::Repost | Kind::Like => local.record.value["subject"]["uri"]
            .as_str()
            .and_then(|s| s.strip_prefix("at://"))
            .and_then(|s| s.split_once('/'))
            .map(|(did, _)| known_handle(db, did).unwrap_or_else(|| did.to_owned())),
    };
    json!({"item_kind":local.display_kind(),"collection":local.record.collection(),"account_handle":local.handle,"author_label":author,"title":local.record.value["title"],"source_url":local.source_url(db),"published_at":local.record.time,"uri":local.record.uri})
}
pub fn search_summary(root: &Path, rel: &str) -> Option<Value> {
    let mut parts = rel.strip_prefix("chronicle/").unwrap_or(rel).split('/');
    let (day, stream, key, name) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || name != PASSAGE {
        return None;
    }
    let id = stream.strip_prefix(PREFIX)?;
    let db = store::reader(root).ok()??;
    let local = load(root, &db, id)?;
    (local.day == day && local.segment == key).then(|| summary(&local, &db))
}
pub fn segment(root: &Path, day: &str, stream: &str, key: &str) -> Option<Value> {
    let id = stream.strip_prefix(PREFIX)?;
    let db = store::reader(root).ok()??;
    let local = load(root, &db, id)?;
    if local.segment != key || local.day != day {
        return None;
    }
    let r = &local.record;
    let v = &r.value;
    let target = match r.kind {
        Kind::Like | Kind::Repost => v.get("subject"),
        Kind::Post => quote(v),
        _ => None,
    }
    .and_then(|reference_value| reference(root, &db, reference_value));
    let is_standard_document = r.collection() == STANDARD_DOCUMENT_COLLECTION;
    let publication_name = is_standard_document
        .then(|| {
            v["site"].as_str().and_then(|site| {
                db.query_row("SELECT name FROM publications WHERE uri=?", [site], |r| {
                    r.get::<_, Option<String>>(0)
                })
                .ok()
                .flatten()
            })
        })
        .flatten();
    let description = v["description"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| v["subtitle"].as_str().filter(|s| !s.trim().is_empty()));
    let canonical_url = is_standard_document.then(|| article_url(&db, v)).flatten();
    let body = r.article_body();
    let body_state = if body.is_some() {
        "full"
    } else if v["content"].is_object() {
        "unsupported_rich_format"
    } else {
        "metadata_only"
    };
    let contributors=v["contributors"].as_array().into_iter().flatten().map(|c|json!({"name":c.get("displayName").or_else(||c.get("did")),"did":c["did"],"role":c["role"]})).collect::<Vec<_>>();
    let author = match r.kind {
        Kind::Like | Kind::Repost => target.as_ref().and_then(|t| t.get("author")).cloned(),
        Kind::Post => Some(local.account()),
        Kind::Article => contributors
            .iter()
            .find(|credit| matches!(credit["role"].as_str(), Some("author" | "writer")))
            .cloned(),
    };
    let mut links = Vec::new();
    let mut mentions = Vec::new();
    let mut tags = v["tags"].as_array().cloned().unwrap_or_default();
    for facet in v["facets"].as_array().into_iter().flatten() {
        for feature in facet["features"].as_array().into_iter().flatten() {
            match feature["$type"].as_str() {
                Some("app.bsky.richtext.facet#link") => {
                    links.push(json!({"uri":feature["uri"],"index":facet["index"]}))
                }
                Some("app.bsky.richtext.facet#mention") => {
                    mentions.push(json!({"did":feature["did"],"index":facet["index"]}))
                }
                Some("app.bsky.richtext.facet#tag") if !tags.contains(&feature["tag"]) => {
                    tags.push(feature["tag"].clone())
                }
                _ => {}
            }
        }
    }
    let dir = solstone_core_segment::SegmentDir::resolve(root, day, key, stream).ok()?;
    let mut item = summary(&local, &db);
    let fields = json!({"local_ref":local.coord(),"cid":r.cid,"account":local.account(),"author":author,"contributors":contributors,
        "published_at":r.time,"edited_at":v["updatedAt"],"upstream_state":if !local.removed{"live"}else if matches!(r.kind,Kind::Like|Kind::Repost){"undone_upstream"}else{"removed_upstream"},
        "text":v["text"],"facets":v["facets"],"document_links":v["links"],"discussion":v.get("bskyPostRef").and_then(|r|reference(root,&db,r)),"links":links,"mentions":mentions,"tags":tags,"langs":v["langs"],"content_warnings":v["labels"]["values"],
        "publication_name":publication_name,"description":description,"body_state":body_state,"body_text":body,"canonical_url":canonical_url,
        "parent":v.pointer("/reply/parent").and_then(|r|reference(root,&db,r)),"root":v.pointer("/reply/root").and_then(|r|reference(root,&db,r)),
        "target":target,"thread_turns":if r.kind==Kind::Post{thread(root,&db,&local)}else{vec![]},
        "attachments":super::media::descriptors(&db,dir.path(),r)});
    item.as_object_mut()?.extend(fields.as_object()?.clone());
    Some(item)
}
