// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The repository side of removing erased things from every backup: run the
//! journal's own restic helper (`restic-erase`, restic 0.19.0 with one added
//! command) through the maintenance runtime prune uses, so own storage and the
//! storage sol pbc operates take the same path. The helper rewrites every
//! backup holding the named paths without them, removes the stored pieces only
//! they used, and scans every stored pack before it reports success. Stock
//! restic stays the program for backup, check and restore.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;
use serde_json::Value;

use solstone_core_backup::lock_wait::retry_lock;

pub use crate::engine::Unreached;
use crate::engine::{BackupServices, Runtime, restic, run_program, runtime_and_storage};
use crate::teardown::owned::StorageRetention;

/// The helper's file name, beside the bundled restic.
#[cfg(windows)]
pub const HELPER: &str = "restic-erase.exe";
#[cfg(not(windows))]
pub const HELPER: &str = "restic-erase";

/// The whole removal holds the exclusive lock; after waiting up to 30 minutes
/// for it, it gets this long to find, rewrite, clean up and scan.
pub const ERASE_TIMEOUT_SECONDS: u64 = 6 * 60 * 60;
const READ_TIMEOUT_SECONDS: u64 = 10 * 60;
/// A search walks every backup.
const FIND_TIMEOUT_SECONDS: u64 = 60 * 60;
/// Pieces named on one command line.
const PIECES_AT_ONCE: usize = 1_000;
const RETENTION_CHECK_TIMEOUT: Duration = Duration::from_secs(20);

/// The helper beside this journal's restic, when the payload has one.
pub fn helper(services: &BackupServices<'_>) -> Option<PathBuf> {
    let restic = services.restic_path().ok()?;
    let helper = restic.with_file_name(HELPER);
    helper.is_file().then_some(helper)
}

/// Whether this installed journal carries the helper, beside its restic: the
/// choice is offered only where the backup half can run. Windows payloads
/// don't carry it yet.
pub fn helper_installed() -> bool {
    #[cfg(windows)]
    {
        false
    }
    #[cfg(not(windows))]
    {
        std::env::current_exe()
            .ok()
            .and_then(|exe| crate::resolve::resolve_restic_member(&exe).ok())
            .is_some_and(|restic| restic.with_file_name(HELPER).is_file())
    }
}

/// The destination, opened with the maintenance credential. `Ok(None)` when
/// backup isn't set up here.
pub struct Destination {
    runtime: Runtime,
    operated: bool,
}

pub fn open(
    journal: &Path,
    services: &BackupServices<'_>,
) -> Result<Option<Destination>, Unreached> {
    let operated = solstone_core_backup::get_backup_config(journal)
        .ok()
        .and_then(|config| config.get("mode").cloned())
        == Some(Value::String("operated".into()));
    let (runtime, _) = runtime_and_storage(journal, services, "maintenance");
    Ok(runtime?.map(|runtime| Destination { runtime, operated }))
}

/// The roots a backup of this journal sits at in a snapshot: the path the
/// backup itself gives restic, in restic's tree form.
pub fn journal_root(journal: &Path) -> Option<String> {
    let resolved = std::fs::canonicalize(journal).ok()?;
    Some(crate::restic_paths::restic_tree_path(&resolved))
}

/// Whether a search read everything. `restic find` exits 0 when it couldn't read
/// a snapshot or a folder, and says so on the side.
pub(crate) fn searched_all(output: &crate::runner::ResticResult) -> bool {
    ["Ignoring", "Unable to load"]
        .iter()
        .all(|word| !output.stderr.contains(word) && !output.stdout.contains(word))
}

/// A search pattern for just this path. What a pattern gives a meaning matches any
/// one character, so it can find a file whose name differs in that one.
pub fn pattern_for(path: &str) -> String {
    path.replace(['*', '?', '[', ']', '\\'], "?")
}

/// Runs of patterns short enough for one command line everywhere.
pub fn by_length(patterns: &[String]) -> impl Iterator<Item = &[String]> {
    const LONGEST: usize = 16_000;
    let mut length = 0;
    patterns.chunk_by(move |_, next| {
        length += next.len();
        let fits = length < LONGEST;
        if !fits {
            length = 0;
        }
        fits
    })
}

/// Where a setup restore records the place its snapshot came from. In
/// `config/`, so it is backed up and a later whole-journal restore keeps it.
pub const ORIGINS_FILE: &str = "config/backup-origins.json";

/// Record that this journal was restored from `snapshot_id`, a backup of it at
/// `path` (restic's tree form): a restored journal is the same journal, so
/// backups at that place are its own, and an erase reaches them. Write-once per path; the first snapshot named is kept.
pub fn record_origin(
    journal: &Path,
    snapshot_id: &str,
    path: &str,
    at: &str,
) -> std::io::Result<()> {
    let file = journal.join(ORIGINS_FILE);
    let mut all = read_origins(&file)?;
    if !path.starts_with('/')
        || all
            .iter()
            .any(|origin| origin.get("path").and_then(Value::as_str) == Some(path))
    {
        return Ok(());
    }
    all.push(serde_json::json!({"path": path, "snapshot": snapshot_id, "at": at}));
    let bytes = serde_json::to_vec_pretty(&serde_json::json!({"schema": 1, "origins": all}))
        .map_err(std::io::Error::other)?;
    solstone_core_journal_io::atomic::atomic_replace(
        &file,
        &bytes,
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
    )
    .map(|_| ())
    .map_err(|error| std::io::Error::other(error.to_string()))
}

fn read_origins(file: &Path) -> std::io::Result<Vec<Value>> {
    match std::fs::read(file) {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes)
            .ok()
            .and_then(|value| value.get("origins").and_then(Value::as_array).cloned())
            .ok_or_else(|| std::io::Error::other("backup origins unreadable")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// One place an earlier copy of this journal was backed up from, and when it
/// was restored from there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub path: String,
    pub at: Timestamp,
}

/// The places restores recorded, in restic's tree form. Unreadable reads as
/// none, and an entry without its restore time is skipped: those backups are
/// then counted elsewhere and said to still hold it, never claimed reached.
pub fn origins(journal: &Path) -> Vec<Origin> {
    read_origins(&journal.join(ORIGINS_FILE))
        .unwrap_or_default()
        .iter()
        .filter_map(|origin| {
            let path = origin.get("path").and_then(Value::as_str)?;
            let at = origin.get("at").and_then(Value::as_str)?;
            Some(Origin {
                path: path.to_owned(),
                at: solstone_core_time::parse_rfc3339(at).ok()?.timestamp(),
            })
        })
        .filter(|origin| origin.path.starts_with('/'))
        .collect()
}

/// The origins whose place holds no backup taken after the restore, by stock
/// restic's listing of every snapshot. Any snapshot there counts, archives
/// included: after the restore only another copy writes that place. A
/// snapshot whose time can't be read counts as after, and an empty listing
/// keeps none.
pub fn quiet_origins(origins: &[Origin], listing: &[Value]) -> Vec<String> {
    if listing.is_empty() {
        return Vec::new();
    }
    let backed_up_after = |origin: &Origin, snapshot: &Value| {
        let here = snapshot
            .get("paths")
            .and_then(Value::as_array)
            .is_some_and(|paths| {
                paths.iter().filter_map(Value::as_str).any(|path| {
                    let place = crate::restic_paths::restic_tree_path(Path::new(path));
                    place == origin.path || place.starts_with(&format!("{}/", origin.path))
                })
            });
        let after = snapshot
            .get("time")
            .and_then(Value::as_str)
            .and_then(|time| solstone_core_time::parse_rfc3339(time).ok())
            .is_none_or(|time| time.timestamp() > origin.at);
        here && after
    };
    origins
        .iter()
        .filter(|origin| {
            !listing
                .iter()
                .any(|snapshot| backed_up_after(origin, snapshot))
        })
        .map(|origin| origin.path.clone())
        .collect()
}

/// What one run returned.
pub struct Erased {
    /// The helper's result document.
    pub result: Value,
    pub returncode: i32,
    /// Why it failed, with what the storage said where only the storage spoke.
    pub stopped_by: Option<Unreached>,
}

/// Where the helper talks only to the storage. Anywhere else what it says can
/// name a folder or a file that was erased.
const STORAGE_PHASES: [&str; 4] = ["open", FORGET_REFUSED, "delete_refused", "residue"];

/// The helper's own word for removing a copy it has replaced.
const FORGETTING: &str = ": forgetting ";

/// The reason `erase` gives when the storage refused to delete a backup that
/// still holds what was erased.
pub const FORGET_REFUSED: &str = "forget_refused";

/// Why a run that had yet to open the repository failed. restic ends the same
/// way for storage it never reached, and only a refusal has words of its own.
fn while_opening(returncode: i32, stderr: &str) -> &'static str {
    match crate::destination::failure_reason(returncode, stderr) {
        "failed" if returncode == 1 => "unreachable",
        reason => reason,
    }
}

/// One place that uses a stored piece: a file in a snapshot.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PieceUse {
    pub piece: String,
    pub snapshot: String,
    pub path: String,
}

/// This computer's name, as restic writes it on the backups made here. `None`
/// when it has none of its own: phones, and computers nobody named, are all
/// called `localhost`.
pub fn this_computer() -> Option<String> {
    #[cfg(unix)]
    {
        let name = nix::unistd::gethostname().ok()?.into_string().ok()?;
        (!name.is_empty() && name.split('.').next() != Some("localhost")).then_some(name)
    }
    #[cfg(windows)]
    {
        solstone_core_system::lifecycle::windows_dns_hostname()
    }
}

/// Whether a listed snapshot carries `tag`.
pub fn has_tag(row: &Value, tag: &str) -> bool {
    row.get("tags")
        .and_then(Value::as_array)
        .is_some_and(|tags| tags.iter().any(|have| have.as_str() == Some(tag)))
}

impl Destination {
    pub fn operated(&self) -> bool {
        self.operated
    }

    /// Run the helper on `request`, keeping the saved piece list at `state`.
    pub fn erase(
        &self,
        services: &BackupServices<'_>,
        helper: &Path,
        request: &Path,
        state: &Path,
    ) -> Result<Erased, Unreached> {
        let [flag, wait] = retry_lock(Duration::from_secs(ERASE_TIMEOUT_SECONDS));
        let args = vec![
            flag,
            wait,
            "erase-paths".into(),
            "--request".into(),
            crate::restic_filesystem_path(request),
            "--state".into(),
            crate::restic_filesystem_path(state),
        ];
        let output = run_program(services, &self.runtime, helper, args, ERASE_TIMEOUT_SECONDS)
            .map_err(|_| Unreached::from("helper_failed_to_run"))?;
        let reason = crate::destination::failure_reason(output.returncode, &output.stderr);
        // Without an answer there's no telling where it was, so no text is kept.
        let mut result = output
            .stdout
            .lines()
            .rev()
            .find_map(|line| serde_json::from_str::<Value>(line).ok())
            .ok_or_else(|| Unreached::from(reason))?;
        // A key that can't delete is first refused here, with a backup rewritten
        // and the old one not gone. That one still holds what was erased, and so
        // do those it hadn't come to.
        if reason == "access"
            && result.get("reason").and_then(Value::as_str) == Some("rewrite")
            && output.stderr.contains(FORGETTING)
        {
            result["reason"] = FORGET_REFUSED.into();
        }
        let done = output.returncode == 0 && result.get("ok") == Some(&Value::Bool(true));
        let phase = result.get("reason").and_then(Value::as_str);
        let reason = match phase {
            Some("open") => while_opening(output.returncode, &output.stderr),
            _ => reason,
        };
        let only_storage = phase.is_some_and(|phase| STORAGE_PHASES.contains(&phase));
        let stopped_by = (!done).then(|| Unreached {
            reason: reason.to_owned(),
            error_text: output.error_text.filter(|_| only_storage),
        });
        Ok(Erased {
            result,
            returncode: output.returncode,
            stopped_by,
        })
    }

    /// Every snapshot, from stock restic.
    pub fn snapshots(&self, services: &BackupServices<'_>) -> Result<Vec<Value>, String> {
        let ids = self.snapshot_ids(services)?;
        let output = self.read(
            services,
            vec!["snapshots".into()],
            true,
            READ_TIMEOUT_SECONDS,
        )?;
        let listing = output
            .json
            .as_ref()
            .and_then(Value::as_array)
            .cloned()
            .ok_or("unreadable_listing")?;
        // The listing leaves out what it couldn't read and exits 0, so it is
        // held against the storage's own list. One made since is fine.
        let listed: BTreeSet<&str> = listing
            .iter()
            .filter_map(|row| row.get("id")?.as_str())
            .collect();
        if ids.iter().any(|id| !listed.contains(id.as_str())) {
            return Err("unreadable_listing".into());
        }
        Ok(listing)
    }

    /// The destination's backups carrying `tag`, as `restic snapshots` lists
    /// them (id, time, tags, `original` when rewritten).
    pub fn snapshots_tagged(
        &self,
        services: &BackupServices<'_>,
        tag: &str,
    ) -> Result<Vec<Value>, String> {
        Ok(self
            .snapshots(services)?
            .into_iter()
            .filter(|row| has_tag(row, tag))
            .collect())
    }

    /// The id of every snapshot file the storage holds, readable or not.
    fn snapshot_ids(&self, services: &BackupServices<'_>) -> Result<Vec<String>, String> {
        let args = vec!["list".into(), "snapshots".into()];
        let output = restic(
            services,
            &self.runtime,
            args,
            false,
            READ_TIMEOUT_SECONDS,
            None,
        )?;
        if output.returncode != 0 {
            return Err(while_opening(output.returncode, &output.stderr).into());
        }
        output
            .stdout
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| {
                let id = line.len() == 64 && line.bytes().all(|byte| byte.is_ascii_hexdigit());
                id.then(|| line.to_owned())
                    .ok_or_else(|| "unreadable_listing".to_owned())
            })
            .collect()
    }

    /// Every place in any snapshot that uses one of these data pieces.
    pub fn uses(
        &self,
        services: &BackupServices<'_>,
        pieces: &BTreeSet<String>,
    ) -> Result<Vec<PieceUse>, String> {
        let pieces: Vec<&String> = pieces.iter().collect();
        let mut uses = Vec::new();
        for group in pieces.chunks(PIECES_AT_ONCE) {
            let mut args = vec!["find".to_owned(), "--blob".to_owned()];
            args.extend(group.iter().map(|piece| (*piece).clone()));
            for row in self.find(services, args)? {
                let word = |key: &str| Some(row.get(key)?.as_str()?.to_owned());
                uses.push(
                    (|| {
                        Some(PieceUse {
                            piece: word("id")?,
                            snapshot: word("snapshot")?,
                            path: word("path")?,
                        })
                    })()
                    .ok_or("unreadable_search")?,
                );
            }
        }
        Ok(uses)
    }

    /// The files in any snapshot whose path matches one of `patterns`, letter
    /// case aside: rows of `snapshot` and its `matches`.
    pub fn files_matching(
        &self,
        services: &BackupServices<'_>,
        patterns: &[String],
    ) -> Result<Vec<Value>, String> {
        let mut args = vec!["find".to_owned(), "--ignore-case".to_owned()];
        args.extend(patterns.iter().cloned());
        self.find(services, args)
    }

    /// `restic find`, which exits 0 when it couldn't read a snapshot or a
    /// folder: it says so on the side, and that is a failed search.
    fn find(&self, services: &BackupServices<'_>, args: Vec<String>) -> Result<Vec<Value>, String> {
        let output = self.read(services, args, true, FIND_TIMEOUT_SECONDS)?;
        if !searched_all(&output) {
            return Err("unreadable_search".into());
        }
        match output.json {
            Some(Value::Array(rows)) => Ok(rows),
            _ => Err("unreadable_search".into()),
        }
    }

    /// What is directly in one folder of a snapshot, as restic stores it: each
    /// file's `name` and its `content`, the pieces it is made of.
    pub fn folder(
        &self,
        services: &BackupServices<'_>,
        snapshot: &str,
        folder: &str,
    ) -> Result<Vec<Value>, String> {
        let args = vec!["cat".into(), "tree".into(), format!("{snapshot}:{folder}")];
        self.read(services, args, true, READ_TIMEOUT_SECONDS)?
            .json
            .as_ref()
            .and_then(|tree| tree.get("nodes"))
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| "unreadable_folder".into())
    }

    /// Everything the files in one folder of a snapshot say, run together.
    pub fn folder_text(
        &self,
        services: &BackupServices<'_>,
        snapshot: &str,
        folder: &str,
    ) -> Result<String, String> {
        let args = ["dump", "--archive", "tar", snapshot, folder]
            .map(str::to_owned)
            .to_vec();
        let text = self
            .read(services, args, false, READ_TIMEOUT_SECONDS)?
            .stdout;
        // Even an empty folder's archive has an end, so nothing at all is no
        // answer.
        if text.is_empty() {
            return Err("unreadable_folder".into());
        }
        Ok(text)
    }

    /// One read of the repository that must succeed.
    fn read(
        &self,
        services: &BackupServices<'_>,
        args: Vec<String>,
        json: bool,
        timeout: u64,
    ) -> Result<crate::runner::ResticResult, String> {
        let output = restic(services, &self.runtime, args, json, timeout, None)?;
        if output.returncode != 0 {
            return Err(
                crate::destination::failure_reason(output.returncode, &output.stderr).into(),
            );
        }
        Ok(output)
    }

    /// Whether the storage keeps what restic deletes. Storage sol pbc operates
    /// keeps no versions and locks nothing (its bucket read 2026-11-15: no lock
    /// rules, and R2 keeps no versions); the owner's own S3 or B2 is asked,
    /// read-only; anything else reads unknown, never as "removes".
    pub fn storage(&self, services: &BackupServices<'_>) -> StorageRetention {
        if self.operated {
            return StorageRetention::Removes;
        }
        let repository = &self.runtime.destination.repository;
        if repository.starts_with("s3:") || repository.starts_with("b2:") {
            let Some(amz_date) = Timestamp::new(services.clock.now_unix(), 0)
                .ok()
                .map(|now| now.strftime("%Y%m%dT%H%M%SZ").to_string())
            else {
                return StorageRetention::Unknown;
            };
            return crate::teardown::owned::retention::observe(
                &self.runtime.destination,
                services.http,
                &solstone_core_backup::archive_admission::ArchiveCancellation::new(),
                RETENTION_CHECK_TIMEOUT,
                &amz_date,
            );
        }
        StorageRetention::Unknown
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test code")]
mod origin_tests {
    use super::*;

    #[test]
    fn a_restore_origin_is_recorded_once_and_kept_only_while_quiet() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        assert!(origins(journal).is_empty());
        let at = "2026-11-15T12:00:00Z";
        record_origin(journal, &"a".repeat(64), "/home/old/journal", at).unwrap();
        record_origin(journal, &"b".repeat(64), "/home/old/journal", at).unwrap();
        record_origin(journal, &"c".repeat(64), "relative/not/kept", at).unwrap();
        record_origin(journal, &"d".repeat(64), "/Users/old/journal", at).unwrap();
        let found = origins(journal);
        assert_eq!(
            found.iter().map(|o| o.path.as_str()).collect::<Vec<_>>(),
            ["/home/old/journal", "/Users/old/journal"]
        );
        // A place backed up again after the restore, even only by an archive
        // under it, is left alone; backups from before don't count.
        let listing = serde_json::json!([
            {"paths": ["/home/old/journal"], "time": "2026-11-14T10:00:00Z"},
            {"paths": ["/Users/old/journal/chronicle/x"], "time": "2026-11-15T13:00:00Z", "tags": ["spb-offload-archive"]},
        ]);
        assert_eq!(
            quiet_origins(&found, listing.as_array().unwrap()),
            ["/home/old/journal"]
        );
        let untimed = serde_json::json!([{"paths": ["/home/old/journal"]}]);
        assert!(quiet_origins(&found[..1], untimed.as_array().unwrap()).is_empty());
        assert!(
            quiet_origins(&found, &[]).is_empty(),
            "an empty listing keeps none"
        );
        std::fs::write(journal.join(ORIGINS_FILE), b"{").unwrap();
        assert!(origins(journal).is_empty(), "unreadable reads as none");
        assert!(
            record_origin(journal, &"e".repeat(64), "/x", at).is_err(),
            "never overwritten"
        );
    }
}
