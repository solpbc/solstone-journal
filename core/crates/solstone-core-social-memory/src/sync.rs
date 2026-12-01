// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Advance a space using its authority's writer set and each writer's own
//! authenticated commit. A writer cannot grant membership, rename a group,
//! or provide content for another writer.

mod groups;

use crate::{
    ABOUT_COLLECTION, EXPERIENCE_COLLECTION, EXPERIENCE_SPACE_TYPE,
    archive::{Writer, check_value, star, supported},
    cli::Net,
    links::{self, Error, Link, Member},
    mac::{COMMIT, Challenge, RECORD, tid},
    photo,
    received::{self, Author, ReceivedExperience},
    space::{Session, SpaceAccess, SpaceError, authorize, json_body, space_authority},
    store,
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_oauth::{
    atproto_client::{
        AtprotoClientError, is_atproto_did, resolve_did_document, resolve_identity, xrpc_url,
    },
    ssrf::{HttpRequest, HttpResponse, OAuthHttpClient},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    time::Duration,
};

const BAD: SpaceError = SpaceError::Malformed("space synchronization response");
const MAX_PAGES: usize = 64;
const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_WRITER_SNAPSHOT_BYTES: usize = 8 * 1024 * 1024;
const MAX_SPACE_SNAPSHOT_BYTES: usize = 32 * 1024 * 1024;
const THREE_DAYS: i64 = 72 * 3600;
const MAX_BLOBS_PER_RECORD: usize = 12;
const MAX_BLOBS_PER_PASS: usize = 24;
const MAX_BLOB_BYTES_PER_PASS: usize = 40 * 1024 * 1024;
const MAX_BLOBS_PER_SPACE: usize = 200;
const MAX_BLOB_BYTES_PER_SPACE: usize = 256 * 1024 * 1024;

fn hash(text: &str) -> String {
    crate::record::hex(&Sha256::digest(text.as_bytes()))[..16].into()
}
fn checkpoint(root: &Path, space: &str) -> PathBuf {
    root.join("social/sync")
        .join(format!("{}.json", hash(space)))
}

#[derive(Default, Serialize, Deserialize)]
struct Snapshot {
    cursor: Option<String>,
    #[serde(default)]
    scanned_at: i64,
    #[serde(default)]
    suspended: BTreeSet<String>,
    writers: BTreeMap<String, Writer>,
}

struct Peer<'a> {
    http: &'a dyn OAuthHttpClient,
    access: &'a SpaceAccess,
    space: &'a str,
    did: &'a str,
    pds: &'a str,
}
impl Peer<'_> {
    fn read(
        &self,
        method: &str,
        params: &[(&str, &str)],
        mac: Option<&Challenge>,
        limit: usize,
    ) -> Result<HttpResponse, SpaceError> {
        let mut q = vec![("space", self.space)];
        q.extend_from_slice(params);
        let mut req = HttpRequest::get(xrpc_url(self.pds, method, &q))
            .with_timeout(Duration::from_secs(25))
            .with_max_body_bytes(limit);
        req.headers.extend(
            self.access
                .key
                .signed_headers(&self.access.credential, self.did)
                .map_err(SpaceError::Key)?,
        );
        if let Some(m) = mac {
            req.headers.push(("Accept-Signature".into(), m.request()));
        }
        let res = self
            .http
            .send(&req)
            .map_err(|e| SpaceError::Client(AtprotoClientError::Fetch(e)))?;
        if res.status != 200 {
            json_body(&res)?;
        }
        Ok(res)
    }
    fn signed(
        &self,
        method: &str,
        params: &[(&str, &str)],
        kem: &str,
        profile: &'static str,
    ) -> Result<(HttpResponse, Challenge), SpaceError> {
        let mac = Challenge::new(kem, profile)?;
        let mut q = vec![("repo", self.did)];
        q.extend_from_slice(params);
        Ok((self.read(method, &q, Some(&mac), MAX_BYTES)?, mac))
    }
    fn full(&self, kem: &str) -> Result<Writer, SpaceError> {
        let (res, mac) = self.signed("com.atproto.space.getRepo", &[], kem, COMMIT)?;
        star(&res, &mac, self.space, self.did)
    }
    fn incremental(&self, kem: &str, old: &Writer) -> Result<Writer, SpaceError> {
        let mut staged = old.clone();
        let mut cursor: Option<String> = None;
        let mut seen = BTreeSet::new();
        let mut n = 0;
        for _ in 0..MAX_PAGES {
            let mut params = vec![("since", old.rev.as_str()), ("limit", "100")];
            if let Some(ref c) = cursor {
                params.push(("cursor", c.as_str()));
            }
            let (res, mac) = self.signed("com.atproto.space.listRepoOps", &params, kem, COMMIT)?;
            let page = json_body(&res)?;
            let commit = &page["commit"];
            let hash = mac.verify_commit(&res, commit, self.space, self.did)?;
            let rev = commit["rev"].as_str().ok_or(BAD)?;
            if rev < old.rev.as_str() {
                return Err(BAD);
            }
            let ops = page["ops"].as_array().ok_or(BAD)?;
            if ops.len() > 100 {
                return Err(BAD);
            }
            for op in ops {
                let r = op["rev"].as_str().filter(|r| tid(r)).ok_or(BAD)?;
                if r <= old.rev.as_str() || r > rev {
                    return Err(BAD);
                }
                staged.apply(op)?;
            }
            n += res.body.len();
            if n > MAX_BYTES {
                return Err(BAD);
            }
            if let Some(next) = page["cursor"].as_str() {
                if ops.is_empty() || next.len() > 256 || !seen.insert(next.to_owned()) {
                    return Err(BAD);
                }
                cursor = Some(next.to_owned());
                continue;
            }
            staged.check_hash(&hash)?;
            staged.rev = rev.into();
            // A compacted operation can omit a value. Fetch only final live
            // records used by the journal and bind the response to its CID.
            for (path, entry) in &mut staged.entries {
                if supported(path) && entry.value.is_none() {
                    let (collection, rkey) = path.split_once('/').ok_or(BAD)?;
                    let (res, challenge) = self.signed(
                        "com.atproto.space.getRecord",
                        &[("collection", collection), ("rkey", rkey)],
                        kem,
                        RECORD,
                    )?;
                    n += res.body.len();
                    if n > MAX_BYTES {
                        return Err(BAD);
                    }
                    let record = json_body(&res)?;
                    let uri = format!("{}/{}/{}", self.space, self.did, path);
                    if record["uri"] != uri || record["cid"] != entry.cid {
                        return Err(BAD);
                    }
                    challenge.verify_record(&res, &uri, &entry.cid)?;
                    check_value(&entry.cid, &record["value"])?;
                    entry.value = Some(record["value"].clone());
                }
            }
            return Ok(staged);
        }
        Err(SpaceError::TooManyPages)
    }

    fn writer(&self, kem: &str, old: Option<&Writer>) -> Result<Writer, SpaceError> {
        let now = Timestamp::now().as_second();
        let result = if let Some(old) = old.filter(|s| {
            s.pds == self.pds
                && !s
                    .entries
                    .iter()
                    .any(|(p, e)| supported(p) && e.value.is_none())
                && now
                    .checked_sub(s.checked)
                    .is_some_and(|age| (0..THREE_DAYS).contains(&age))
        }) {
            let (res, mac) = self.signed("com.atproto.space.getLatestCommit", &[], kem, COMMIT)?;
            let latest = json_body(&res)?;
            let commit = &latest["commit"];
            let digest = mac.verify_commit(&res, commit, self.space, self.did)?;
            if commit["rev"] == old.rev && old.check_hash(&digest).is_ok() {
                Ok(old.clone())
            } else {
                match self.incremental(kem, old) {
                    Err(SpaceError::Malformed(_) | SpaceError::TooManyPages) => self.full(kem),
                    Err(SpaceError::Rejected {
                        error: Some(ref e), ..
                    }) if matches!(e.as_str(), "InvalidCursor" | "RecordNotFound") => {
                        self.full(kem)
                    }
                    other => other,
                }
            }
        } else {
            self.full(kem)
        };
        let mut writer = result?;
        writer.pds = self.pds.into();
        writer.checked = now;
        Ok(writer)
    }
}

fn changed(
    peer: &Peer<'_>,
    snap: &mut Snapshot,
) -> Result<(BTreeSet<String>, BTreeSet<String>), SpaceError> {
    let now = Timestamp::now().as_second();
    let full = !now
        .checked_sub(snap.scanned_at)
        .is_some_and(|age| (0..THREE_DAYS).contains(&age));
    let mut active: BTreeSet<_> = if full {
        snap.cursor = None;
        BTreeSet::new()
    } else {
        snap.writers.keys().cloned().collect()
    };
    let mut to_poll: BTreeSet<String> = if full {
        BTreeSet::new()
    } else {
        snap.writers
            .iter()
            .filter(|(_, w)| {
                !now.checked_sub(w.checked)
                    .is_some_and(|age| (0..THREE_DAYS).contains(&age))
            })
            .map(|(did, _)| did.clone())
            .collect()
    };
    let mut seen = BTreeSet::new();
    for _ in 0..MAX_PAGES {
        let mut params = vec![("limit", "100")];
        if let Some(c) = snap.cursor.as_deref() {
            params.push(("cursor", c));
        }
        let res = peer.read("com.atproto.space.listWriters", &params, None, 1024 * 1024)?;
        let page = json_body(&res)?;
        let repos = page["repos"].as_array().ok_or(BAD)?;
        if repos.len() > 100 {
            return Err(BAD);
        }
        for row in repos {
            let did = row["repo"]
                .as_str()
                .filter(|s| is_atproto_did(s))
                .ok_or(BAD)?;
            match row["$type"].as_str() {
                Some("com.atproto.space.defs#repoWrite") => {
                    active.insert(did.to_owned());
                    to_poll.insert(did.to_owned());
                    if active.len() > 1024 {
                        return Err(BAD);
                    }
                }
                Some("com.atproto.space.defs#repoRemoved") => {
                    active.remove(did);
                    to_poll.remove(did);
                    snap.writers.remove(did);
                }
                _ => return Err(BAD),
            }
        }
        match page["cursor"].as_str() {
            Some(next)
                if !repos.is_empty()
                    && !next.is_empty()
                    && next.len() <= 512
                    && seen.insert(next.to_owned()) =>
            {
                snap.cursor = Some(next.into())
            }
            None => {
                active.insert(peer.did.to_owned());
                to_poll.insert(peer.did.to_owned());
                for did in &active {
                    if !snap.writers.contains_key(did) {
                        to_poll.insert(did.clone());
                    }
                }
                snap.writers.retain(|did, _| active.contains(did));
                snap.suspended.retain(|did| active.contains(did));
                snap.scanned_at = now;
                return Ok((active, to_poll));
            }
            _ => return Err(BAD),
        }
    }
    Err(SpaceError::TooManyPages)
}

fn suspended(e: &SpaceError) -> bool {
    matches!(e,SpaceError::Rejected {error:Some(code),..} if matches!(code.as_str(),"RepoTakendown"|"RepoTakenDown"|"RepoDeactivated"|"RepoSuspended"))
}

fn apply_synced_writer(
    did: &str,
    authority: &str,
    snap: &mut Snapshot,
    writer_sizes: &mut BTreeMap<String, usize>,
    writer: Writer,
    writer_cap: usize,
    space_cap: usize,
) -> Result<(), SpaceError> {
    let size = match serde_json::to_vec(&writer) {
        Ok(encoded) => encoded.len(),
        Err(_) if did != authority => return Ok(()),
        Err(_) => return Err(BAD),
    };
    if did == authority {
        if size > MAX_BYTES {
            return Err(BAD);
        }
        snap.suspended.remove(did);
        snap.writers.insert(did.to_owned(), writer);
        writer_sizes.insert(did.to_owned(), size);
        return Ok(());
    }
    if size > writer_cap {
        // Isolate an oversized non-authority writer rather than stalling the whole space.
        return Ok(());
    }
    let other_bytes: usize = writer_sizes
        .iter()
        .filter(|(other, _)| other.as_str() != did)
        .map(|(_, len)| *len)
        .fold(0usize, usize::saturating_add);
    if other_bytes.saturating_add(size) > space_cap {
        return Ok(());
    }
    snap.suspended.remove(did);
    snap.writers.insert(did.to_owned(), writer);
    writer_sizes.insert(did.to_owned(), size);
    Ok(())
}

fn sync_writer(
    net: &Net,
    host: &Peer<'_>,
    authority: &str,
    snap: &mut Snapshot,
    did: &str,
    writer_sizes: &mut BTreeMap<String, usize>,
) -> Result<(), SpaceError> {
    let identity = match resolve_did_document(net.http.as_ref(), did, &net.plc) {
        Ok(ident) => ident,
        Err(_) if did != authority => return Ok(()),
        Err(err) => return Err(err.into()),
    };
    let Some(pds) = identity.pds else {
        return if did == authority { Err(BAD) } else { Ok(()) };
    };
    let Some(kem) = identity.kem else {
        return if did == authority { Err(BAD) } else { Ok(()) };
    };
    let peer = Peer {
        did,
        pds: &pds,
        ..*host
    };
    let attempt = match peer.writer(&kem, snap.writers.get(did)) {
        Err(SpaceError::Malformed("space MAC")) => {
            // Writer may have rotated its `#atproto_kem` key mid-sync; refresh once.
            if let Ok(refreshed) = resolve_did_document(net.http.as_ref(), did, &net.plc)
                && let (Some(new_pds), Some(new_kem)) = (refreshed.pds, refreshed.kem)
                && (new_kem != kem || new_pds != pds)
            {
                let retry_peer = Peer {
                    did,
                    pds: &new_pds,
                    ..*host
                };
                retry_peer.writer(&new_kem, snap.writers.get(did))
            } else {
                Err(SpaceError::Malformed("space MAC"))
            }
        }
        other => other,
    };
    match attempt {
        Ok(w) => apply_synced_writer(
            did,
            authority,
            snap,
            writer_sizes,
            w,
            MAX_WRITER_SNAPSHOT_BYTES,
            MAX_SPACE_SNAPSHOT_BYTES,
        ),
        Err(e) if did != authority && suspended(&e) => {
            snap.suspended.insert(did.to_owned());
            snap.writers.entry(did.to_owned()).or_default();
            Ok(())
        }
        // Only the authority can abort space sync; isolate failing peer writers.
        Err(_) if did != authority => Ok(()),
        Err(e) => Err(e),
    }
}

fn measure_writer_sizes(snap: &Snapshot) -> BTreeMap<String, usize> {
    snap.writers
        .iter()
        .map(|(did, writer)| {
            let len = serde_json::to_vec(writer).map_or(0, |b| b.len());
            (did.clone(), len)
        })
        .collect()
}

fn refresh(
    net: &Net,
    session: &Session<'_>,
    space: &str,
    snap: &mut Snapshot,
) -> Result<SpaceAccess, SpaceError> {
    let access = authorize(session, space, &net.plc)?;
    let authority = space_authority(space)?;
    let host = Peer {
        http: net.http.as_ref(),
        access: &access,
        space,
        did: authority,
        pds: &access.authority_pds,
    };
    let authority_policy = |s: &Snapshot| {
        s.writers
            .get(authority)
            .and_then(|w| w.entries.get("com.atproto.space.policy/self"))
            .map(|e| e.cid.clone())
    };
    let previous_policy = authority_policy(snap);
    let (_, mut to_poll) = changed(&host, snap)?;
    let mut writer_sizes = measure_writer_sizes(snap);
    // Sync the space authority first so peer writers can never delay or displace it.
    if to_poll.remove(authority) {
        sync_writer(net, &host, authority, snap, authority, &mut writer_sizes)?;
    }
    for did in to_poll {
        sync_writer(net, &host, authority, snap, &did, &mut writer_sizes)?;
    }
    if previous_policy.is_some() && previous_policy != authority_policy(snap) {
        snap.scanned_at = 0;
        let (active, _) = changed(&host, snap)?;
        writer_sizes = measure_writer_sizes(snap);
        let newly_discovered: Vec<String> = active
            .into_iter()
            .filter(|did| !snap.writers.contains_key(did))
            .collect();
        for did in newly_discovered {
            sync_writer(net, &host, authority, snap, &did, &mut writer_sizes)?;
        }
    }
    Ok(access)
}

fn load_checkpoint(root: &Path, space: &str) -> Snapshot {
    let path = checkpoint(root, space);
    solstone_core_journal_io::JournalRoot::open(root)
        .ok()
        .and_then(|journal| {
            let rel = path.strip_prefix(root).ok()?;
            solstone_core_journal_io::read_relative_file_bounded(&journal, rel, 128 * 1024 * 1024)
                .ok()
                .flatten()
        })
        .and_then(|d| serde_json::from_slice(&d.bytes).ok())
        .unwrap_or_default()
}

fn moderation_record_uri(space: &str, uri: &str) -> bool {
    let Some(tail) = uri.strip_prefix(space).and_then(|s| s.strip_prefix('/')) else {
        return false;
    };
    let mut parts = tail.split('/');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(did), Some(EXPERIENCE_COLLECTION), Some(rkey), None) => {
            is_atproto_did(did) && did.len() <= 512 && tid(rkey)
        }
        _ => false,
    }
}

fn moderation(writer: &Writer, roster: Option<&Writer>, space: &str) -> received::Moderation {
    let now = Timestamp::now();
    let mut result = received::Moderation::default();
    for (source, accounts_only) in std::iter::once((writer, false)).chain(roster.map(|w| (w, true)))
    {
        for (path, entry) in &source.entries {
            let Some((crate::LABEL_COLLECTION, _)) = path.split_once('/') else {
                continue;
            };
            let Some(label) = &entry.value else { continue };
            if label["$type"] != crate::LABEL_COLLECTION
                || label["val"] != "!takedown"
                || label.get("exp").is_some_and(|v| {
                    !v.as_str()
                        .and_then(|s| s.parse::<Timestamp>().ok())
                        .is_some_and(|t| t > now)
                })
            {
                continue;
            }
            let Some(uri) = label["uri"].as_str() else {
                continue;
            };
            let is_account = is_atproto_did(uri) && uri.len() <= 512;
            if !is_account && (accounts_only || !moderation_record_uri(space, uri)) {
                continue;
            }
            let cid = match label.get("cid") {
                None => None,
                Some(v) => {
                    let Some(s) = v
                        .as_str()
                        .filter(|s| s.len() <= 128 && s.parse::<cid::Cid>().is_ok())
                    else {
                        continue;
                    };
                    Some(s)
                }
            };
            result.add(uri, cid);
        }
    }
    result
}

fn metadata(net: &Net, space: &str, owner: &str, id: &str, snap: &Snapshot) -> Result<Link, Error> {
    let authority = space_authority(space)?;
    let writer = snap.writers.get(authority).ok_or(Error(
        403,
        "journal.window.facets.experiences.error.verify.person.started.space",
    ))?;
    let policy = writer
        .entries
        .get("com.atproto.space.policy/self")
        .and_then(|e| e.value.as_ref())
        .ok_or(Error(
            403,
            "journal.window.facets.experiences.error.space.publish.access.settings",
        ))?;
    if policy["$type"] != "com.atproto.space.policy"
        || policy["policy"]["$type"] != "com.atproto.memberspace.policy"
        || policy["policy"]["publishMembers"] != true
        || policy["policy"]["publishPolicy"] != true
        || policy["policy"]["publicWrite"] == true
        || policy["policy"]["publicRead"] == true
    {
        return Err(Error(
            403,
            "journal.window.facets.experiences.error.verify.read.space",
        ));
    }
    let mut role = if owner == authority {
        Some("authority")
    } else {
        None
    };
    let mut members = Vec::new();
    let mut add = |did: &str, write: bool| -> Result<(), Error> {
        let identity = resolve_identity(net.http.as_ref(), net.dns.as_ref(), did, &net.plc)
            .map_err(|_| {
                Error(
                    502,
                    "journal.window.facets.experiences.error.verify.member.space",
                )
            })?;
        let handle = identity.handle.unwrap_or_else(|| identity.did.clone());
        members.push(Member {
            did: identity.did,
            name: handle.clone(),
            handle,
            can_share: write,
        });
        Ok(())
    };
    if authority != owner {
        add(authority, true)?;
    }
    for (k, e) in &writer.entries {
        let Some(did) = k.strip_prefix("com.atproto.memberspace.member/") else {
            continue;
        };
        let Some(value) = e.value.as_ref() else {
            continue;
        };
        if !is_atproto_did(did)
            || value["$type"] != "com.atproto.memberspace.member"
            || value["read"] != true
        {
            continue;
        }
        let write = value["write"] == true;
        if did == owner {
            role = Some(if write { "writer" } else { "reader" });
        } else if did != authority {
            add(did, write)?;
        }
    }
    let role = role.ok_or(Error(
        403,
        "journal.window.facets.experiences.error.account.member.space",
    ))?;
    let about = writer
        .entries
        .get(&format!("{ABOUT_COLLECTION}/self"))
        .and_then(|e| e.value.as_ref())
        .filter(|v| v["$type"] == ABOUT_COLLECTION)
        .and_then(|v| v["name"].as_str())
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.chars().count() <= 120);
    let is_group = about.is_some() || members.len() > 1;
    let handle = members.first().map(|m| m.handle.clone());
    Ok(Link {
        id: id.into(),
        account: owner.into(),
        space: space.into(),
        kind: if is_group { "group" } else { "person" }.into(),
        name: about.or(handle.as_deref()).unwrap_or(authority).into(),
        handle: if !is_group { handle } else { None },
        members,
        role: role.into(),
        pending: false,
        moderation: Default::default(),
        policy_kind: String::new(),
        audience_unverified: false,
        member_lookup_after: None,
        access_lost: false,
        suspended_writers: snap.suspended.clone(),
        invited_at: None,
    })
}

pub use crate::received::blob_path;

pub fn matches_blob(cid: &str, bytes: &[u8]) -> bool {
    photo::raw_cid(bytes) == cid
}

pub fn images(record: &Value) -> impl Iterator<Item = &Value> {
    let moment_media = record["moments"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|m| m["media"].as_array().into_iter().flatten());
    let top_media = record["media"].as_array().into_iter().flatten();
    let segment_media = record["activities"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|a| a["segments"].as_array().into_iter().flatten())
        .flat_map(|s| s["media"].as_array().into_iter().flatten());
    moment_media
        .chain(top_media)
        .chain(segment_media)
        .filter(|m| m["$type"] == "app.solstone.memory.defs#image")
}

struct BlobBudget {
    pass_count: usize,
    pass_bytes: usize,
    space_count: usize,
    space_bytes: usize,
}

fn cache_images(
    root: &Path,
    peer: &Peer<'_>,
    record: &Value,
    budget: &mut BlobBudget,
) -> Result<(), Error> {
    use solstone_core_journal_io::{JournalRoot, journal_directory::JournalNamespace};
    let err = Error(
        500,
        "journal.window.facets.experiences.error.save.received.photo",
    );
    let journal = std::sync::Arc::new(JournalRoot::open(root).map_err(|_| err)?);
    let ns = JournalNamespace::new(journal.clone());
    for img in images(record).take(MAX_BLOBS_PER_RECORD) {
        if budget.pass_count >= MAX_BLOBS_PER_PASS
            || budget.pass_bytes >= MAX_BLOB_BYTES_PER_PASS
            || budget.space_count >= MAX_BLOBS_PER_SPACE
            || budget.space_bytes >= MAX_BLOB_BYTES_PER_SPACE
        {
            break;
        }
        let Some(cid) = img["blob"]["ref"]["$link"].as_str() else {
            continue;
        };
        let Some(path) = blob_path(peer.space, cid) else {
            continue;
        };
        if solstone_core_journal_io::read_relative_file_bounded(&journal, &path, 5_000_000)
            .map_err(|_| err)?
            .is_some_and(|prior| matches_blob(cid, &prior.bytes))
        {
            continue;
        }
        let Ok(res) = peer.read(
            "com.atproto.space.getBlob",
            &[("repo", peer.did), ("cid", cid)],
            None,
            5_000_000,
        ) else {
            continue;
        };
        if photo::raw_cid(&res.body) != cid {
            continue;
        }
        let size = res.body.len();
        if budget.pass_bytes.saturating_add(size) > MAX_BLOB_BYTES_PER_PASS
            || budget.space_bytes.saturating_add(size) > MAX_BLOB_BYTES_PER_SPACE
        {
            continue;
        }
        let Some(parent_rel) = path.parent() else {
            continue;
        };
        let parent = ns
            .directory(parent_rel, true)
            .map_err(|_| err)?
            .ok_or(err)?;
        let check = || ns.revalidate().map_err(|e| e.to_string());
        let outcome = solstone_core_journal_io::atomic_replace_from_bound_stage_checked(
            parent.as_ref(),
            parent.as_ref(),
            std::ffi::OsStr::new(cid),
            &res.body,
            0o600,
            &check,
        )
        .map_err(|_| err)?;
        #[cfg(unix)]
        let published = matches!(
            outcome,
            solstone_core_journal_io::BoundAtomicOutcome::Published { .. }
        );
        #[cfg(windows)]
        let published = matches!(
            outcome,
            solstone_core_journal_io::DetailedAtomicOutcome::Published
        );
        if !published {
            return Err(err);
        }
        budget.pass_count += 1;
        budget.pass_bytes = budget.pass_bytes.saturating_add(size);
        budget.space_count += 1;
        budget.space_bytes = budget.space_bytes.saturating_add(size);
    }
    Ok(())
}

fn materialize(
    root: &Path,
    net: &Net,
    link: &Link,
    snap: &Snapshot,
    access: &SpaceAccess,
) -> Result<(), Error> {
    let mut keep = received::list_space(root, &link.space)
        .map_err(|_| {
            Error(
                500,
                "journal.window.facets.experiences.error.read.received.memories",
            )
        })?
        .into_iter()
        .filter(|i| {
            let path = format!("{EXPERIENCE_COLLECTION}/{}", i.rkey);
            i.space == link.space
                && (link.suspended_writers.contains(&i.author.did)
                    || (i.hidden
                        && link
                            .moderation
                            .hides(&link.space, &i.author.did, &path, &i.cid)
                        && snap
                            .writers
                            .get(&i.author.did)
                            .is_some_and(|w| w.entries.contains_key(&path))))
        })
        .map(|i| i.id())
        .collect::<BTreeSet<_>>();
    let (space_count, space_bytes) =
        received::space_blob_usage(root, &link.space).unwrap_or((0, 0));
    let mut budget = BlobBudget {
        pass_count: 0,
        pass_bytes: 0,
        space_count,
        space_bytes,
    };
    let mut staged = Vec::new();
    let mut space_record_bytes = 0usize;
    for (did, writer) in &snap.writers {
        if did == &link.account || link.suspended_writers.contains(did) {
            continue;
        }
        let peer = Peer {
            http: net.http.as_ref(),
            access,
            space: &link.space,
            did,
            pds: &writer.pds,
        };
        let mut author = None;
        let mut writer_record_bytes = 0usize;
        // Stage newest TIDs first so an over-budget writer keeps its latest valid records.
        for (path, e) in writer.entries.iter().rev() {
            let Some((EXPERIENCE_COLLECTION, key)) = path.split_once('/') else {
                continue;
            };
            if link.moderation.hides(&link.space, did, path, &e.cid) {
                continue;
            }
            let Some(record) = &e.value else { continue };
            if !tid(key) || record["$type"] != EXPERIENCE_COLLECTION {
                continue;
            }
            let by = match &author {
                Some(a) => a,
                None => {
                    let handle =
                        resolve_identity(net.http.as_ref(), net.dns.as_ref(), did, &net.plc)
                            .ok()
                            .and_then(|ident| ident.handle)
                            .unwrap_or_else(|| did.clone());
                    author.insert(Author {
                        did: did.clone(),
                        handle,
                        name: None,
                    })
                }
            };
            let item = ReceivedExperience {
                author: by.clone(),
                space: link.space.clone(),
                link_id: link.id.clone(),
                cid: e.cid.clone(),
                rkey: key.into(),
                record: record.clone(),
                hidden: false,
            };
            if !item.is_valid() {
                continue;
            }
            let Ok(encoded) = serde_json::to_vec(&item) else {
                continue;
            };
            if encoded.len() > received::MAX_DOCUMENT {
                continue;
            }
            if writer_record_bytes.saturating_add(encoded.len()) > received::MAX_WRITER_SCAN_BYTES {
                break;
            }
            if space_record_bytes.saturating_add(encoded.len()) > received::MAX_SPACE_SCAN_BYTES {
                continue;
            }
            writer_record_bytes = writer_record_bytes.saturating_add(encoded.len());
            space_record_bytes = space_record_bytes.saturating_add(encoded.len());
            cache_images(root, &peer, record, &mut budget)?;
            keep.insert(item.id());
            staged.push(item);
        }
    }
    for item in staged {
        received::store_verified(root, &item).map_err(|_| {
            Error(
                500,
                "journal.window.facets.experiences.error.save.received.memory",
            )
        })?;
    }
    received::prune_space_link(root, &link.space, &link.id, &keep).map_err(|_| {
        Error(
            500,
            "journal.window.facets.experiences.error.remove.received.copy",
        )
    })?;
    let live_cids: BTreeSet<String> = received::list_space(root, &link.space)
        .map_err(|_| {
            Error(
                500,
                "journal.window.facets.experiences.error.read.received.memories",
            )
        })?
        .into_iter()
        .filter(|i| {
            i.space == link.space
                && !link.moderation.hides(
                    &link.space,
                    &i.author.did,
                    &format!("{EXPERIENCE_COLLECTION}/{}", i.rkey),
                    &i.cid,
                )
        })
        .flat_map(|i| {
            images(&i.record)
                .filter_map(|img| img["blob"]["ref"]["$link"].as_str().map(ToOwned::to_owned))
                .collect::<Vec<_>>()
        })
        .collect();
    received::retain_blobs(root, &link.space, &live_cids).map_err(|_| {
        Error(
            500,
            "journal.window.facets.experiences.error.remove.received.copy",
        )
    })?;
    Ok(())
}

#[cfg(test)]
pub(crate) fn clear_link(root: &Path, link: &Link) -> Result<(), Error> {
    let links = links::list(root)?;
    clear_link_with(root, link, &links)
}

pub(crate) fn clear_link_with(root: &Path, link: &Link, links: &[Link]) -> Result<(), Error> {
    let shared_elsewhere = links
        .iter()
        .any(|l| l.id != link.id && l.space == link.space && !l.access_lost);
    if shared_elsewhere {
        received::prune_space_link(root, &link.space, &link.id, &BTreeSet::new()).map_err(
            |_| {
                Error(
                    500,
                    "journal.window.facets.experiences.error.remove.received.copy",
                )
            },
        )?;
    } else {
        received::clear_space_records(root, &link.space).map_err(|_| {
            Error(
                500,
                "journal.window.facets.experiences.error.remove.received.copy",
            )
        })?;
        received::clear_blobs(root, &link.space).map_err(|_| {
            Error(
                500,
                "journal.window.facets.experiences.error.remove.received.copy",
            )
        })?;
        let path = checkpoint(root, &link.space);
        if let Err(e) = std::fs::remove_file(&path)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            return Err(Error(
                500,
                "journal.window.facets.experiences.error.remove.received.copy",
            ));
        }
        photo::Uploads::forget_space(root, &link.space)?;
    }
    if link.policy_kind == crate::ATGRP_POLICY_TYPE {
        let authority = space_authority(&link.space)?;
        if !links.iter().any(|l| {
            l.id != link.id
                && !l.access_lost
                && l.policy_kind == crate::ATGRP_POLICY_TYPE
                && space_authority(&l.space).ok() == Some(authority)
        }) {
            for kind in [
                crate::ATGRP_META_SPACE_TYPE,
                crate::ATGRP_MEMBERS_SPACE_TYPE,
            ] {
                let path = checkpoint(root, &groups::reference(authority, kind));
                if let Err(e) = std::fs::remove_file(path)
                    && e.kind() != std::io::ErrorKind::NotFound
                {
                    return Err(Error(
                        500,
                        "journal.window.facets.experiences.error.remove.received.copy",
                    ));
                }
            }
        }
    }
    crate::shares::forget_link(root, &link.id)
}

pub fn join(root: &Path, space: &str) -> Result<Link, Error> {
    let input = space.trim();
    groups::validate_input(input)?;
    links::network(root, |net, session| {
        let _guard = links::lock(root)?;
        let (target, roster) = groups::target(root, net, session, input)?;
        let space = target.as_str();
        let mut all = links::list(root)?;
        if let Some(l) = all
            .iter()
            .find(|l| l.account == session.did && l.space == space && !l.pending && !l.access_lost)
        {
            return Ok(l.clone());
        }
        let link_id = all
            .iter()
            .find(|l| l.account == session.did && l.space == space)
            .map(|l| l.id.clone())
            .unwrap_or_else(|| {
                let candidate = hash(space);
                if all.iter().any(|l| l.id == candidate) {
                    hash(&format!("{}\0{}", session.did, space))
                } else {
                    candidate
                }
            });
        let mut snap = Snapshot::default();
        let access = refresh(net, session, space, &mut snap).map_err(|err| match err {
            SpaceError::DelegationRejected { status: 401, .. } => Error(
                401,
                "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
            ),
            SpaceError::Rejected { status: 403, .. } => Error(
                403,
                "journal.window.facets.experiences.error.account.member.space",
            ),
            SpaceError::Rejected {
                error: Some(ref code),
                ..
            } if matches!(
                code.as_str(),
                "AccountNotAuthorized" | "NotAuthorized" | "AppNotAuthorized"
            ) =>
            {
                Error(
                    403,
                    "journal.window.facets.experiences.error.account.member.space",
                )
            }
            SpaceError::Rejected {
                status: 404 | 410, ..
            } => Error(404, "journal.window.facets.experiences.error.find.link"),
            SpaceError::Rejected {
                error: Some(ref code),
                ..
            } if matches!(code.as_str(), "SpaceNotFound" | "SpaceDeleted") => {
                Error(404, "journal.window.facets.experiences.error.find.link")
            }
            other => other.into(),
        })?;
        let (link, group_checkpoints) = groups::Context { root, net, session }.link(
            space,
            &link_id,
            &snap,
            all.iter().find(|l| l.id == link_id),
            roster,
        )?;
        materialize(root, net, &link, &snap, &access)?;
        store::write_compact(&checkpoint(root, space), &snap)?;
        if let Some(checkpoints) = group_checkpoints {
            checkpoints.save(root)?;
        }
        all.retain(|l| l.account != session.did || l.space != space);
        all.push(link.clone());
        links::save(root, &all)?;
        Ok(link)
    })
}

fn authority_error(
    root: &Path,
    link: &mut Link,
    all: &[Link],
    error: SpaceError,
) -> Result<(), Error> {
    match error {
        SpaceError::Rejected { error: Some(e), .. } if e == "SpaceDeleted" => {
            clear_link_with(root, link, all)?;
            link.access_lost = true;
            Ok(())
        }
        e if suspended(&e) => {
            link.suspended_writers
                .insert(space_authority(&link.space)?.into());
            Ok(())
        }
        SpaceError::Rejected {
            status,
            error: Some(ref code),
        } if (400..500).contains(&status)
            && matches!(
                code.as_str(),
                "SpaceNotFound" | "AccountNotAuthorized" | "NotAuthorized" | "AppNotAuthorized"
            ) =>
        {
            link.access_lost = true;
            Ok(())
        }
        other => Err(other.into()),
    }
}

pub fn sync(root: &Path) -> Result<(), Error> {
    if links::list(root)?.is_empty() {
        return Ok(());
    }
    links::network(root, |net, session| {
        let _guard = links::lock(root)?;
        let mut all = links::list(root)?;
        let mut first_error = None;
        for idx in 0..all.len() {
            if all[idx].pending || all[idx].account != session.did || all[idx].access_lost {
                continue;
            }
            let path = checkpoint(root, &all[idx].space);
            let mut snap = load_checkpoint(root, &all[idx].space);
            let result = match refresh(net, session, &all[idx].space, &mut snap) {
                Ok(access) => (|| {
                    let (mut verified, group_checkpoints) = groups::Context { root, net, session }
                        .link(&all[idx].space, &all[idx].id, &snap, Some(&all[idx]), None)?;
                    verified.invited_at = all[idx].invited_at.clone();
                    materialize(root, net, &verified, &snap, &access)?;
                    if snap
                        .writers
                        .iter()
                        .any(|(did, w)| did != &all[idx].account && !w.entries.is_empty())
                    {
                        verified.invited_at = None;
                    }
                    store::write_compact(&path, &snap)?;
                    if let Some(checkpoints) = group_checkpoints {
                        checkpoints.save(root)?;
                    }
                    all[idx] = verified;
                    Ok(())
                })(),
                Err(e) => {
                    let others: Vec<Link> = all
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| *i != idx)
                        .map(|(_, l)| l.clone())
                        .collect();
                    authority_error(root, &mut all[idx], &others, e)
                }
            };
            if let Err(e) = result {
                if all[idx].policy_kind == crate::ATGRP_POLICY_TYPE {
                    all[idx].audience_unverified = true;
                }
                if matches!(e.0, 403 | 404) {
                    all[idx].access_lost = true;
                }
                first_error.get_or_insert(e);
            }
        }
        links::save(root, &all)?;
        first_error.map_or(Ok(()), Err)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{archive::Entry, space::tests::Routes};
    use serde_json::json;
    #[test]
    fn temporary_failure_revocation_and_suspension_preserve_the_last_copy() {
        let dir = tempfile::tempdir().unwrap();
        let record:ReceivedExperience=serde_json::from_value(json!({
            "author":{"did":"did:plc:sender","handle":"sender.test"},
            "space":"at:space/did:plc:authority/app.solstone.memory.shared/3n2wamhgx6k2n",
            "link_id":"link-one","cid":"bafyreigzgrhazmmij5kv2t4g5mbs3z2dpuufjvbf3ix7e4liphntcntog4",
            "rkey":"3n2wamhgx6k2o","hidden":false,
            "record":{"$type":EXPERIENCE_COLLECTION,"startedAt":"2026-11-20T12:00:00Z","createdAt":"2026-11-20T12:00:00Z","futureField":{"foo":"bar"}}
        })).unwrap();
        let mut link:Link=serde_json::from_value(json!({"space":record.space,"id":record.link_id,"account":"did:plc:owner","kind":"group","name":"garden","members":[],"pending":false,"role":"writer"})).unwrap();
        received::store_verified(dir.path(), &record).unwrap();
        let err = |status, code: &str| SpaceError::Rejected {
            status,
            error: Some(code.to_owned()),
        };
        assert_eq!(
            authority_error(dir.path(), &mut link, &[], err(502, "UpstreamFailure"))
                .unwrap_err()
                .0,
            502
        );
        assert!(!link.access_lost);
        for code in ["RepoTakendown", "RepoDeactivated", "RepoSuspended"] {
            authority_error(dir.path(), &mut link, &[], err(403, code)).unwrap();
            assert!(!link.access_lost);
            assert!(link.suspended_writers.contains("did:plc:authority"));
        }
        for (status, code) in [
            (403, "NotAuthorized"),
            (400, "AccountNotAuthorized"),
            (404, "SpaceNotFound"),
        ] {
            link.access_lost = false;
            authority_error(dir.path(), &mut link, &[], err(status, code)).unwrap();
            assert!(link.access_lost);
            assert!(received::load(dir.path(), &record.id()).unwrap().is_some());
        }
        authority_error(dir.path(), &mut link, &[], err(410, "SpaceDeleted")).unwrap();
        assert!(received::load(dir.path(), &record.id()).unwrap().is_none());
    }

    #[test]
    fn only_the_authoritys_snapshot_can_name_a_group_or_grant_access() {
        let owner = "did:plc:owner";
        let other = "did:plc:other";
        let space = format!("at:space/{owner}/{EXPERIENCE_SPACE_TYPE}/3n2wamhgx6k2n");
        let net = Net::for_test(std::sync::Arc::new(Routes::new(vec![])));
        let mut authority = Writer::default();
        let policy = json!({"$type":"com.atproto.space.policy","policy":{"$type":"com.atproto.memberspace.policy","publishMembers":true,"publishPolicy":true}});
        let about = json!({"$type":ABOUT_COLLECTION,"name":"Garden"});
        for (path, value) in [
            ("com.atproto.space.policy/self", policy),
            ("app.solstone.memory.about/self", about),
        ] {
            authority.entries.insert(
                path.into(),
                Entry {
                    cid: String::new(),
                    value: Some(value),
                },
            );
        }
        let mut foreign = authority.clone();
        foreign
            .entries
            .get_mut("app.solstone.memory.about/self")
            .unwrap()
            .value
            .as_mut()
            .unwrap()["name"] = "Other name".into();
        let mut snap = Snapshot::default();
        snap.writers.insert(other.into(), foreign);
        assert_eq!(
            metadata(&net, &space, owner, "link", &snap).unwrap_err().0,
            403
        );
        snap.writers.insert(owner.into(), authority);
        assert_eq!(
            metadata(&net, &space, owner, "link", &snap).unwrap().name,
            "Garden"
        );
    }

    #[test]
    fn oversized_non_authority_writer_is_isolated_without_stalling_space() {
        let authority = "did:plc:authority";
        let peer_big = "did:plc:bigpeer";
        let peer_good = "did:plc:goodpeer";
        let mut snap = Snapshot::default();
        let mut sizes = BTreeMap::new();

        let make_writer = |pad: usize| {
            let mut w = Writer::default();
            w.entries.insert(
                format!("{EXPERIENCE_COLLECTION}/3n2wamhgx6k2o"),
                Entry {
                    cid: "bafyreigzgrhazmmij5kv2t4g5mbs3z2dpuufjvbf3ix7e4liphntcntog4".into(),
                    value: Some(json!({
                        "$type": EXPERIENCE_COLLECTION,
                        "startedAt": "2026-11-20T12:00:00Z",
                        "createdAt": "2026-11-20T12:00:00Z",
                        "pad": "x".repeat(pad),
                    })),
                },
            );
            w
        };

        // Authority syncs cleanly.
        apply_synced_writer(
            authority,
            authority,
            &mut snap,
            &mut sizes,
            make_writer(64),
            1024,
            2048,
        )
        .unwrap();
        assert!(snap.writers.contains_key(authority));

        // Oversized non-authority writer is silently skipped (does NOT error or stall).
        apply_synced_writer(
            peer_big,
            authority,
            &mut snap,
            &mut sizes,
            make_writer(4096),
            1024,
            2048,
        )
        .unwrap();
        assert!(!snap.writers.contains_key(peer_big));

        // Sibling good peer writer still syncs cleanly right after the oversized peer.
        apply_synced_writer(
            peer_good,
            authority,
            &mut snap,
            &mut sizes,
            make_writer(64),
            1024,
            2048,
        )
        .unwrap();
        assert!(snap.writers.contains_key(peer_good));
    }

    #[test]
    fn last_group_link_owns_the_shared_authority_checkpoints() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let authority = "did:plc:group";
        let link = |id: &str, key: &str| -> Link {
            serde_json::from_value(json!({
                "space": format!("at:space/{authority}/{EXPERIENCE_SPACE_TYPE}/{key}"),
                "id":id, "account":"did:plc:owner", "name":"memories", "kind":"group",
                "members":[], "role":"reader", "pending":false, "policy_kind":crate::ATGRP_POLICY_TYPE
            })).unwrap()
        };
        let a = link("one", "3n2wamhgx6k2n");
        let b = link("two", "3n2wamhgx6k2p");
        let shared = [
            crate::ATGRP_META_SPACE_TYPE,
            crate::ATGRP_MEMBERS_SPACE_TYPE,
        ]
        .map(|kind| checkpoint(root, &groups::reference(authority, kind)));
        for path in &shared {
            store::write_compact(path, &Snapshot::default()).unwrap();
        }
        links::save(root, &[a.clone(), b.clone()]).unwrap();
        clear_link(root, &a).unwrap();
        assert!(shared.iter().all(|p| p.exists()));
        // Simulate two links both hitting SpaceDeleted in a single sync() pass:
        // passing the live in-memory sibling slice removes the shared checkpoints.
        let mut a_deleted = a.clone();
        let mut b_deleted = b.clone();
        let deleted = SpaceError::Rejected {
            status: 410,
            error: Some("SpaceDeleted".into()),
        };
        authority_error(
            root,
            &mut a_deleted,
            std::slice::from_ref(&b_deleted),
            deleted.clone(),
        )
        .unwrap();
        assert!(a_deleted.access_lost);
        assert!(shared.iter().all(|p| p.exists()));
        authority_error(
            root,
            &mut b_deleted,
            std::slice::from_ref(&a_deleted),
            deleted,
        )
        .unwrap();
        assert!(b_deleted.access_lost);
        assert!(shared.iter().all(|p| !p.exists()));
    }

    #[test]
    fn clear_link_succeeds_even_with_oversized_or_corrupt_stored_records() {
        let dir = tempfile::tempdir().unwrap();
        let space_a = "at:space/did:plc:autha/app.solstone.memory.shared/3n2wamhgx6k2n";
        let space_b = "at:space/did:plc:authb/app.solstone.memory.shared/3n2wamhgx6k2m";

        let link_a: Link = serde_json::from_value(json!({
            "space": space_a,
            "id": "link-a",
            "account": "did:plc:owner",
            "kind": "group",
            "name": "bloated",
            "members": [],
            "pending": false,
            "role": "writer"
        }))
        .unwrap();
        let link_b: Link = serde_json::from_value(json!({
            "space": space_b,
            "id": "link-b",
            "account": "did:plc:owner",
            "kind": "group",
            "name": "healthy",
            "members": [],
            "pending": false,
            "role": "writer"
        }))
        .unwrap();
        links::save(dir.path(), &[link_a.clone(), link_b.clone()]).unwrap();

        let healthy: ReceivedExperience = serde_json::from_value(json!({
            "author": {"did": "did:plc:sender", "handle": "sender.test"},
            "space": space_b,
            "link_id": "link-b",
            "cid": "bafyreigzgrhazmmij5kv2t4g5mbs3z2dpuufjvbf3ix7e4liphntcntog4",
            "rkey": "3n2wamhgx6k2o",
            "hidden": false,
            "record": {"$type": EXPERIENCE_COLLECTION, "startedAt": "2026-11-20T12:00:00Z", "createdAt": "2026-11-20T12:00:00Z", "futureField": {"foo": "bar"}}
        }))
        .unwrap();
        received::store_verified(dir.path(), &healthy).unwrap();

        // Plant a corrupt oversized (>MAX_DOCUMENT) file in space A's writers directory.
        let bad_dir = dir
            .path()
            .join("social/received")
            .join(hash(space_a))
            .join("writers")
            .join(hash("did:plc:attacker"));
        std::fs::create_dir_all(&bad_dir).unwrap();
        let huge_file = bad_dir.join("3n2wamhgx6k2z.json");
        std::fs::write(&huge_file, vec![b'!'; received::MAX_DOCUMENT + 1024]).unwrap();

        // Leaving/closing link A succeeds unconditionally and leaves link B untouched.
        clear_link(dir.path(), &link_a).unwrap();
        assert!(!huge_file.exists());
        let remaining = received::list(dir.path()).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id(), healthy.id());
    }
}
