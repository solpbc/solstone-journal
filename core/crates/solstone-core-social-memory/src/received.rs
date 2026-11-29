// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Local copies of verified experience records, separated by space and writer.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::record_content::tid;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{
    FileObservation, JournalEntryKind, JournalRoot,
    journal_directory::{JournalDirectory, JournalNamespace},
};
use solstone_core_oauth::atproto_client::{is_atproto_did, normalize_handle};

const ROOT: &str = "social/received";
// A 1 MiB DAG-CBOR record can expand sixfold when JSON escapes control
// characters. The remaining bytes cover verified attribution and link data.
const MAX_DOCUMENT: usize = 6 * 1024 * 1024 + 16 * 1024;
const MAX_SCAN_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Author {
    pub did: String,
    pub handle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReceivedExperience {
    pub author: Author,
    pub space: String,
    pub link_id: String,
    pub cid: String,
    pub rkey: String,
    pub hidden: bool,
    pub record: Value,
}

#[derive(Deserialize)]
struct LinkVisibility {
    id: String,
    space: String,
    #[serde(default)]
    name: Option<String>,
    pending: bool,
    #[serde(default)]
    suspended_writers: BTreeSet<String>,
}

/// A bounded snapshot of published links and writers whose data may be displayed.
pub struct Visibility(BTreeMap<String, LinkVisibility>);

impl Visibility {
    pub fn load(journal: &Path) -> io::Result<Self> {
        let root = JournalRoot::open(journal).map_err(io::Error::other)?;
        let observation = solstone_core_journal_io::read_relative_file_bounded(
            &root,
            Path::new("social/links.json"),
            4 * 1024 * 1024,
        )
        .map_err(io::Error::other)?;
        let mut by_id = BTreeMap::new();
        if let Some(file) = observation {
            for link in serde_json::from_slice::<Vec<LinkVisibility>>(&file.bytes)? {
                if by_id.insert(link.id.clone(), link).is_some() {
                    return Err(invalid());
                }
            }
        }
        Ok(Self(by_id))
    }

    /// Local hiding is an independent owner choice. This check only verifies
    /// that the receiving link still publishes the named writer's records.
    pub fn allows(&self, item: &ReceivedExperience) -> bool {
        self.0.get(&item.link_id).is_some_and(|link| {
            !link.pending
                && link.space == item.space
                && !link.suspended_writers.contains(&item.author.did)
                && crate::space::space_authority(&link.space)
                    .is_ok_and(|authority| !link.suspended_writers.contains(authority))
        })
    }

    pub fn space_label(&self, item: &ReceivedExperience) -> Option<&str> {
        self.0
            .get(&item.link_id)
            .filter(|link| link.space == item.space)
            .and_then(|link| link.name.as_deref())
            .map(str::trim)
            .filter(|name| !name.is_empty())
    }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid received experience")
}

fn digest(value: &str) -> String {
    crate::record::hex(&Sha256::digest(value.as_bytes()))[..16].to_owned()
}

fn is_hash(value: &str) -> bool {
    value.len() == 16
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn path_for(id: &str) -> io::Result<PathBuf> {
    let mut parts = id.split('.');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(space), Some(writer), Some(key), None)
            if is_hash(space) && is_hash(writer) && tid(key) =>
        {
            Ok(Path::new(ROOT)
                .join(space)
                .join("writers")
                .join(writer)
                .join(format!("{key}.json")))
        }
        _ => Err(invalid()),
    }
}

// Unrecognized properties and open union members are forward compatible. Fields
// the journal interprets must satisfy their declared types, formats, and bounds.

fn valid_str(value: &Value, max_bytes: usize) -> bool {
    value.as_str().is_some_and(|s| s.len() <= max_bytes)
}

fn valid_datetime(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|s| s.len() <= 64 && s.parse::<jiff::Timestamp>().is_ok())
}

fn valid_did(value: &Value) -> bool {
    value.as_str().is_some_and(is_atproto_did)
}

fn valid_cid(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|s| s.len() <= 128 && s.parse::<cid::Cid>().is_ok())
}

fn valid_uri(value: &Value) -> bool {
    value.as_str().is_some_and(|s| {
        !s.is_empty()
            && s.len() <= 8192
            && s.contains(':')
            && !s
                .bytes()
                .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    })
}

fn valid_at_uri(value: &Value) -> bool {
    value.as_str().is_some_and(|s| {
        !s.is_empty()
            && s.len() <= 8192
            && (s.starts_with("at://") || s.starts_with("at:space/"))
            && !s
                .bytes()
                .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    })
}

fn valid_language(value: &Value) -> bool {
    value.as_str().is_some_and(|s| {
        !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

fn valid_array(value: &Value, max_len: usize, item_ok: impl Fn(&Value) -> bool) -> bool {
    value
        .as_array()
        .is_some_and(|arr| arr.len() <= max_len && arr.iter().all(item_ok))
}

fn valid_blob(value: &Value, accept: &[&str], max_size: u64) -> bool {
    value["$type"] == "blob"
        && valid_cid(&value["ref"]["$link"])
        && value["mimeType"].as_str().is_some_and(|mime| {
            accept.iter().any(|pattern| {
                *pattern == mime
                    || pattern
                        .strip_suffix('*')
                        .is_some_and(|prefix| mime.starts_with(prefix) && mime.len() > prefix.len())
            })
        })
        && value["size"].as_u64().is_some_and(|size| size <= max_size)
}

fn valid_union_type(value: &Value) -> Option<&str> {
    value
        .as_object()?
        .get("$type")?
        .as_str()
        .filter(|name| !name.is_empty() && !name.starts_with('#') && name.len() <= 384)
}

fn valid_aspect_ratio(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.get("width")
            .and_then(Value::as_i64)
            .is_some_and(|w| w >= 1)
            && obj
                .get("height")
                .and_then(Value::as_i64)
                .is_some_and(|h| h >= 1)
    })
}

fn valid_participant(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.contains_key("name")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "name" => valid_str(v, 1200),
                "did" => valid_did(v),
                "role" => valid_str(v, 64),
                "ref" => valid_at_uri(v),
                _ => true,
            })
    })
}

fn valid_place_name(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.contains_key("name")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "$type" => valid_str(v, 384),
                "name" => valid_str(v, 2000),
                _ => true,
            })
    })
}

fn valid_location_union(value: &Value) -> bool {
    match valid_union_type(value) {
        Some("app.solstone.memory.defs#placeName") => valid_place_name(value),
        Some(_) => true,
        None => false,
    }
}

fn valid_image(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.contains_key("blob")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "$type" => valid_str(v, 384),
                "blob" => valid_blob(v, &["image/*"], 5_000_000),
                "alt" => valid_str(v, 20_000),
                "caption" => valid_str(v, 10_000),
                "aspectRatio" => valid_aspect_ratio(v),
                "mimeType" => valid_str(v, 128),
                "capturedAt" => valid_datetime(v),
                _ => true,
            })
    })
}

fn valid_audio(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.contains_key("blob")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "$type" => valid_str(v, 384),
                "blob" => valid_blob(v, &["audio/*", "video/mp4", "video/webm"], 50_000_000),
                "durationMs" => v.as_i64().is_some_and(|n| n >= 0),
                "alt" => valid_str(v, 20_000),
                "transcript" => valid_str(v, 20_000),
                "mimeType" => valid_str(v, 128),
                "capturedAt" => valid_datetime(v),
                _ => true,
            })
    })
}

fn valid_video(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.contains_key("blob")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "$type" => valid_str(v, 384),
                "blob" => valid_blob(v, &["video/mp4", "video/webm"], 50_000_000),
                "poster" => valid_blob(v, &["image/*"], 1_000_000),
                "aspectRatio" => valid_aspect_ratio(v),
                "durationMs" => v.as_i64().is_some_and(|n| n >= 0),
                "alt" => valid_str(v, 20_000),
                "mimeType" => valid_str(v, 128),
                "capturedAt" => valid_datetime(v),
                _ => true,
            })
    })
}

fn valid_external(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.contains_key("uri")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "$type" => valid_str(v, 384),
                "uri" => valid_uri(v),
                "title" => valid_str(v, 3000),
                "description" => valid_str(v, 10_000),
                "thumb" => valid_blob(v, &["image/*"], 1_000_000),
                _ => true,
            })
    })
}

fn valid_media_union(value: &Value) -> bool {
    match valid_union_type(value) {
        Some("app.solstone.memory.defs#image") => valid_image(value),
        Some("app.solstone.memory.defs#audio") => valid_audio(value),
        Some("app.solstone.memory.defs#video") => valid_video(value),
        Some("app.solstone.memory.defs#external") => valid_external(value),
        Some(_) => true,
        None => false,
    }
}

fn valid_reference_union(value: &Value) -> bool {
    match valid_union_type(value) {
        Some("app.solstone.memory.defs#recordRef") => value.as_object().is_some_and(|obj| {
            obj.contains_key("uri")
                && obj.iter().all(|(k, v)| match k.as_str() {
                    "$type" => valid_str(v, 384),
                    "uri" => valid_at_uri(v),
                    "cid" => valid_cid(v),
                    "relation" => valid_str(v, 64),
                    _ => true,
                })
        }),
        Some("app.solstone.memory.defs#uriRef") => value.as_object().is_some_and(|obj| {
            obj.contains_key("uri")
                && obj.iter().all(|(k, v)| match k.as_str() {
                    "$type" => valid_str(v, 384),
                    "uri" => valid_uri(v),
                    "title" => valid_str(v, 3000),
                    "relation" => valid_str(v, 64),
                    _ => true,
                })
        }),
        Some(_) => true,
        None => false,
    }
}

fn valid_moment(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.contains_key("startedAt")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "id" => valid_str(v, 64),
                "startedAt" => valid_datetime(v),
                "endedAt" => valid_datetime(v),
                "summary" => valid_str(v, 15_000),
                "facets" => valid_array(v, 50, Value::is_object),
                "media" => valid_array(v, 12, valid_media_union),
                "locations" => valid_array(v, 4, valid_location_union),
                "people" => valid_array(v, 50, valid_participant),
                "activityIds" => valid_array(v, 50, |id| valid_str(id, 64)),
                _ => true,
            })
    })
}

fn valid_segment(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.contains_key("startedAt")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "id" => valid_str(v, 64),
                "startedAt" => valid_datetime(v),
                "endedAt" => valid_datetime(v),
                "summary" => valid_str(v, 15_000),
                "facets" => valid_array(v, 50, Value::is_object),
                "media" => valid_array(v, 12, valid_media_union),
                _ => true,
            })
    })
}

fn valid_activity_detail(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.contains_key("startedAt")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "id" => valid_str(v, 64),
                "title" => valid_str(v, 3000),
                "summary" => valid_str(v, 20_000),
                "facets" => valid_array(v, 100, Value::is_object),
                "kind" => valid_str(v, 64),
                "startedAt" => valid_datetime(v),
                "endedAt" => valid_datetime(v),
                "segments" => valid_array(v, 200, valid_segment),
                _ => true,
            })
    })
}

pub(crate) fn is_valid_experience_record(value: &Value) -> bool {
    value.as_object().is_some_and(|obj| {
        obj.get("$type").and_then(Value::as_str) == Some(crate::EXPERIENCE_COLLECTION)
            && obj.contains_key("startedAt")
            && obj.contains_key("createdAt")
            && obj.iter().all(|(k, v)| match k.as_str() {
                "$type" => true,
                "title" => valid_str(v, 3000),
                "summary" => valid_str(v, 20_000),
                "facets" => valid_array(v, 100, Value::is_object),
                "startedAt" => valid_datetime(v),
                "endedAt" => valid_datetime(v),
                "timezone" => valid_str(v, 64),
                "timePrecision" => valid_str(v, 32),
                "people" => valid_array(v, 100, valid_participant),
                "locations" => valid_array(v, 10, valid_location_union),
                "moments" => valid_array(v, 100, valid_moment),
                "media" => valid_array(v, 24, valid_media_union),
                "activities" => valid_array(v, 100, valid_activity_detail),
                "references" => valid_array(v, 50, valid_reference_union),
                "authorship" => valid_str(v, 64),
                "langs" => valid_array(v, 5, valid_language),
                "labels" => valid_union_type(v).is_some(),
                "createdAt" => valid_datetime(v),
                "updatedAt" => valid_datetime(v),
                _ => true,
            })
    })
}

impl ReceivedExperience {
    pub fn id(&self) -> String {
        format!(
            "{}.{}.{}",
            digest(&self.space),
            digest(&self.author.did),
            self.rkey
        )
    }

    pub(crate) fn is_valid(&self) -> bool {
        is_atproto_did(&self.author.did)
            && (normalize_handle(&self.author.handle).as_deref()
                == Some(self.author.handle.as_str())
                || self.author.handle == self.author.did)
            && self.author.name.as_ref().is_none_or(|s| s.len() <= 1200)
            && self.space.len() <= 8192
            && crate::space::space_authority(&self.space).is_ok()
            && tid(&self.rkey)
            && !self.link_id.is_empty()
            && self.link_id.len() <= 256
            && self.cid.len() <= 128
            && crate::record_content::check_value(&self.cid, &self.record).is_ok()
            && is_valid_experience_record(&self.record)
    }
}

fn read(root: &JournalRoot, id: &str) -> io::Result<Option<(ReceivedExperience, usize)>> {
    let Some(observation) =
        solstone_core_journal_io::read_relative_file_bounded(root, &path_for(id)?, MAX_DOCUMENT)
            .map_err(io::Error::other)?
    else {
        return Ok(None);
    };
    let item = decode(&observation.bytes, id)?;
    Ok(Some((item, observation.bytes.len())))
}

fn decode(bytes: &[u8], id: &str) -> io::Result<ReceivedExperience> {
    let item: ReceivedExperience = serde_json::from_slice(bytes)?;
    if !item.is_valid() || item.id() != id {
        return Err(invalid());
    }
    Ok(item)
}

pub fn load(journal: &Path, id: &str) -> io::Result<Option<ReceivedExperience>> {
    Ok(read(&JournalRoot::open(journal).map_err(io::Error::other)?, id)?.map(|(item, _)| item))
}

enum Mutation<'a> {
    Store(&'a ReceivedExperience),
    Hide(bool),
    Delete,
}

fn observe(
    ns: &JournalNamespace,
    parent: &JournalDirectory,
    name: &OsStr,
    limit: usize,
) -> io::Result<Option<FileObservation>> {
    #[cfg(unix)]
    let prior =
        solstone_core_journal_io::flat_directory::read_observed_file_bounded(parent, name, limit);
    #[cfg(windows)]
    let prior = solstone_core_journal_io::read_windows_observed_file_bounded(parent, name, limit);
    let prior = prior.map_err(io::Error::other)?;
    ns.revalidate()?;
    Ok(prior)
}

fn remove_observed(
    ns: &JournalNamespace,
    parent: &JournalDirectory,
    name: &OsStr,
    prior: Option<FileObservation>,
    limit: usize,
) -> io::Result<()> {
    let Some(prior) = prior else {
        return Ok(());
    };
    #[cfg(unix)]
    let removed = {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQUENCE: AtomicU64 = AtomicU64::new(1);
        let claim = solstone_core_journal_io::ClaimName::parse(&format!(
            "!solstone-claim-{:08x}-{:016x}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ))
        .map_err(|e| io::Error::other(e.to_string()))?;
        solstone_core_journal_io::claim_remove::claim_and_remove_observed_bounded(
            parent, name, &prior, &claim, limit,
        )
    };
    #[cfg(windows)]
    let removed =
        solstone_core_journal_io::remove_windows_observed_file_bounded(parent, name, &prior, limit);
    use solstone_core_journal_io::errors::ClaimRemovalOutcome;
    match removed.map_err(io::Error::other)? {
        ClaimRemovalOutcome::Removed | ClaimRemovalOutcome::RemovedUnflushed => ns.revalidate(),
        _ => Err(io::Error::other("received file removal unconfirmed")),
    }
}

fn update(journal: &Path, id: &str, mutation: Mutation<'_>) -> io::Result<()> {
    let path = path_for(id)?;
    let root = Arc::new(JournalRoot::open(journal).map_err(io::Error::other)?);
    let ns = JournalNamespace::new(root.clone());
    let rel = path.parent().ok_or_else(invalid)?;
    let Some(parent) = ns.directory(rel, matches!(mutation, Mutation::Store(_)))? else {
        return if matches!(mutation, Mutation::Delete) {
            Ok(())
        } else {
            Err(io::ErrorKind::NotFound.into())
        };
    };
    let name = path.file_name().ok_or_else(invalid)?;
    let check = || ns.revalidate().map_err(|err| err.to_string());
    let _lock = solstone_core_journal_io::hold_lock_bound_checked(
        parent.as_ref(),
        name,
        &journal.join(rel),
        Default::default(),
        false,
        &check,
    )
    .map_err(io::Error::other)?;
    let prior = observe(&ns, &parent, name, MAX_DOCUMENT)?;
    let item = match mutation {
        Mutation::Delete => return remove_observed(&ns, &parent, name, prior, MAX_DOCUMENT),
        Mutation::Hide(hidden) => {
            let mut item = decode(&prior.ok_or(io::ErrorKind::NotFound)?.bytes, id)?;
            item.hidden = hidden;
            item
        }
        Mutation::Store(item) => {
            let mut next = item.clone();
            next.hidden = prior
                .map(|p| decode(&p.bytes, id))
                .transpose()?
                .is_some_and(|previous| previous.hidden);
            next
        }
    };
    if !item.is_valid() || item.id() != id {
        return Err(invalid());
    }
    let bytes = serde_json::to_vec(&item)?;
    if bytes.len() > MAX_DOCUMENT {
        return Err(invalid());
    }
    let result = solstone_core_journal_io::atomic_replace_from_bound_stage_checked(
        parent.as_ref(),
        parent.as_ref(),
        name,
        &bytes,
        0o600,
        &check,
    )
    .map_err(io::Error::other)?;
    #[cfg(unix)]
    let confirmed = matches!(
        result,
        solstone_core_journal_io::BoundAtomicOutcome::Published { .. }
    );
    #[cfg(windows)]
    let confirmed = matches!(
        result,
        solstone_core_journal_io::DetailedAtomicOutcome::Published
    );
    if !confirmed {
        return Err(io::Error::other("received record publication unconfirmed"));
    }
    Ok(())
}

/// Called only after transport authentication and record verification.
pub fn store_verified(journal: &Path, item: &ReceivedExperience) -> io::Result<()> {
    update(journal, &item.id(), Mutation::Store(item))
}

pub fn set_hidden(journal: &Path, id: &str, hidden: bool) -> io::Result<()> {
    update(journal, id, Mutation::Hide(hidden))
}

/// Remove one named record when a verified update or link closure withdraws it.
/// The record may already have been removed by an earlier attempt.
pub fn delete(journal: &Path, id: &str) -> io::Result<()> {
    update(journal, id, Mutation::Delete)
}

fn raw_blob_id(name: &str) -> bool {
    name.parse::<cid::Cid>().is_ok_and(|id| {
        id.version() == cid::Version::V1
            && id.codec() == 0x55
            && id.hash().code() == 0x12
            && id.hash().size() == 32
            && id.to_string() == name
    })
}

fn blob_directory(space: &str) -> PathBuf {
    Path::new(ROOT).join(digest(space)).join("blobs")
}

pub fn blob_path(space: &str, cid: &str) -> Option<PathBuf> {
    raw_blob_id(cid).then(|| blob_directory(space).join(cid))
}

/// Remove only raw SHA-256 blob files within this space's retained directory.
pub fn clear_blobs(journal: &Path, space: &str) -> io::Result<()> {
    retain_blobs(journal, space, &BTreeSet::new())
}

/// Remove raw SHA-256 blob files in this space that are not in `keep`.
pub fn retain_blobs(journal: &Path, space: &str, keep: &BTreeSet<String>) -> io::Result<()> {
    crate::space::space_authority(space).map_err(|_| invalid())?;
    let ns = JournalNamespace::new(Arc::new(
        JournalRoot::open(journal).map_err(io::Error::other)?,
    ));
    let Some(dir) = ns.directory(&blob_directory(space), false)? else {
        return Ok(());
    };
    for name in names_in(&dir, JournalEntryKind::RegularFile, raw_blob_id)? {
        if keep.contains(&name) {
            continue;
        }
        let name = OsStr::new(&name);
        // The image lexicon admits at most five million bytes.
        const MAX_IMAGE: usize = 5_000_000;
        let prior = observe(&ns, &dir, name, MAX_IMAGE)?;
        remove_observed(&ns, &dir, name, prior, MAX_IMAGE)?;
    }
    ns.revalidate()
}

/// Count retained raw SHA-256 blob files in a space and their total byte size.
#[cfg(feature = "dev-command")]
pub(crate) fn space_blob_usage(journal: &Path, space: &str) -> io::Result<(usize, usize)> {
    crate::space::space_authority(space).map_err(|_| invalid())?;
    let root = Arc::new(JournalRoot::open(journal).map_err(io::Error::other)?);
    let ns = JournalNamespace::new(root.clone());
    let dir_rel = blob_directory(space);
    let Some(dir) = ns.directory(&dir_rel, false)? else {
        return Ok((0, 0));
    };
    let mut count = 0usize;
    let mut bytes = 0usize;
    for name in names_in(&dir, JournalEntryKind::RegularFile, raw_blob_id)? {
        if let Ok(Some(obs)) = solstone_core_journal_io::read_relative_file_bounded(
            &root,
            &dir_rel.join(&name),
            5_000_000,
        ) {
            count += 1;
            bytes = bytes.saturating_add(obs.bytes.len());
        }
    }
    Ok((count, bytes))
}

fn names(
    root: &Arc<JournalRoot>,
    path: &Path,
    kind: JournalEntryKind,
    accept: impl Fn(&str) -> bool,
) -> io::Result<Vec<String>> {
    let ns = JournalNamespace::new(root.clone());
    let Some(directory) = ns.directory(path, false)? else {
        return Ok(vec![]);
    };
    names_in(&directory, kind, accept)
}

fn names_in(
    directory: &JournalDirectory,
    kind: JournalEntryKind,
    accept: impl Fn(&str) -> bool,
) -> io::Result<Vec<String>> {
    #[cfg(unix)]
    let entries = solstone_core_journal_io::flat_directory::list_flat_directory(directory, 65536);
    #[cfg(windows)]
    let entries = solstone_core_journal_io::list_windows_flat_directory(directory, 65536);
    let entries = entries
        .map_err(io::Error::other)?
        .ok_or_else(|| io::Error::other("received directory exceeds its size limit"))?;
    Ok(entries
        .into_iter()
        .filter(|e| e.kind == kind)
        .filter_map(|e| e.name.into_string().ok())
        .filter(|s| accept(s))
        .collect())
}

/// The UI includes hidden rows so the owner can restore them. Agent callers
/// must filter hidden on every read, including reads by a retained reference.
pub fn list(journal: &Path) -> io::Result<Vec<ReceivedExperience>> {
    let root = Arc::new(JournalRoot::open(journal).map_err(io::Error::other)?);
    let base = Path::new(ROOT);
    let mut items = Vec::new();
    let mut bytes = 0;
    for space in names(&root, base, JournalEntryKind::Directory, is_hash)? {
        let writers = base.join(&space).join("writers");
        for writer in names(&root, &writers, JournalEntryKind::Directory, is_hash)? {
            for file in names(
                &root,
                &writers.join(&writer),
                JournalEntryKind::RegularFile,
                |s| s.strip_suffix(".json").is_some_and(tid),
            )? {
                let key = file.strip_suffix(".json").ok_or_else(invalid)?;
                match read(&root, &format!("{space}.{writer}.{key}")) {
                    Ok(Some((item, size))) => {
                        bytes += size;
                        if bytes > MAX_SCAN_BYTES {
                            return Err(io::Error::other(
                                "received record scan exceeds its size limit",
                            ));
                        }
                        items.push(item);
                    }
                    Ok(None) => {}
                    Err(err)
                        if matches!(
                            err.kind(),
                            io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
                        ) => {}
                    Err(err) => return Err(err),
                }
            }
        }
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn experience() -> ReceivedExperience {
        ReceivedExperience {
            author: Author {
                did: "did:plc:sender".into(),
                handle: "sender.test".into(),
                name: None,
            },
            space: "at:space/did:plc:authority/app.solstone.memory.shared/3n2wamhgx6k2n".into(),
            link_id: "link-one".into(),
            cid: "bafyreigzgrhazmmij5kv2t4g5mbs3z2dpuufjvbf3ix7e4liphntcntog4".into(),
            rkey: "3n2wamhgx6k2o".into(),
            hidden: false,
            record: json!({"$type": crate::EXPERIENCE_COLLECTION, "startedAt":"2026-11-20T12:00:00Z","createdAt":"2026-11-20T12:00:00Z","futureField":{"foo":"bar"}}),
        }
    }

    #[test]
    fn same_record_key_from_two_writers_is_independent_and_deletion_is_idempotent() {
        let journal = tempfile::tempdir().unwrap();
        let first = experience();
        let mut second = first.clone();
        second.author.did = "did:plc:another".into();
        second.author.handle = "another.test".into();
        assert_ne!(first.id(), second.id());
        store_verified(journal.path(), &first).unwrap();
        store_verified(journal.path(), &second).unwrap();
        set_hidden(journal.path(), &first.id(), true).unwrap();
        store_verified(journal.path(), &first).unwrap();
        assert!(load(journal.path(), &first.id()).unwrap().unwrap().hidden);
        assert!(!load(journal.path(), &second.id()).unwrap().unwrap().hidden);
        assert_eq!(list(journal.path()).unwrap().len(), 2);
        delete(journal.path(), &first.id()).unwrap();
        delete(journal.path(), &first.id()).unwrap();
        assert_eq!(list(journal.path()).unwrap()[0].id(), second.id());
        assert!(delete(journal.path(), "../outside").is_err());
    }

    #[test]
    fn clearing_space_blobs_is_idempotent_and_removes_only_canonical_files_in_that_space() {
        let journal = tempfile::tempdir().unwrap();
        let item = experience();
        let other = "at:space/did:plc:other/app.solstone.memory.shared/3n2wamhgx6k2n";
        let hash = cid::multihash::Multihash::<64>::wrap(0x12, &Sha256::digest(b"photo")).unwrap();
        let cid = cid::Cid::new_v1(0x55, hash).to_string();
        let file = journal.path().join(blob_path(&item.space, &cid).unwrap());
        let unrelated = journal.path().join(blob_path(other, &cid).unwrap());
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::create_dir_all(unrelated.parent().unwrap()).unwrap();
        std::fs::write(&file, b"photo").unwrap();
        std::fs::write(&unrelated, b"photo").unwrap();
        let wrong_codec = file.with_file_name(item.cid);
        std::fs::write(&wrong_codec, b"retained").unwrap();
        #[cfg(unix)]
        {
            let hash =
                cid::multihash::Multihash::<64>::wrap(0x12, &Sha256::digest(b"alias")).unwrap();
            let alias = file.with_file_name(cid::Cid::new_v1(0x55, hash).to_string());
            std::os::unix::fs::symlink(&unrelated, &alias).unwrap();
        }
        clear_blobs(journal.path(), &item.space).unwrap();
        clear_blobs(journal.path(), &item.space).unwrap();
        assert!(!file.exists());
        assert!(unrelated.is_file());
        assert!(wrong_codec.is_file());
        assert!(clear_blobs(journal.path(), "../outside").is_err());
    }

    #[test]
    fn interpreted_fields_are_validated_before_read_and_unknown_fields_are_retained() {
        let mut item = experience();
        assert!(item.is_valid());
        item.record["activities"] = json!([{"segments":[{"summary":42}]}]);
        assert!(!item.is_valid());
        item.record.as_object_mut().unwrap().remove("activities");
        item.record["media"] = json!([{"$type": "#image"}]);
        assert!(!is_valid_experience_record(&item.record));
        item.record.as_object_mut().unwrap().remove("media");
        item.record.as_object_mut().unwrap().remove("startedAt");
        assert!(!item.is_valid());
    }

    #[test]
    fn visibility_allows_multiple_accounts_in_same_space_and_did_handle_fallback() {
        let journal = tempfile::tempdir().unwrap();
        let mut item = experience();
        item.author.handle = item.author.did.clone();
        assert!(item.is_valid());
        item.author.handle = "did:plc:someoneelse".into();
        assert!(!item.is_valid());
        item.author.handle = item.author.did.clone();
        store_verified(journal.path(), &item).unwrap();

        // Write a corrupt sibling file alongside the valid record and verify list() skips it.
        let corrupt = journal
            .path()
            .join(ROOT)
            .join(digest(&item.space))
            .join("writers")
            .join(digest(&item.author.did))
            .join("3n2wamhgx6k2p.json");
        std::fs::write(corrupt, b"{not valid json").unwrap();
        let listed = list(journal.path()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id(), item.id());

        let links_path = journal.path().join("social/links.json");
        std::fs::create_dir_all(links_path.parent().unwrap()).unwrap();
        std::fs::write(
            &links_path,
            serde_json::to_vec(&json!([
                {"id": "link-one", "space": item.space, "name": "Weekend Crew", "pending": false},
                {"id": "link-two", "space": item.space, "name": "Other Account", "pending": false}
            ]))
            .unwrap(),
        )
        .unwrap();
        let vis = Visibility::load(journal.path()).unwrap();
        assert!(vis.allows(&item));
        assert_eq!(vis.space_label(&item), Some("Weekend Crew"));
    }
}
