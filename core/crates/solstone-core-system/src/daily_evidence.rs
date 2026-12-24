// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only daily source projection. This is independent of the search database.

use jiff::civil::Date;
use jiff::{Span, Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::content::strava_body::STRAVA_STREAM;
use solstone_core_format::content::{self, ContentResolution, Family};
use std::{
    collections::{BTreeMap, HashMap},
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    time::SystemTime,
};

/// Part of every daily contract.  ⚠ Bumping it re-derives only today and the
/// seven closed days before it (older days keep their output and read as made
/// with an earlier version); re-deriving further back is `--from-scratch`.
pub const SEMANTIC_EVIDENCE_VERSION: &str = "daily-sources-3";
const OUTPUTS: &[&str] = &[
    // Retired; outputs it already wrote are still not evidence.
    "schedule",
    "daily_schedule",
    "morning_briefing",
    "entities_review",
    "entity_suggest",
    "entity_observer",
    "_entities_entities_review",
    "_entities_entity_suggest",
    "_entities_entity_observer",
    "pulse",
    "topics",
    "objects",
    "screen_text",
    "experiences_detect_facet",
    "experiences_detect",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SourceChunk {
    pub path: String,
    pub idx: usize,
    pub text: String,
    pub day: String,
    pub facet: String,
    pub agent: String,
    pub occurrence_time_ms: Option<i64>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SourceEvidence {
    pub path: String,
    pub shape: String,
    pub content_digest: String,
    pub agent: String,
    pub facet: String,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SourceProjection {
    pub chunks: Vec<SourceChunk>,
    pub sources: Vec<SourceEvidence>,
}

/// A facet folder's name and path.
type FacetFolder = (std::ffi::OsString, PathBuf);

/// The facet folders under `facets/`. A dot-named folder is never a facet: a
/// merge's scratch copy, its dropped files, or a leftover.
fn facet_folders(journal: &Path, locale: &str) -> Result<Vec<FacetFolder>, String> {
    let mut folders = Vec::new();
    for entry in entries(&journal.join("facets"), locale)? {
        if entry.file_type().map_err(|e| e.to_string())?.is_dir()
            && !entry.file_name().to_string_lossy().starts_with('.')
        {
            folders.push((entry.file_name(), entry.path()));
        }
    }
    Ok(folders)
}

fn entries(path: &Path, locale: &str) -> Result<Vec<fs::DirEntry>, String> {
    let values = match fs::read_dir(path) {
        Ok(values) => values,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.doctor.unretryable.transcribe.input.read",
                [("path", &path.display()), ("error", &e)],
            ));
        }
    };
    let mut values = values
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    values.sort_by_key(|entry| entry.file_name());
    Ok(values)
}

fn collect(
    root: &Path,
    directory: &Path,
    out: &mut BTreeMap<String, PathBuf>,
    locale: &str,
) -> Result<(), String> {
    for entry in entries(directory, locale)? {
        let name = entry.file_name();
        let name = name.to_str().ok_or_else(|| {
            solstone_core_cli_copy::render_for(locale, "journal.cli.reprocess.source.utf8", &[])
        })?;
        // The entire purchase segment, including internal Sense and any
        // later talent outputs, stays outside the day’s evidence.
        if name.starts_with("lunchmoney.") && directory.parent() == Some(root) {
            continue;
        }
        if name.starts_with('.') || matches!(name, "health" | "logs" | "news") {
            continue;
        }
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            return Err(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.reprocess.source.symlink",
                [("path", &entry.path().display())],
            ));
        }
        if kind.is_dir() {
            collect(root, &entry.path(), out, locale)?;
        } else if kind.is_file() {
            let path = entry.path();
            let rel = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_str()
                .ok_or_else(|| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.reprocess.source.utf8",
                        &[],
                    )
                })?
                .replace('\\', "/");
            out.insert(rel, path);
        }
    }
    Ok(())
}

fn normalized_rel(rel: &str) -> String {
    // The canonical family registry's segment coordinate includes a stream.
    // Direct segments retain their real identity; only classification gets this coordinate.
    let parts = rel.split('/').collect::<Vec<_>>();
    if parts.len() >= 3
        && parts[0].len() == 8
        && parts[1]
            .split_once('_')
            .is_some_and(|(clock, _)| clock.len() == 6 && clock.bytes().all(|b| b.is_ascii_digit()))
    {
        format!("{}/_direct/{}", parts[0], parts[1..].join("/"))
    } else {
        rel.to_owned()
    }
}

enum StrictSource {
    Jsonl { text: String, rows: Vec<Value> },
    Json { text: String, value: Value },
    Text(String),
}

fn read_strict_source(path: &Path, locale: &str) -> Result<StrictSource, String> {
    let text = fs::read_to_string(path).map_err(|e| {
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.doctor.unretryable.transcribe.input.read",
            [("path", &path.display()), ("error", &e)],
        )
    })?;
    match path.extension().and_then(|v| v.to_str()) {
        Some("jsonl") => {
            let mut rows = Vec::new();
            for (i, line) in text
                .lines()
                .enumerate()
                .filter(|(_, s)| !s.trim().is_empty())
            {
                let row: Value = serde_json::from_str(line).map_err(|e| {
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.reprocess.source.line.error",
                        [("path", &path.display()), ("line", &(i + 1)), ("error", &e)],
                    )
                })?;
                if !row.is_object() {
                    return Err(solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.reprocess.source.line.object",
                        [("path", &path.display()), ("line", &(i + 1))],
                    ));
                }
                rows.push(row);
            }
            Ok(StrictSource::Jsonl { text, rows })
        }
        Some("json") => {
            let value: Value =
                serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            if !value.is_object() {
                return Err(solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.reprocess.source.json.object",
                    [("path", &path.display())],
                ));
            }
            Ok(StrictSource::Json { text, value })
        }
        _ => Ok(StrictSource::Text(text)),
    }
}

/// Day documents the journal derives for search, at `chronicle/<day>/<name>`.
///
/// These files stay excluded from daily evidence. Admitting a new source into
/// the evidence value changes `revision_under` on every day that source touches,
/// so `EarlierContract` does not keep those days. The seven-day window applies
/// only when evidence still matches under the accepted contract.
const DERIVED_DAY_DOCUMENTS: &[&str] = &["location.md", "body.md"];

/// A supplemental source's immutable contract policy. Mutable source state
/// belongs only to unfinished-packet freshness, never semantic evidence.
#[derive(Debug)]
pub struct DailyInput {
    pub id: &'static str,
    pub version: &'static str,
    pub recipients: &'static [&'static str],
    pub lookback_closed_days: i64,
}

pub const DAILY_INPUTS: &[DailyInput] = &[DailyInput {
    id: "location",
    version: "location-words-1",
    lookback_closed_days: 7,
    recipients: &[
        "entities:entity_suggest",
        "entities:entity_observer",
        "morning_briefing",
    ],
}];

impl DailyInput {
    pub fn applies(
        &self,
        hook: &str,
        day: &str,
        config: &Map<String, Value>,
    ) -> Result<bool, String> {
        if !self.recipients.contains(&hook) {
            return Ok(false);
        }
        let cutoff = solstone_core_journal_config::daily_input_since(config, self.id, self.version)
            .map_err(|error| error.to_string())?;
        Ok(self.version_since(hook, day, cutoff).is_some())
    }
    fn version_since(&self, hook: &str, day: &str, cutoff: Option<Date>) -> Option<&'static str> {
        let cutoff = cutoff?;
        let day = solstone_core_time::parse_day(day)?;
        (self.recipients.contains(&hook) && day >= cutoff).then_some(self.version)
    }
}

/// Registered providers admitted to a recipient's contract on this day.
pub fn daily_input_contract(
    hook: &str,
    day: &str,
    config: &Map<String, Value>,
) -> Result<Map<String, Value>, String> {
    let mut admitted = Map::new();
    for input in DAILY_INPUTS {
        if input.applies(hook, day, config)? {
            admitted.insert(input.id.to_owned(), Value::String(input.version.to_owned()));
        }
    }
    Ok(admitted)
}

fn output_path(rel: &str) -> bool {
    let parts = rel.split('/').collect::<Vec<_>>();
    if let [day, name] = parts.as_slice()
        && day.len() == 8
        && day.bytes().all(|b| b.is_ascii_digit())
        && DERIVED_DAY_DOCUMENTS.contains(name)
    {
        return true;
    }
    let stem = Path::new(rel)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    parts.contains(&"talents") && OUTPUTS.contains(&stem)
}

/// Canonical chunks for one day, in path/original-chunk order.
/// No all-history discovery, index reads, or source mutations occur here.
pub fn capture_day_sources(journal: &Path, day: &str) -> Result<Vec<SourceChunk>, String> {
    Ok(capture_day_projection(journal, day)?.chunks)
}

pub fn capture_day_projection(journal: &Path, day: &str) -> Result<SourceProjection, String> {
    capture_day_projection_in(journal, day, solstone_core_cli_copy::ENGLISH)
}
fn capture_day_projection_in(
    journal: &Path,
    day: &str,
    locale: &str,
) -> Result<SourceProjection, String> {
    capture_day_projection_with_facets_os(journal, day, locale, None, true)
}

fn capture_day_projection_with_facets_os(
    journal: &Path,
    day: &str,
    locale: &str,
    cached_facets: Option<&[FacetFolder]>,
    collect_chunks: bool,
) -> Result<SourceProjection, String> {
    solstone_core_time::parse_day(day).ok_or_else(|| {
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.reprocess.input.day",
            [("day", &day)],
        )
    })?;
    let chronicle = journal.join("chronicle");
    let mut files = BTreeMap::new();
    collect(&chronicle, &chronicle.join(day), &mut files, locale)?;
    let owned_facets;
    let facets = match cached_facets {
        Some(facets) => facets,
        None => {
            owned_facets = facet_folders(journal, locale)?;
            owned_facets.as_slice()
        }
    };
    for (_, facet_path) in facets {
        for kind in ["activities", "events", "entities"] {
            let path = facet_path.join(kind).join(format!("{day}.jsonl"));
            match fs::metadata(&path) {
                Ok(_) => {
                    files.insert(
                        path.strip_prefix(journal)
                            .map_err(|e| e.to_string())?
                            .to_string_lossy()
                            .replace('\\', "/"),
                        path,
                    );
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        collect(
            journal,
            &facet_path.join("activities").join(day),
            &mut files,
            locale,
        )?;
    }
    project_sources_inner(files, locale, collect_chunks)
}

/// Whether `rel` sits in a Strava tile that holds body data alone. A tile is
/// another system's account of a workout, so no daily unit reads it, even
/// where thinking once read it.
/// Every file in a Strava tile, whatever else its folder holds: no daily unit
/// reads a Strava segment, so none of it is evidence.
fn in_strava_tile(rel: &str) -> bool {
    let parts = rel.split('/').collect::<Vec<_>>();
    parts.len() >= 4 && parts[1] == STRAVA_STREAM
}

fn strip_activity_media_fields(row: &mut Value) {
    if let Some(object) = row.as_object_mut() {
        object.remove("media");
        object.remove("media_corrections");
    }
}

fn is_activity_jsonl_path(path: &Path) -> bool {
    path.parent()
        .and_then(|parent| parent.file_name())
        .and_then(|name| name.to_str())
        == Some("activities")
        && path.extension().and_then(|ext| ext.to_str()) == Some("jsonl")
}

fn digest_jsonl_rows(mut rows: Vec<Value>) -> String {
    for row in &mut rows {
        // Processing status is an operational header annotation. All
        // factual fields and occurrence times retain their full values.
        if let Some(object) = row.as_object_mut() {
            object.remove("_solstone_processing");
        }
    }
    digest(&Value::Array(rows))
}

fn digest_str(text: &str) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(text).expect("JSON string serializes"))
    )
}

fn project_sources_inner(
    files: BTreeMap<String, PathBuf>,
    locale: &str,
    collect_chunks: bool,
) -> Result<SourceProjection, String> {
    let mut chunks = Vec::new();
    let mut sources = Vec::new();
    let mut shape_cache: HashMap<PathBuf, Option<Map<String, Value>>> = HashMap::new();
    for (rel, path) in files {
        if output_path(&rel)
            || in_strava_tile(&rel)
            || content::transactions::is_transaction(&rel)
            || content::segment_items::is_connections_list(&rel)
        {
            continue;
        }
        let normalized = normalized_rel(&rel);
        let mut resolution = content::classify_file(&path, &normalized);
        // Calendar notes and body records are not something the owner did; no
        // daily unit reads them.
        if matches!(
            resolution,
            ContentResolution::Indexed(Family::Calendar | Family::BodyRecords | Family::Experience)
        ) {
            continue;
        }
        let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if resolution == ContentResolution::Unrecognized
            && content::markdown_transcript_name(filename)
        {
            resolution = ContentResolution::Indexed(Family::Markdown);
        }
        let path_selected_family = matches!(
            resolution,
            ContentResolution::Indexed(Family::ProtectedVideo | Family::DesktopActivity)
        );
        // A written shape is an input contract: malformed/unreadable sidecars cannot mean empty evidence.
        let sidecar = path.with_file_name(content::SHAPE_SIDECAR_BASENAME);
        let shape_map = if let Some(cached) = shape_cache.get(&sidecar) {
            cached.as_ref()
        } else {
            let loaded = match fs::read_to_string(&sidecar) {
                Ok(text) => {
                    let shape: Value = serde_json::from_str(&text)
                        .map_err(|e| format!("{}: {e}", sidecar.display()))?;
                    let shape = shape.as_object().ok_or_else(|| {
                        solstone_core_cli_copy::render_for(
                            locale,
                            "journal.cli.reprocess.shape.object",
                            &[],
                        )
                    })?;
                    Some(shape.clone())
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                Err(e) => return Err(e.to_string()),
            };
            shape_cache.entry(sidecar).or_insert(loaded).as_ref()
        };
        if !path_selected_family
            && let Some(value) = shape_map.and_then(|shape| shape.get(filename))
        {
            resolution = value
                .as_str()
                .and_then(content::parse_shape_name)
                .ok_or_else(|| {
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.reprocess.shape.invalid",
                        [("path", &rel)],
                    )
                })?;
        }
        if matches!(
            resolution,
            ContentResolution::Unrecognized | ContentResolution::IndexedElsewhere
        ) {
            continue;
        }
        let is_jsonl_ext = path.extension().and_then(|v| v.to_str()) == Some("jsonl");
        let (text, content_digest) = if path_selected_family {
            let raw = fs::read_to_string(&path).map_err(|e| {
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.doctor.unretryable.transcribe.input.read",
                    [("path", &path.display()), ("error", &e)],
                )
            })?;
            let mut kept_lines = Vec::new();
            let mut kept_rows = Vec::new();
            for line in raw.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(mut value) = serde_json::from_str::<Value>(trimmed)
                    && value.is_object()
                {
                    if resolution == ContentResolution::Indexed(Family::Activity) {
                        strip_activity_media_fields(&mut value);
                        kept_lines.push(value.to_string());
                    } else {
                        kept_lines.push(line.to_owned());
                    }
                    if is_jsonl_ext {
                        kept_rows.push(value);
                    }
                }
            }
            let joined = kept_lines.join("\n");
            let content_digest = if is_jsonl_ext {
                digest_jsonl_rows(kept_rows)
            } else {
                source_content_digest(&path, &joined)?
            };
            (joined, content_digest)
        } else {
            match read_strict_source(&path, locale)? {
                StrictSource::Jsonl { text, mut rows } => {
                    if resolution == ContentResolution::Indexed(Family::Activity) {
                        rows.retain(|row| {
                            // Nor is a body record: it refers to a body window and copies none of it.
                            !matches!(
                                row.get("source").and_then(Value::as_str),
                                Some(
                                    "anticipated"
                                        | solstone_core_format::content::BODY_RECORD_SOURCE
                                )
                            )
                            // Nor is thinking's reading of a Strava workout, which is body data.
                            && !row.as_object().is_some_and(content::is_strava_reading)
                        });
                        // A file containing only generated anticipations is not factual
                        // evidence, including when the generated file first appears.
                        if rows.is_empty() {
                            continue;
                        }
                        for row in &mut rows {
                            strip_activity_media_fields(row);
                        }
                        let filtered = rows
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join("\n");
                        let content_digest = digest_jsonl_rows(rows);
                        (filtered, content_digest)
                    } else {
                        let content_digest = digest_jsonl_rows(rows);
                        (text, content_digest)
                    }
                }
                StrictSource::Json { text, value } => {
                    let content_digest = digest(&value);
                    (text, content_digest)
                }
                StrictSource::Text(text) => {
                    let content_digest = digest_str(&text);
                    (text, content_digest)
                }
            }
        };
        let produced = match resolution {
            ContentResolution::Indexed(family) => {
                content::produce_chunks(family, &normalized, &text)
            }
            ContentResolution::Unindexed(family) => {
                content::produce_raw_percept_chunks(family, &normalized, &text)
            }
            _ => {
                return Err(solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.reprocess.shape.written",
                    [("path", &rel)],
                ));
            }
        };
        if let Some(error) = produced.error {
            return Err(format!("{rel}: {error}"));
        }
        let metadata = solstone_core_indexer::metadata::extract_path_metadata(&rel);
        let agent = produced
            .agent_override
            .unwrap_or(metadata.agent)
            .to_lowercase();
        let facet_lower = metadata.facet.to_lowercase();
        let warnings: Vec<String> = produced.warnings.iter().map(ToString::to_string).collect();
        // Search formatting may collapse whitespace or omit structured fields.
        // Revision identity must retain every source field the hooks can read,
        // even when this source produces no searchable chunks at all.
        sources.push(SourceEvidence {
            path: rel.clone(),
            shape: resolution.fingerprint_token(),
            content_digest,
            agent: agent.clone(),
            facet: facet_lower.clone(),
            warnings: warnings.clone(),
        });
        if collect_chunks {
            for (idx, chunk) in produced.chunks.into_iter().enumerate() {
                if chunk.content.trim().is_empty() {
                    continue;
                }
                chunks.push(SourceChunk {
                    path: rel.clone(),
                    idx,
                    text: chunk.content.trim().to_owned(),
                    day: metadata.day.clone(),
                    facet: facet_lower.clone(),
                    agent: agent.clone(),
                    occurrence_time_ms: chunk.occurrence_time_ms.map(|t| t.0),
                    warnings: warnings.clone(),
                });
            }
        }
    }
    if collect_chunks {
        // Path, then chunk order. Occurrence times mix two clocks across source
        // families (true epoch, and local wall time stored as if it were UTC), so
        // they cannot order chunks from different sources.
        chunks.sort_by(|a, b| a.path.cmp(&b.path).then_with(|| a.idx.cmp(&b.idx)));
    }
    Ok(SourceProjection { chunks, sources })
}

fn source_content_digest(path: &Path, text: &str) -> Result<String, String> {
    let value = match path.extension().and_then(|v| v.to_str()) {
        Some("jsonl") => Value::Array(
            text.lines()
                .filter(|line| !line.trim().is_empty())
                .map(|line| {
                    let mut row: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
                    // Processing status is an operational header annotation. All
                    // factual fields and occurrence times retain their full values.
                    if let Some(object) = row.as_object_mut() {
                        object.remove("_solstone_processing");
                    }
                    if is_activity_jsonl_path(path) {
                        strip_activity_media_fields(&mut row);
                    }
                    Ok(row)
                })
                .collect::<Result<Vec<_>, String>>()?,
        ),
        Some("json") => serde_json::from_str(text).map_err(|e| e.to_string())?,
        _ => Value::String(text.to_owned()),
    };
    Ok(digest(&value))
}

/// The `kind` day files of every facet, or of `selected` alone, in the order a
/// revision hashes them: by whole journal-relative path. Folder names sort
/// differently (`work-home/` comes before `work/`), and a run and a coverage
/// pass that disagree on the order never agree that a day is finished, so both
/// read here. The pass lends its `held` files; the order never depends on it.
fn capture_facet_day_sources(
    journal: &Path,
    facets: &[FacetFolder],
    day: &str,
    kind: &str,
    selected: Option<&str>,
    locale: &str,
    held: Option<&Mutex<FacetFileCache>>,
) -> Result<Vec<SourceEvidence>, String> {
    let mut files = BTreeMap::new();
    for (facet_name, facet_path) in facets {
        if selected.is_some_and(|name| facet_name.as_os_str() != std::ffi::OsStr::new(name)) {
            continue;
        }
        let path = facet_path.join(kind).join(format!("{day}.jsonl"));
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.to_string()),
        };
        let rel = path
            .strip_prefix(journal)
            .map_err(|e| e.to_string())?
            .to_str()
            .ok_or_else(|| {
                solstone_core_cli_copy::render_for(locale, "journal.cli.reprocess.path.utf8", &[])
            })?
            .replace('\\', "/");
        files.insert(rel, (path, FacetFileStamp::from_metadata(&metadata)));
    }
    let mut sources = Vec::new();
    for (rel, (path, stamp)) in files {
        let project = |path: PathBuf| {
            project_sources_inner(BTreeMap::from([(rel, path)]), locale, false)
                .map(|projection| projection.sources)
        };
        sources.extend(match held {
            Some(held) => held_facet_file(held, (path, stamp), project)?,
            None => project(path)?,
        });
    }
    Ok(sources)
}

/// One facet day file's sources, read again only when its stamp has changed.
fn held_facet_file(
    held: &Mutex<FacetFileCache>,
    key: (PathBuf, FacetFileStamp),
    project: impl FnOnce(PathBuf) -> Result<Vec<SourceEvidence>, String>,
) -> Result<Vec<SourceEvidence>, String> {
    let lock = || held.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(sources) = lock().get(&key).cloned() {
        return sources;
    }
    let sources = project(key.0.clone());
    let mut files = lock();
    if files.len() >= FACET_FILE_CACHE_LIMIT {
        files.clear();
    }
    files.insert(key, sources.clone());
    sources
}

pub fn daily_hook(name: &str, metadata: &Map<String, Value>) -> Result<String, String> {
    if metadata
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|kind| kind != "generate")
    {
        return Err("unsupported daily execution type".to_owned());
    }
    let hook = Some(
        metadata
            .get("hook")
            .ok_or_else(|| format!("unsupported daily talent without declared hook: {name}"))?,
    );
    let pre = hook.and_then(|h| h.get("pre")).and_then(Value::as_str);
    let post = hook.and_then(|h| h.get("post")).and_then(Value::as_str);
    let effective = pre
        .or(post)
        .or_else(|| hook.and_then(Value::as_str))
        .ok_or_else(|| format!("unsupported empty daily hook: {name}"))?;
    if name != effective {
        return Err(format!(
            "unsupported daily talent/hook pairing: {name}/{effective}"
        ));
    }
    if !matches!(
        effective,
        "morning_briefing"
            | "entities:entities_review"
            | "entities:entity_suggest"
            | "entities:entity_observer"
            | "experiences_detect_facet"
            | "experiences_detect"
    ) || pre.zip(post).is_some_and(|(a, b)| a != b)
    {
        return Err(format!("unsupported daily hook: {effective}"));
    }
    let phases_match = match effective {
        "morning_briefing" => pre == Some(effective) && post.is_none(),
        _ => pre == Some(effective) && post == Some(effective),
    };
    if !phases_match {
        return Err(format!(
            "unsupported daily hook phase contract: {effective}"
        ));
    }
    Ok(effective.to_owned())
}

pub fn compute_contract_digest(
    journal: &Path,
    name: &str,
    metadata: &Map<String, Value>,
    body: &str,
    overrides: Option<&Map<String, Value>>,
    daily_inputs: Option<&Map<String, Value>>,
) -> Result<String, String> {
    compute_contract_digest_in(
        journal,
        name,
        metadata,
        body,
        overrides,
        daily_inputs,
        solstone_core_cli_copy::ENGLISH,
    )
}
fn compute_contract_digest_in(
    journal: &Path,
    name: &str,
    metadata: &Map<String, Value>,
    body: &str,
    overrides: Option<&Map<String, Value>>,
    daily_inputs: Option<&Map<String, Value>>,
    locale: &str,
) -> Result<String, String> {
    let facets = facet_declarations(journal, locale)?;
    let configured = solstone_core_journal_config::read_journal_config(journal)
        .map_err(|e| e.to_string())?
        .config
        .unwrap_or_default();
    compute_contract_digest_with_context(
        name,
        metadata,
        body,
        overrides,
        daily_inputs,
        &facets,
        &configured,
        locale,
    )
}

#[allow(clippy::too_many_arguments)]
fn compute_contract_digest_with_context(
    name: &str,
    metadata: &Map<String, Value>,
    body: &str,
    overrides: Option<&Map<String, Value>>,
    daily_inputs: Option<&Map<String, Value>>,
    facets: &BTreeMap<String, Value>,
    configured: &Map<String, Value>,
    locale: &str,
) -> Result<String, String> {
    let mut effective = metadata.clone();
    let key = name
        .split_once(':')
        .map(|(app, n)| format!("talent.{app}.{n}"))
        .unwrap_or_else(|| format!("talent.system.{name}"));
    if let Some(values) = overrides
        .and_then(|v| v.get(&key))
        .and_then(Value::as_object)
    {
        for field in ["disabled"] {
            if let Some(v) = values.get(field) {
                effective.insert(field.to_owned(), v.clone());
            }
        }
    }
    daily_hook(name, &effective)?;
    if let Some(schema) = effective.get("schema") {
        let schema = schema.as_str().ok_or_else(|| {
            solstone_core_cli_copy::render_for(locale, "journal.cli.reprocess.schema.name", &[])
        })?;
        let base = effective
            .get("path")
            .and_then(Value::as_str)
            .and_then(|p| Path::new(p).parent())
            .ok_or_else(|| {
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.reprocess.schema.missing",
                    &[],
                )
            })?;
        let schema: Value = serde_json::from_str(
            &fs::read_to_string(base.join(schema)).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        effective.insert("schema".to_owned(), schema);
    }
    let templates = template_contract(&effective, body, locale)?;
    // The output ceiling is not part of what a day's result means: it is measured
    // above every natural completion, so retuning it must not re-owe finished days.
    for key in [
        "path",
        "file",
        "mtime",
        "description",
        "label",
        "group",
        "priority",
        "max_output_tokens",
        "thinking_budget",
    ] {
        effective.remove(key);
    }
    // Facet declarations determine both prompt scope and runtime schema substitution.
    let active = configured.get("providers").and_then(|v| v.get("active"));
    let brain = json!({"provider":active.and_then(|v|v.get("provider")),"model":active.and_then(|v|v.get("model"))});
    let mut contract = json!({"version":SEMANTIC_EVIDENCE_VERSION,"name":name,"metadata":effective,"body":body.trim(),"templates":templates,"facets":facets,"brain":brain});
    if let Some(inputs) = daily_inputs.filter(|inputs| !inputs.is_empty()) {
        contract
            .as_object_mut()
            .expect("contract digest is an object")
            .insert("daily_inputs".to_owned(), Value::Object(inputs.clone()));
    }
    Ok(digest(&contract))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FacetFileStamp {
    len: u64,
    modified: Option<SystemTime>,
    #[cfg(unix)]
    ino: u64,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ctime: i64,
    #[cfg(unix)]
    ctime_nsec: i64,
}

impl FacetFileStamp {
    fn from_metadata(metadata: &fs::Metadata) -> Self {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            Self {
                len: metadata.len(),
                modified: metadata.modified().ok(),
                ino: metadata.ino(),
                dev: metadata.dev(),
                ctime: metadata.ctime(),
                ctime_nsec: metadata.ctime_nsec(),
            }
        }
        #[cfg(not(unix))]
        {
            Self {
                len: metadata.len(),
                modified: metadata.modified().ok(),
            }
        }
    }
}

const FACET_FILE_CACHE_LIMIT: usize = 512;

type ContractCacheKey = [u8; 32];
type FacetFileCache = HashMap<(PathBuf, FacetFileStamp), Result<Vec<SourceEvidence>, String>>;

fn contract_cache_key(
    name: &str,
    metadata: &Map<String, Value>,
    body: &str,
    inputs: &Map<String, Value>,
) -> ContractCacheKey {
    let mut hasher = Sha256::new();
    hasher.update(name.len().to_le_bytes());
    hasher.update(name.as_bytes());
    hasher.update(body.len().to_le_bytes());
    hasher.update(body.as_bytes());
    let meta_bytes = serde_json::to_vec(metadata).expect("metadata serializes");
    hasher.update(meta_bytes.len().to_le_bytes());
    hasher.update(&meta_bytes);
    let input_bytes = serde_json::to_vec(inputs).expect("inputs serialize");
    hasher.update(input_bytes.len().to_le_bytes());
    hasher.update(&input_bytes);
    hasher.finalize().into()
}

/// Pass-scoped evidence context reused across all days of one coverage pass.
///
/// Snapshots journal configuration, facet declarations, and facet directories
/// once for the pass, memoizes immutable talent contract digests, and caches
/// individual facet day files keyed by filesystem metadata stamp so rolling
/// multi-day windows avoid re-reading and re-parsing unchanged files.
pub struct DailyEvidencePass {
    journal: PathBuf,
    locale: String,
    configured: Result<Map<String, Value>, String>,
    facet_dirs: Result<Vec<FacetFolder>, String>,
    facet_declarations: Result<BTreeMap<String, Value>, String>,
    contracts: Mutex<BTreeMap<ContractCacheKey, String>>,
    facet_files: Mutex<FacetFileCache>,
}

impl DailyEvidencePass {
    pub fn load_in(journal: &Path, locale: &str) -> Self {
        let configured = solstone_core_journal_config::read_journal_config(journal)
            .map(|read| read.config.unwrap_or_default())
            .map_err(|e| e.to_string());
        let facet_dirs = facet_folders(journal, locale);
        let facet_declarations = match &facet_dirs {
            Ok(dirs) => facet_declarations_from_dirs(dirs, locale),
            Err(error) => Err(error.clone()),
        };
        Self {
            journal: journal.to_path_buf(),
            locale: locale.to_owned(),
            configured,
            facet_dirs,
            facet_declarations,
            contracts: Mutex::new(BTreeMap::new()),
            facet_files: Mutex::new(HashMap::new()),
        }
    }

    fn contract_digest(
        &self,
        name: &str,
        metadata: &Map<String, Value>,
        body: &str,
        overrides: Option<&Map<String, Value>>,
        inputs: &Map<String, Value>,
    ) -> Result<String, String> {
        let facets = self.facet_declarations.as_ref().map_err(Clone::clone)?;
        let configured = self.configured.as_ref().map_err(Clone::clone)?;
        if overrides.is_some() {
            return compute_contract_digest_with_context(
                name,
                metadata,
                body,
                overrides,
                Some(inputs),
                facets,
                configured,
                &self.locale,
            );
        }
        let cache_key = contract_cache_key(name, metadata, body, inputs);
        if let Some(cached) = self
            .contracts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&cache_key)
            .cloned()
        {
            return Ok(cached);
        }
        let computed = compute_contract_digest_with_context(
            name,
            metadata,
            body,
            None,
            Some(inputs),
            facets,
            configured,
            &self.locale,
        )?;
        self.contracts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(cache_key, computed.clone());
        Ok(computed)
    }
}

fn facet_declarations(journal: &Path, locale: &str) -> Result<BTreeMap<String, Value>, String> {
    facet_declarations_from_dirs(&facet_folders(journal, locale)?, locale)
}

fn facet_declarations_from_dirs(
    dirs: &[FacetFolder],
    locale: &str,
) -> Result<BTreeMap<String, Value>, String> {
    let mut out = BTreeMap::new();
    for (facet_name, facet_path) in dirs {
        let path = solstone_core_facets::facet_declaration_file(facet_path);
        match fs::read_to_string(&path) {
            Ok(text) => {
                let mut value: Value =
                    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
                if let Some(map) = value.as_object_mut() {
                    // Background suggestion refreshes do not invalidate prior daily
                    // contracts; only explicit owner `description` writes do. Remove
                    // these with `shift_remove` before the legacy timestamp loop so
                    // `serde_json::Map::remove` (`swap_remove` under `preserve_order`)
                    // never perturbs remaining key order or shifts existing digests
                    // that carry non-trailing legacy timestamps.
                    for key in ["description_suggestion", "description_day"] {
                        map.shift_remove(key);
                    }
                    for key in ["created_at", "updated_at", "last_seen"] {
                        map.remove(key);
                    }
                }
                out.insert(
                    facet_name
                        .to_str()
                        .ok_or_else(|| {
                            solstone_core_cli_copy::render_for(
                                locale,
                                "journal.cli.reprocess.facet.utf8",
                                &[],
                            )
                        })?
                        .to_owned(),
                    value,
                );
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(out)
}

pub fn digest(value: &Value) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(value).expect("JSON serializes"))
    )
}

/// One day's source projection, captured at most once and shared by the units of a
/// single coverage read.
///
/// A day has dozens of daily units and all but a few derive their revision from the
/// same whole-day projection; capturing it per unit walks and re-hashes the day dozens
/// of times. The cache belongs to the caller of one read and is never global or shared
/// across threads, so every unit sees the day exactly as that one read captured it.
pub struct DayProjectionCache {
    locale: String,
    journal: PathBuf,
    day: String,
    /// Only the source list is kept: the chunk text of a projection is large and no unit needs it.
    sources: Option<Result<Vec<SourceEvidence>, String>>,
    captures: u32,
    requests: u32,
}

impl DayProjectionCache {
    pub fn new(journal: &Path, day: &str) -> Self {
        Self::new_in(journal, day, solstone_core_cli_copy::ENGLISH)
    }
    pub fn new_in(journal: &Path, day: &str, locale: &str) -> Self {
        Self {
            locale: locale.to_owned(),
            journal: journal.to_path_buf(),
            day: day.to_owned(),
            sources: None,
            captures: 0,
            requests: 0,
        }
    }

    /// Whole-day captures made on behalf of this cache's computations, including any
    /// made directly because a call did not match the cache's journal and day.
    #[doc(hidden)]
    pub fn captures(&self) -> u32 {
        self.captures
    }

    /// Times a computation asked this cache for the day's sources.
    #[doc(hidden)]
    pub fn requests(&self) -> u32 {
        self.requests
    }

    fn sources_with_pass(
        &mut self,
        pass: Option<&DailyEvidencePass>,
    ) -> Result<Vec<SourceEvidence>, String> {
        self.requests += 1;
        if self.sources.is_none() {
            self.captures += 1;
            let facet_paths = match pass.filter(|p| p.journal == self.journal) {
                Some(p) => Some(p.facet_dirs.as_ref().map_err(Clone::clone)?),
                None => None,
            };
            self.sources = Some(
                capture_day_projection_with_facets_os(
                    &self.journal,
                    &self.day,
                    &self.locale,
                    facet_paths.map(Vec::as_slice),
                    false,
                )
                .map(|projection| projection.sources),
            );
        }
        match self.sources.as_ref() {
            Some(Ok(sources)) => Ok(sources.clone()),
            Some(Err(error)) => Err(error.clone()),
            None => unreachable!("captured above"),
        }
    }
}

pub fn compute_daily_evidence_revision(
    journal: &Path,
    day: &str,
    name: &str,
    metadata: &Map<String, Value>,
    body: &str,
    facet: Option<&str>,
    overrides: Option<&Map<String, Value>>,
) -> Result<(String, String), String> {
    compute_daily_evidence_revision_cached(
        journal,
        day,
        name,
        metadata,
        body,
        facet,
        overrides,
        &mut DayProjectionCache::new(journal, day),
    )
}

/// `compute_daily_evidence_revision` for a caller that computes several units of the
/// same day: the day's own sources are captured once through `cache` instead of once
/// per unit. `cache` must be for this `journal` and `day`; a cache for any other day
/// is ignored and the day is captured directly, so the result never depends on it.
#[allow(clippy::too_many_arguments)] // The unit identity and its cache travel together.
pub fn compute_daily_evidence_revision_cached(
    journal: &Path,
    day: &str,
    name: &str,
    metadata: &Map<String, Value>,
    body: &str,
    facet: Option<&str>,
    overrides: Option<&Map<String, Value>>,
    cache: &mut DayProjectionCache,
) -> Result<(String, String), String> {
    compute_daily_evidence_cached(journal, day, name, metadata, body, facet, overrides, cache)
        .map(|evidence| (evidence.revision, evidence.contract))
}

/// One unit's revision, its contract, and the evidence the revision was made from.
///
/// The evidence is kept so a caller can ask whether an accepted result was made
/// from this same evidence under an older contract ([`Self::revision_under`]),
/// without storing anything new in the unit record.
#[derive(Clone, Debug)]
pub struct DailyEvidence {
    pub revision: String,
    pub contract: String,
    evidence: Value,
}

impl DailyEvidence {
    /// The revision this evidence would have had under `contract`.
    pub fn revision_under(&self, contract: &str) -> String {
        revision_digest(contract, &self.evidence)
    }

    /// Retry permission follows source changes, not a maintenance window's
    /// calendar anchor or newly named empty days. Ordinary acceptance retains
    /// the full calendar evidence above.
    pub fn retry_revision_under(&self, contract: &str) -> String {
        let Some(windows) = self.evidence.get("windows").and_then(Value::as_object) else {
            return self.revision_under(contract);
        };
        let sources = windows
            .iter()
            .filter(|(_, entries)| entries.as_array().is_none_or(|entries| !entries.is_empty()))
            .collect::<BTreeMap<_, _>>();
        revision_digest(contract, &json!({"windows": sources}))
    }
}

fn revision_digest(contract: &str, evidence: &Value) -> String {
    digest(&json!({"contract":contract,"evidence":evidence}))
}

/// Uncached [`compute_daily_evidence_cached`].
pub fn compute_daily_evidence(
    journal: &Path,
    day: &str,
    name: &str,
    metadata: &Map<String, Value>,
    body: &str,
    facet: Option<&str>,
    overrides: Option<&Map<String, Value>>,
) -> Result<DailyEvidence, String> {
    compute_daily_evidence_cached(
        journal,
        day,
        name,
        metadata,
        body,
        facet,
        overrides,
        &mut DayProjectionCache::new(journal, day),
    )
}

/// [`compute_daily_evidence_revision_cached`], keeping the evidence it hashed.
#[allow(clippy::too_many_arguments)] // The unit identity and its cache travel together.
pub fn compute_daily_evidence_cached(
    journal: &Path,
    day: &str,
    name: &str,
    metadata: &Map<String, Value>,
    body: &str,
    facet: Option<&str>,
    overrides: Option<&Map<String, Value>>,
    cache: &mut DayProjectionCache,
) -> Result<DailyEvidence, String> {
    compute_daily_evidence_in_pass(
        journal, day, name, metadata, body, facet, overrides, cache, None,
    )
}

/// [`compute_daily_evidence_cached`] reusing pass-scoped config, contracts, and facet file caches.
#[allow(clippy::too_many_arguments)] // The unit identity, cache, and pass travel together.
pub fn compute_daily_evidence_in_pass(
    journal: &Path,
    day: &str,
    name: &str,
    metadata: &Map<String, Value>,
    body: &str,
    facet: Option<&str>,
    overrides: Option<&Map<String, Value>>,
    cache: &mut DayProjectionCache,
    pass: Option<&DailyEvidencePass>,
) -> Result<DailyEvidence, String> {
    let active_pass = pass.filter(|p| p.journal == journal && p.locale == cache.locale);
    let locale = cache.locale.as_str();
    let hook = daily_hook(name, metadata)?;
    let inputs = match active_pass {
        Some(p) => {
            let configured = p.configured.as_ref().map_err(Clone::clone)?;
            daily_input_contract(&hook, day, configured)?
        }
        None => {
            let configured = solstone_core_journal_config::read_journal_config(journal)
                .map_err(|error| error.to_string())?
                .config
                .unwrap_or_default();
            daily_input_contract(&hook, day, &configured)?
        }
    };
    let contract = match active_pass {
        Some(p) => p.contract_digest(name, metadata, body, overrides, &inputs)?,
        None => compute_contract_digest_in(
            journal,
            name,
            metadata,
            body,
            overrides,
            Some(&inputs),
            &cache.locale,
        )?,
    };
    let date = solstone_core_time::parse_day(day).ok_or_else(|| {
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.reprocess.input.day",
            [("day", &day)],
        )
    })?;
    let evidence = {
        // ⛔ No forward window for the briefing.  Its packet reads nothing from
        // the days after it, while a forward read of the activity files hashes
        // rows the packet never reads: every closed day then re-owed the eight
        // briefings before it.  A briefing is
        // generated the night its day closes, when every later day is still
        // today or the future, and it is frozen once its morning has passed
        // (`solstone_core_system::daily_coverage::accepted_reuse`).
        let mut sources = Vec::new();
        for offset in evidence_day_offsets(&hook) {
            let d = solstone_core_time::day_key(
                date.checked_add(Span::new().days(offset))
                    .map_err(|e| e.to_string())?,
            );
            let facet_kind = match hook.as_str() {
                "entities:entities_review" => Some("entities"),
                "experiences_detect_facet" | "experiences_detect" => Some("activities"),
                _ => None,
            };
            sources.extend(if let Some(kind) = facet_kind {
                let listed;
                let (facets, held) = match active_pass {
                    Some(p) => (
                        p.facet_dirs.as_ref().map_err(Clone::clone)?,
                        Some(&p.facet_files),
                    ),
                    None => {
                        listed = facet_folders(journal, &cache.locale)?;
                        (&listed, None)
                    }
                };
                capture_facet_day_sources(journal, facets, &d, kind, facet, &cache.locale, held)?
            } else if cache.journal == journal && cache.day == d {
                cache.sources_with_pass(active_pass)?
            } else {
                cache.captures += 1;
                let facet_paths = match active_pass {
                    Some(p) => Some(p.facet_dirs.as_ref().map_err(Clone::clone)?),
                    None => None,
                };
                capture_day_projection_with_facets_os(
                    journal,
                    &d,
                    &cache.locale,
                    facet_paths.map(Vec::as_slice),
                    false,
                )?
                .sources
            });
        }
        let suggestions_digest = if hook == "entities:entity_observer" {
            let sugg_path = journal
                .join("facets")
                .join(facet.unwrap_or_default())
                .join("entities")
                .join(format!("{day}_observer_suggestions.json"));
            if let Ok(bytes) = fs::read(&sugg_path) {
                format!("{:x}", Sha256::digest(&bytes))
            } else {
                "missing".to_string()
            }
        } else if hook == "experiences_detect" {
            let cand_dir = journal
                .join("chronicle")
                .join(day)
                .join("health")
                .join("experience-candidates");
            let mut hasher = Sha256::new();
            let mut found = false;
            if let Ok(read_dir) = fs::read_dir(&cand_dir) {
                let mut entries: Vec<_> = read_dir.filter_map(Result::ok).collect();
                entries.sort_by_key(|e| e.file_name());
                for entry in entries {
                    let name = entry.file_name();
                    let name_str = name.to_string_lossy();
                    if name_str.ends_with(".json")
                        && let Ok(bytes) = fs::read(entry.path())
                    {
                        hasher.update(name_str.as_bytes());
                        hasher.update(b"\0");
                        hasher.update(&bytes);
                        hasher.update(b"\0");
                        found = true;
                    }
                }
            }
            if found {
                format!("{:x}", hasher.finalize())
            } else {
                "missing".to_string()
            }
        } else {
            String::new()
        };
        json!({"day":day,"facet":facet,"sources":sources,"suggestions_digest":suggestions_digest})
    };
    Ok(DailyEvidence {
        revision: revision_digest(&contract, &evidence),
        contract,
        evidence,
    })
}

/// The days, relative to its own, whose sources a daily unit's evidence reads.
/// The entity review reads only the seven days before its day, so its evidence
/// changes when those days do, never with its own.
pub fn evidence_day_offsets(hook: &str) -> Vec<i64> {
    match hook {
        "entities:entities_review" => (-7..=-1).collect(),
        _ => vec![0],
    }
}

/// Today in the journal's owner zone.
pub fn journal_today(journal: &Path) -> Date {
    solstone_core_journal_config::owner_zone(journal)
        .to_datetime(Timestamp::now())
        .date()
}

fn template_contract(
    metadata: &Map<String, Value>,
    body: &str,
    locale: &str,
) -> Result<BTreeMap<String, String>, String> {
    let mut templates = BTreeMap::new();
    let Some(path) = metadata.get("path").and_then(Value::as_str) else {
        return Ok(templates);
    };
    let Some(root) = Path::new(path)
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "solstone"))
    else {
        return Ok(templates);
    };
    for entry in entries(&root.join("think/templates"), locale)? {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| {
            solstone_core_cli_copy::render_for(locale, "journal.cli.reprocess.template.utf8", &[])
        })?;
        if body.contains(&format!("${stem}")) || body.contains(&format!("${{{stem}}}")) {
            templates.insert(
                stem.to_owned(),
                fs::read_to_string(&path).map_err(|e| e.to_string())?,
            );
        }
    }
    Ok(templates)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transcribe_header_puts_arbitrarily_named_speech_into_daily_evidence() {
        let root = root("daily-headered-speech");
        let rel = "chronicle/20261024/phone.audio/120000_60/note-0.jsonl";
        let bytes = "{\"_solstone_processing\":{\"handler\":\"transcribe\"}}\n{\"start\":\"12:00:01\",\"text\":\"a source sentence\"}\n";
        write(&root, rel, bytes);
        write(
            &root,
            "chronicle/20261024/phone.audio/120000_60/events.jsonl",
            "{\"text\":\"an unrelated event\"}\n",
        );
        let projected = capture_day_projection(&root, "20261024").unwrap();
        assert!(
            projected
                .chunks
                .iter()
                .any(|chunk| chunk.text.contains("a source sentence"))
        );
        assert!(
            !projected
                .chunks
                .iter()
                .any(|chunk| chunk.text.contains("an unrelated event"))
        );
        assert_eq!(fs::read_to_string(root.join(rel)).unwrap(), bytes);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_facet_merges_hidden_folders_are_never_facets_here() {
        let root = root("daily-hidden-merge-folders");
        write(&root, "facets/work/facet.json", r#"{"title":"Work"}"#);
        write(
            &root,
            "facets/work/activities/20261024.jsonl",
            "{\"title\":\"shown\"}\n",
        );
        write(
            &root,
            "facets/.facet-merge-x.source/facet.json",
            "{not json",
        );
        write(
            &root,
            "facets/.facet-merge-x.source/activities/20261024.jsonl",
            "{\"title\":\"hidden\"}\n",
        );
        write(
            &root,
            "facets/.facet-merge-x.dropped/files/activities/20261024.jsonl",
            "{\"title\":\"hidden\"}\n",
        );
        let names: Vec<String> = facet_folders(&root, solstone_core_cli_copy::ENGLISH)
            .unwrap()
            .iter()
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["work"]);
        let declarations = facet_declarations(&root, solstone_core_cli_copy::ENGLISH).unwrap();
        assert_eq!(declarations.keys().collect::<Vec<_>>(), vec!["work"]);
        let sources = capture_facet_day_sources(
            &root,
            &facet_folders(&root, solstone_core_cli_copy::ENGLISH).unwrap(),
            "20261024",
            "activities",
            None,
            solstone_core_cli_copy::ENGLISH,
            None,
        )
        .unwrap();
        let paths: Vec<_> = sources.iter().map(|source| &source.path).collect();
        assert_eq!(paths, ["facets/work/activities/20261024.jsonl"]);
        fs::remove_dir_all(root).unwrap();
    }
    /// This value is saved in owners' journals. If this test fails you have
    /// changed what every existing journal owes: restore the old value, or make
    /// the change deliberately and say so in the changelog.
    #[test]
    fn golden_daily_evidence_revision() {
        let root = root("daily-golden-revision");
        write(
            &root,
            "chronicle/20260910/mic/090000_60/talents/audio.md",
            "# Named\n\nA useful fact.",
        );
        write(
            &root,
            "chronicle/20260910/phone.audio/120000_60/note-0.jsonl",
            "{\"_solstone_processing\":{\"handler\":\"transcribe\"}}\n{\"start\":\"12:00:01\",\"text\":\"a source sentence\"}\n",
        );
        write(
            &root,
            "chronicle/20260910/mic/090000_60/audio.jsonl",
            "{\"start\":\"09:00:01\",\"text\":\"A meeting about a garden.\"}\n",
        );
        let shapes = capture_day_projection(&root, "20260910")
            .unwrap()
            .sources
            .into_iter()
            .map(|source| source.shape)
            .collect::<Vec<_>>();
        assert_eq!(
            shapes,
            ["Indexed(Audio)", "Indexed(Markdown)", "Unindexed(Audio)"]
        );
        assert_eq!(
            revision(&root, "morning_briefing", None),
            "7296ae94042701c9ce6084872da3ba65eee63a8b6818d354d52dd8ee1639e100"
        );
        fs::remove_dir_all(root).unwrap();
    }
    fn root(name: &str) -> PathBuf {
        tempfile::Builder::new()
            .prefix(name)
            .tempdir()
            .unwrap()
            .keep()
    }
    fn write(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    fn revision(root: &Path, name: &str, facet: Option<&str>) -> String {
        evidence_of(root, "20260910", name, facet).revision
    }

    fn metadata_for(name: &str) -> Map<String, Value> {
        let hook = match name {
            "morning_briefing" => json!({"pre":name}),
            _ => json!({"pre":name,"post":name}),
        };
        Map::from_iter([("hook".to_owned(), hook)])
    }

    fn evidence_of(root: &Path, day: &str, name: &str, facet: Option<&str>) -> DailyEvidence {
        compute_daily_evidence(root, day, name, &metadata_for(name), "prompt", facet, None)
            .unwrap_or_else(|error| panic!("{name} {day}: {error}"))
    }

    fn write_config(root: &Path, value: &Value) {
        write(root, "config/journal.json", &value.to_string());
    }

    /// The briefing's revision used to hash the observed activity of the eight
    /// days after it, which its packet never reads, so every closed day
    /// re-owed the eight briefings before it.  Later days no longer move it,
    /// and a damaged later day no longer fails it.
    #[test]
    fn a_later_days_activity_does_not_move_a_briefings_revision() {
        let root = root("briefing-no-forward-window");
        write(
            &root,
            "chronicle/20260910/talents/flow.md",
            "# Flow\nMeeting.",
        );
        write(&root, "facets/work/facet.json", r#"{"title":"Work"}"#);
        let before = revision(&root, "morning_briefing", None);
        write(
            &root,
            "facets/work/activities/20260911.jsonl",
            "{\"id\":\"a\",\"title\":\"Observed\",\"source\":\"observed\"}\n",
        );
        write(
            &root,
            "facets/work/activities/20260913.jsonl",
            "{\"truncated",
        );
        assert_eq!(revision(&root, "morning_briefing", None), before);
        // Control: the day's own evidence still moves it.
        write(
            &root,
            "chronicle/20260910/talents/flow.md",
            "# Flow\nAnother meeting.",
        );
        assert_ne!(revision(&root, "morning_briefing", None), before);
    }

    #[test]
    fn a_revision_can_be_recomputed_under_an_older_contract() {
        let root = root("revision-under-contract");
        write(
            &root,
            "chronicle/20260910/talents/flow.md",
            "# Flow\nMeeting.",
        );
        let metadata = Map::from_iter([("hook".to_owned(), json!({"pre":"morning_briefing"}))]);
        let old = compute_daily_evidence(
            &root,
            "20260910",
            "morning_briefing",
            &metadata,
            "old prompt",
            None,
            None,
        )
        .unwrap();
        let new = compute_daily_evidence(
            &root,
            "20260910",
            "morning_briefing",
            &metadata,
            "new prompt",
            None,
            None,
        )
        .unwrap();
        assert_ne!(old.contract, new.contract);
        assert_ne!(old.revision, new.revision);
        assert_eq!(new.revision_under(&old.contract), old.revision);
        write(
            &root,
            "chronicle/20260910/talents/flow.md",
            "# Flow\nChanged.",
        );
        let changed = compute_daily_evidence(
            &root,
            "20260910",
            "morning_briefing",
            &metadata,
            "new prompt",
            None,
            None,
        )
        .unwrap();
        assert_ne!(changed.revision_under(&old.contract), old.revision);
    }

    /// Publishing body records beside a day's recordings owes that day nothing new.
    #[test]
    fn body_records_and_their_day_document_are_not_daily_evidence() {
        let root = root("body-records");
        write(
            &root,
            "chronicle/20260910/talents/flow.md",
            "# Flow\nMeeting.",
        );
        let names = ["morning_briefing", "entities:entity_observer"];
        let before = names.map(|name| revision(&root, name, Some("work")));
        write(
            &root,
            "chronicle/20260910/import.apple_health/063000_300/body.jsonl",
            r#"{"v":1,"kind":"experience","id":"a","source":"apple_health","type":"t","label":"running"}"#,
        );
        write(
            &root,
            "chronicle/20260910/body.md",
            "# body on Thursday, September 10, 2026\n",
        );
        assert_eq!(
            names.map(|name| revision(&root, name, Some("work"))),
            before
        );
    }

    /// 2.0.42's first start wrote `location.md` into every past day holding phone
    /// location, and every such day's outputs read as owed by changed evidence.
    #[test]
    fn the_derived_location_document_is_not_daily_evidence() {
        let root = root("derived-location-document");
        write(
            &root,
            "chronicle/20260910/talents/flow.md",
            "# Flow\nMeeting.",
        );
        let names = ["morning_briefing", "entities:entity_observer"];
        let before = names.map(|name| revision(&root, name, Some("work")));
        for text in [
            "# location on Thursday, September 10, 2026\n\n- readings near Golden, 14:00 to 14:09: 3 readings from your iphone.\n",
            "# location on Thursday, September 10, 2026\n\n- a visit your iphone reported at a place you named.\n",
        ] {
            write(&root, "chronicle/20260910/location.md", text);
            assert_eq!(
                names.map(|name| revision(&root, name, Some("work"))),
                before
            );
        }
        assert!(
            capture_day_sources(&root, "20260910")
                .unwrap()
                .iter()
                .all(|chunk| chunk.path != "20260910/location.md")
        );
        write_config(
            &root,
            &json!({"identity":{"timezone":"UTC"},"daily_inputs":{"location":{"location-words-1":"20260901"}}}),
        );
        let activated = names.map(|name| evidence_of(&root, "20260910", name, Some("work")));
        for text in [
            "# location on Thursday, September 10, 2026\n\n- readings near Golden, 14:00 to 14:09: 3 readings from your iphone.\n",
            "# location on Thursday, September 10, 2026\n\n- a visit your iphone reported at a place you named.\n",
        ] {
            write(&root, "chronicle/20260910/location.md", text);
            let next = names.map(|name| evidence_of(&root, "20260910", name, Some("work")));
            for (index, name) in names.iter().enumerate() {
                assert_eq!(next[index].evidence, activated[index].evidence, "{name}");
                assert_eq!(next[index].contract, activated[index].contract, "{name}");
                assert!(
                    !next[index].evidence.to_string().contains("location.md"),
                    "{name}"
                );
            }
        }
        // Control: the day's own material still moves every revision.
        write(
            &root,
            "chronicle/20260910/talents/flow.md",
            "# Flow\nAnother meeting.",
        );
        for (name, before) in names.iter().zip(before) {
            assert_ne!(revision(&root, name, Some("work")), before, "{name}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn calendar_notes_never_move_a_daily_units_evidence() {
        let root = root("calendar-not-daily-evidence");
        let today = solstone_core_time::day_key(journal_today(&root));
        write(
            &root,
            "streams/phone_calendar.json",
            r#"{"name":"phone_calendar","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"calendar"}"#,
        );
        write(
            &root,
            &format!("chronicle/{today}/talents/flow.md"),
            "# Flow\nMeeting.",
        );
        let names = ["morning_briefing", "entities:entity_observer"];
        let before = names.map(|name| evidence_of(&root, &today, name, Some("work")).revision);
        write(
            &root,
            &format!(
                "chronicle/{today}/phone_calendar/094000_300/calendar_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.jsonl"
            ),
            include_str!("../../../fixtures/calendar_notes/golden.jsonl"),
        );
        let with_notes = names.map(|name| evidence_of(&root, &today, name, Some("work")).revision);
        assert_eq!(with_notes, before);
        assert!(
            capture_day_sources(&root, &today)
                .unwrap()
                .iter()
                .all(|chunk| !chunk.path.contains("calendar_"))
        );
        // The twin: an ordinary capture segment moves every revision.
        write(
            &root,
            &format!("chronicle/{today}/mic/100000_300/audio.jsonl"),
            r#"{"start":"00:00:01","text":"hello there"}"#,
        );
        let with_capture =
            names.map(|name| evidence_of(&root, &today, name, Some("work")).revision);
        for (index, name) in names.iter().enumerate() {
            assert_ne!(with_capture[index], before[index], "{name}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_imported_calendar_s_notes_never_move_a_daily_units_evidence() {
        let root = root("calendar-import-not-daily-evidence");
        let today = solstone_core_time::day_key(journal_today(&root));
        let window = format!("chronicle/{today}/import.ics/094130_301");
        write(
            &root,
            &format!("{window}/event_transcript.md"),
            "## planning\nThe garden beds.\n",
        );
        let names = ["morning_briefing", "entities:entity_observer"];
        let before = names.map(|name| evidence_of(&root, &today, name, Some("work")).revision);
        write(
            &root,
            &format!("{window}/calendar_{}.jsonl", "b".repeat(64)),
            include_str!("../../../fixtures/calendar_notes/golden.jsonl"),
        );
        let with_notes = names.map(|name| evidence_of(&root, &today, name, Some("work")).revision);
        assert_eq!(with_notes, before);
        // The twin: a changed transcript in the same window moves every unit
        // that reads it; the schedule reads only segment times.
        write(
            &root,
            &format!("{window}/event_transcript.md"),
            "## planning\nThe garden beds, moved.\n",
        );
        let with_transcript =
            names.map(|name| evidence_of(&root, &today, name, Some("work")).revision);
        for (index, name) in names[..2].iter().enumerate() {
            assert_ne!(with_transcript[index], before[index], "{name}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn daily_evidence_tracks_named_direct_imported_sources_and_removal() {
        let root = root("daily-sources-shapes");
        let files = [
            (
                "chronicle/20260910/mic/090000_60/talents/audio.md",
                "# Named\n\nA useful fact.",
            ),
            (
                "chronicle/20260910/100000_60/_transcript.md",
                "# Direct\n\nAnother fact.",
            ),
            (
                "chronicle/20260910/import.ics/110000_60/event_transcript.md",
                "# Imported\n\nAn event.",
            ),
        ];
        let mut previous = revision(&root, "morning_briefing", None);
        for (rel, text) in files {
            write(&root, rel, text);
            let next = revision(&root, "morning_briefing", None);
            assert_ne!(previous, next, "{rel}");
            previous = next;
        }
        fs::remove_file(root.join(files[0].0)).unwrap();
        assert_ne!(previous, revision(&root, "morning_briefing", None));
        fs::remove_dir_all(root).unwrap();
    }
    fn strava_tile(root: &Path, key: &str, index: u64) {
        write(
            root,
            &format!("chronicle/20260910/import.strava/{key}/workout.json"),
            &serde_json::json!({
                "activity_id": 9,
                "tile": {"index": index, "count": 2},
                "workout": {"name": "Morning Run", "type": "Run", "distance_m": 10200.0}
            })
            .to_string(),
        );
    }

    fn workout_chunks(root: &Path) -> usize {
        capture_day_sources(root, "20260910")
            .unwrap()
            .iter()
            .filter(|chunk| chunk.text.contains("## Strava workout: Morning Run"))
            .count()
    }

    /// A Strava tile is body data, sensed or not, so no daily unit reads it.
    #[test]
    fn a_strava_workout_is_never_daily_evidence_whatever_its_tile_holds() {
        let root = root("daily-sources-strava");
        write(
            &root,
            "chronicle/20260910/talents/flow.md",
            "# Flow\nMeeting.",
        );
        let names = ["morning_briefing", "entities:entity_observer"];
        let before = names.map(|name| revision(&root, name, Some("work")));
        strava_tile(&root, "070200_300", 0);
        strava_tile(&root, "070700_300", 1);
        // A tile thinking once read, with its outputs beside it.
        write(
            &root,
            "chronicle/20260910/import.strava/070200_300/talents/activity.md",
            "A run along the river.",
        );
        assert_eq!(workout_chunks(&root), 0);
        assert_eq!(
            names.map(|name| revision(&root, name, Some("work"))),
            before
        );
        // A tile the body-only test rejects doesn't count either: no daily
        // unit reads any Strava segment.
        write(
            &root,
            "chronicle/20260910/import.strava/070200_300/notes.md",
            "Something else.",
        );
        assert_eq!(workout_chunks(&root), 0);
        assert_eq!(
            names.map(|name| revision(&root, name, Some("work"))),
            before
        );
        fs::remove_dir_all(root).unwrap();
    }

    /// Thinking's reading of a Strava workout leaves evidence with the tile. A
    /// capture row beside it in the same file still moves it, and a file with no
    /// such row hashes as it did before.
    #[test]
    fn a_converted_workouts_outputs_leaving_re_owes_its_day_once_and_its_record_does_not() {
        let root = root("daily-strava-converted");
        write(&root, "facets/work/facet.json", "{\"title\":\"Work\"}");
        let capture = "{\"id\":\"meeting_090000_300\",\"title\":\"Actual\",\"source\":\"cogitate\",\"stream\":\"phone\"}\n";
        let sensed = "{\"id\":\"exercise_070000_300\",\"facet\":\"work\",\"activity\":\"exercise\",\"segments\":[\"070000_300\"],\"stream\":\"import.strava\"}\n";
        let code = "{\"id\":\"body_0123456789abcdef\",\"source\":\"body\",\"activity\":\"workout\",\"title\":\"Run\",\"account\":{\"key\":\"import.strava\\u001f901\"}}\n";
        let rel = "facets/work/activities/20260910.jsonl";
        let output = "facets/work/activities/20260910/exercise_070000_300/story.md";
        write(&root, rel, &format!("{sensed}{capture}"));
        write(&root, output, "model words about a run");
        let observer = |root: &Path| revision(root, "entities:entity_observer", Some("work"));
        let suggest = |root: &Path| revision(root, "entities:entity_suggest", Some("work"));
        let (observed, suggested) = (observer(&root), suggest(&root));

        // The record becoming a code record is evidence-neutral on its own.
        write(&root, rel, &format!("{code}{capture}"));
        assert_eq!(observed, observer(&root));
        assert_eq!(suggested, suggest(&root));

        // The outputs leaving is what the day's two units re-derive for.
        fs::remove_file(root.join(output)).unwrap();
        assert_ne!(observed, observer(&root));
        assert_ne!(suggested, suggest(&root));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn transaction_sense_and_siblings_are_never_daily_evidence() {
        let root = root("daily-transaction-sense");
        let before = revision(&root, "morning_briefing", None);
        let path = "chronicle/20260910/lunchmoney.123/120000_300";
        for (name, text) in [
            (
                "transaction_rows.jsonl",
                r#"{"date":"2026-09-10","payee":"Cedar Cafe","amount":"4.75","currency":"usd"}"#,
            ),
            ("transaction_summary.md", "Lunch at Cedar Cafe"),
            (
                "talents/sense.json",
                r#"{"activity_summary":"Lunch at Cedar Cafe"}"#,
            ),
            ("talents/screen.json", "not valid JSON"),
        ] {
            write(&root, &format!("{path}/{name}"), text);
        }
        let projection = capture_day_projection(&root, "20260910").unwrap();
        assert!(projection.sources.is_empty() && projection.chunks.is_empty());
        assert_eq!(revision(&root, "morning_briefing", None), before);
        write(
            &root,
            "chronicle/20260910/default/120000_300/talents/sense.json",
            r#"{"activity_summary":"An ordinary meeting"}"#,
        );
        assert_ne!(revision(&root, "morning_briefing", None), before);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_list_of_connections_is_never_daily_evidence() {
        let root = root("daily-connections");
        write(
            &root,
            "chronicle/20260910/default/120000_300/talents/sense.json",
            r#"{"activity_summary":"An ordinary meeting"}"#,
        );
        let before = revision(&root, "morning_briefing", None);
        let sources = || {
            capture_day_projection(&root, "20260910")
                .unwrap()
                .sources
                .len()
        };
        let had = sources();
        let segment = "chronicle/20260910/import.linkedin/120000_299";
        write(
            &root,
            &format!("{segment}/connections.jsonl"),
            r#"{"first":"Theo","last":"Park","day":"20260910"}"#,
        );
        write(
            &root,
            &format!("{segment}/connections_transcript.md"),
            "connected on LinkedIn with Theo Park",
        );
        assert_eq!(revision(&root, "morning_briefing", None), before);
        assert_eq!(sources(), had);
        // What the owner did there that day is evidence.
        write(
            &root,
            "chronicle/20260910/import.linkedin/120000_300/social_transcript.md",
            "Shipping day!",
        );
        assert_ne!(revision(&root, "morning_briefing", None), before);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_strava_sense_row_never_moves_daily_evidence_and_a_capture_row_beside_it_does() {
        let root = root("daily-strava-sense-row");
        write(&root, "facets/work/facet.json", "{\"title\":\"Work\"}");
        let capture = "{\"id\":\"meeting_090000_300\",\"title\":\"Actual\",\"source\":\"cogitate\",\"stream\":\"default\"}\n";
        let sensed = |description: &str| {
            format!(
                "{{\"id\":\"exercise_070000_300\",\"facet\":\"work\",\"activity\":\"exercise\",\"segments\":[\"070000_300\"],\"description\":\"{description}\",\"stream\":\"import.strava\"}}\n"
            )
        };
        let rel = "facets/work/activities/20260910.jsonl";
        write(&root, rel, capture);
        let before = revision(&root, "entities:entity_observer", Some("work"));
        let projected = |root: &Path| {
            capture_day_projection(root, "20260910")
                .unwrap()
                .sources
                .into_iter()
                .find(|source| source.path == rel)
                .map(|source| source.content_digest)
        };
        // The digest a file with no Strava row had before the filter existed.
        let path = root.join(rel);
        assert_eq!(
            projected(&root),
            Some(source_content_digest(&path, capture.trim()).unwrap())
        );
        for description in ["A run along the river.", "Hill repeats."] {
            write(&root, rel, &format!("{}{capture}", sensed(description)));
            assert_eq!(
                before,
                revision(&root, "entities:entity_observer", Some("work"))
            );
        }
        write(
            &root,
            rel,
            &format!(
                "{}{}",
                sensed("Hill repeats."),
                capture.replace("Actual", "Changed")
            ),
        );
        assert_ne!(
            before,
            revision(&root, "entities:entity_observer", Some("work"))
        );
        // A row from another stream with the same shape still counts.
        write(
            &root,
            rel,
            &format!("{}{capture}", sensed("x").replace("import.strava", "phone")),
        );
        assert_ne!(
            before,
            revision(&root, "entities:entity_observer", Some("work"))
        );
        fs::remove_dir_all(root).unwrap();
        // A file holding only Strava rows is no evidence at all.
        let only = super::tests::root("daily-strava-sense-only");
        write(&only, "facets/work/facet.json", "{\"title\":\"Work\"}");
        let before = revision(&only, "entities:entity_observer", Some("work"));
        write(&only, rel, &sensed("A run along the river."));
        assert_eq!(
            before,
            revision(&only, "entities:entity_observer", Some("work"))
        );
        fs::remove_dir_all(only).unwrap();
    }
    #[test]
    fn daily_evidence_projection_preserves_agent_and_original_chunk_identity() {
        let root = root("daily-source-chunks");
        write(
            &root,
            "chronicle/20260910/talents/Followups.jsonl",
            "{\"ts\":100,\"summary\":\"first\"}\n{\"ts\":200,\"summary\":\"second\"}\n",
        );
        let chunks = capture_day_sources(&root, "20260910").unwrap();
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].agent, "followups");
        assert_eq!(chunks[0].idx, 0);
        assert_eq!(chunks[0].path, "20260910/talents/Followups.jsonl");
        write(
            &root,
            "chronicle/20260910/import.ics/imported.jsonl",
            "{\"import\":{\"source\":\"ICS\"}}\n{\"type\":\"calendar_event\",\"title\":\"planning\"}\n",
        );
        assert!(
            capture_day_sources(&root, "20260910")
                .unwrap()
                .iter()
                .any(|c| c.agent == "import.ics")
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn evidence_retains_whitespace_collapsed_by_search_formatting() {
        let root = root("daily-lossless-transcript");
        let path = "chronicle/20260910/mic/090000_60/audio_transcript.md";
        let padded = |width| format!("Meeting{}is on Monday.", " ".repeat(width));
        write(&root, path, &padded(100_000));
        let projected = capture_day_sources(&root, "20260910").unwrap();
        assert_eq!(projected.len(), 1);
        assert_eq!(projected[0].text, "Meeting is on Monday.");
        let before = revision(&root, "morning_briefing", None);
        write(&root, path, &padded(100_001));
        assert_eq!(projected, capture_day_sources(&root, "20260910").unwrap());
        assert_ne!(before, revision(&root, "morning_briefing", None));
        let report = capture_day_projection(&root, "20260910").unwrap();
        assert_eq!(report.sources.len(), 1);
        assert!(
            !report.sources[0].warnings.is_empty(),
            "collapsed whitespace must retain its diagnostic"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn evidence_retains_unrendered_activity_fields_and_semantic_percept_headers() {
        let root = root("daily-lossless-structured");
        let path = "facets/work/activities/20260910.jsonl";
        let mut row = json!({"id":"meeting", "source":"user", "title":"Planning", "description":"Weekly planning", "decisions":["ship Monday"], "start":"09:00:00"});
        write(&root, path, &row.to_string());
        let projected = capture_day_sources(&root, "20260910").unwrap();
        let before = revision(&root, "entities:entity_suggest", Some("work"));
        row["source"] = json!("import");
        row["start"] = json!("11:00:00");
        write(&root, path, &row.to_string());
        assert_eq!(projected, capture_day_sources(&root, "20260910").unwrap());
        assert_ne!(
            before,
            revision(&root, "entities:entity_suggest", Some("work"))
        );

        let audio = "chronicle/20260910/mic/090000_60/audio.jsonl";
        write(
            &root,
            audio,
            "{\"imported\":{\"facet\":\"work\",\"id\":\"one\"},\"_solstone_processing\":{\"state\":\"first\"}}\n{\"start\":\"00:00:00\",\"text\":\"A factual statement.\"}\n",
        );
        let before = revision(&root, "morning_briefing", None);
        write(
            &root,
            audio,
            "{\"imported\":{\"facet\":\"work\",\"id\":\"one\"},\"_solstone_processing\":{\"state\":\"second\"}}\n{\"start\":\"00:00:00\",\"text\":\"A factual statement.\"}\n",
        );
        assert_eq!(before, revision(&root, "morning_briefing", None));
        write(
            &root,
            audio,
            "{\"imported\":{\"facet\":\"personal\",\"id\":\"one\"}}\n{\"start\":\"00:00:00\",\"text\":\"A factual statement.\"}\n",
        );
        assert_ne!(before, revision(&root, "morning_briefing", None));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn daily_evidence_is_copy_stable_and_ignores_generated_activity_and_memory() {
        let a = root("daily-copy-a");
        let b = root("daily-copy-b");
        for root in [&a, &b] {
            write(root, "facets/work/facet.json", "{\"title\":\"Work\"}");
            write(
                root,
                "facets/work/entities/20260910.jsonl",
                "{\"name\":\"Alice\",\"description\":\"Engineer\"}\n",
            );
        }
        let before = revision(&a, "entities:entity_observer", Some("work"));
        assert_eq!(
            before,
            revision(&b, "entities:entity_observer", Some("work"))
        );
        write(
            &a,
            "facets/work/activities/20260910.jsonl",
            "{\"title\":\"Generated\",\"source\":\"anticipated\"}\n",
        );
        write(
            &a,
            "facets/work/entities/alice/observations.jsonl",
            "{\"content\":\"new memory\"}\n",
        );
        write(
            &a,
            "chronicle/20260910/talents/morning_briefing.json",
            "{\"body\":\"output\"}",
        );
        assert_eq!(
            before,
            revision(&a, "entities:entity_observer", Some("work"))
        );
        write(
            &a,
            "facets/work/activities/20260910.jsonl",
            "{\"title\":\"Actual\",\"source\":\"user\"}\n",
        );
        assert_ne!(
            before,
            revision(&a, "entities:entity_observer", Some("work"))
        );
        fs::remove_dir_all(a).unwrap();
        fs::remove_dir_all(b).unwrap();
    }
    #[test]
    fn a_body_record_never_moves_daily_evidence_and_a_capture_row_beside_it_does() {
        let root = root("daily-body-record");
        write(&root, "facets/work/facet.json", "{\"title\":\"Work\"}");
        let capture = "{\"id\":\"run_070000_300\",\"title\":\"Actual\",\"source\":\"user\"}\n";
        let body = |end: &str| {
            format!(
                "{{\"id\":\"body_0123456789abcdef\",\"source\":\"body\",\"activity\":\"workout\",\"account\":{{\"key\":\"import.apple_health\\u001fw1\",\"start\":\"2026-09-10 07:00:00 -0600\",\"end\":\"{end}\"}}}}\n"
            )
        };
        write(&root, "facets/work/activities/20260910.jsonl", capture);
        let before = revision(&root, "entities:entity_observer", Some("work"));
        // A body record before the capture row, then edited: nothing moves.
        for end in ["2026-09-10 07:40:00 -0600", "2026-09-10 07:45:00 -0600"] {
            write(
                &root,
                "facets/work/activities/20260910.jsonl",
                &format!("{}{capture}", body(end)),
            );
            assert_eq!(
                before,
                revision(&root, "entities:entity_observer", Some("work"))
            );
        }
        // The capture row changing beside it does.
        write(
            &root,
            "facets/work/activities/20260910.jsonl",
            &format!(
                "{}{}",
                body("2026-09-10 07:45:00 -0600"),
                capture.replace("Actual", "Changed")
            ),
        );
        assert_ne!(
            before,
            revision(&root, "entities:entity_observer", Some("work"))
        );
        fs::remove_dir_all(root).unwrap();
        // A file holding only a body record is no evidence at all.
        let only = super::tests::root("daily-body-only");
        write(&only, "facets/work/facet.json", "{\"title\":\"Work\"}");
        let before = revision(&only, "entities:entity_observer", Some("work"));
        write(
            &only,
            "facets/work/activities/20260910.jsonl",
            &body("2026-09-10 07:40:00 -0600"),
        );
        assert_eq!(
            before,
            revision(&only, "entities:entity_observer", Some("work"))
        );
        fs::remove_dir_all(only).unwrap();
    }

    #[test]
    fn daily_evidence_review_reads_actual_previous_seven_days_and_rejects_corruption() {
        let root = root("daily-review-window");
        let before = revision(&root, "entities:entities_review", Some("work"));
        write(
            &root,
            "facets/work/entities/20260903.jsonl",
            "{\"name\":\"Alice\",\"description\":\"Engineer\"}\n",
        );
        let after = revision(&root, "entities:entities_review", Some("work"));
        assert_ne!(before, after);
        write(
            &root,
            "facets/work/entities/20260902.jsonl",
            "{\"name\":\"Outside\"}\n",
        );
        assert_eq!(
            after,
            revision(&root, "entities:entities_review", Some("work"))
        );
        write(&root, "facets/work/entities/20260909.jsonl", "not json");
        assert!(
            compute_daily_evidence_revision(
                &root,
                "20260910",
                "entities:entities_review",
                &Map::from_iter([(
                    "hook".to_owned(),
                    json!({"pre":"entities:entities_review","post":"entities:entities_review"})
                )]),
                "prompt",
                Some("work"),
                None
            )
            .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn daily_contract_uses_schema_contents_and_ignores_the_output_ceiling() {
        let root = root("daily-contract");
        write(
            &root,
            "talent/morning_briefing.schema.json",
            "{\"type\":\"object\"}",
        );
        let metadata = Map::from_iter([
            (
                "path".to_owned(),
                json!(root.join("talent/morning_briefing.md")),
            ),
            ("schema".to_owned(), json!("morning_briefing.schema.json")),
            ("hook".to_owned(), json!({"pre":"morning_briefing"})),
            ("max_output_tokens".to_owned(), json!(1024)),
        ]);
        let first =
            compute_contract_digest(&root, "morning_briefing", &metadata, "prompt", None, None)
                .unwrap();
        // Retuning a talent's ceiling, or an old owner override of it, re-owes nothing.
        let mut retuned = metadata.clone();
        retuned.insert("max_output_tokens".to_owned(), json!(4096));
        assert_eq!(
            first,
            compute_contract_digest(&root, "morning_briefing", &retuned, "prompt", None, None)
                .unwrap()
        );
        let overrides = Map::from_iter([(
            "talent.system.morning_briefing".to_owned(),
            json!({"max_output_tokens":9999,"extract":true}),
        )]);
        assert_eq!(
            first,
            compute_contract_digest(
                &root,
                "morning_briefing",
                &metadata,
                "prompt",
                Some(&overrides),
                None
            )
            .unwrap()
        );
        write(
            &root,
            "talent/morning_briefing.schema.json",
            "{\"type\":\"array\"}",
        );
        assert_ne!(
            first,
            compute_contract_digest(&root, "morning_briefing", &metadata, "prompt", None, None)
                .unwrap()
        );
        write(&root, "talent/morning_briefing.schema.json", "malformed");
        assert!(
            compute_contract_digest(&root, "morning_briefing", &metadata, "prompt", None, None)
                .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn facet_description_suggestions_leave_contract_digest_and_key_order_unchanged() {
        // Captured on the pre-fix `facet_declarations_from_dirs` (where `remove`
        // uses `swap_remove` under `preserve_order`) so changing the legacy
        // timestamp removal from `remove` to `shift_remove` cannot silently
        // shift existing journals' digests.
        const EXPECTED_LEGACY_DIGEST: &str =
            "1776f015140537612feee2be0a855d76704f8d72a257312bcdf468daa2fa3bda";

        let contract_pair = |root: &Path| {
            let briefing_meta = metadata_for("morning_briefing");
            let observer_meta = metadata_for("entities:entity_observer");
            let direct_briefing = compute_contract_digest(
                root,
                "morning_briefing",
                &briefing_meta,
                "prompt",
                None,
                None,
            )
            .unwrap();
            let direct_observer = compute_contract_digest(
                root,
                "entities:entity_observer",
                &observer_meta,
                "prompt",
                None,
                None,
            )
            .unwrap();
            let pass = DailyEvidencePass::load_in(root, solstone_core_cli_copy::ENGLISH);
            let mut cache = DayProjectionCache::new(root, "20260910");
            let pass_briefing = compute_daily_evidence_in_pass(
                root,
                "20260910",
                "morning_briefing",
                &briefing_meta,
                "prompt",
                None,
                None,
                &mut cache,
                Some(&pass),
            )
            .unwrap()
            .contract;
            let pass_observer = compute_daily_evidence_in_pass(
                root,
                "20260910",
                "entities:entity_observer",
                &observer_meta,
                "prompt",
                Some("work"),
                None,
                &mut cache,
                Some(&pass),
            )
            .unwrap()
            .contract;
            assert_eq!(direct_briefing, pass_briefing);
            assert_eq!(direct_observer, pass_observer);
            (direct_briefing, direct_observer)
        };

        let root = root("facet-description-suggestion-contract");
        let meta = metadata_for("morning_briefing");
        write(
            &root,
            "facets/work/facet.json",
            r#"{"title":"Work","created_at":"2026-01-01T00:00:00Z","color":"blue","emoji":"wrench"}"#,
        );
        let legacy =
            compute_contract_digest(&root, "morning_briefing", &meta, "prompt", None, None)
                .unwrap();
        assert_eq!(legacy, EXPECTED_LEGACY_DIGEST);

        // Matches the `swap_remove`-ordered keys, not the `shift_remove` order.
        write(
            &root,
            "facets/work/facet.json",
            r#"{"title":"Work","emoji":"wrench","color":"blue"}"#,
        );
        assert_eq!(
            compute_contract_digest(&root, "morning_briefing", &meta, "prompt", None, None)
                .unwrap(),
            legacy
        );
        write(
            &root,
            "facets/work/facet.json",
            r#"{"title":"Work","color":"blue","emoji":"wrench"}"#,
        );
        assert_ne!(
            compute_contract_digest(&root, "morning_briefing", &meta, "prompt", None, None)
                .unwrap(),
            legacy
        );

        for variant in [
            r#"{"title":"Work","created_at":"2026-01-01T00:00:00Z","color":"blue","emoji":"wrench","description_suggestion":"draft","description_day":"2026-12-16"}"#,
            r#"{"title":"Work","description_suggestion":"draft","created_at":"2026-01-01T00:00:00Z","description_day":"2026-12-16","color":"blue","emoji":"wrench"}"#,
            r#"{"title":"Work","description_day":"2026-12-16","description_suggestion":"draft","created_at":"2026-01-01T00:00:00Z","color":"blue","emoji":"wrench"}"#,
            r#"{"title":"Work","description_suggestion":"draft","created_at":"2026-01-01T00:00:00Z","color":"blue","emoji":"wrench"}"#,
            r#"{"title":"Work","description_day":null,"created_at":"2026-01-01T00:00:00Z","color":"blue","emoji":"wrench"}"#,
        ] {
            write(&root, "facets/work/facet.json", variant);
            assert_eq!(
                contract_pair(&root).0,
                legacy,
                "legacy digest shifted for {variant}"
            );
        }

        for desc_entry in [
            r#""description":"Owner wording","#,
            r#""description":"","#,
            r#""description":"   ","#,
            "",
        ] {
            let base_json = format!(
                r#"{{"id":"fct_01","title":"Work",{desc_entry}"color":"blue","emoji":"wrench"}}"#
            );
            write(&root, "facets/work/facet.json", &base_json);
            let base = contract_pair(&root);
            for variant in [
                format!(
                    r#"{{"id":"fct_01","title":"Work",{desc_entry}"color":"blue","emoji":"wrench","description_suggestion":"first","description_day":"2026-12-16"}}"#
                ),
                format!(
                    r#"{{"id":"fct_01","title":"Work",{desc_entry}"color":"blue","emoji":"wrench","description_suggestion":"second","description_day":"2026-12-23"}}"#
                ),
                format!(
                    r#"{{"id":"fct_01","title":"Work",{desc_entry}"description_suggestion":"first","description_day":"2026-12-16","color":"blue","emoji":"wrench"}}"#
                ),
                format!(
                    r#"{{"id":"fct_01","title":"Work",{desc_entry}"description_day":"2026-12-16","description_suggestion":"first","color":"blue","emoji":"wrench"}}"#
                ),
            ] {
                write(&root, "facets/work/facet.json", &variant);
                assert_eq!(contract_pair(&root), base, "digest shifted for {variant}");
            }
        }

        // Negative controls: explicit owner description edits still invalidate.
        write(
            &root,
            "facets/work/facet.json",
            r#"{"id":"fct_01","title":"Work","description":"Owner wording","color":"blue","emoji":"wrench"}"#,
        );
        let owner = contract_pair(&root);
        write(
            &root,
            "facets/work/facet.json",
            r#"{"id":"fct_01","title":"Work","description":"Revised wording","color":"blue","emoji":"wrench"}"#,
        );
        let revised = contract_pair(&root);
        assert_ne!(owner.0, revised.0);
        assert_ne!(owner.1, revised.1);
        write(
            &root,
            "facets/work/facet.json",
            r#"{"id":"fct_01","title":"Work","description":"","color":"blue","emoji":"wrench"}"#,
        );
        let cleared = contract_pair(&root);
        assert_ne!(revised.0, cleared.0);
        assert_ne!(revised.1, cleared.1);

        write(
            &root,
            "facets/work/facet.json",
            r#"{"id":"fct_01","title":"Work","description":"","color":"blue","emoji":"wrench","description_suggestion":"Accepted","description_day":"2026-12-16"}"#,
        );
        let empty_with_suggestion = contract_pair(&root);
        write(
            &root,
            "facets/work/facet.json",
            r#"{"id":"fct_01","title":"Work","description":"Accepted","color":"blue","emoji":"wrench","description_suggestion":"Accepted","description_day":"2026-12-16"}"#,
        );
        let accepted = contract_pair(&root);
        assert_ne!(empty_with_suggestion.0, accepted.0);
        assert_ne!(empty_with_suggestion.1, accepted.1);

        write(
            &root,
            "facets/work/facet.json",
            r#"{"id":"fct_01","title":"Work","color":"blue","emoji":"wrench","description_suggestion":"Draft","description_day":"2026-12-16"}"#,
        );
        let absent = contract_pair(&root);
        write(
            &root,
            "facets/work/facet.json",
            r#"{"id":"fct_01","title":"Work","color":"blue","emoji":"wrench","description_suggestion":"Draft","description_day":"2026-12-16","description":"Added"}"#,
        );
        let added = contract_pair(&root);
        assert_ne!(absent.0, added.0);
        assert_ne!(absent.1, added.1);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn absent_cutoff_keeps_todays_contract_bytes() {
        let root = root("absent-cutoff-contract");
        let evidence = evidence_of(&root, "20260910", "morning_briefing", None);
        let direct = compute_contract_digest(
            &root,
            "morning_briefing",
            &metadata_for("morning_briefing"),
            "prompt",
            None,
            None,
        )
        .unwrap();
        assert_eq!(evidence.contract, direct);
        assert!(evidence.evidence.get("daily_location_input").is_none());
        assert!(!root.join("config/journal.json").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn eligible_recipient_appends_daily_location_input_and_excluded_hooks_do_not_read_a_malformed_cutoff()
     {
        let root = root("location-input-cutoff");
        write(&root, "facets/work/facet.json", r#"{"title":"Work"}"#);
        let recipients = [
            "entities:entity_suggest",
            "entities:entity_observer",
            "morning_briefing",
        ];
        let excluded = ["entities:entities_review"];
        write_config(
            &root,
            &json!({"identity":{"timezone":"UTC"},"daily_inputs":{"location":{"location-words-1":"not-a-day"}}}),
        );
        for name in excluded {
            let facet = Some("work");
            let without =
                compute_contract_digest(&root, name, &metadata_for(name), "prompt", None, None)
                    .unwrap();
            let evidence = evidence_of(&root, "20260910", name, facet);
            assert_eq!(evidence.contract, without, "{name}");
            assert!(evidence.evidence.get("daily_location_input").is_none());
        }
        for name in recipients {
            let facet = (name != "morning_briefing").then_some("work");
            assert!(
                compute_daily_evidence(
                    &root,
                    "20260910",
                    name,
                    &metadata_for(name),
                    "prompt",
                    facet,
                    None,
                )
                .is_err(),
                "{name}"
            );
        }
        write_config(
            &root,
            &json!({"identity":{"timezone":"UTC"},"daily_inputs":{"location":{"location-words-1":"20260910"}}}),
        );
        for name in recipients {
            let facet = (name != "morning_briefing").then_some("work");
            let on_cutoff = evidence_of(&root, "20260910", name, facet);
            let with_bit = compute_contract_digest(
                &root,
                name,
                &metadata_for(name),
                "prompt",
                None,
                Some(
                    &serde_json::from_value(json!({"location": DAILY_INPUTS[0].version})).unwrap(),
                ),
            )
            .unwrap();
            let without =
                compute_contract_digest(&root, name, &metadata_for(name), "prompt", None, None)
                    .unwrap();
            assert_eq!(on_cutoff.contract, with_bit, "{name}");
            assert_ne!(on_cutoff.contract, without, "{name}");
            assert!(on_cutoff.evidence.get("daily_location_input").is_none());
            let before = evidence_of(&root, "20260909", name, facet);
            assert_eq!(before.contract, without, "{name} before cutoff");
        }
        for name in excluded {
            let facet = Some("work");
            let evidence = evidence_of(&root, "20260910", name, facet);
            let without =
                compute_contract_digest(&root, name, &metadata_for(name), "prompt", None, None)
                    .unwrap();
            assert_eq!(evidence.contract, without, "{name}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn daily_location_input_version_is_none_until_the_cutoff() {
        let cutoff = jiff::civil::date(2026, 9, 10);
        for hook in [
            "entities:entity_suggest",
            "entities:entity_observer",
            "morning_briefing",
        ] {
            assert_eq!(DAILY_INPUTS[0].version_since(hook, "20260910", None), None);
            assert_eq!(
                DAILY_INPUTS[0].version_since(hook, "20260909", Some(cutoff)),
                None
            );
            assert_eq!(
                DAILY_INPUTS[0].version_since(hook, "20260910", Some(cutoff)),
                Some(DAILY_INPUTS[0].version)
            );
            assert_eq!(
                DAILY_INPUTS[0].version_since(hook, "not-a-day", Some(cutoff)),
                None
            );
        }
        assert_eq!(
            DAILY_INPUTS[0].version_since("entities:entities_review", "20260910", Some(cutoff)),
            None,
        );
    }

    #[test]
    fn compute_daily_evidence_on_a_journal_with_no_config_file_creates_none() {
        let root = root("evidence-no-config");
        let evidence = evidence_of(&root, "20260910", "morning_briefing", None);
        assert!(!evidence.contract.is_empty());
        assert!(!root.join("config/journal.json").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn daily_contract_changes_for_brain_choice_but_not_runtime_incarnation() {
        let root = root("daily-brain-contract");
        write(
            &root,
            "config/journal.json",
            r#"{"providers":{"active":{"provider":"local","model":"m1","pid":1}}}"#,
        );
        let first = revision(&root, "morning_briefing", None);
        write(
            &root,
            "config/journal.json",
            r#"{"providers":{"active":{"provider":"local","model":"m1","pid":2}}}"#,
        );
        assert_eq!(first, revision(&root, "morning_briefing", None));
        write(
            &root,
            "config/journal.json",
            r#"{"providers":{"active":{"provider":"local","model":"m2","pid":2}}}"#,
        );
        assert_ne!(first, revision(&root, "morning_briefing", None));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn daily_contract_refuses_missing_unknown_or_changed_hook_phases() {
        assert!(daily_hook("morning_briefing", &Map::new()).is_err());
        assert!(
            daily_hook(
                "morning_briefing",
                &Map::from_iter([("hook".to_owned(), json!({"post":"morning_briefing"}))])
            )
            .is_err()
        );
        assert!(
            daily_hook(
                "morning_briefing",
                &Map::from_iter([("hook".to_owned(), json!({"pre":"unknown"}))])
            )
            .is_err()
        );
        // A retired daily talent is an unknown hook.
        assert!(
            daily_hook(
                "schedule",
                &Map::from_iter([("hook".to_owned(), json!({"post":"schedule"}))])
            )
            .is_err()
        );
    }

    // --- one projection per day, shared by the units of a coverage read ---------

    const DAY: &str = "20260910";
    const UNITS: [(&str, Option<&str>); 4] = [
        ("entities:entity_observer", Some("work")),
        ("entities:entity_suggest", Some("work")),
        ("entities:entities_review", Some("work")),
        ("morning_briefing", None),
    ];

    /// A day with sources on the day itself, activities on later days (before today) and
    /// entities inside the review window, so every offset route has data.
    fn shared_day(name: &str) -> PathBuf {
        let root = root(name);
        write(
            &root,
            "chronicle/20260910/mic/090000_60/talents/audio.md",
            "# Named\n\nA useful fact.",
        );
        write(
            &root,
            "chronicle/20260910/100000_60/_transcript.md",
            "# Direct\n\nAnother fact.",
        );
        let row = |t: &str| {
            json!({"id":"meeting","source":"user","title":t,"description":"d","start":"09:00:00"})
                .to_string()
        };
        write(
            &root,
            "facets/work/activities/20260910.jsonl",
            &row("Planning"),
        );
        write(
            &root,
            "facets/home/activities/20260910.jsonl",
            &row("Chores"),
        );
        write(
            &root,
            "facets/work/activities/20260911.jsonl",
            &row("Next day"),
        );
        write(
            &root,
            "facets/work/activities/20260913.jsonl",
            &row("Three days later"),
        );
        write(
            &root,
            "facets/work/entities/20260909.jsonl",
            "{\"name\":\"Alice\",\"description\":\"Engineer\"}\n",
        );
        write(
            &root,
            "facets/work/entities/20260904.jsonl",
            "{\"name\":\"Bob\",\"description\":\"Designer\"}\n",
        );
        root
    }

    fn unit_metadata(name: &str) -> Map<String, Value> {
        let hook = match name {
            "morning_briefing" => json!({"pre":name}),
            _ => json!({"pre":name,"post":name}),
        };
        Map::from_iter([("hook".to_owned(), hook)])
    }

    fn cached(
        root: &Path,
        day: &str,
        name: &str,
        facet: Option<&str>,
        cache: &mut DayProjectionCache,
    ) -> Result<(String, String), String> {
        compute_daily_evidence_revision_cached(
            root,
            day,
            name,
            &unit_metadata(name),
            "prompt",
            facet,
            None,
            cache,
        )
    }

    fn uncached(
        root: &Path,
        day: &str,
        name: &str,
        facet: Option<&str>,
    ) -> Result<(String, String), String> {
        compute_daily_evidence_revision(
            root,
            day,
            name,
            &unit_metadata(name),
            "prompt",
            facet,
            None,
        )
    }

    #[test]
    fn shared_projection_gives_every_unit_the_revision_it_computed_alone_from_one_capture() {
        let root = shared_day("daily-shared-projection");
        let mut cache = DayProjectionCache::new(&root, DAY);
        let mut revisions = std::collections::BTreeSet::new();
        for (name, facet) in UNITS {
            let shared = cached(&root, DAY, name, facet, &mut cache).unwrap();
            assert_eq!(
                shared,
                uncached(&root, DAY, name, facet).unwrap(),
                "{name} {facet:?}"
            );
            revisions.insert(shared.0);
        }
        assert_eq!(
            revisions.len(),
            UNITS.len(),
            "the fixture must tell the units apart"
        );
        // Every unit but the review reads the day's own projection; the review reads facet entities.
        let projecting = UNITS
            .iter()
            .filter(|(name, _)| *name != "entities:entities_review")
            .count();
        assert_eq!(cache.requests() as usize, projecting);
        assert_eq!(
            cache.captures(),
            1,
            "the day is captured once, not once per unit"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_new_cache_sees_a_changed_source_exactly_as_an_uncached_computation_does() {
        let root = shared_day("daily-shared-projection-fresh");
        let first = cached(
            &root,
            DAY,
            "entities:entity_observer",
            Some("work"),
            &mut DayProjectionCache::new(&root, DAY),
        )
        .unwrap();
        write(
            &root,
            "chronicle/20260910/100000_60/_transcript.md",
            "# Direct\n\nA changed fact.",
        );
        let second = cached(
            &root,
            DAY,
            "entities:entity_observer",
            Some("work"),
            &mut DayProjectionCache::new(&root, DAY),
        )
        .unwrap();
        assert_ne!(first, second);
        assert_eq!(
            second,
            uncached(&root, DAY, "entities:entity_observer", Some("work")).unwrap()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn units_that_never_read_the_projection_never_capture_it_or_see_its_failure() {
        let root = shared_day("daily-shared-projection-lazy");
        let mut cache = DayProjectionCache::new(&root, DAY);
        cached(
            &root,
            DAY,
            "entities:entities_review",
            Some("work"),
            &mut cache,
        )
        .unwrap();
        assert_eq!((cache.captures(), cache.requests()), (0, 0));
        // A source that makes the whole-day projection fail.
        write(&root, "facets/work/activities/20260910.jsonl", "not json");
        let failure = capture_day_projection(&root, DAY).unwrap_err();
        let mut cache = DayProjectionCache::new(&root, DAY);
        assert_eq!(
            cached(
                &root,
                DAY,
                "entities:entities_review",
                Some("work"),
                &mut cache
            ),
            uncached(&root, DAY, "entities:entities_review", Some("work")),
        );
        assert!(
            cached(
                &root,
                DAY,
                "entities:entities_review",
                Some("work"),
                &mut cache
            )
            .is_ok()
        );
        assert_eq!((cache.captures(), cache.requests()), (0, 0));
        // A unit that does read the projection gets the same error as its own capture.
        assert_eq!(
            cached(
                &root,
                DAY,
                "entities:entity_observer",
                Some("work"),
                &mut cache
            )
            .unwrap_err(),
            failure
        );
        assert_eq!(
            cached(&root, DAY, "morning_briefing", None, &mut cache).unwrap_err(),
            failure
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_cache_for_another_day_or_journal_never_supplies_the_result() {
        let root = shared_day("daily-shared-projection-wrong-day");
        let other = shared_day("daily-shared-projection-other-journal");
        write(
            &other,
            "chronicle/20260910/100000_60/_transcript.md",
            "# Direct\n\nDifferent.",
        );
        let expected = uncached(&root, DAY, "entities:entity_observer", Some("work")).unwrap();
        for mut cache in [
            DayProjectionCache::new(&root, "20260909"),
            DayProjectionCache::new(&other, DAY),
        ] {
            assert_eq!(
                cached(
                    &root,
                    DAY,
                    "entities:entity_observer",
                    Some("work"),
                    &mut cache
                )
                .unwrap(),
                expected
            );
            assert_eq!(cache.requests(), 0, "a mismatched cache is never asked");
            assert_eq!(cache.captures(), 1, "the direct capture is counted");
        }
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(other).unwrap();
    }

    #[test]
    fn topics_md_in_talents_excluded_from_daily_evidence_projection_and_revision() {
        let root = root("topics-md-excluded");
        write(
            &root,
            "chronicle/20260910/mic/090000_60/talents/sense.md",
            "# Sense\n\nOriginal sense narrative.",
        );
        let rev_before = revision(&root, "morning_briefing", None);
        let proj_before = capture_day_projection(&root, "20260910").expect("capture before");
        assert!(
            !proj_before.chunks.is_empty(),
            "projection should include sense.md chunk"
        );

        write(
            &root,
            "chronicle/20260910/mic/090000_60/talents/topics.md",
            "## Topics\n- testing\n\n## Quotes\n- none\n",
        );
        let rev_after = revision(&root, "morning_briefing", None);
        let proj_after = capture_day_projection(&root, "20260910").expect("capture after");

        assert_eq!(rev_before, rev_after);
        assert_eq!(proj_before.chunks, proj_after.chunks);
        assert_eq!(proj_before.sources, proj_after.sources);

        write(
            &root,
            "chronicle/20260910/mic/090000_60/talents/sense.md",
            "# Sense\n\nUpdated sense narrative.",
        );
        let rev_changed = revision(&root, "morning_briefing", None);
        assert_ne!(rev_before, rev_changed);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn objects_md_in_talents_excluded_from_daily_evidence_projection_and_revision() {
        let root = root("objects-md-excluded");
        write(
            &root,
            "chronicle/20260910/desk/090000_60/talents/sense.md",
            "# Sense\n\nOriginal sense narrative.",
        );
        let rev_before = revision(&root, "morning_briefing", None);
        let proj_before = capture_day_projection(&root, "20260910").expect("capture before");

        write(
            &root,
            "chronicle/20260910/desk/090000_60/talents/objects.md",
            "# Objects\n\n- person: in 2 frames, up to 3 at once\n",
        );
        let rev_after = revision(&root, "morning_briefing", None);
        let proj_after = capture_day_projection(&root, "20260910").expect("capture after");

        assert_eq!(rev_before, rev_after);
        assert_eq!(proj_before.chunks, proj_after.chunks);
        assert_eq!(proj_before.sources, proj_after.sources);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn screen_text_md_in_talents_excluded_from_daily_evidence_projection_and_revision() {
        let root = root("screen-text-md-excluded");
        write(
            &root,
            "chronicle/20260910/desk/090000_60/talents/sense.md",
            "# Sense\n\nOriginal sense narrative.",
        );
        let rev_before = revision(&root, "morning_briefing", None);
        let proj_before = capture_day_projection(&root, "20260910").expect("capture before");

        write(
            &root,
            "chronicle/20260910/desk/090000_60/talents/screen_text.md",
            "## 00:01 · editor\n\n- code on screen\n",
        );
        let rev_after = revision(&root, "morning_briefing", None);
        let proj_after = capture_day_projection(&root, "20260910").expect("capture after");

        assert_eq!(rev_before, rev_after);
        assert_eq!(proj_before.chunks, proj_after.chunks);
        assert_eq!(proj_before.sources, proj_after.sources);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn protected_video_captures_sources_and_tolerates_corrupt_lines() {
        let root = root("protected-video-daily");
        let note_rel = "chronicle/20260910/desk/120000_60/120000_60_protected_video.jsonl";
        let row_a = r#"{"t":"protected_video","ts":1792027800000,"end_ts":1792030500000,"service":"Netflix","app":"Comet","title":"Netflix"}"#;
        let row_b = r#"{"t":"protected_video","ts":1000,"end_ts":91000,"service":"Apple TV"}"#;
        write(&root, note_rel, &format!("{row_a}\n{row_b}\n"));

        let sources = capture_day_sources(&root, "20260910").expect("capture day sources");
        assert_eq!(sources.len(), 2);
        assert_eq!(
            sources[0].path,
            "20260910/desk/120000_60/120000_60_protected_video.jsonl"
        );
        assert_eq!(sources[0].occurrence_time_ms, Some(1792027800000));
        assert_eq!(sources[0].agent, "protected_video");
        assert_eq!(sources[1].occurrence_time_ms, Some(1000));
        assert_eq!(sources[1].agent, "protected_video");

        // Same day, add a valid activity and add corrupt lines to note file
        write(
            &root,
            "facets/work/activities/20260910.jsonl",
            r#"{"source":"user","title":"QuarterlySentinelToken"}"#,
        );
        write(&root, note_rel, &format!("{row_a}\n{{\n42\n{row_b}\n"));
        let sources_mixed =
            capture_day_sources(&root, "20260910").expect("capture with mixed note");
        assert!(
            sources_mixed
                .iter()
                .any(|c| c.text.contains("QuarterlySentinelToken"))
        );
        assert!(sources_mixed.iter().any(|c| c.text.contains("Netflix")));
        assert!(sources_mixed.iter().any(|c| c.text.contains("Apple TV")));

        // Sibling shape.json with Browser
        write(
            &root,
            "chronicle/20260910/desk/120000_60/shape.json",
            r#"{"120000_60_protected_video.jsonl":"Browser"}"#,
        );
        let sources_sidecar = capture_day_sources(&root, "20260910").expect("capture with sidecar");
        let note_chunks = sources_sidecar
            .iter()
            .filter(|c| c.path.ends_with("_protected_video.jsonl"))
            .collect::<Vec<_>>();
        assert_eq!(note_chunks.len(), 2);
        assert_eq!(note_chunks[0].agent, "protected_video");
        assert!(note_chunks[0].text.contains("Netflix"));

        // Sibling shape.json with NotAShape
        write(
            &root,
            "chronicle/20260910/desk/120000_60/shape.json",
            r#"{"120000_60_protected_video.jsonl":"NotAShape"}"#,
        );
        let sources_not_a_shape =
            capture_day_sources(&root, "20260910").expect("capture with unparseable shape");
        assert!(
            sources_not_a_shape
                .iter()
                .any(|c| c.agent == "protected_video")
        );

        // Malformed sidecar JSON on this file must still return Err
        write(
            &root,
            "chronicle/20260910/desk/120000_60/shape.json",
            "{not json",
        );
        assert!(capture_day_sources(&root, "20260910").is_err());

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn protected_video_activity_malformed_json_still_errors_without_panic() {
        let root = root("protected-video-activity-malformed");
        write(&root, "facets/work/activities/20260910.jsonl", "{not json");
        let result = capture_day_sources(&root, "20260910");
        assert!(result.is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn desktop_activity_captures_sources_two_files_and_tolerates_corrupt_lines() {
        let root = root("desktop-activity-daily");
        let note_rel_1 = "chronicle/20260910/desk/120000_60/120000_60_desktop_activity.jsonl";
        let note_rel_2 = "chronicle/20260910/desk/120000_60/120000_60_z1_desktop_activity.jsonl";
        let row_1 = r#"{"v":1,"t":"desktop_activity","kind":"foreground","method":"nsworkspace","ts":1792027800000,"end_ts":1792027800000,"app":"Finder"}"#;
        let row_2 = r#"{"v":1,"t":"desktop_activity","kind":"terminal","method":"tmux","ts":1792027850000,"end_ts":1792027860000,"exe":"bash"}"#;
        write(&root, note_rel_1, &format!("{row_1}\n{{\n"));
        write(&root, note_rel_2, &format!("{row_2}\n"));

        // Conflicting shape.json does not change family or agent
        write(
            &root,
            "chronicle/20260910/desk/120000_60/shape.json",
            r#"{"120000_60_desktop_activity.jsonl":"Browser","120000_60_z1_desktop_activity.jsonl":"Activity"}"#,
        );

        let sources = capture_day_sources(&root, "20260910").expect("capture day sources");
        let act_chunks = sources
            .iter()
            .filter(|c| c.path.ends_with("_desktop_activity.jsonl"))
            .collect::<Vec<_>>();
        assert_eq!(act_chunks.len(), 2);
        assert_eq!(act_chunks[0].occurrence_time_ms, Some(1792027800000));
        assert_eq!(act_chunks[0].agent, "desktop_activity");
        assert!(act_chunks[0].text.contains("Finder"));

        assert_eq!(act_chunks[1].occurrence_time_ms, Some(1792027850000));
        assert_eq!(act_chunks[1].agent, "desktop_activity");
        assert!(act_chunks[1].text.contains("bash"));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn daily_evidence_pass_matches_uncached_and_invalidates_changed_facet_files() {
        let root = shared_day("daily-evidence-pass-equiv");
        write(
            &root,
            "facets/work/entities/20260908.jsonl",
            "{\"name\":\"Alpha\"}\n",
        );
        write(
            &root,
            "facets/work/entities/20260909.jsonl",
            "{\"name\":\"Beta\"}\n",
        );
        write(
            &root,
            "facets/work/activities/20260910.jsonl",
            "{\"id\":\"a1\",\"source\":\"observed\",\"summary\":\"Review\"}\n",
        );
        write(
            &root,
            "facets/work/activities/20260911.jsonl",
            "{\"id\":\"a2\",\"source\":\"observed\",\"summary\":\"Follow up\"}\n",
        );
        write(
            &root,
            "chronicle/20260911/100000_60/_transcript.md",
            "# Day two\n\nSome speech.",
        );
        write(
            &root,
            "config/journal.json",
            r#"{"providers":{"active":{"provider":"test","model":"m1"}},"daily_inputs":{"location":{"location-words-1":"20260911"}}}"#,
        );

        let pass = DailyEvidencePass::load_in(&root, solstone_core_cli_copy::ENGLISH);
        let check_all = |day: &str| {
            let mut cache = DayProjectionCache::new(&root, day);
            for (name, facet) in [
                ("morning_briefing", None),
                ("entities:entity_suggest", Some("work")),
                ("entities:entity_observer", Some("work")),
                ("entities:entities_review", Some("work")),
                ("experiences_detect_facet", Some("work")),
                ("experiences_detect", None),
            ] {
                let meta = unit_metadata(name);
                let got = compute_daily_evidence_in_pass(
                    &root,
                    day,
                    name,
                    &meta,
                    "prompt body",
                    facet,
                    None,
                    &mut cache,
                    Some(&pass),
                )
                .unwrap();
                let expected =
                    compute_daily_evidence(&root, day, name, &meta, "prompt body", facet, None)
                        .unwrap();
                assert_eq!(got.contract, expected.contract, "{day} {name}");
                assert_eq!(got.revision, expected.revision, "{day} {name}");
            }
        };

        check_all("20260910");
        check_all("20260911");

        // Mutate a cached facet file (changing length/content) and verify the pass
        // invalidates its stamped entry rather than serving stale evidence.
        write(
            &root,
            "facets/work/entities/20260909.jsonl",
            "{\"name\":\"Beta\"}\n{\"name\":\"Gamma\"}\n",
        );
        check_all("20260911");

        // A different prompt body for the same talent name on the same pass must
        // not reuse the prior contract digest.
        let meta = metadata_for("morning_briefing");
        let mut cache = DayProjectionCache::new(&root, "20260911");
        let got_alt = compute_daily_evidence_in_pass(
            &root,
            "20260911",
            "morning_briefing",
            &meta,
            "alternate prompt body",
            None,
            None,
            &mut cache,
            Some(&pass),
        )
        .unwrap();
        let expected_alt = compute_daily_evidence(
            &root,
            "20260911",
            "morning_briefing",
            &meta,
            "alternate prompt body",
            None,
            None,
        )
        .unwrap();
        assert_eq!(got_alt.contract, expected_alt.contract);
        assert_eq!(got_alt.revision, expected_alt.revision);

        fs::remove_dir_all(root).unwrap();
    }

    /// `work-home` comes before `work` by whole path and after it by folder
    /// name, so these two tell the orders apart.
    const WORK: &str = "facets/work/activities/20260910.jsonl";
    const WORK_HOME: &str = "facets/work-home/activities/20260910.jsonl";

    fn activity_row(title: &str) -> String {
        json!({"id":"meeting","source":"user","title":title,"start":"09:00:00"}).to_string()
    }

    fn two_facet_day(name: &str) -> PathBuf {
        let root = root(name);
        write(&root, "facets/work/facet.json", r#"{"title":"Work"}"#);
        write(&root, "facets/work-home/facet.json", r#"{"title":"Home"}"#);
        write(&root, WORK, &activity_row("Planning"));
        write(&root, WORK_HOME, &activity_row("Chores"));
        root
    }

    fn detect(
        root: &Path,
        facet: Option<&str>,
        pass: Option<&DailyEvidencePass>,
    ) -> Result<DailyEvidence, String> {
        let name = if facet.is_some() {
            "experiences_detect_facet"
        } else {
            "experiences_detect"
        };
        compute_daily_evidence_in_pass(
            root,
            DAY,
            name,
            &unit_metadata(name),
            "prompt",
            facet,
            None,
            &mut DayProjectionCache::new(root, DAY),
            pass,
        )
    }

    fn source_field(evidence: &DailyEvidence, field: &str) -> Vec<String> {
        evidence.evidence["sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|source| source[field].as_str().unwrap().to_owned())
            .collect()
    }

    /// The run that saves a receipt reads without a pass and coverage reads
    /// with one. If their revisions differ, a finished day is owed forever.
    /// The literal is saved in owners' journals, as the golden revision is.
    #[test]
    fn a_unit_over_every_facet_has_one_revision_with_and_without_the_pass() {
        let root = two_facet_day("daily-two-facets");
        let pass = DailyEvidencePass::load_in(&root, solstone_core_cli_copy::ENGLISH);
        let agreed = |step: &str| {
            let alone = detect(&root, None, None).unwrap();
            for read in ["first", "cached"] {
                let shared = detect(&root, None, Some(&pass)).unwrap();
                assert_eq!(shared.evidence, alone.evidence, "{step} {read}");
                assert_eq!(shared.contract, alone.contract, "{step} {read}");
                assert_eq!(shared.revision, alone.revision, "{step} {read}");
            }
            alone
        };
        let original = agreed("original");
        assert_eq!(source_field(&original, "path"), [WORK_HOME, WORK]);
        assert_eq!(
            original.revision,
            "c9647a202d48dc64d76839e378d551d1aefc3d7eadca432449983d05a22b4ad8"
        );

        write(&root, WORK, &activity_row("Planning, moved"));
        let work_changed = agreed("work changed");
        assert_ne!(work_changed.revision, original.revision);
        write(&root, WORK_HOME, &activity_row("Chores, moved"));
        let both_changed = agreed("both changed");
        assert_ne!(both_changed.revision, original.revision);
        assert_ne!(both_changed.revision, work_changed.revision);
        write(&root, WORK, &activity_row("Planning"));
        write(&root, WORK_HOME, &activity_row("Chores"));
        assert_eq!(agreed("put back").revision, original.revision);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_pass_reads_an_unchanged_facet_file_once() {
        let root = two_facet_day("daily-two-facets-cached");
        let pass = DailyEvidencePass::load_in(&root, solstone_core_cli_copy::ENGLISH);
        detect(&root, None, Some(&pass)).unwrap();
        for held in pass.facet_files.lock().unwrap().values_mut() {
            held.as_mut().unwrap()[0].content_digest = "held".to_owned();
        }
        let again = detect(&root, None, Some(&pass)).unwrap();
        assert_eq!(source_field(&again, "content_digest"), ["held", "held"]);
        let fresh = detect(&root, None, None).unwrap();
        assert!(!source_field(&fresh, "content_digest").contains(&"held".to_owned()));
        write(&root, WORK, &activity_row("Planning, moved"));
        let changed = detect(&root, None, Some(&pass)).unwrap();
        let digests = source_field(&changed, "content_digest");
        assert_eq!(digests[0], "held");
        assert_ne!(digests[1], "held");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_missing_facet_file_is_skipped_and_a_damaged_one_fails_only_its_readers() {
        let root = two_facet_day("daily-two-facets-damaged");
        let pass = DailyEvidencePass::load_in(&root, solstone_core_cli_copy::ENGLISH);
        for pass in [None, Some(&pass)] {
            let only = detect(&root, Some("work"), pass).unwrap();
            assert_eq!(source_field(&only, "path"), [WORK]);
        }
        fs::remove_file(root.join(WORK)).unwrap();
        for pass in [None, Some(&pass)] {
            let rest = detect(&root, None, pass).unwrap();
            assert_eq!(source_field(&rest, "path"), [WORK_HOME]);
        }
        write(&root, WORK, "{not json");
        write(&root, WORK_HOME, "{not json either");
        let alone = detect(&root, None, None).unwrap_err();
        assert!(alone.contains("work-home"), "{alone}");
        // The second read is the held failure.
        for _ in 0..2 {
            assert_eq!(detect(&root, None, Some(&pass)).unwrap_err(), alone);
        }
        write(&root, WORK, &activity_row("Planning"));
        for pass in [None, Some(&pass)] {
            assert!(detect(&root, None, pass).is_err());
            assert!(detect(&root, Some("work"), pass).is_ok());
        }
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
#[test]
fn retry_maintenance_fingerprint_ignores_midnight_without_new_sources() {
    let evidence = |anchor: &str, windows: Value| DailyEvidence {
        revision: "unused".into(),
        contract: "contract".into(),
        evidence: json!({"anchor":anchor,"windows":windows}),
    };
    let before = evidence(
        "2026-01-01",
        json!({"20260101":[],"20251231":["120000_300"]}),
    );
    let after = evidence(
        "2026-01-02",
        json!({"20260102":[],"20260101":[],"20251231":["120000_300"]}),
    );
    assert_ne!(before.revision_under("same"), after.revision_under("same"));
    assert_eq!(
        before.retry_revision_under("same"),
        after.retry_revision_under("same")
    );
    let changed = evidence(
        "2026-01-02",
        json!({"20260102":["090000_300"],"20260101":[],"20251231":["120000_300"]}),
    );
    assert_ne!(
        before.retry_revision_under("same"),
        changed.retry_revision_under("same")
    );
}

#[cfg(test)]
#[test]
fn activity_media_fields_do_not_change_daily_evidence_digest() {
    let dir = tempfile::tempdir().unwrap().keep();
    let act_dir = dir.join("facets/work/activities");
    fs::create_dir_all(&act_dir).unwrap();
    let path = act_dir.join("20261115.jsonl");

    let base_row = json!({
        "id": "a1",
        "title": "design review",
        "stream": "watch",
        "segments": ["140000_600"]
    });
    let with_media = json!({
        "id": "a1",
        "title": "design review",
        "stream": "watch",
        "segments": ["140000_600"],
        "media": [{"ref": {"day": "20261115", "stream": "photos", "segment": "140500_1", "kind": "photo", "artifact_selector": "original.jpg"}, "relation": "artifact_shown"}],
        "media_corrections": [{"key": {"day": "20261115", "stream": "photos", "segment": "140600_1", "artifact_selector": "original.jpg"}, "action": "removed", "timestamp": "2026-11-15T15:00:00Z"}]
    });
    let changed_title = json!({
        "id": "a1",
        "title": "architecture review",
        "stream": "watch",
        "segments": ["140000_600"]
    });

    let base_text = format!("{}\n", base_row);
    let media_text = format!("{}\n", with_media);
    let title_text = format!("{}\n", changed_title);

    // source_content_digest path
    let d_base = source_content_digest(&path, &base_text).unwrap();
    let d_media = source_content_digest(&path, &media_text).unwrap();
    let d_title = source_content_digest(&path, &title_text).unwrap();
    assert_eq!(
        d_base, d_media,
        "media fields must leave source_content_digest byte-identical"
    );
    assert_ne!(
        d_base, d_title,
        "negative twin: title change must alter digest"
    );

    // Full project_sources_inner path
    let mut files = BTreeMap::new();
    files.insert(
        "facets/work/activities/20261115.jsonl".to_owned(),
        path.clone(),
    );
    fs::write(&path, &base_text).unwrap();
    let p_base = project_sources_inner(files.clone(), "en-US", true).unwrap();
    fs::write(&path, &media_text).unwrap();
    let p_media = project_sources_inner(files.clone(), "en-US", true).unwrap();
    fs::write(&path, &title_text).unwrap();
    let p_title = project_sources_inner(files, "en-US", true).unwrap();
    assert_eq!(
        p_base.sources, p_media.sources,
        "media fields must leave daily evidence projection unchanged"
    );
    assert_ne!(
        p_base.sources, p_title.sources,
        "negative twin: title change must alter daily evidence"
    );
    let _ = fs::remove_dir_all(&dir);
}
