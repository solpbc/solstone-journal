// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a backup holds, read before a turn-off deletes any of it. Nothing here
//! changes the storage, and it all counts against the turn-off's own time.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use solstone_core_backup::teardown_configuration::TeardownConfiguration;

use super::own_storage::{Repository, resolve_restic, succeeded};
use super::{Cause, TeardownOperation, TeardownRemoteRefusal, s3_credentials};
use crate::hosted_runtime::{
    HostedCredsReason, decode_hosted_credentials, hosted_credentials_request, operated_destination,
};
use crate::restore_catalog::{SnapshotKind, is_full_lower_hex_id as is_id, snapshot_kind};

/// How long the listing of what every snapshot is may take. Without it the owner
/// is asked or refused, so waiting longer only makes them wait.
const LISTING_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// A backup's snapshots by name, as the delete will list them.
pub struct BackupLook {
    pub names: BTreeSet<String>,
    /// Which of restic and the key is missing, when one is.
    repository: Result<Repository, &'static str>,
}

pub enum LookRefusal {
    /// Another copy of this journal has the hosted backup now.
    TakenOver,
    Unreached(TeardownRemoteRefusal),
}

/// One snapshot, as restic's own listing describes it.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub id: String,
    /// The id it had before its tags or files were changed.
    pub original: Option<String>,
    pub kind: SnapshotKind,
    pub paths: Vec<String>,
    /// Unix seconds.
    pub made: Option<i64>,
    /// Unknown when the restic that made it kept no summary.
    pub files: Option<u64>,
    pub bytes: Option<u64>,
}

impl Snapshot {
    fn read(row: &Value) -> Option<Self> {
        let row = row.as_object()?;
        let word = |key: &str| row.get(key).and_then(Value::as_str);
        let total = |key: &str| row.get("summary")?.get(key)?.as_u64();
        Some(Self {
            id: word("id").filter(|id| is_id(id))?.to_owned(),
            original: word("original").map(str::to_owned),
            kind: snapshot_kind(row),
            paths: row
                .get("paths")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            made: word("time")
                .and_then(|time| solstone_core_time::parse_rfc3339(time).ok())
                .map(|time| time.timestamp().as_second()),
            files: total("total_files_processed"),
            bytes: total("total_bytes_processed"),
        })
    }

    /// The one folder all its paths are in, as restic names it.
    pub fn folder(&self) -> Option<String> {
        let mut folders = self.paths.iter().map(|path| {
            let path = crate::restic_tree_path(Path::new(path));
            path.rsplit_once('/').map(|(folder, _)| folder.to_owned())
        });
        let first = folders.next()??;
        folders
            .all(|folder| folder.as_ref() == Some(&first))
            .then_some(first)
    }
}

/// The files directly in one folder of a snapshot: name, size, and the stored
/// pieces they are made of.
pub type StoredFiles = BTreeMap<String, (u64, Vec<String>)>;

fn stored_files(tree: &Value) -> Option<StoredFiles> {
    let nodes = tree.get("nodes")?.as_array()?;
    let mut files = StoredFiles::new();
    for node in nodes {
        if node.get("type")?.as_str()? != "file" {
            return None;
        }
        let pieces = node.get("content")?.as_array()?;
        let pieces = pieces
            .iter()
            .map(|piece| piece.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        // An empty file has no size here.
        let size = node.get("size").map_or(Some(0), Value::as_u64)?;
        files.insert(node.get("name")?.as_str()?.to_owned(), (size, pieces));
    }
    Some(files)
}

impl TeardownOperation {
    /// List the snapshots of the backup this would delete. Hosted storage lists
    /// them itself, as the delete does, so this needs neither restic nor the key.
    pub fn look(
        &self,
        configuration: &TeardownConfiguration,
        version: &str,
    ) -> Result<BackupLook, LookRefusal> {
        let unreached = LookRefusal::Unreached;
        let repository = |destination: &solstone_core_backup::Destination| {
            let restic = resolve_restic(&destination.repository).ok_or("restic_unavailable")?;
            let keys = configuration.keys().ok_or("keys_unavailable")?;
            Repository::of(destination, keys, &restic).ok_or("destination_unavailable")
        };
        let Some(binding) = configuration.binding() else {
            let repository = configuration
                .destination()
                .and_then(|destination| repository(destination).ok())
                .ok_or(unreached(TeardownRemoteRefusal::DestinationUnavailable))?;
            let ids = repository.list(self, "snapshots").map_err(unreached)?;
            return Ok(BackupLook {
                names: ids.into_iter().collect(),
                repository: Ok(repository),
            });
        };
        let request = hosted_credentials_request(binding, "maintenance", version);
        let response = self.request(request).map_err(unreached)?;
        let credentials = decode_hosted_credentials(&response).map_err(|refusal| {
            if refusal.reason == HostedCredsReason::BindingSuperseded {
                LookRefusal::TakenOver
            } else {
                unreached(TeardownRemoteRefusal::Broker(refusal))
            }
        })?;
        let repository = repository(&operated_destination(binding, &credentials));
        let names =
            crate::s3_wipe::owned::snapshot_names(self, binding, &s3_credentials(credentials))
                .map_err(unreached)?;
        Ok(BackupLook { names, repository })
    }

    /// What each of those snapshots is. Refused unless restic described them and no
    /// other. It says nothing about one it couldn't read, and exits 0.
    pub fn snapshots(&self, look: &BackupLook) -> Result<Vec<Snapshot>, Cause> {
        // Restic passes over a file there that isn't named by an id.
        if !look.names.iter().any(|name| is_id(name)) {
            return Ok(Vec::new());
        }
        let args = ["snapshots".into(), "--no-lock".into()];
        let repository = look.repository.as_ref().map_err(|missing| *missing)?;
        let listing = repository
            .run(self, &args, true, Some(LISTING_TIMEOUT))
            .and_then(succeeded)
            .map_err(|refusal| refusal.cause())?;
        let rows = listing.json.as_ref().and_then(Value::as_array);
        let rows: Vec<_> = rows
            .and_then(|rows| rows.iter().map(Snapshot::read).collect())
            .ok_or("malformed")?;
        let described: BTreeSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        let named = look.names.iter().map(String::as_str);
        if named.filter(|name| is_id(name)).collect::<BTreeSet<_>>() != described {
            return Err("listing_incomplete".into());
        }
        Ok(rows)
    }

    /// The files in a snapshot's one folder. This reads only what the backup says
    /// about them, never the recordings.
    pub fn stored_files(
        &self,
        look: &BackupLook,
        snapshot: &Snapshot,
        limit: Duration,
    ) -> Option<StoredFiles> {
        let args = [
            "cat".into(),
            "tree".into(),
            format!("{}:{}", snapshot.id, snapshot.folder()?),
            "--no-lock".into(),
        ];
        let tree = look
            .repository
            .as_ref()
            .ok()?
            .run(self, &args, true, Some(limit));
        stored_files(succeeded(tree.ok()?).ok()?.json.as_ref()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_folder_with_anything_but_files_in_it_is_not_compared() {
        let file = json!({"name":"audio.flac","type":"file","size":3,"content":["ab"]});
        let empty = json!({"name":"empty.json","type":"file","content":[]});
        let read = stored_files(&json!({"nodes":[file, empty]})).unwrap();
        assert_eq!(read["audio.flac"], (3, vec!["ab".into()]));
        assert_eq!(read["empty.json"], (0, vec![]));
        for odd in [
            json!({"name":"inside","type":"dir","subtree":"cd"}),
            json!({"name":"audio.flac","type":"file","size":3}),
            json!({"type":"file","size":3,"content":["ab"]}),
        ] {
            assert!(stored_files(&json!({"nodes":[file, odd]})).is_none());
        }
        assert!(stored_files(&json!({})).is_none());
    }
}
