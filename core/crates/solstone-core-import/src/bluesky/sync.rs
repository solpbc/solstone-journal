// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{
    landing,
    repository::{Kind, Page, ReadError, Record, Repository, STANDARD_DOCUMENT_COLLECTION},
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
    let paused: bool = db.query_row("SELECT paused FROM accounts WHERE did=?", [did], |r| {
        r.get(0)
    })?;
    if paused {
        return Ok(());
    }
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
            .map_err(|e| match e {
                solstone_core_oauth::atproto_client::AtprotoClientError::NoPds
                | solstone_core_oauth::atproto_client::AtprotoClientError::DidDocumentInvalid => {
                    Error::Account
                }
                _ => Error::Network,
            })?;
        store::fence(&db, did, generation)?;
        let previous: String =
            db.query_row("SELECT pds FROM accounts WHERE did=?", [did], |r| r.get(0))?;
        let moved = identity.pds != previous;
        let repo = Repository {
            http: &http,
            identity: &identity,
        };
        reconcile(root, &mut db, &repo, generation, &selection).map_err(|err| {
            if moved && err == Error::Network {
                Error::Migration
            } else {
                err
            }
        })
    })();
    if let Err(error) = read {
        let phase = match error {
            Error::Changed | Error::Busy => return read,
            Error::Storage | Error::Invalid | Error::Account => "needs_attention",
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
    ops: &'a dyn crate::publish::PublicationOperations,
}
impl Pass<'_> {
    fn apply(
        &self,
        db: &Connection,
        kind: Kind,
        collection: &str,
        epoch: i64,
        page: Page,
    ) -> Result<()> {
        let did = &self.repo.identity.did;
        for row in page.records {
            let key = row["uri"]
                .as_str()
                .map(store::identity_key)
                .unwrap_or_else(|| store::identity_key(&row.to_string()));
            match Record::read(did, kind, collection, row) {
                Ok(Some(mut record)) => {
                    record.handle.clone_from(&self.repo.identity.handle);
                    landing::land(self.root, db, &record, self.selection, epoch, self.ops)?;
                    db.execute(
                        "DELETE FROM unreadable WHERE did=? AND kind=? AND id=?",
                        params![did, collection, key],
                    )?;
                }
                Ok(None) => {
                    db.execute(
                        "DELETE FROM unreadable WHERE did=? AND kind=? AND id=?",
                        params![did, collection, key],
                    )?;
                }
                Err(_) => {
                    db.execute(
                        "INSERT OR REPLACE INTO unreadable(did,kind,id,epoch) VALUES(?,?,?,?)",
                        params![did, collection, key, epoch],
                    )?;
                }
            }
        }
        Ok(())
    }
    fn next(
        &self,
        db: &mut Connection,
        kind: Kind,
        collection: &str,
        head: &str,
        front: bool,
    ) -> Result<bool> {
        let did = &self.repo.identity.did;
        store::fence(db, did, self.generation)?;
        let (mut cursor, mut epoch, mut start, done): (Option<String>, i64, Option<String>, bool) =
            db.query_row(
                "SELECT cursor,epoch,head,finished FROM pages WHERE did=? AND kind=?",
                params![did, collection],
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
        db.execute(
            "UPDATE accounts SET active_kind=? WHERE did=? AND generation=?",
            params![collection, did, self.generation],
        )?;
        let page = match self.repo.list(collection, requested) {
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
        if collection == STANDARD_DOCUMENT_COLLECTION {
            let sites: BTreeSet<_> = page
                .records
                .iter()
                .filter_map(|row| {
                    let value = &row["value"];
                    if value["$type"] != STANDARD_DOCUMENT_COLLECTION {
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
        self.apply(&tx, kind, collection, epoch, page)?;
        if front && cursor.is_some() {
            tx.commit()?;
            return Ok(false);
        }
        let finished = next.is_none();
        let stable = end_head.as_deref() == Some(initial);
        if stable && finished {
            let unreadable: i64 = tx.query_row(
                "SELECT COUNT(*) FROM unreadable WHERE did=? AND kind=? AND epoch=?",
                params![did, collection, epoch],
                |r| r.get(0),
            )?;
            if unreadable == 0 {
                tx.execute(
                    "UPDATE items SET removed=1 WHERE did=? AND kind=? AND epoch<>?",
                    params![did, collection, epoch],
                )?;
            }
            tx.execute(
                "DELETE FROM unreadable WHERE did=? AND kind=? AND epoch<>?",
                params![did, collection, epoch],
            )?;
        }
        // Complete the traversal even if the head moves. Start reconciliation from
        // the front on the next invocation; never starve older pages by restarting early.
        tx.execute(
            "UPDATE pages SET cursor=?,epoch=?,head=?,finished=? WHERE did=? AND kind=?",
            params![next, epoch, initial, finished, did, collection],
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
    reconcile_with_operations(
        root,
        db,
        repo,
        generation,
        selection,
        &crate::publish::NativePublicationOperations,
    )
}

fn reconcile_with_operations(
    root: &Path,
    db: &mut Connection,
    repo: &Repository<'_>,
    generation: i64,
    selection: &Selection,
    ops: &dyn crate::publish::PublicationOperations,
) -> Result<()> {
    let deferred = crate::publish::DeferredDrainOperations::new(ops);
    let did = &repo.identity.did;
    let known: BTreeSet<_> = Kind::ALL
        .iter()
        .flat_map(|k| k.collections().iter().map(|c| (*c).to_string()))
        .collect();
    let supported = repo.collections()?;
    let unsupported = supported.difference(&known).collect::<Vec<_>>();
    let head = repo.head()?;
    {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        store::fence(&tx, did, generation)?;
        tx.execute(
            "UPDATE accounts SET handle=?,pds=?,last_checked=?,unsupported=?,phase='syncing',error=NULL,retry_at=NULL WHERE did=? AND generation=?",
            params![
                repo.identity.handle,
                repo.identity.pds,
                jiff::Timestamp::now().to_string(),
                serde_json::to_string(&unsupported).map_err(|_| Error::Storage)?,
                did,
                generation
            ],
        )?;
        // Seed page rows for any newly supported collection under an already-selected kind
        // without resetting existing collections' cursors or finished heads.
        for kind in &selection.kinds {
            for &collection in kind.collections() {
                tx.execute(
                    "INSERT OR IGNORE INTO pages(did,kind) VALUES (?,?)",
                    params![did, collection],
                )?;
            }
        }
        tx.commit()?;
    }

    let pass = Pass {
        root,
        repo,
        generation,
        selection,
        ops: &deferred,
    };
    let mut todo: BTreeSet<(Kind, &'static str)> = selection
        .kinds
        .iter()
        .flat_map(|&kind| {
            kind.collections()
                .iter()
                .map(move |&collection| (kind, collection))
        })
        .collect();
    for slice in 0..256 {
        if !crate::work_continues() {
            break;
        }
        let mut completed = Vec::new();
        for &(kind, collection) in &todo {
            if pass.next(db, kind, collection, &head, slice == 0)? {
                completed.push((kind, collection));
            }
        }
        for item in completed {
            todo.remove(&item);
        }
        if todo.is_empty() {
            break;
        }
    }
    super::media::fetch(root, db, repo, generation, &deferred)?;
    store::fence(db, did, generation)?;
    let current = todo.is_empty()
        && repo.head()? == head
        && selection.kinds.iter().all(|kind| {
            kind.collections().iter().all(|&collection| {
                db.query_row(
                    "SELECT finished AND head=? FROM pages WHERE did=? AND kind=?",
                    params![head, did, collection],
                    |r| r.get::<_, bool>(0),
                )
                .unwrap_or(false)
            })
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
    db.execute("UPDATE accounts SET active_kind=NULL,phase=?,last_success=CASE WHEN ? THEN ? ELSE last_success END WHERE did=? AND generation=?",params![phase,current,jiff::Timestamp::now().to_string(),did,generation])?;
    deferred.flush();
    Ok(())
}

#[cfg(test)]
#[path = "sync_tests.rs"]
mod tests;
