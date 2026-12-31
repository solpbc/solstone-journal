// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Producers publish create-only hints. Only a drain holds claims or writes the index.

pub mod producers;

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_format::paths::{relative_to_journal, resolve_journal_path};
use solstone_core_journal_io::atomic::{AtomicWriteOptions, atomic_replace, write_bytes_exclusive};
use solstone_core_journal_io::durability::{ArtifactId, DurableRead, read_json_durable};
use solstone_core_journal_io::errors::AtomicWriteError;
use solstone_core_journal_io::paths::realpath_non_strict;

/// The longest an index check waits to retry, doubled so a small clock step
/// doesn't read as a clock that moved.
pub const INDEX_CHECK_RETRY_CEILING_MS: u64 = 2 * 60 * 60 * 1000;
/// The same for the wait before a second check.
pub const INDEX_CHECK_HOLD_CEILING_MS: u64 = 20 * 60 * 1000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Token {
    /// A full pass that was asked for. It also removes the rows of days that
    /// are gone from disk, however many there are. From an older build it may be
    /// an upgrade's.
    ScanFull,
    /// The full pass the owner asks for to remove the rows of days that are gone.
    ClearRemoved,
    /// A full pass that an upgrade needs and nobody asked for. While so many
    /// days are gone that a light scan would keep their rows, it changes nothing.
    ScanGuarded,
    Reclassify,
    EntitySearch,
    /// Connections waiting to be brought current after a change they were
    /// resolved against. Last in line: it runs a short slice and re-queues.
    Edges,
    /// A real operation hit what looks like a damaged index, so the drain should
    /// check the file. Never claimed and never served as work.
    IndexCheck,
    /// An owner explicitly asked to verify and rebuild the search index on the
    /// next drain. Processed before normal work, never claimed.
    Rebuild,
}

impl Token {
    /// The key this token is listed under.
    pub fn key(self) -> &'static str {
        match self {
            Self::ScanFull => "@scan-full",
            Self::ClearRemoved => "@clear-removed",
            Self::ScanGuarded => "@scan-guarded",
            Self::Reclassify => "@reclassify",
            Self::EntitySearch => "@entity-search",
            Self::Edges => "@edges",
            Self::IndexCheck => "@index-check",
            Self::Rebuild => "@rebuild",
        }
    }

    /// The name of this token's file on the list.
    #[must_use]
    pub fn filename(self) -> String {
        format!("{:x}.json", Sha256::digest(self.key().as_bytes()))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub key: String,
    pub kind: String,
    pub enqueued_ms: u64,
    pub attempts: u32,
    pub not_before_ms: u64,
}

impl Entry {
    pub fn rank(&self) -> Option<u8> {
        match (self.kind.as_str(), self.key.as_str()) {
            ("path", key) if !key.starts_with('@') && valid_key(key) => Some(0),
            ("scan-full", "@scan-full") => Some(1),
            ("reclassify", "@reclassify") => Some(2),
            ("entity-search", "@entity-search") => Some(3),
            ("edges", "@edges") => Some(4),
            ("index-check", "@index-check") => Some(5),
            ("rebuild", "@rebuild") => Some(6),
            ("scan-guarded", "@scan-guarded") => Some(7),
            ("clear-removed", "@clear-removed") => Some(8),
            _ => None,
        }
    }

    /// Whether this entry is a full pass, of any kind.
    #[must_use]
    pub fn is_full_pass(&self) -> bool {
        matches!(self.rank(), Some(1 | 7 | 8))
    }

    pub fn filename(&self) -> String {
        format!("{:x}.json", Sha256::digest(self.key.as_bytes()))
    }
}

/// The day a journal-relative key belongs to: its first `YYYYMMDD` folder,
/// or a `YYYYMMDD` file name (`facets/<f>/activities/<day>.jsonl`). Keys with
/// no day (entities, config, facet entity files) have none.
#[must_use]
pub fn key_day(key: &str) -> Option<&str> {
    use solstone_core_format::segment::is_date_key;
    let key = key.strip_prefix("chronicle/").unwrap_or(key);
    let mut parts = key.split('/').peekable();
    while let Some(part) = parts.next() {
        if is_date_key(part) {
            return Some(part);
        }
        if parts.peek().is_none() {
            let stem = part.split('.').next().unwrap_or(part);
            if is_date_key(stem) {
                return Some(stem);
            }
        }
    }
    None
}

/// The day a key sorts under when newer days go first. A key with no day,
/// or one dated after `today`, sorts as `today`: current-state files and
/// future-dated listings wait behind nothing older.
#[must_use]
pub fn sort_day<'a>(key: &'a str, today: &'a str) -> &'a str {
    key_day(key).map_or(today, |day| day.min(today))
}

fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && !key.contains('\\')
        && !key
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
        && Path::new(key)
            .components()
            .all(|p| matches!(p, Component::Normal(_)))
}

fn path_key(journal: &Path, path: &Path) -> io::Result<String> {
    let key = saved_relative(journal, path).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "index path is outside the journal or is not UTF-8",
        )
    })?;
    let key = key.strip_prefix("chronicle/").unwrap_or(&key).to_owned();
    if !valid_key(&key) || key.starts_with('@') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "index path must be journal-relative",
        ));
    }
    Ok(key)
}

/// A path a writer just saved, relative to the journal. An absolute path, or
/// one that starts with the journal as given, must be inside it; any other
/// relative path is taken as it is. The file need not exist.
///
/// Writers that resolve their target through `contained_path` hold its
/// realpath. On Windows that is the verbatim `\\?\C:\...` form while the
/// configured journal root is not, so the lexical comparison misses; compare
/// both resolved before giving up.
pub fn saved_relative(journal: &Path, path: &Path) -> Option<String> {
    if !path.is_absolute() && !path.starts_with(journal) {
        return path.to_str().map(str::to_owned);
    }
    relative_to_journal(journal, path).or_else(|| {
        let journal = realpath_non_strict(journal).ok()?;
        let path = realpath_non_strict(path).ok()?;
        relative_to_journal(&journal, &path)
    })
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub fn root(journal: &Path) -> PathBuf {
    journal.join("indexer/todo")
}

/// Save a hint after the source write, move or removal becomes visible.
/// Does not open SQLite, acquire its lease, or replace an existing hint.
pub fn enqueue_path(journal: &Path, path: &Path) -> io::Result<()> {
    enqueue(journal, path_key(journal, path)?, "path")
}

/// Publish the maintained path hint beneath a retained journal identity.
/// This keeps create-only publication and existing valid-hint deduplication.
pub fn enqueue_path_bound(
    namespace: &solstone_core_journal_io::journal_directory::JournalNamespace,
    path: &Path,
) -> io::Result<()> {
    namespace.revalidate()?;
    let owner = namespace.root();
    let entry = Entry {
        key: path_key(owner.canonical_path(), path)?,
        kind: "path".to_owned(),
        enqueued_ms: now_ms(),
        attempts: 0,
        not_before_ms: 0,
    };
    let directory = namespace
        .directory(Path::new("indexer/todo"), true)?
        .expect("created index hint directory");
    let name = entry.filename();
    let bytes = serde_json::to_vec(&entry)?;
    loop {
        namespace.revalidate()?;
        let result = solstone_core_journal_io::write_bytes_exclusive_bound_detailed(
            directory.as_ref(),
            std::ffi::OsStr::new(&name),
            &bytes,
            0o600,
        );
        match result {
            Ok(published) => {
                use solstone_core_journal_io::{
                    FinalNameConfirmation, MetadataDurability, StageCleanup,
                };
                let final_ok = matches!(
                    published.final_name,
                    FinalNameConfirmation::Confirmed { .. }
                );
                let cleanup_ok = matches!(&published.cleanup, StageCleanup::Removed);
                let durable = match &published.durability {
                    MetadataDurability::Confirmed => true,
                    #[cfg(windows)]
                    MetadataDurability::Unproven { source: None } => true,
                    _ => false,
                };
                if !final_ok || !cleanup_ok || !durable {
                    // Do not erase committed/cleanup facts or log hint contents.
                    return Err(io::Error::other(HintPublicationUncertain {
                        path: root(owner.canonical_path()).join(&name),
                        publication: published,
                    }));
                }
                namespace.revalidate()?;
                return Ok(());
            }
            Err(error) if error.source.kind() == io::ErrorKind::AlreadyExists => {
                #[cfg(unix)]
                let existing = solstone_core_journal_io::flat_directory::read_observed_file_bounded(
                    directory.as_ref(),
                    std::ffi::OsStr::new(&name),
                    usize::MAX,
                );
                #[cfg(windows)]
                let existing =
                    solstone_core_journal_io::windows_sync_dir::read_windows_observed_file_bounded(
                        directory.as_ref(),
                        std::ffi::OsStr::new(&name),
                        usize::MAX,
                    );
                match existing.map_err(io::Error::other)? {
                    Some(existing) => {
                        serde_json::from_slice::<serde_json::Value>(&existing.bytes)
                            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
                        namespace.revalidate()?;
                        return Ok(());
                    }
                    None => continue,
                }
            }
            Err(error) => return Err(io::Error::other(error)),
        }
    }
}

#[derive(Debug)]
struct HintPublicationUncertain {
    path: PathBuf,
    publication: solstone_core_journal_io::ExclusivePublication,
}
impl std::fmt::Display for HintPublicationUncertain {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use solstone_core_journal_io::{FinalNameConfirmation, MetadataDurability, StageCleanup};
        write!(
            formatter,
            "index hint {} was published",
            self.path.display()
        )?;
        match &self.publication.final_name {
            FinalNameConfirmation::Confirmed { .. } => write!(formatter, "; final name confirmed")?,
            FinalNameConfirmation::Unverified { reason, .. } => {
                write!(formatter, "; final name unverified: {reason}")?
            }
        }
        match &self.publication.cleanup {
            StageCleanup::Removed => write!(formatter, "; stage removed")?,
            StageCleanup::Retained { stage, source } => {
                write!(formatter, "; retained stage {:?}: {source}", stage)?
            }
        }
        match &self.publication.durability {
            MetadataDurability::Confirmed => write!(formatter, "; durability confirmed"),
            MetadataDurability::Unproven {
                source: Some(source),
            } => write!(formatter, "; durability unproven: {source}"),
            MetadataDurability::Unproven { source: None } => {
                write!(formatter, "; platform has no directory flush")
            }
        }
    }
}
impl std::error::Error for HintPublicationUncertain {}

pub fn enqueue_token(journal: &Path, token: Token) -> io::Result<()> {
    enqueue(journal, token.key().to_owned(), &token.key()[1..])
}

/// Whether `token` is on the list, or can be put there, as an entry this build
/// reads. A newer build's entry of that name is never replaced, so while one is
/// there this build can't have its own.
pub fn can_queue(journal: &Path, token: Token) -> io::Result<bool> {
    let name = Entry {
        key: token.key().to_owned(),
        kind: token.key()[1..].to_owned(),
        enqueued_ms: 0,
        attempts: 0,
        not_before_ms: 0,
    }
    .filename();
    let path = root(journal).join(name);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(error),
    };
    let value = serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(decode(value, &path).is_some())
}

/// Queue `token` and clear any existing retry backoff or stuck failure count so
/// the next drain processes it immediately.
pub fn enqueue_token_now(journal: &Path, token: Token) -> io::Result<()> {
    enqueue_token(journal, token)?;
    let name = Entry {
        key: token.key().to_owned(),
        kind: token.key()[1..].to_owned(),
        enqueued_ms: 0,
        attempts: 0,
        not_before_ms: 0,
    }
    .filename();
    let path = root(journal).join(name);
    if let Some(mut entry) = read_entry(&path, false)?
        && (entry.attempts > 0 || entry.not_before_ms > 0)
    {
        entry.attempts = 0;
        entry.not_before_ms = 0;
        rewrite(&path, &entry)?;
    }
    Ok(())
}

/// Queue a search catch-up pass: clears retry backoff on pending entries
/// (including stuck `@edges`) and queues `@scan-full` when no search work is
/// already waiting. Never acquires the SQLite writer lease.
pub fn enqueue_search_update(journal: &Path) -> io::Result<()> {
    let now = now_ms();
    let mut has_search_work = false;
    for path in entry_paths(&root(journal))? {
        let Some(mut entry) = read_entry(&path, false)? else {
            continue;
        };
        if entry.key == Token::IndexCheck.key() {
            continue;
        }
        if entry.is_search_work() {
            has_search_work = true;
        }
        if entry.not_before_ms > now || entry.attempts >= 3 {
            entry.not_before_ms = 0;
            entry.attempts = 0;
            rewrite(&path, &entry)?;
        }
    }
    if !has_search_work {
        enqueue_token_now(journal, Token::ScanFull)?;
    }
    Ok(())
}

/// Queue the full pass that clears retained rows for removed days.
/// Never acquires the SQLite writer lease.
pub fn enqueue_clear_removed(journal: &Path) -> io::Result<()> {
    enqueue_token_now(journal, Token::ClearRemoved)
}

/// Queue an explicit owner-requested search index verify and rebuild on the next
/// drain. Never acquires the SQLite writer lease.
pub fn enqueue_search_rebuild(journal: &Path) -> io::Result<()> {
    enqueue_token_now(journal, Token::Rebuild)
}

fn enqueue(journal: &Path, key: String, kind: &str) -> io::Result<()> {
    let entry = Entry {
        key,
        kind: kind.to_owned(),
        enqueued_ms: now_ms(),
        attempts: 0,
        not_before_ms: 0,
    };
    publish_if_absent(&root(journal).join(entry.filename()), &entry)
}

fn atomic_error(error: AtomicWriteError) -> io::Error {
    match error {
        AtomicWriteError::Io { source, .. } => source,
        #[cfg(windows)]
        other => io::Error::other(other),
    }
}

pub fn publish_if_absent(path: &Path, entry: &Entry) -> io::Result<()> {
    let bytes = serde_json::to_vec(entry)?;
    loop {
        match write_bytes_exclusive(path, &bytes, AtomicWriteOptions::default()) {
            Ok(()) => return Ok(()),
            Err(AtomicWriteError::Io { source, .. })
                if source.kind() == io::ErrorKind::AlreadyExists =>
            {
                match fs::read(path) {
                    Ok(existing) => {
                        // Valid future entries stay untouched. A broken directory
                        // or corrupt hint must not certify successful publication.
                        serde_json::from_slice::<serde_json::Value>(&existing)
                            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
                        return Ok(());
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                    Err(error) => return Err(error),
                }
            }
            Err(error) => return Err(atomic_error(error)),
        }
    }
}

pub fn rewrite(path: &Path, entry: &Entry) -> io::Result<()> {
    atomic_replace(
        path,
        &serde_json::to_vec(entry)?,
        AtomicWriteOptions::default(),
    )
    .map_err(atomic_error)
}

pub fn entry_paths(directory: &Path) -> io::Result<Vec<PathBuf>> {
    entry_paths_iter(directory)?.collect()
}

/// The list's entry files, read from the directory as they are needed.
fn entry_paths_iter(directory: &Path) -> io::Result<impl Iterator<Item = io::Result<PathBuf>>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => Some(entries),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    Ok(entries.into_iter().flatten().filter_map(|entry| {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => return Some(Err(error)),
        };
        let name = entry.file_name();
        let name = name.to_str()?;
        // Temp files, set-asides and the claims directory never count as work.
        if name.len() != 69
            || !name.ends_with(".json")
            || !name.as_bytes()[..64].iter().all(u8::is_ascii_hexdigit)
        {
            return None;
        }
        match entry.file_type() {
            Ok(kind) if kind.is_file() => Some(Ok(entry.path())),
            Ok(_) => None,
            Err(error) => Some(Err(error)),
        }
    }))
}

fn decode(value: serde_json::Value, path: &Path) -> Option<Entry> {
    // Unknown fields and kinds belong to a newer binary. Leave its bytes alone.
    let entry: Entry = serde_json::from_value(value).ok()?;
    (entry.rank().is_some() && path.file_name()?.to_str()? == entry.filename()).then_some(entry)
}

pub fn read_entry(path: &Path, repair: bool) -> io::Result<Option<Entry>> {
    let value = if repair {
        match read_json_durable::<serde_json::Value>(ArtifactId::IndexTodo, path)? {
            DurableRead::Present(value) => value,
            DurableRead::Unreadable { error, .. } => return Err(io::Error::other(error)),
            _ => return Ok(None),
        }
    } else {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let Ok(value) = serde_json::from_slice(&bytes) else {
            return Ok(None);
        };
        value
    };
    Ok(decode(value, path))
}

/// Read-only: a future kind, delayed retry, or torn temp cannot trigger a task.
/// Stops at the first due entry, without listing the whole directory first.
pub fn has_due(journal: &Path, at_ms: u64) -> io::Result<bool> {
    for path in entry_paths_iter(&root(journal))? {
        if read_entry(&path?, false)?
            .is_some_and(|entry| entry.not_before_ms <= at_ms || entry.check_time_is_wrong(at_ms))
        {
            return Ok(true);
        }
    }
    // A crashed drain may have left the only hint in claimed/.
    for path in entry_paths_iter(&root(journal).join("claimed"))? {
        if read_entry(&path?, false)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a path is due that `skip` doesn't exclude. Stops at the first, and
/// ignores tokens and claims, so a whole-journal pass can ask whether a save is
/// waiting without seeing itself.
pub fn any_due_path(journal: &Path, at_ms: u64, skip: &dyn Fn(&str) -> bool) -> io::Result<bool> {
    for path in entry_paths_iter(&root(journal))? {
        if read_entry(&path?, false)?.is_some_and(|entry| {
            entry.rank() == Some(0) && entry.not_before_ms <= at_ms && !skip(&entry.key)
        }) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The attempts of a queued or claimed token, if it is on the list. One keyed
/// read of each directory, cheap enough for a search to ask.
pub fn listed_attempts(journal: &Path, token: Token) -> io::Result<Option<u32>> {
    let name = Entry {
        key: token.key().to_owned(),
        kind: token.key()[1..].to_owned(),
        enqueued_ms: 0,
        attempts: 0,
        not_before_ms: 0,
    }
    .filename();
    for directory in [root(journal), root(journal).join("claimed")] {
        if let Some(entry) = read_entry(&directory.join(&name), false)? {
            return Ok(Some(entry.attempts));
        }
    }
    Ok(None)
}

#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
pub struct TodoStatus {
    pub pending: usize,
    pub claimed: usize,
    pub failed_deletions: usize,
    pub keys: Vec<String>,
    /// When the longest-waiting search entry was first queued. Queued
    /// connections refreshes are not search work, and entries that have
    /// failed three times are counted as failed instead; both are left out.
    #[serde(default)]
    pub oldest_enqueued_ms: Option<u64>,
    /// A check of the index file is asked for or under way. It isn't work on the
    /// list: nothing serves it, so it stays out of the counts and keys.
    #[serde(default)]
    pub index_check: bool,
    /// Search tokens (whole-journal scans, reclassification, entity search)
    /// that have failed three or more times and are waiting to retry.
    #[serde(default)]
    pub failed_tokens: usize,
    /// Whether the `@edges` connections refresh has failed three or more times.
    /// Kept separate from `failed_tokens` so full-text search health stays intact.
    #[serde(default)]
    pub edges_failed: bool,
    /// Failure attempt count recorded on `@edges` when `edges_failed` is true.
    #[serde(default)]
    pub edges_failed_attempts: u32,
}

impl Entry {
    /// An index check set further ahead than any wait it sets means a clock
    /// moved. It's due now, or it could wait until the clock catches up.
    #[must_use]
    pub fn check_time_is_wrong(&self, at_ms: u64) -> bool {
        self.key == Token::IndexCheck.key()
            && self.not_before_ms.saturating_sub(at_ms)
                > if self.attempts == 0 {
                    INDEX_CHECK_RETRY_CEILING_MS
                } else {
                    INDEX_CHECK_HOLD_CEILING_MS
                }
    }

    /// Whether this entry is search work, as opposed to a queued connections
    /// refresh, which runs a slice at a time while search is current.
    #[must_use]
    pub fn is_search_work(&self) -> bool {
        self.key != Token::Edges.key() && self.key != Token::IndexCheck.key()
    }
}

/// Read the actual list, including claims, without changing it.
pub fn inspect(journal: &Path) -> io::Result<TodoStatus> {
    let mut status = TodoStatus::default();
    for (directory, claimed) in [
        (root(journal), false),
        (root(journal).join("claimed"), true),
    ] {
        for path in entry_paths(&directory)? {
            if let Some(entry) = read_entry(&path, false)? {
                if entry.key == Token::IndexCheck.key() {
                    status.index_check = true;
                    continue;
                }
                if claimed {
                    status.claimed += 1
                } else {
                    status.pending += 1
                }
                if entry.kind == "path" && entry.attempts >= 3 && path_absent(journal, &entry.key) {
                    status.failed_deletions += 1;
                }
                if entry.kind != "path" && entry.is_search_work() && entry.attempts >= 3 {
                    status.failed_tokens += 1;
                }
                if entry.key == Token::Edges.key() && entry.attempts >= 3 {
                    status.edges_failed = true;
                    status.edges_failed_attempts = status.edges_failed_attempts.max(entry.attempts);
                }
                // Entries that have failed three times read as failed on
                // Health, not as lag; a kept one keeps its first enqueue time.
                if entry.is_search_work() && entry.attempts < 3 {
                    status.oldest_enqueued_ms = Some(
                        status
                            .oldest_enqueued_ms
                            .map_or(entry.enqueued_ms, |oldest| oldest.min(entry.enqueued_ms)),
                    );
                }
                status.keys.push(entry.key);
            }
        }
    }
    status.keys.sort();
    status.keys.dedup();
    Ok(status)
}

/// A missing component or a non-directory ancestor proves the child is absent.
pub fn path_is_absent_error(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

pub fn path_absent(journal: &Path, key: &str) -> bool {
    resolve_journal_path(journal, key).ok().is_some_and(
        |path| matches!(fs::metadata(path), Err(error) if path_is_absent_error(&error)),
    )
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
