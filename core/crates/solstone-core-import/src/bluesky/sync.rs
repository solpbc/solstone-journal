// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{
    landing,
    repository::{Kind, Page, ReadError, Record, Repository},
    store::{self, Error, Result, Selection},
};
use rusqlite::{Connection, TransactionBehavior, params};
use solstone_core_oauth::{
    atproto_client::{DEFAULT_PLC_DIRECTORY, SystemHandleDns, resolve_identity},
    ssrf::SsrfHttpsClient,
};
use std::{collections::BTreeSet, path::Path, time::Duration};

impl From<ReadError> for Error {
    fn from(e: ReadError) -> Self {
        match e {
            ReadError::Unavailable => Self::Network,
            ReadError::Throttled { .. } => Self::Limited,
            ReadError::InvalidResponse => Self::Response,
        }
    }
}
pub fn all(root: &Path) -> Result<()> {
    let mut result = Ok(());
    for did in store::accounts(root)? {
        if let Err(error) = account(root, &did)
            && !matches!(error, Error::Busy | Error::Changed)
        {
            result = Err(error);
        }
    }
    result
}
pub fn account(root: &Path, did: &str) -> Result<()> {
    let mut db = store::open(root)?;
    let (generation, selection) = store::current(&db, did)?;
    let lock = root
        .join("imports/bluesky-source")
        .join(store::identity_key(did));
    let _runner = solstone_core_journal_io::hold_lock(
        lock,
        solstone_core_journal_io::LockOptions {
            timeout: Duration::ZERO,
            ..Default::default()
        },
    )
    .map_err(|_| Error::Busy)?;
    let wait: Option<i64> =
        db.query_row("SELECT retry_at FROM accounts WHERE did=?", [did], |r| {
            r.get(0)
        })?;
    if wait.is_some_and(|time| time > jiff::Timestamp::now().as_second()) {
        return Err(Error::Limited);
    }
    let read = (|| {
        let http = SsrfHttpsClient::new();
        let identity = resolve_identity(&http, &SystemHandleDns, did, DEFAULT_PLC_DIRECTORY)
            .map_err(|_| Error::Network)?;
        let repo = Repository {
            http: &http,
            identity: &identity,
        };
        reconcile(root, &mut db, &repo, generation, &selection)
    })();
    if let Err(error) = read {
        let phase = match error {
            Error::Changed | Error::Busy => return read,
            Error::Response | Error::Storage | Error::Invalid => "needs_attention",
            _ => "retrying",
        };
        let retry = (error == Error::Limited).then(|| jiff::Timestamp::now().as_second() + 300);
        db.execute("UPDATE accounts SET phase=?,error=?,retry_at=COALESCE(retry_at,?) WHERE did=? AND generation=?",params![phase,error.code(),retry,did,generation])?;
    }
    read
}

struct Pass<'a> {
    root: &'a Path,
    repo: &'a Repository<'a>,
    generation: i64,
    selection: &'a Selection,
}
impl Pass<'_> {
    fn apply(&self, db: &Connection, kind: Kind, epoch: i64, page: Page) -> Result<()> {
        let did = &self.repo.identity.did;
        for row in page.records {
            let key = store::identity_key(row["uri"].as_str().unwrap_or(&row.to_string()));
            match Record::read(did, kind, row) {
                Ok(record) => {
                    landing::land(self.root, db, &record, self.selection, epoch)?;
                    db.execute(
                        "DELETE FROM unreadable WHERE did=? AND kind=? AND id=?",
                        params![did, kind.collection(), key],
                    )?;
                }
                Err(_) => {
                    db.execute(
                        "INSERT OR REPLACE INTO unreadable(did,kind,id,epoch) VALUES(?,?,?,?)",
                        params![did, kind.collection(), key, epoch],
                    )?;
                }
            }
        }
        Ok(())
    }
    fn next(&self, db: &mut Connection, kind: Kind, head: &str, front: bool) -> Result<bool> {
        let did = &self.repo.identity.did;
        store::fence(db, did, self.generation)?;
        let (mut cursor, mut epoch, mut start, done): (Option<String>, i64, Option<String>, bool) =
            db.query_row(
                "SELECT cursor,epoch,head,finished FROM pages WHERE did=? AND kind=?",
                params![did, kind.collection()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;
        if done && start.as_deref() == Some(head) {
            return Ok(true);
        }
        if done {
            cursor = None;
            epoch += 1;
            start = None;
        }
        let initial = start.as_deref().unwrap_or(head);
        let requested = if front { None } else { cursor.as_deref() };
        let page = match self.repo.list(kind, requested) {
            Err(ReadError::Throttled {
                retry_after_seconds,
            }) => {
                let seconds = retry_after_seconds.unwrap_or(300).min(i64::MAX as u64) as i64;
                db.execute(
                    "UPDATE accounts SET retry_at=? WHERE did=? AND generation=?",
                    params![
                        jiff::Timestamp::now().as_second().saturating_add(seconds),
                        did,
                        self.generation
                    ],
                )?;
                return Err(Error::Limited);
            }
            other => other?,
        };
        let mut publications = Vec::new();
        if kind == Kind::Article {
            let sites: BTreeSet<_> = page
                .records
                .iter()
                .filter_map(|row| {
                    let value = &row["value"];
                    if value["$type"] != "site.standard.document" {
                        return None;
                    }
                    if let Some(since) = self.selection.since.as_ref()
                        && solstone_core_time::parse_rfc3339(value["publishedAt"].as_str()?)
                            .ok()?
                            .timestamp()
                            < solstone_core_time::parse_rfc3339(since).ok()?.timestamp()
                    {
                        return None;
                    }
                    value["site"]
                        .as_str()
                        .filter(|uri| uri.starts_with("at://"))
                })
                .collect();
            for site in sites {
                let known: bool = db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM publications WHERE uri=?)",
                    [site],
                    |r| r.get(0),
                )?;
                if !known && let Some((url, name)) = self.repo.publication(site) {
                    publications.push((site.to_owned(), url, name));
                }
            }
        }
        let next = page.cursor.clone();
        let end_head = if next.is_none() && (!front || cursor.is_none()) {
            Some(self.repo.head()?)
        } else {
            None
        };
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        store::fence(&tx, did, self.generation)?;
        for (site, url, name) in publications {
            tx.execute(
                "INSERT OR REPLACE INTO publications(uri,url,name) VALUES(?,?,?)",
                params![site, url, name],
            )?;
        }
        self.apply(&tx, kind, epoch, page)?;
        if front && cursor.is_some() {
            tx.commit()?;
            return Ok(false);
        }
        let finished = next.is_none();
        let stable = end_head.as_deref() == Some(initial);
        if stable && finished {
            let unreadable: i64 = tx.query_row(
                "SELECT COUNT(*) FROM unreadable WHERE did=? AND kind=? AND epoch=?",
                params![did, kind.collection(), epoch],
                |r| r.get(0),
            )?;
            if unreadable == 0 {
                tx.execute(
                    "UPDATE items SET removed=1 WHERE did=? AND kind=? AND epoch<>?",
                    params![did, kind.collection(), epoch],
                )?;
            }
            tx.execute(
                "DELETE FROM unreadable WHERE did=? AND kind=? AND epoch<>?",
                params![did, kind.collection(), epoch],
            )?;
        }
        // Complete the traversal even if the head moves. Start reconciliation from
        // the front on the next invocation; never starve older pages by restarting early.
        tx.execute(
            "UPDATE pages SET cursor=?,epoch=?,head=?,finished=? WHERE did=? AND kind=?",
            params![next, epoch, initial, finished, did, kind.collection()],
        )?;
        tx.commit()?;
        Ok(finished)
    }
}

fn reconcile(
    root: &Path,
    db: &mut Connection,
    repo: &Repository<'_>,
    generation: i64,
    selection: &Selection,
) -> Result<()> {
    let did = &repo.identity.did;
    let known: BTreeSet<_> = Kind::ALL
        .iter()
        .map(|k| k.collection().to_string())
        .collect();
    let supported = repo.collections()?;
    let unsupported = supported.difference(&known).collect::<Vec<_>>();
    let head = repo.head()?;
    db.execute("UPDATE accounts SET handle=?,pds=?,last_checked=?,unsupported=?,phase='syncing',error=NULL,retry_at=NULL WHERE did=? AND generation=?",params![repo.identity.handle,repo.identity.pds,jiff::Timestamp::now().to_string(),serde_json::to_string(&unsupported).map_err(|_|Error::Storage)?,did,generation])?;
    let paused: bool = db.query_row("SELECT paused FROM accounts WHERE did=?", [did], |r| {
        r.get(0)
    })?;
    let pass = Pass {
        root,
        repo,
        generation,
        selection,
    };
    let mut todo = selection.kinds.clone();
    for slice in 0..if paused { 1 } else { 256 } {
        if !crate::work_continues() {
            break;
        }
        let mut completed = Vec::new();
        for &kind in &todo {
            if pass.next(db, kind, &head, slice == 0)? {
                completed.push(kind);
            }
        }
        for kind in completed {
            todo.remove(&kind);
        }
        if todo.is_empty() {
            break;
        }
    }
    super::media::fetch(root, db, repo, generation)?;
    store::fence(db, did, generation)?;
    let current = todo.is_empty()
        && repo.head()? == head
        && selection.kinds.iter().all(|kind| {
            db.query_row(
                "SELECT finished AND head=? FROM pages WHERE did=? AND kind=?",
                params![head, did, kind.collection()],
                |r| r.get::<_, bool>(0),
            )
            .unwrap_or(false)
        });
    let unreadable: i64 =
        db.query_row("SELECT COUNT(*) FROM unreadable WHERE did=?", [did], |r| {
            r.get(0)
        })?;
    let phase = if current && unreadable == 0 {
        "current"
    } else {
        "partial"
    };
    db.execute("UPDATE accounts SET phase=?,last_success=CASE WHEN ? THEN ? ELSE last_success END WHERE did=? AND generation=?",params![phase,current,jiff::Timestamp::now().to_string(),did,generation])?;
    Ok(())
}

#[cfg(test)]
mod tests {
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
            let body = if request.url.contains("getLatestCommit") {
                json!({"cid":self.head.lock().unwrap().clone()})
            } else if request.url.contains("describeRepo") {
                json!({"did":self.identity.did,"collections":["app.bsky.feed.post","app.bsky.graph.follow"]})
            } else {
                assert!(request.url.contains("listRecords"));
                let rows = self.pages.lock().unwrap();
                if request.url.contains("cursor=older") {
                    json!({"records":&rows[1..]})
                } else if rows.len() > 1 {
                    json!({"records":&rows[..1],"cursor":"older"})
                } else {
                    json!({"records":&*rows})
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
}
