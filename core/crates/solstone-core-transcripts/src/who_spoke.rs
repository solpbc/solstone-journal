// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who spoke each transcript line, for the readers that show it.
//!
//! A reader that shows who spoke names a segment's lines from its speaker
//! label rows with the owner's own answers (`talents/owner_line_labels.json`)
//! applied. Voice, evidence, discovery, naming and accumulation code reads the
//! labels file alone and never calls this loader: owner-voice mode removes
//! audio based on voice evidence, and an owner's answer about who spoke is not
//! voice evidence. A repository source census lists the readers allowed to
//! call it.
//!
//! An answer applies only to the source the reader renders, and only while
//! the line at its statement ordinal is still the line it was given for: the
//! same start and the same text, and a stored sentence id, if the line has
//! one, equal to that ordinal (`line_coordinate`). Otherwise it is
//! inert and the line reads from the journal's own row, as if there were no
//! answer.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Read};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use solstone_core_speaker_id::owner_line_labels::{
    LineFingerprint, OwnerLineEntry, OwnerLineLabels, decode_owner_line_labels,
    owner_line_labels_path, read_owner_line_labels_checked,
};

use crate::{line_coordinate, next_statement_ordinal};

/// The method an owner's answer reads with in a who-spoke row.
pub const OWNER_ANSWER_METHOD: &str = "user_labeled";

/// Upper bound on process-local transcript/derivation digest caches before half-eviction.
const DIGEST_CACHE_CAP: usize = 32_768;

fn evict_half<K, V>(cache: &mut std::collections::HashMap<K, V>) {
    let mut keep = false;
    cache.retain(|_, _| {
        keep = !keep;
        keep
    });
}

fn is_plain_dir(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_dir() && (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) == 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_dir()
    }
}

/// Whether `segment_dir/talents` may hold speaker labels or owner line answers.
///
/// Returns `false` only when `talents/` is provably absent (`NotFound`), or is
/// a non-symlink/non-reparse directory in which both `speaker_labels.json` and
/// `owner_line_labels.json` return `NotFound`. Any symlink, reparse point,
/// non-directory `talents`, or non-`NotFound` I/O error returns `true` so
/// [`load_who_spoke`] handles and surfaces it.
pub fn segment_may_have_who_spoke(segment_dir: &Path) -> bool {
    let talents = segment_dir.join("talents");
    match std::fs::symlink_metadata(&talents) {
        Err(error) if error.kind() == ErrorKind::NotFound => return false,
        Ok(meta) if is_plain_dir(&meta) => {}
        _ => return true,
    }
    let labels_absent = matches!(
        std::fs::symlink_metadata(talents.join("speaker_labels.json")),
        Err(error) if error.kind() == ErrorKind::NotFound
    );
    let owner_absent = matches!(
        std::fs::symlink_metadata(owner_line_labels_path(segment_dir)),
        Err(error) if error.kind() == ErrorKind::NotFound
    );
    !(labels_absent && owner_absent)
}

/// What the segment's own `speaker_labels.json` held for this read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JournalLabels {
    /// No labels file.
    Absent,
    /// A labels file with a `labels` list.
    Loaded,
    /// A labels file that can't be read, isn't a labels record, or is larger
    /// than the reader's bound.
    Damaged,
}

/// One owner answer that applies to a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnerAnswer {
    /// The entity the owner named, or `None` for someone they don't know.
    pub speaker: Option<String>,
    /// When the owner gave the answer.
    pub set_at: String,
}

/// The owner's answers file exists but can't be read, isn't a valid record,
/// or is larger than the reader's bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadableAnswers {
    pub file: PathBuf,
    pub detail: String,
}

/// The rows a who-spoke reader names a segment's lines from.
#[derive(Clone, Debug, PartialEq)]
pub struct WhoSpoke {
    pub labels: JournalLabels,
    /// Set when the owner's answers can't be read. Every line of the segment
    /// is then an unnamed voice: `rows` and `owner_set` are empty.
    pub owner_unreadable: Option<UnreadableAnswers>,
    /// The journal's rows with every applying answer in place of the row for
    /// its line, or added where the journal had none. An answer's row has the
    /// line's `sentence_id`, its `speaker` (an entity id or `null`),
    /// `"confidence": "high"` and [`OWNER_ANSWER_METHOD`].
    pub rows: Vec<Map<String, Value>>,
    /// The answers that apply, by sentence id.
    pub owner_set: BTreeMap<i64, OwnerAnswer>,
}

impl WhoSpoke {
    /// Whether the segment says anything about who spoke: journal labels, an
    /// applying owner answer, or owner answers that can't be read.
    pub fn present(&self) -> bool {
        self.labels != JournalLabels::Absent
            || !self.owner_set.is_empty()
            || self.owner_unreadable.is_some()
    }
}

/// Load who spoke each line of `source` in one segment. `source` is the audio
/// source stem the reader renders names on; without one no answer applies.
/// `max_bytes` bounds the reads of both the labels file and the owner's
/// answers; either file over it reads as damaged or unreadable.
pub fn load_who_spoke(
    segment_dir: &Path,
    source: Option<&str>,
    max_bytes: Option<usize>,
) -> WhoSpoke {
    load(segment_dir, source, max_bytes, &mut None)
}

/// [`load_who_spoke`], unbounded, for a reader that must tell a read that
/// failed from a file that names no one: a labels file or owner's answers
/// that can't be read is an error. A malformed file reads as it does there.
pub(crate) fn load_who_spoke_or_io_error(
    segment_dir: &Path,
    source: Option<&str>,
) -> std::io::Result<WhoSpoke> {
    let mut failed = None;
    let who = load(segment_dir, source, None, &mut failed);
    failed.map_or(Ok(who), Err)
}

/// Load who spoke, keeping the first read error in `failed`.
fn load(
    segment_dir: &Path,
    source: Option<&str>,
    max_bytes: Option<usize>,
    failed: &mut Option<std::io::Error>,
) -> WhoSpoke {
    let (labels, rows) = journal_rows(segment_dir, source, max_bytes, failed);
    let entries = match owner_entries(segment_dir, max_bytes, failed) {
        Ok(entries) => entries,
        Err(detail) => {
            return WhoSpoke {
                labels,
                owner_unreadable: Some(UnreadableAnswers {
                    file: owner_line_labels_path(segment_dir),
                    detail,
                }),
                rows: Vec::new(),
                owner_set: BTreeMap::new(),
            };
        }
    };
    let owner_set = match source {
        Some(source) => applying(segment_dir, source, entries),
        None => BTreeMap::new(),
    };
    let rows = apply_answers(rows, &owner_set);
    WhoSpoke {
        labels,
        owner_unreadable: None,
        rows,
        owner_set,
    }
}

fn apply_answers(
    mut rows: Vec<Map<String, Value>>,
    owner_set: &BTreeMap<i64, OwnerAnswer>,
) -> Vec<Map<String, Value>> {
    for (sentence_id, answer) in owner_set {
        let line = |row: &Map<String, Value>| {
            row.get("sentence_id").and_then(Value::as_i64) == Some(*sentence_id)
        };
        match rows.iter().position(line) {
            Some(first) => {
                rows[first] = answer_row(*sentence_id, answer);
                let mut index = 0;
                rows.retain(|row| {
                    let keep = index == first || !line(row);
                    index += 1;
                    keep
                });
            }
            None => rows.push(answer_row(*sentence_id, answer)),
        }
    }
    rows
}

/// A segment resolver may return a verbatim Windows drive path while the
/// caller holds the ordinary spelling. Match the drive and every directory
/// component; the bounded reader still opens the result under its held root.
pub(super) fn relative_segment_path<'a>(journal: &Path, dir: &'a Path) -> Option<&'a Path> {
    use std::path::Component;
    #[cfg(windows)]
    fn drive_tail(path: &Path) -> Option<(u8, &Path)> {
        let mut parts = path.components();
        let Component::Prefix(prefix) = parts.next()? else {
            return None;
        };
        let (std::path::Prefix::Disk(drive) | std::path::Prefix::VerbatimDisk(drive)) =
            prefix.kind()
        else {
            return None;
        };
        (parts.next() == Some(Component::RootDir))
            .then(|| (drive.to_ascii_uppercase(), parts.as_path()))
    }
    #[cfg(windows)]
    let (journal, dir) = match (journal.components().next(), dir.components().next()) {
        (Some(Component::Prefix(_)), Some(Component::Prefix(_))) => {
            let (root_drive, root_path) = drive_tail(journal)?;
            let (dir_drive, dir_path) = drive_tail(dir)?;
            if root_drive != dir_drive
                || !root_path
                    .components()
                    .all(|c| matches!(c, Component::Normal(_)))
            {
                return None;
            }
            (root_path, dir_path)
        }
        (Some(Component::Prefix(_) | Component::RootDir), _)
        | (_, Some(Component::Prefix(_) | Component::RootDir)) => return None,
        _ => (journal, dir),
    };
    let relative = dir.strip_prefix(journal).ok()?;
    (!relative.as_os_str().is_empty()
        && relative
            .components()
            .all(|c| matches!(c, Component::Normal(_))))
    .then_some(relative)
}

/// Resolve labels and overrides using only the source bytes already admitted
/// by a bounded journal reader. Missing files are normal; damaged files fail closed.
pub(super) fn load_who_spoke_snapshot(
    journal: &Path,
    dir: &Path,
    source: &str,
    max_bytes: usize,
) -> Option<(String, Vec<Map<String, Value>>)> {
    use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
    let root = JournalRoot::open(journal).ok()?;
    let relative = relative_segment_path(journal, dir)?;
    let read =
        |path: &Path| read_relative_file_bounded(&root, &relative.join(path), max_bytes).ok();
    let text = String::from_utf8(read(Path::new(&format!("{source}.jsonl")))??.bytes).ok()?;
    let labels = read(Path::new("talents/speaker_labels.json"))?;
    let answers = read(&owner_line_labels_path(Path::new("")))?;
    let rows = match labels {
        Some(file) => label_rows(&file.bytes, Some(source), dir, |expected| {
            transcript_bytes_match(text.as_bytes(), expected)
        })?,
        None => Vec::new(),
    };
    let entries = match answers {
        Some(file) => decode_owner_line_labels(&file.bytes).ok()?,
        None => Vec::new(),
    };
    let owner_set = matching_answers(source, entries, || Some(text.as_bytes()));
    Some((text, apply_answers(rows, &owner_set)))
}

/// Content fingerprint of a recording's speaker evidence: its speaker label
/// file, the owner's line answers and every voice-bearing audio source. The
/// speaker edges a label file yields are stamped with it. Never embeds or
/// re-scores audio. `Ok(None)` when the folder holds none of these.
pub(super) fn derivation_version(dir: &Path) -> Result<Option<String>, ()> {
    use sha2::{Digest, Sha256};
    use std::collections::HashMap;
    use std::io::ErrorKind;
    use std::sync::{LazyLock, Mutex};

    // Filesystem identity only selects a process-local cache entry. The
    // fingerprint is made from UTF-8 source names and their bytes, so
    // restoring or moving a journal preserves it.
    let label_path = dir.join("talents/speaker_labels.json");
    let owner_path = owner_line_labels_path(dir);
    let mut paths = vec![label_path, owner_path.clone()];
    let mut audio_stems = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|_| ())? {
        let entry = entry.map_err(|_| ())?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some((stem, ext)) = name.rsplit_once('.') else {
            continue;
        };
        if (stem == "audio"
            || stem.ends_with("_audio")
            || solstone_core_format::audio_archive::is_audio_archive_part_stem(stem))
            && matches!(ext, "npz" | "jsonl")
        {
            audio_stems.push((name.to_owned(), ext == "npz"));
            paths.push(entry.path());
        }
    }
    paths.sort();
    audio_stems.sort();
    let mut local = Sha256::new();
    #[cfg(windows)]
    let mut native_versions = Some(Vec::new());
    let mut sources = Vec::new();
    for path in paths {
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(m) if m.is_file() => m,
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            _ => return Err(()),
        };
        let name = path
            .strip_prefix(dir)
            .map_err(|_| ())?
            .to_str()
            .ok_or(())?
            .replace('\\', "/");
        local.update(name.as_bytes());
        local.update([0]);
        local.update(meta.len().to_le_bytes());
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            for v in [
                meta.dev(),
                meta.ino(),
                meta.ctime() as u64,
                meta.ctime_nsec() as u64,
            ] {
                local.update(v.to_le_bytes());
            }
        }
        #[cfg(windows)]
        if let Some(versions) = &mut native_versions {
            if let Some(version) = solstone_core_journal_io::media::cacheable_file_version(&path) {
                local.update(serde_json::to_vec(&version).map_err(|_| ())?);
                versions.push((path.clone(), version));
            } else {
                native_versions = None;
            }
        }
        sources.push((path, name));
    }
    if sources.is_empty() {
        return Ok(None);
    }
    for (name, _) in &audio_stems {
        local.update(name.as_bytes());
        local.update([0]);
    }
    type Cache = HashMap<std::path::PathBuf, ([u8; 32], Option<String>)>;
    static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| Mutex::new(Cache::new()));
    let signature: [u8; 32] = local.finalize().into();
    #[cfg(windows)]
    let reusable = native_versions.is_some();
    #[cfg(unix)]
    let reusable = true;
    if reusable
        && let Some(result) = CACHE.lock().ok().and_then(|c| {
            c.get(dir)
                .filter(|(key, _)| *key == signature)
                .map(|(_, result)| result.clone())
        })
    {
        return Ok(result);
    }

    let mut hash = Sha256::new();
    let mut seen = false;
    for (path, name) in sources {
        if let Some(stem) = name.strip_suffix(".npz") {
            // Only the ZIP directory's encoder marker affects identity policy.
            // Neither vectors nor the waveform are read into this fingerprint.
            hash.update(name.as_bytes());
            hash.update([0, u8::from(retired_machine_source(dir, Some(stem)))]);
            continue;
        }
        if let Some(stem) = name.strip_suffix(".jsonl")
            && path != owner_path
            && !super::speaker_coordinates::may_have_voice_labels(dir, stem)
        {
            continue;
        }
        let bytes = solstone_core_journal_io::read_regular_file_capped(&path, 32 * 1024 * 1024)
            .map_err(|_| ())?;
        seen = true;
        hash.update(name.as_bytes());
        hash.update([0]);
        hash.update(Sha256::digest(&bytes));
    }
    for (name, archive) in audio_stems {
        if archive && seen {
            hash.update(name.as_bytes());
            hash.update([0]);
        }
    }
    let result = seen.then(|| format!("{:x}", hash.finalize()));
    #[cfg(windows)]
    let reusable = native_versions.is_some_and(|versions| {
        versions.into_iter().all(|(path, version)| {
            solstone_core_journal_io::media::cacheable_file_version(&path) == Some(version)
        })
    });
    if reusable && let Ok(mut cache) = CACHE.lock() {
        if cache.len() >= DIGEST_CACHE_CAP {
            evict_half(&mut cache);
        }
        cache.insert(dir.to_owned(), (signature, result.clone()));
    }
    Ok(result)
}

fn answer_row(sentence_id: i64, answer: &OwnerAnswer) -> Map<String, Value> {
    Map::from_iter([
        ("sentence_id".to_owned(), Value::from(sentence_id)),
        (
            "speaker".to_owned(),
            answer.speaker.clone().map_or(Value::Null, Value::String),
        ),
        ("confidence".to_owned(), Value::from("high")),
        ("method".to_owned(), Value::from(OWNER_ANSWER_METHOD)),
    ])
}

/// Read a whole file, or up to `max_bytes`; `Ok(None)` when it is absent.
fn read_bounded(path: &Path, max_bytes: usize) -> Result<Option<Vec<u8>>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return Ok(None);
        }
        Err(error) => return Err(error.to_string()),
    };
    let mut bytes = Vec::new();
    file.take(max_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > max_bytes {
        return Err(format!("larger than {max_bytes} bytes"));
    }
    Ok(Some(bytes))
}

fn journal_rows(
    segment_dir: &Path,
    source: Option<&str>,
    max_bytes: Option<usize>,
    failed: &mut Option<std::io::Error>,
) -> (JournalLabels, Vec<Map<String, Value>>) {
    let path = segment_dir.join("talents").join("speaker_labels.json");
    if !path.is_file() {
        return (JournalLabels::Absent, Vec::new());
    }
    let bytes = match max_bytes {
        Some(max_bytes) => read_bounded(&path, max_bytes).ok().flatten(),
        None => read_labels(&path)
            .map_err(|error| failed.get_or_insert(error))
            .ok(),
    };
    match bytes.as_deref().and_then(|bytes| {
        label_rows(bytes, source, segment_dir, |expected| {
            source.is_some_and(|source| source_bytes_match(segment_dir, source, expected))
        })
    }) {
        Some(rows) => (JournalLabels::Loaded, rows),
        None => (JournalLabels::Damaged, Vec::new()),
    }
}

#[cfg(test)]
thread_local! {
    /// Fails every labels file read on this thread. A superuser reads any
    /// file, so a test can't make the read fail through permissions.
    pub(crate) static LABELS_UNREADABLE: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
}

fn read_labels(path: &Path) -> std::io::Result<Vec<u8>> {
    #[cfg(test)]
    if LABELS_UNREADABLE.get() {
        return Err(std::io::Error::other("labels read failed"));
    }
    std::fs::read(path)
}

/// Who a speaker labels file names on each line of the segment's labelled
/// source, and on what evidence, as a reader binds its rows to the source:
/// all of the file a reader names speakers from. `bytes` is the file as it
/// was or is, `None` when there was none. Unusable bytes name no one.
pub fn label_namings(
    dir: &Path,
    bytes: Option<&[u8]>,
) -> BTreeMap<i64, (String, crate::LabelEvidence)> {
    let source = crate::labelled_audio_source(dir);
    let source = source.as_deref();
    bytes
        .and_then(|bytes| {
            label_rows(bytes, source, dir, |expected| {
                source.is_some_and(|source| source_bytes_match(dir, source, expected))
            })
        })
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            let line = row.get("sentence_id")?.as_i64()?;
            let (speaker, evidence) = crate::label_naming(row)?;
            Some((line, (speaker.to_owned(), evidence)))
        })
        .collect()
}

fn transcript_bytes_match(bytes: &[u8], expected: &str) -> bool {
    use sha2::{Digest, Sha256};
    expected.len() == 64 && format!("{:x}", Sha256::digest(bytes)) == expected
}

#[cfg(all(test, unix))]
thread_local! {
    static SOURCE_DIGEST_CACHE_MISSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Bind machine attribution to the exact transcript consumed by the resolver.
/// Metadata selects a local digest cache entry only. Persisted proof is portable.
fn source_bytes_match(dir: &Path, source: &str, expected: &str) -> bool {
    use sha2::{Digest, Sha256};
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    if expected.len() != 64 || source.is_empty() || source.contains(['/', '\\']) {
        return false;
    }
    let path = dir.join(format!("{source}.jsonl"));
    let Ok(meta) = std::fs::symlink_metadata(&path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    type Stamp = (u64, u64, i64, i64, u64);
    #[cfg(windows)]
    type Stamp = solstone_core_journal_io::media::FileReadVersion;
    #[cfg(unix)]
    let stamp = {
        use std::os::unix::fs::MetadataExt;
        Some((
            meta.dev(),
            meta.ino(),
            meta.ctime(),
            meta.ctime_nsec(),
            meta.len(),
        ))
    };
    #[cfg(windows)]
    let stamp = solstone_core_journal_io::media::cacheable_file_version(&path);
    type Cache = HashMap<PathBuf, (Stamp, String)>;
    static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| Mutex::new(Cache::new()));
    if let Some(stamp) = stamp
        && let Ok(cache) = CACHE.lock()
        && let Some((prior, digest)) = cache.get(&path)
        && *prior == stamp
    {
        return digest == expected;
    }
    #[cfg(all(test, unix))]
    SOURCE_DIGEST_CACHE_MISSES.with(|c| c.set(c.get() + 1));
    let Ok(bytes) = solstone_core_journal_io::read_regular_file_capped(&path, 32 * 1024 * 1024)
    else {
        return false;
    };
    let digest = format!("{:x}", Sha256::digest(&bytes));
    let matches = digest == expected;
    #[cfg(windows)]
    let stamp = stamp.filter(|before| {
        Some(*before) == solstone_core_journal_io::media::cacheable_file_version(&path)
    });
    if let Some(stamp) = stamp
        && let Ok(mut cache) = CACHE.lock()
    {
        if cache.len() >= DIGEST_CACHE_CAP {
            evict_half(&mut cache);
        }
        cache.insert(path, (stamp, digest));
    }
    matches
}

/// Apply source and version bindings before interpreting rows or answering a suggestion.
pub fn label_source_matches(payload: &Value, source: Option<&str>, dir: &Path) -> bool {
    payload
        .get("source")
        .filter(|v| !v.is_null())
        .is_none_or(|v| v.as_str().is_some() && v.as_str() == source)
        && payload.get("source_sha256").is_none_or(|v| {
            v.as_str()
                .zip(source)
                .is_some_and(|(expected, source)| source_bytes_match(dir, source, expected))
        })
}

/// The encoder marker is read from the ZIP directory, never from audio or
/// voice vectors. The speaker library caches that marker by file revision.
pub fn retired_machine_source(dir: &Path, source: Option<&str>) -> bool {
    let Some(source) = source else { return false };
    if source.is_empty() || source.contains(['/', '\\']) {
        return true;
    }
    let path = dir.join(format!("{source}.npz"));
    match std::fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => {
            solstone_core_speaker_id::embeddings::from_retired_model(&path)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => false,
        _ => true,
    }
}

fn label_rows(
    bytes: &[u8],
    source: Option<&str>,
    dir: &Path,
    matches_digest: impl FnOnce(&str) -> bool,
) -> Option<Vec<Map<String, Value>>> {
    let Value::Object(mut payload) = serde_json::from_slice(bytes).ok()? else {
        return None;
    };
    if let Some(declared) = payload.get("source").filter(|v| !v.is_null())
        && (declared.as_str().is_none() || declared.as_str() != source)
    {
        return None;
    }
    let bound = payload
        .get("source_sha256")
        .is_none_or(|v| v.as_str().is_some_and(matches_digest));
    let supported = !retired_machine_source(dir, source)
        && payload
            .get("attribution_policy")
            .is_none_or(|v| v.as_u64() == Some(2));
    let Value::Array(rows) = payload.remove("labels")? else {
        return None;
    };
    let mut labels: Vec<_> = rows
        .into_iter()
        .filter_map(|value| {
            let Value::Object(mut row) = value else {
                return None;
            };
            if !bound
                || !supported
                    && !row
                        .get("method")
                        .and_then(Value::as_str)
                        .is_some_and(|m| m.starts_with("user_"))
            {
                row.retain(|key, _| key == "sentence_id");
            }
            Some(row)
        })
        .collect();
    let coordinate = |row: &Map<String, Value>| row.get("sentence_id").and_then(Value::as_i64);
    // Normal producer rows are strictly ordered. A damaged sidecar can give
    // one line several identities. Retain that line exactly once as unknown.
    if !labels
        .windows(2)
        .all(|pair| coordinate(&pair[0]) < coordinate(&pair[1]))
    {
        let mut counts = std::collections::HashMap::new();
        for id in labels.iter().filter_map(coordinate) {
            *counts.entry(id).or_insert(0usize) += 1;
        }
        labels.retain_mut(|row| {
            let Some(id) = coordinate(row) else {
                return true;
            };
            match counts.get_mut(&id) {
                Some(0) => false,
                Some(n) if *n > 1 => {
                    row.retain(|key, _| key == "sentence_id");
                    *n = 0;
                    true
                }
                _ => true,
            }
        });
    }
    Some(labels)
}

fn owner_entries(
    segment_dir: &Path,
    max_bytes: Option<usize>,
    failed: &mut Option<std::io::Error>,
) -> Result<Vec<OwnerLineEntry>, String> {
    let Some(max_bytes) = max_bytes else {
        return match read_owner_line_labels_checked(segment_dir) {
            Ok(OwnerLineLabels::Absent) => Ok(Vec::new()),
            Ok(OwnerLineLabels::Present(entries)) => Ok(entries),
            Ok(OwnerLineLabels::Unreadable(detail)) => Err(detail),
            Err(error) => {
                let detail = format!("{}: {error}", owner_line_labels_path(segment_dir).display());
                failed.get_or_insert(error);
                Err(detail)
            }
        };
    };
    match read_bounded(&owner_line_labels_path(segment_dir), max_bytes)? {
        None => Ok(Vec::new()),
        Some(bytes) => decode_owner_line_labels(&bytes),
    }
}

/// The entries for `source` whose line is still the line they were given for.
fn applying(
    segment_dir: &Path,
    source: &str,
    entries: Vec<OwnerLineEntry>,
) -> BTreeMap<i64, OwnerAnswer> {
    matching_answers(source, entries, || {
        File::open(segment_dir.join(format!("{source}.jsonl")))
            .ok()
            .map(BufReader::new)
    })
}

fn matching_answers<R: BufRead>(
    source: &str,
    entries: Vec<OwnerLineEntry>,
    open: impl FnOnce() -> Option<R>,
) -> BTreeMap<i64, OwnerAnswer> {
    let mut wanted = entries
        .into_iter()
        .filter(|entry| entry.source == source)
        .map(|entry| (entry.sentence_id, entry))
        .collect::<BTreeMap<_, _>>();
    let Some(last) = wanted.keys().next_back().copied() else {
        return BTreeMap::new();
    };
    let Some(file) = open() else {
        return BTreeMap::new();
    };
    let mut applying = BTreeMap::new();
    let mut ordinal = 0;
    for line in file.split(b'\n') {
        let Ok(line) = line else {
            break;
        };
        let line = String::from_utf8_lossy(&line);
        let Some(id) = next_statement_ordinal(&line, &mut ordinal) else {
            continue;
        };
        if let Some(entry) = wanted.remove(&id)
            && let Ok(Value::Object(record)) = serde_json::from_str::<Value>(line.trim())
            && line_coordinate(&record, Some(id)) == Some(id)
            && LineFingerprint::of_record(&record) == entry.fingerprint
        {
            applying.insert(
                id,
                OwnerAnswer {
                    speaker: entry.speaker,
                    set_at: entry.set_at,
                },
            );
        }
        if id >= last {
            break;
        }
    }
    applying
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use serde_json::json;
    use solstone_core_journal_io::paths::Segment;
    use solstone_core_speaker_id::owner_line_labels::{
        LineFingerprint, OwnerLineEntry, encode_owner_line_labels, owner_line_labels_path,
    };

    use super::*;
    use crate::{
        AgentSpeakers, Sources, TalentSource, VoiceNames, cluster_span, owner_voice_lines,
        read_segment_transcript_page,
    };

    const DAY: &str = "20260731";
    const STREAM: &str = "device";
    const KEY: &str = "090000_60";

    /// Three lines: Quinn by voice, the owner by a confirmed owner match, and
    /// Quinn again.
    const LINES: [&str; 3] = [
        r#"{"start":"00:00:01","speaker":1,"sentence_id":1,"text":"Let us begin"}"#,
        r#"{"start":"00:00:02","speaker":2,"sentence_id":2,"text":"I will send it"}"#,
        r#"{"start":"00:00:03","speaker":1,"sentence_id":3,"text":"Sounds good"}"#,
    ];

    fn attributed_segment(root: &Path) -> PathBuf {
        let dir = root.join("chronicle").join(DAY).join(STREAM).join(KEY);
        fs::create_dir_all(dir.join("talents")).unwrap();
        let mut jsonl = String::from("{\"raw\":\"audio.flac\"}\n");
        for line in LINES {
            jsonl.push_str(line);
            jsonl.push('\n');
        }
        fs::write(dir.join("audio.jsonl"), jsonl).unwrap();
        fs::write(
            dir.join("talents/speaker_labels.json"),
            json!({"labels": [
                {"sentence_id": 1, "speaker": "quinn", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 2, "speaker": "owner", "method": "owner_centroid", "confidence": "high", "attribution_policy": 2},
                {"sentence_id": 3, "speaker": "quinn", "method": "acoustic", "confidence": "high", "attribution_policy": 2}
            ]})
            .to_string(),
        )
        .unwrap();
        dir
    }

    fn entry(line: usize, speaker: Option<&str>) -> OwnerLineEntry {
        let Value::Object(record) = serde_json::from_str(LINES[line - 1]).unwrap() else {
            unreachable!()
        };
        OwnerLineEntry {
            source: "audio".to_owned(),
            sentence_id: line as i64,
            fingerprint: LineFingerprint::of_record(&record),
            speaker: speaker.map(str::to_owned),
            set_at: "2026-10-31T12:00:00Z".to_owned(),
        }
    }

    /// The owner says Quinn's first line was theirs, their own line was Pat's,
    /// and Quinn's second line was someone they don't know.
    fn answer(dir: &Path) {
        write_answers(
            dir,
            &[
                entry(1, Some("owner")),
                entry(2, Some("pat")),
                entry(3, None),
            ],
        );
    }

    fn write_answers(dir: &Path, entries: &[OwnerLineEntry]) {
        fs::write(
            owner_line_labels_path(dir),
            encode_owner_line_labels(entries),
        )
        .unwrap();
    }

    fn voices() -> VoiceNames {
        VoiceNames {
            principal: "owner".into(),
            owner_voice_confirmed: true,
            people: [
                ("quinn".to_owned(), "Quinn".to_owned()),
                ("pat".to_owned(), "Pat".to_owned()),
            ]
            .into(),
            owner_name: None,
        }
    }

    fn talent_view(root: &Path) -> String {
        let sources = Sources {
            transcripts: true,
            percepts: false,
            talents: TalentSource::Disabled,
            voices: Some(voices()),
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        };
        cluster_span(root, DAY, &[KEY], &sources, Some(STREAM))
            .unwrap()
            .0
            .lines()
            .filter(|line| line.starts_with("[00:"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn agent_page(root: &Path) -> Vec<String> {
        let segment = Segment::resolve_exact(root, DAY, STREAM, KEY)
            .unwrap()
            .unwrap();
        let speakers = AgentSpeakers {
            voices: voices(),
            owner: "The owner".to_owned(),
        };
        read_segment_transcript_page(&segment, None, Some(&speakers), None)
            .unwrap()
            .entries
            .into_iter()
            .map(|entry| entry.text)
            .collect()
    }

    /// Every reader in this crate, as one comparable value.
    fn readers(root: &Path, dir: &Path) -> (String, Vec<String>, Vec<String>) {
        (
            talent_view(root),
            agent_page(root),
            owner_voice_lines(dir, &voices()),
        )
    }

    type Readers = (String, Vec<String>, Vec<String>);

    fn lines(lines: [&str; 3]) -> Vec<String> {
        lines.into_iter().map(str::to_owned).collect()
    }

    /// What every reader showed for the attributed segment before the owner's
    /// answers existed.
    fn attributed_before() -> Readers {
        (
            "[00:00:01] Quinn: Let us begin\n[00:00:02] You: I will send it\n[00:00:03] Quinn: Sounds good"
                .to_owned(),
            lines([
                "[00:00:01] Quinn: Let us begin",
                "[00:00:02] The owner: I will send it",
                "[00:00:03] Quinn: Sounds good",
            ]),
            vec!["I will send it".to_owned()],
        )
    }

    /// What every reader showed for a segment nobody was named on.
    fn unnamed_before() -> Readers {
        (
            "[00:00:01] Speaker 1: Let us begin\n[00:00:02] Speaker 2: I will send it\n[00:00:03] Speaker 1: Sounds good"
                .to_owned(),
            lines([
                "[00:00:01] Speaker 1: Let us begin",
                "[00:00:02] Speaker 2: I will send it",
                "[00:00:03] Speaker 1: Sounds good",
            ]),
            Vec::new(),
        )
    }

    #[test]
    fn who_spoke_readers_follow_the_owners_answers() {
        let root = tempfile::tempdir().unwrap();
        let dir = attributed_segment(root.path());
        assert_eq!(readers(root.path(), &dir), attributed_before());

        answer(&dir);
        let (talent, page, said) = readers(root.path(), &dir);
        assert_eq!(
            talent,
            "[00:00:01] You: Let us begin\n[00:00:02] Pat: I will send it\n[00:00:03] Speaker 1: Sounds good"
        );
        assert_eq!(
            page,
            lines([
                "[00:00:01] The owner: Let us begin",
                "[00:00:02] Pat: I will send it",
                "[00:00:03] Speaker 1: Sounds good",
            ])
        );
        // The line the owner doesn't know names no one, by name or by id.
        for line in [talent.lines().nth(2).unwrap(), page[2].as_str()] {
            assert!(!line.to_lowercase().contains("quinn"), "{line}");
        }
        // What the owner said is the line they claimed, not the one now Pat's.
        assert_eq!(said, vec!["Let us begin".to_owned()]);

        fs::remove_file(owner_line_labels_path(&dir)).unwrap();
        assert_eq!(readers(root.path(), &dir), attributed_before());
        write_answers(&dir, &[]);
        assert_eq!(readers(root.path(), &dir), attributed_before());
    }

    #[test]
    fn lines_that_store_no_sentence_id_are_named_by_their_ordinal_in_every_reader() {
        let root = tempfile::tempdir().unwrap();
        let dir = attributed_segment(root.path());
        let mut jsonl = String::from("{\"raw\":\"audio.flac\"}\n");
        for (index, line) in LINES.iter().enumerate() {
            jsonl.push_str(&line.replace(&format!("\"sentence_id\":{},", index + 1), ""));
            jsonl.push('\n');
        }
        assert!(!jsonl.contains("sentence_id"));
        fs::write(dir.join("audio.jsonl"), jsonl).unwrap();
        assert_eq!(readers(root.path(), &dir), attributed_before());

        answer(&dir);
        let (talent, page, said) = readers(root.path(), &dir);
        assert_eq!(
            talent,
            "[00:00:01] You: Let us begin\n[00:00:02] Pat: I will send it\n[00:00:03] Speaker 1: Sounds good"
        );
        assert_eq!(page[0], "[00:00:01] The owner: Let us begin");
        assert_eq!(page[1], "[00:00:02] Pat: I will send it");
        assert_eq!(said, vec!["Let us begin".to_owned()]);
        assert_eq!(load_who_spoke(&dir, Some("audio"), None).owner_set.len(), 3);
    }

    #[test]
    fn an_answer_names_a_line_on_a_segment_without_labels() {
        let root = tempfile::tempdir().unwrap();
        let dir = attributed_segment(root.path());
        fs::remove_file(dir.join("talents/speaker_labels.json")).unwrap();
        assert_eq!(readers(root.path(), &dir), unnamed_before());

        write_answers(&dir, &[entry(1, Some("pat"))]);
        let (talent, page, said) = readers(root.path(), &dir);
        assert!(
            talent.starts_with("[00:00:01] Pat: Let us begin\n"),
            "{talent}"
        );
        assert_eq!(page[0], "[00:00:01] Pat: Let us begin");
        assert_eq!(page[1..], unnamed_before().1[1..]);
        assert!(said.is_empty());
    }

    #[test]
    fn unreadable_answers_leave_every_line_unnamed() {
        let root = tempfile::tempdir().unwrap();
        let dir = attributed_segment(root.path());
        fs::write(owner_line_labels_path(&dir), "not a record").unwrap();
        assert_eq!(readers(root.path(), &dir), unnamed_before());
        assert!(
            load_who_spoke(&dir, Some("audio"), None)
                .owner_unreadable
                .is_some()
        );

        // Valid answers over the agent page's bound read as unreadable there.
        let mut oversize =
            encode_owner_line_labels(&[entry(1, Some("owner")), entry(2, Some("pat"))]);
        oversize.resize(crate::MAX_TRANSCRIPT_PAGE_BYTES + 1, b' ');
        fs::write(owner_line_labels_path(&dir), oversize).unwrap();
        assert_eq!(agent_page(root.path()), unnamed_before().1);

        fs::remove_file(owner_line_labels_path(&dir)).unwrap();
        assert_eq!(readers(root.path(), &dir), attributed_before());
    }

    #[test]
    fn an_answer_for_a_changed_line_or_another_source_changes_nothing() {
        let root = tempfile::tempdir().unwrap();
        let dir = attributed_segment(root.path());
        let mut retranscribed = entry(1, Some("pat"));
        retranscribed.fingerprint.text_sha256 = "0".repeat(64);
        let mut moved = entry(2, Some("pat"));
        moved.fingerprint.start = json!("00:00:09");
        let mut renumbered = entry(3, None);
        renumbered.sentence_id = 4;
        write_answers(&dir, &[retranscribed, moved, renumbered]);
        assert_eq!(readers(root.path(), &dir), attributed_before());

        // A line whose stored sentence id no longer matches its ordinal.
        let shifted = LINES[0].replace("\"sentence_id\":1", "\"sentence_id\":7");
        let jsonl = fs::read_to_string(dir.join("audio.jsonl")).unwrap();
        fs::write(dir.join("audio.jsonl"), jsonl.replace(LINES[0], &shifted)).unwrap();
        let unanswered = readers(root.path(), &dir);
        answer(&dir);
        let mut answered = readers(root.path(), &dir);
        answered.0 = answered.0.lines().next().unwrap().to_owned();
        assert_eq!(answered.0, unanswered.0.lines().next().unwrap());
        assert_eq!(answered.1[0], unanswered.1[0]);
        fs::write(dir.join("audio.jsonl"), jsonl).unwrap();

        // Embeddings added for another source after the answers were given.
        answer(&dir);
        fs::write(dir.join("a_audio.npz"), b"").unwrap();
        let answered = readers(root.path(), &dir);
        fs::remove_file(owner_line_labels_path(&dir)).unwrap();
        assert_eq!(answered, readers(root.path(), &dir));
    }

    #[test]
    fn resolved_segment_preserves_manual_owner_quotes_and_refuses_tentative_or_missing_labels() {
        let root = tempfile::tempdir().unwrap();
        let dir = attributed_segment(root.path());
        let resolved =
            solstone_core_segment::SegmentDir::resolve_live(root.path(), DAY, KEY, STREAM).unwrap();
        let resolved = resolved.path();
        let labels = dir.join("talents/speaker_labels.json");
        let voices = VoiceNames {
            owner_voice_confirmed: false,
            ..voices()
        };
        let read = |journal: &Path, path: &Path| {
            crate::bounded_owner_voice_sentences(journal, path, &voices, 65536)
        };
        fs::write(
            &labels,
            r#"{"labels":[{"sentence_id":1,"speaker":"owner","method":"user_confirmed"}]}"#,
        )
        .unwrap();
        let admitted = read(root.path(), resolved).unwrap();
        assert_eq!(admitted.len(), 1);
        assert_eq!(admitted[0].text, "Let us begin");
        assert_eq!(
            read(&root.path().canonicalize().unwrap(), &dir),
            Some(admitted)
        );
        let evidence = |path| crate::derived_speech::segment_version(root.path(), path);
        assert_eq!(evidence(&dir), evidence(resolved));
        assert!(evidence(resolved).is_some());
        let outside = tempfile::tempdir().unwrap();
        assert!(read(outside.path(), resolved).is_none());

        fs::write(&labels, r#"{"labels":[{"sentence_id":1,"speaker":null,"candidate":"owner","confidence":"medium","attribution_policy":2,"method":"owner_centroid"}]}"#).unwrap();
        assert!(read(root.path(), resolved).unwrap().is_empty());
        fs::remove_file(labels).unwrap();
        fs::remove_dir(dir.join("talents")).unwrap();
        assert!(read(root.path(), resolved).unwrap().is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn only_equivalent_local_drive_spellings_share_a_segment() {
        let journal = Path::new(r"C:\journal");
        let relative = Path::new(r"chronicle\day\segment");
        let canonical = Path::new(r"\\?\C:\journal\chronicle\day\segment");
        assert_eq!(relative_segment_path(journal, canonical), Some(relative));
        for outside in [
            r"\\?\D:\journal\chronicle\day\segment",
            r"\\?\C:\journal-other\chronicle\day\segment",
            r"\\?\C:\journal\..\elsewhere",
            r"\\.\C:\journal\chronicle\day\segment",
            r"\\server\journal\chronicle\day\segment",
            r"C:journal\chronicle\day\segment",
        ] {
            assert!(
                relative_segment_path(journal, Path::new(outside)).is_none(),
                "{outside}"
            );
        }
    }

    #[test]
    fn changed_transcript_or_duplicate_coordinate_cannot_reuse_a_machine_name() {
        use sha2::{Digest, Sha256};
        let root = tempfile::tempdir().unwrap();
        let dir = attributed_segment(root.path());
        let audio = dir.join("audio.jsonl");
        let bytes = fs::read(&audio).unwrap();
        let file = dir.join("talents/speaker_labels.json");
        let mut payload: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        payload["source_sha256"] = json!(format!("{:x}", Sha256::digest(&bytes)));
        payload["source"] = json!("audio");
        fs::write(&file, payload.to_string()).unwrap();
        let named = |row: &Map<String, Value>| {
            solstone_core_speaker_id::attribution::matched_fields(row).is_some()
        };
        let rows = || load_who_spoke(&dir, Some("audio"), None).rows;
        assert_eq!(rows().iter().filter(|r| named(r)).count(), 3);
        let text = std::str::from_utf8(&bytes).unwrap();
        let changed = text.replace("Let us begin", "Let us pause");
        assert_eq!(changed.len(), bytes.len());
        assert_ne!(changed.as_bytes(), bytes);
        fs::write(&audio, changed).unwrap();
        assert_eq!(rows().len(), 3);
        assert!(!rows().iter().any(named));
        let (_, bounded) = load_who_spoke_snapshot(root.path(), &dir, "audio", 65536).unwrap();
        assert!(!bounded.iter().any(named));
        fs::write(&audio, bytes).unwrap();
        // A producer that had embeddings but no transcript records an
        // explicit null. A transcript arriving later cannot inherit its names.
        let mut missing_source = payload.clone();
        missing_source["source_sha256"] = Value::Null;
        fs::write(&file, missing_source.to_string()).unwrap();
        assert!(!label_source_matches(&missing_source, Some("audio"), &dir));
        assert!(!rows().iter().any(named));
        let (_, bounded) = load_who_spoke_snapshot(root.path(), &dir, "audio", 65536).unwrap();
        assert!(!bounded.iter().any(named));
        let duplicate = payload["labels"][0].clone();
        payload["labels"].as_array_mut().unwrap().push(duplicate);
        fs::write(&file, payload.to_string()).unwrap();
        let projected = rows();
        assert_eq!(projected.len(), 3);
        assert!(!named(&projected[0]));
        assert!(named(&projected[1]));
    }

    #[test]
    fn the_loader_puts_answers_in_place_of_rows_and_bounds_both_files() {
        let root = tempfile::tempdir().unwrap();
        let dir = attributed_segment(root.path());
        fs::write(
            dir.join("talents/speaker_labels.json"),
            json!({"labels": [
                {"sentence_id": 2, "speaker": "owner", "method": "owner_centroid"},
                {"sentence_id": 1, "speaker": "quinn", "method": "acoustic"},
                {"sentence_id": 2, "speaker": "quinn", "method": "acoustic"}
            ]})
            .to_string(),
        )
        .unwrap();
        write_answers(&dir, &[entry(2, Some("pat")), entry(3, None)]);
        let row = |id: i64, speaker: Value| json!({"sentence_id": id, "speaker": speaker, "confidence": "high", "method": OWNER_ANSWER_METHOD});
        let who = load_who_spoke(&dir, Some("audio"), None);
        assert_eq!(who.labels, JournalLabels::Loaded);
        assert_eq!(
            who.rows.into_iter().map(Value::Object).collect::<Vec<_>>(),
            vec![
                row(2, json!("pat")),
                json!({"sentence_id": 1, "speaker": "quinn", "method": "acoustic"}),
                row(3, Value::Null),
            ]
        );
        assert_eq!(who.owner_set.keys().copied().collect::<Vec<_>>(), [2, 3]);
        assert_eq!(who.owner_set[&3].speaker, None);

        // No answer applies without a rendered source.
        let who = load_who_spoke(&dir, None, None);
        assert!(who.owner_set.is_empty());
        assert_eq!(who.rows.len(), 2);
        assert_eq!(
            who.rows[0],
            json!({"sentence_id":2}).as_object().unwrap().clone()
        );

        // Damaged or oversize labels leave the owner's rows only.
        let answers = fs::metadata(owner_line_labels_path(&dir)).unwrap().len() as usize;
        let oversize = format!("{{\"labels\":[]}}{}", " ".repeat(answers));
        for (labels, bound) in [("not json", None), (oversize.as_str(), Some(answers))] {
            fs::write(dir.join("talents/speaker_labels.json"), labels).unwrap();
            let who = load_who_spoke(&dir, Some("audio"), bound);
            assert_eq!(who.labels, JournalLabels::Damaged);
            assert_eq!(
                who.rows.into_iter().map(Value::Object).collect::<Vec<_>>(),
                vec![row(2, json!("pat")), row(3, Value::Null)]
            );
        }

        fs::remove_file(dir.join("talents/speaker_labels.json")).unwrap();
        let who = load_who_spoke(&dir, Some("audio"), None);
        assert_eq!(who.labels, JournalLabels::Absent);
        assert!(who.present());
        assert_eq!(who.rows.len(), 2);

        // The owner's answers over the bound read as unreadable.
        let who = load_who_spoke(&dir, Some("audio"), Some(16));
        assert!(who.owner_unreadable.is_some());
        assert!(who.rows.is_empty() && who.owner_set.is_empty());
        assert!(who.present());

        fs::remove_file(owner_line_labels_path(&dir)).unwrap();
        assert!(!load_who_spoke(&dir, Some("audio"), None).present());
    }

    #[test]
    fn segment_may_have_who_spoke_fast_path_matches_presence_and_preserves_errors() {
        let root = tempfile::tempdir().unwrap();
        let seg = root.path().join("chronicle/20261201/090000_300");
        fs::create_dir_all(&seg).unwrap();

        // Missing talents/ -> false.
        assert!(!segment_may_have_who_spoke(&seg));

        // Empty talents/ -> false.
        fs::create_dir_all(seg.join("talents")).unwrap();
        assert!(!segment_may_have_who_spoke(&seg));

        // Present speaker_labels.json -> true.
        fs::write(seg.join("talents/speaker_labels.json"), b"{}").unwrap();
        assert!(segment_may_have_who_spoke(&seg));
        fs::remove_file(seg.join("talents/speaker_labels.json")).unwrap();
        assert!(!segment_may_have_who_spoke(&seg));

        // Present owner_line_labels.json -> true.
        fs::write(owner_line_labels_path(&seg), b"{}").unwrap();
        assert!(segment_may_have_who_spoke(&seg));
        fs::remove_file(owner_line_labels_path(&seg)).unwrap();
        assert!(!segment_may_have_who_spoke(&seg));

        // Non-directory talents file -> true (defers to full loader).
        let file_seg = root.path().join("chronicle/20261201/090500_300");
        fs::create_dir_all(&file_seg).unwrap();
        fs::write(file_seg.join("talents"), b"not a dir").unwrap();
        assert!(segment_may_have_who_spoke(&file_seg));

        // Symlink talents -> true (defers to full loader).
        #[cfg(unix)]
        {
            let link_seg = root.path().join("chronicle/20261201/091000_300");
            let outside = root.path().join("outside_talents");
            fs::create_dir_all(&link_seg).unwrap();
            fs::create_dir_all(&outside).unwrap();
            std::os::unix::fs::symlink(&outside, link_seg.join("talents")).unwrap();
            assert!(segment_may_have_who_spoke(&link_seg));
        }
    }

    #[test]
    fn source_digest_cache_hits_and_half_eviction_retains_entries() {
        use sha2::{Digest, Sha256};
        use std::collections::HashMap;

        let mut map: HashMap<usize, usize> = (0..100).map(|i| (i, i)).collect();
        evict_half(&mut map);
        assert_eq!(map.len(), 50);

        let root = tempfile::tempdir().unwrap();
        let seg = root.path().join("seg");
        fs::create_dir_all(&seg).unwrap();
        let body = b"{\"start\":0,\"text\":\"hello\"}\n";
        let expected = format!("{:x}", Sha256::digest(body));
        fs::write(seg.join("audio.jsonl"), body).unwrap();

        // On Windows, `cacheable_file_version` intentionally withholds caching
        // for newly written files during its 2 s quiet window (`QUIET_TICKS`)
        // to avoid same-tick in-place rewrite aliasing. Assert exact cache-miss
        // deltas on Unix while verifying content matching & invalidation on all
        // platforms.
        #[cfg(unix)]
        let misses = || SOURCE_DIGEST_CACHE_MISSES.with(std::cell::Cell::get);
        #[cfg(unix)]
        let before = misses();
        assert!(source_bytes_match(&seg, "audio", &expected));
        #[cfg(unix)]
        assert_eq!(misses() - before, 1, "first lookup must miss cache");
        assert!(source_bytes_match(&seg, "audio", &expected));
        #[cfg(unix)]
        assert_eq!(misses() - before, 1, "second lookup must hit cache");

        let updated = b"{\"start\":0,\"text\":\"changed line\"}\n";
        let updated_hash = format!("{:x}", Sha256::digest(updated));
        fs::write(seg.join("audio.jsonl"), updated).unwrap();
        assert!(!source_bytes_match(&seg, "audio", &expected));
        #[cfg(unix)]
        assert_eq!(misses() - before, 2, "modified file must invalidate cache");
        assert!(source_bytes_match(&seg, "audio", &updated_hash));
        #[cfg(unix)]
        assert_eq!(misses() - before, 2, "updated digest must hit cache");
    }
}
