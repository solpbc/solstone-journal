// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A structured Day One JSON export, with a source UUID independent of archive names.
mod archive;
mod index;
mod media;
use crate::evernote::copy::{FinishCounts, FinishDisplay};
use crate::journal_photo_title::{format_iso_day, sanitize_single_line};
use crate::note_transcript::PlannedFile;
pub use archive::claims_path;
use index::Result;
use jiff::{Timestamp, civil::Date, tz::TimeZone};
pub use media::Asset;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::obsidian::{
    NOTE_TRANSCRIPT_FILE, NoteEntry, render_edit_document, render_transcript_document,
};
use solstone_core_format::stored_markdown::{Document, Message};
use solstone_core_import::size::{BulkReviewWork, BulkSelection};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
pub const STREAM: &str = "import.day_one";

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn rich(v: &Value) -> Value {
    if let Some(raw) = v["richText"].as_str() {
        serde_json::from_str(raw).unwrap_or(Value::Null)
    } else {
        v["richText"].clone()
    }
}
fn rich_text_lines(v: &Value) -> String {
    let mut text = String::new();
    let r = rich(v);
    for b in r["contents"].as_array().into_iter().flatten() {
        if let Some(s) = b["text"].as_str() {
            text.push_str(s);
            text.push('\n');
        }
    }
    text
}
fn entry_photo_base_title(raw: &Value) -> Option<String> {
    if let Some(title) = raw["title"]
        .as_str()
        .and_then(crate::journal_photo_title::clean_explicit_title)
    {
        return Some(title);
    }
    if let Some(text) = raw["text"].as_str()
        && let Some(line) = crate::journal_photo_title::extract_prose_title(text, true)
    {
        return Some(line);
    }
    let rich_lines = rich_text_lines(raw);
    crate::journal_photo_title::extract_prose_title(&rich_lines, true)
}
/// The entry's own title, fit to name a note. Most exports carry none.
fn own_title(raw: &Value) -> Option<String> {
    let title = raw["title"].as_str()?;
    let title = title
        .trim_start_matches('#')
        .replace(['\r', '\n', '/', '\\'], " ");
    let title = title.trim();
    (!title.is_empty()).then(|| title.to_owned())
}
fn fallback_attachment_title_for_record(record: &Record) -> String {
    entry_photo_base_title(&record.raw).unwrap_or_else(|| {
        crate::journal_photo_title::untitled_photo_title(
            crate::journal_photo_title::day_one_source_key(),
            &format_iso_day(&record.day),
        )
    })
}
fn body(v: &Value) -> String {
    let mut text = v["text"].as_str().unwrap_or("").to_owned();
    if text.trim().is_empty() {
        let r = rich(v);
        for b in r["contents"].as_array().into_iter().flatten() {
            for embed in b["embeddedObjects"].as_array().into_iter().flatten() {
                if let Some(id) = embed["identifier"]
                    .as_str()
                    .filter(|s| s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
                {
                    text.push_str(&format!("![](dayone-moment://{id})\n"));
                }
            }
            if let Some(s) = b["text"].as_str() {
                if let Some(level) = b["attributes"]["line"]["header"]
                    .as_u64()
                    .filter(|n| (1..=6).contains(n))
                {
                    text.push_str(&"#".repeat(level as usize));
                    text.push(' ');
                }
                text.push_str(s);
                text.push('\n');
            }
        }
    }
    for &field in media::FIELDS {
        for asset in v[field].as_array().into_iter().flatten() {
            for key in ["caption", "transcript", "transcription"] {
                if let Some(words) = asset[key].as_str().filter(|s| !s.is_empty())
                    && !text.contains(words)
                {
                    text.push_str("\n\n");
                    text.push_str(words);
                }
            }
        }
    }
    for c in v["comments"].as_array().into_iter().flatten() {
        let author = c["author"]["name"]
            .as_str()
            .or(c["author"].as_str())
            .unwrap_or("");
        let stamp = c["creationDate"].as_str().unwrap_or("");
        let comment = c["text"].as_str().or(c["body"].as_str()).unwrap_or("");
        if !comment.is_empty() {
            text.push_str(&format!("\n\n{author} {stamp}\n{comment}"));
        }
    }
    text
}
fn record_dir(journal: &Path) -> PathBuf {
    journal.join("config/day-one-imports/entries")
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub uuid: String,
    pub day: String,
    pub segment: String,
    pub manifest: String,
    pub raw: Value,
    pub revision: Option<Timestamp>,
    pub instant: Timestamp,
    pub assets: Vec<Asset>,
    pub block: String,
}
impl Record {
    /// One receipt item per source entry, including entries sharing a segment.
    pub fn content_item(&self) -> Value {
        let words = body(&self.raw);
        let iso_day = format_iso_day(&self.day);
        let title = self.raw["title"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                words
                    .lines()
                    .find(|s| !s.trim().is_empty() && !s.starts_with("!["))
            })
            .unwrap_or(&iso_day);
        json!({"title":title.trim_start_matches('#').trim().chars().take(160).collect::<String>(),
            "date":self.day,"type":"note","source_id":self.uuid,
            "source_timestamp":self.instant,"preview":words.chars().take(200).collect::<String>(),
            "segments":[{"day":self.day,"key":self.segment,"stream":STREAM}]})
    }
}
pub struct Plan {
    pub projection: Value,
    pub notes: crate::apple_journal::Plan,
    pub updates: Vec<Record>,
    pub attachments: Vec<Asset>,
    pub counts: FinishCounts,
    pub gaps: Vec<String>,
}
#[derive(Default)]
struct Counts {
    missing: usize,
    damaged: usize,
    unsupported: usize,
    conflicts: usize,
    unidentified: usize,
    removed: usize,
    unplaced: u64,
    future: u64,
    matched: u64,
}
struct Candidate {
    uuid: String,
    stamp: Timestamp,
    manifest: String,
}

impl Plan {
    pub fn review_text(&self) -> String {
        use solstone_core_window_catalog::Value as Arg;
        let locale = solstone_core_cli_copy::cli_locale();
        let count = |field: &str, key: &str| {
            let n = self.projection[field].as_i64().unwrap_or(0);
            solstone_core_window_catalog::render(
                locale,
                key,
                &[
                    ("quantity", Arg::Cardinal(n)),
                    ("count", Arg::String(&n.to_string())),
                ],
            )
        };
        let mut lines = vec![
            count("entries", "journal.window.body.count.entry"),
            count("days", "journal.window.sources.selective.estimate.days"),
            if self.projection["estimated_thoughts"] == 0 {
                message("journal.window.import.bulk.thoughts.zero")
            } else {
                count(
                    "estimated_thoughts",
                    "journal.window.sources.selective.estimate.thoughts",
                )
            },
        ];
        lines.extend(self.gaps.iter().cloned());
        lines.join(" · ")
    }
}

pub fn message(key: &str) -> String {
    solstone_core_window_catalog::text(solstone_core_cli_copy::cli_locale(), key)
}
fn change_dates(selection: &BulkSelection) -> Result<(Option<Date>, Option<Date>)> {
    if selection.keys().any(|k| k != "from" && k != "through") {
        return Err("choose the dates again".into());
    }
    let date = |k| {
        selection
            .get(k)
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<Date>().map_err(|e| e.to_string()))
            .transpose()
    };
    let from = date("from")?;
    let through = date("through")?;
    if from.zip(through).is_some_and(|(f, t)| f > t) {
        return Err(message("journal.window.search.date.invalid"));
    }
    Ok((from, through))
}
fn note_path(journal: &Path, day: &str, segment: &str) -> PathBuf {
    journal
        .join("chronicle")
        .join(day)
        .join(STREAM)
        .join(segment)
        .join(NOTE_TRANSCRIPT_FILE)
}
fn read_record(journal: &Path, id: &str) -> Result<Option<Record>> {
    match fs::read(record_dir(journal).join(format!("{id}.json"))) {
        Ok(bytes) => {
            let r: Record = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            if r.uuid != id
                || r.day.len() != 8
                || !r.day.bytes().all(|b| b.is_ascii_digit())
                || solstone_core_format::segment::segment_parse(&r.segment).is_none()
            {
                return Err(message("journal.window.import.day.one.saved"));
            }
            Ok(Some(r))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
pub fn plan(
    journal: &Path,
    path: &Path,
    zone: &TimeZone,
    today: Date,
    selection: &BulkSelection,
) -> Result<Plan> {
    let (from, through) = change_dates(selection)?;
    let (mut zip, names) = archive::open(path)?;
    let paths = archive::assets(&names);
    let index = index::Index::build(&mut zip, &names)?;
    let mut counts = Counts {
        conflicts: index.conflicts,
        unidentified: index.unidentified,
        ..Default::default()
    };
    let held: BTreeSet<_> = solstone_core_trash::held_paths(journal)
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter_map(|s| {
            s.strip_prefix("config/day-one-imports/entries/")?
                .strip_suffix(".json")
                .map(str::to_owned)
        })
        .collect();
    let mut candidates = Vec::new();
    let mut st = index
        .conn
        .prepare("SELECT uuid,manifest,raw FROM entry WHERE conflict=0 ORDER BY uuid")
        .map_err(|e| e.to_string())?;
    let mut rows = st.query([]).map_err(|e| e.to_string())?;
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let uuid = row.get(0).map_err(|e| e.to_string())?;
        let manifest = row.get(1).map_err(|e| e.to_string())?;
        let raw: String = row.get(2).map_err(|e| e.to_string())?;
        let entry: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        let Some(stamp) = index::instant(&entry, "creationDate") else {
            counts.unplaced += 1;
            continue;
        };
        let date = stamp.to_zoned_datetime(zone.clone()).date();
        if date > today {
            counts.future += 1;
            continue;
        }
        if from.is_some_and(|f| date < f) || through.is_some_and(|t| date > t) {
            continue;
        }
        candidates.push((
            stamp,
            Candidate {
                uuid,
                stamp,
                manifest,
            },
        ));
    }
    let mut files = BTreeMap::<(String, String), String>::new();
    let mut updates = Vec::new();
    let mut assets = Vec::new();
    let mut cache = BTreeMap::new();
    let mut prior_digests = BTreeMap::new();
    // The identity index spills to disk. Bound the selected output retained
    // for publication as well, including previously written transcript blocks.
    let mut retained_bytes = 0_usize;
    const MAX_PLAN_BYTES: usize = 64 << 20;
    let mut edited = 0;
    let mut moved = BTreeSet::new();
    for window in crate::shared::window_by_offset(candidates, zone) {
        for (_, item) in window.items {
            if held.contains(&item.uuid) {
                counts.removed += 1;
                continue;
            }
            let json: String = index
                .conn
                .query_row("SELECT raw FROM entry WHERE uuid=?1", [&item.uuid], |row| {
                    row.get(0)
                })
                .map_err(|e| e.to_string())?;
            let raw: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
            let old = read_record(journal, &item.uuid)?;
            let revision = index::instant(&raw, "modifiedDate");
            if let Some(prev) = &old {
                let path = note_path(journal, &prev.day, &prev.segment);
                if !path.is_file()
                    || solstone_core_segment::owner_deletion_state(path.parent().unwrap())
                        .map_err(|e| e.to_string())?
                        != solstone_core_segment::OwnerDeletionState::Live
                {
                    counts.removed += 1;
                    continue;
                }
                if prev.raw != raw && revision.zip(prev.revision).is_some_and(|(n, p)| n < p) {
                    counts.matched += 1;
                    continue;
                }
                if prev.raw != raw
                    && (revision.is_none() || prev.revision.is_none() || revision == prev.revision)
                {
                    counts.conflicts += 1;
                    continue;
                }
            }
            let entry_base_title = entry_photo_base_title(&raw);
            let entry_iso_date = item
                .stamp
                .to_zoned_datetime(zone.clone())
                .strftime("%Y-%m-%d")
                .to_string();
            let verified = media::inspect(
                &mut zip,
                &paths,
                &mut cache,
                &item.manifest,
                &raw,
                item.stamp,
                entry_base_title.as_deref(),
                &entry_iso_date,
            );
            counts.missing += verified.missing;
            counts.damaged += verified.damaged;
            counts.unsupported += verified.unsupported;
            let previous_assets = old
                .as_ref()
                .map(|v| v.assets.as_slice())
                .unwrap_or_default();
            let arriving: Vec<_> = verified
                .assets
                .into_iter()
                .filter(|asset| {
                    !previous_assets.iter().any(|prior| {
                        prior.id == asset.id
                            && prior.sha256 == asset.sha256
                            && prior.stamp == asset.stamp
                    })
                })
                .collect();
            if old.as_ref().is_some_and(|p| p.raw == raw) && arriving.is_empty() {
                counts.matched += 1;
                continue;
            }
            retained_bytes = retained_bytes
                .saturating_add(json.len())
                .saturating_add(old.as_ref().map_or(0, |p| p.block.len()));
            if retained_bytes > MAX_PLAN_BYTES {
                return Err(message("journal.window.import.day.one.size"));
            }
            let (day, segment) = old
                .as_ref()
                .filter(|p| p.instant == item.stamp)
                .map(|p| (p.day.clone(), p.segment.clone()))
                .unwrap_or_else(|| (window.day.clone(), window.segment_key.clone()));
            let marker = format!("<!-- Day One {} -->", item.uuid);
            let finish_marker =
                format!("<!-- /Day One {} {} -->", item.uuid, hash(json.as_bytes()));
            // Recovery also covers a revision whose transcript landed before
            // its private identity record. A missing original on its own is
            // ambiguous and must preserve any writing the owner changed.
            if let Some(prev) = &old {
                let existing = fs::read_to_string(note_path(journal, &prev.day, &prev.segment))
                    .map_err(|e| e.to_string())?;
                if !existing.contains(&prev.block) {
                    let destination = note_path(journal, &day, &segment);
                    let published = match fs::read_to_string(destination) {
                        Ok(s) => s,
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
                        Err(e) => return Err(e.to_string()),
                    };
                    if prev.raw == raw
                        || !published
                            .split_once(&marker)
                            .is_some_and(|(_, rest)| rest.contains(&finish_marker))
                    {
                        counts.conflicts += 1;
                        continue;
                    }
                }
            }
            if let Some(prev) = &old
                && prev.day != day
            {
                moved.insert(format!("{} → {}", prev.day, day));
            }
            let mut all_assets = previous_assets.to_vec();
            all_assets.extend(arriving.iter().cloned());

            let key = (day.clone(), segment.clone());
            let get_file = |key: &(String, String)| -> Result<String> {
                match fs::read_to_string(note_path(journal, &key.0, &key.1)) {
                    Ok(s) => Ok(s),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
                    Err(e) => Err(e.to_string()),
                }
            };
            let original = body(&raw);
            // An untitled entry is filed under its day. Search repeats a note's
            // heading above its words, so the source's name stays out of it.
            let title = own_title(&raw).unwrap_or_else(|| format_iso_day(&day));
            let author = raw["author"]["name"]
                .as_str()
                .or(raw["author"].as_str())
                .map(sanitize_single_line)
                .filter(|author| !author.is_empty());
            let note = render_transcript_document(&[NoteEntry {
                path: format!("{title}.md"),
                status: author.map(Document::plain),
                body: Document::plain(original.clone()),
            }])
            .into_text();
            let mut block = note;
            if let Some(prev) = &old {
                edited += 1;
                block = prev
                    .block
                    .rsplit_once("\n<!-- /Day One ")
                    .map_or(prev.block.as_str(), |(words, _)| words)
                    .to_owned();
                if prev.day != day {
                    let heading = |day: &str| {
                        let day = format_iso_day(day);
                        format!("## {day}\nSource: {day}.md\n")
                    };
                    block = block.replacen(&heading(&prev.day), &heading(&day), 1);
                }
                if let Some(diff) = render_edit_document(&body(&prev.raw), &original) {
                    let mut label = Document::default();
                    label.push_message(Message::NoteEdited);
                    block.push_str("\n\n");
                    block.push_str(&label);
                    block.push('\n');
                    block.push_str(&diff);
                }
                let prior = (prev.day.clone(), prev.segment.clone());
                if !files.contains_key(&prior) {
                    let text = get_file(&prior)?;
                    prior_digests.insert(prior.clone(), hash(text.as_bytes()));
                    files.insert(prior.clone(), text);
                }
                let text = files.get_mut(&prior).unwrap();
                if let Some(offset) = text.find(&prev.block) {
                    text.replace_range(offset..offset + prev.block.len(), "");
                }
            }
            if !files.contains_key(&key) {
                let text = get_file(&key)?;
                prior_digests.insert(key.clone(), hash(text.as_bytes()));
                files.insert(key.clone(), text);
            }
            let text = files.get_mut(&key).unwrap();
            // A completed note write can outlive an interrupted publication.
            // Its closing marker binds the original input, so retry preserves
            // the exact existing block, including resolved attachment links.
            if !block.starts_with(&marker) {
                block = format!("{marker}\n{block}");
            }
            block.push('\n');
            block.push_str(&finish_marker);
            if let Some(start) = text.find(&marker) {
                let current = &text[start..];
                if let Some(end) = current.find(&finish_marker) {
                    block = current[..end + finish_marker.len()].to_owned();
                } else {
                    return Err(message("journal.window.import.day.one.conflicts"));
                }
            } else {
                if !text.is_empty() {
                    text.push_str("\n\n");
                }
                text.push_str(&block);
            }
            assets.extend(arriving);
            updates.push(Record {
                uuid: item.uuid,
                day,
                segment,
                manifest: item.manifest,
                raw,
                revision,
                instant: item.stamp,
                assets: all_assets,
                block,
            });
        }
    }
    // References retain their own moment IDs. The producer processes each
    // combination of content, source instant and media kind only once.
    let mut unique = BTreeMap::new();
    for a in assets {
        unique.entry(a.placement_key()).or_insert(a);
    }
    if !unique.is_empty() && record_dir(journal).is_dir() {
        for entry in fs::read_dir(record_dir(journal)).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            #[derive(Deserialize)]
            struct SavedMedia {
                assets: Vec<Asset>,
            }
            let previous: SavedMedia =
                serde_json::from_reader(fs::File::open(path).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            for prior in previous.assets {
                if !prior.placements.is_empty()
                    && let Some(new) = unique.get_mut(&prior.placement_key())
                {
                    new.placements = prior.placements;
                }
            }
        }
        for record in &mut updates {
            for a in &mut record.assets {
                if let Some(known) = unique.get(&a.placement_key()) {
                    a.placements.clone_from(&known.placements);
                }
            }
        }
    }
    let assets: Vec<_> = unique
        .into_values()
        .filter(|a| a.placements.is_empty())
        .collect();
    let mut days: BTreeSet<_> = files.keys().map(|(day, _)| day.clone()).collect();
    days.extend(assets.iter().map(|a| {
        a.stamp
            .to_zoned_datetime(zone.clone())
            .strftime("%Y%m%d")
            .to_string()
    }));
    let entries = updates.len();
    let skipped = counts.matched as usize
        + counts.removed
        + counts.conflicts
        + counts.unidentified
        + counts.unplaced as usize
        + counts.future as usize;
    let count = FinishCounts {
        new_count: entries as u64 - edited,
        changed: edited,
        matched: counts.matched,
        undated: counts.unplaced,
        future: counts.future,
        attachments: assets.len() as u64,
        ended_early: false,
    };
    let summary = count.render(solstone_core_cli_copy::cli_locale());
    let finish_display = serde_json::to_vec(&FinishDisplay::new(count.clone(), &summary)).ok();
    let mut lines: Vec<_> = moved.into_iter().collect();
    for (n, label) in [
        (
            paths
                .iter()
                .filter(|(md5, _)| !index.referenced.contains(*md5))
                .map(|(_, members)| members.len())
                .sum(),
            "journal.window.import.day.one.unlinked",
        ),
        (counts.missing, "journal.window.import.day.one.missing"),
        (counts.damaged, "journal.window.import.day.one.damaged"),
        (
            counts.unsupported,
            "journal.window.import.day.one.unsupported",
        ),
        (counts.conflicts, "journal.window.import.day.one.conflicts"),
        (
            counts.unidentified,
            "journal.window.import.day.one.identity",
        ),
        (counts.removed, "journal.window.import.day.one.removed"),
        (
            counts.unplaced as usize,
            "journal.window.import.day.one.unplaced",
        ),
        (
            counts.future as usize,
            "journal.window.import.day.one.future",
        ),
        (
            counts.matched as usize,
            "journal.window.import.day.one.matched",
        ),
    ] {
        if n > 0 {
            lines.push(format!("{} · {n}", message(label)));
        }
    }
    let work = BulkReviewWork {
        changed_segments: files.len(),
        attachment_thoughts: assets.len(),
    };
    let prior: Vec<_> = prior_digests.into_iter().collect();
    let digest = hash(
        &serde_json::to_vec(&(selection, &updates, prior, zone.iana_name()))
            .map_err(|e| e.to_string())?,
    );
    let keep_original = path
        .strip_prefix(journal.join("imports"))
        .ok()
        .and_then(|p| p.components().next())
        .and_then(|c| c.as_os_str().to_str())
        .and_then(|id| solstone_core_import::read_import_metadata(journal, id).ok())
        .and_then(|m| m.get("bulk_keep_original").and_then(Value::as_bool))
        .unwrap_or(false);
    let projection = json!({"schema":"solstone.import.size.v1","ready":entries>0 || keep_original,"nothing_new":entries==0 && assets.is_empty() && !keep_original,"recordings":files.len(),"entries":entries,"days":days.len(),"skipped":skipped,
        "other_units":null,"estimated_thoughts":work.estimated_thoughts(),"plan_digest":digest,"review_lines":lines,
        "bulk_choices":[{"key":"from","type":"date","label":message("journal.window.search.date.from"),"selected":selection.get("from").cloned().unwrap_or_default()},
            {"key":"through","type":"date","label":message("journal.window.search.date.through"),"selected":selection.get("through").cloned().unwrap_or_default()}]});
    let files = files
        .into_iter()
        .map(|((day, segment), contents)| PlannedFile {
            day,
            segment,
            contents,
            units: 1,
            display_receipt: None,
        })
        .collect();
    Ok(Plan {
        projection,
        notes: crate::apple_journal::Plan {
            refusal: None,
            summary,
            finish_display,
            files,
            images: Vec::new(),
            audio: Vec::new(),
            entries: entries as u64,
            matched: counts.matched,
            skipped,
            heic_skipped: 0,
            updates: vec![],
            counts: None,
        },
        updates,
        attachments: assets,
        counts: count,
        gaps: lines,
    })
}

/// Resolve each entry's exported moment references to the recordings that
/// actually landed. Keep the original structured entry in its private record.
pub fn link_recordings(records: &mut [Record], files: &mut [PlannedFile]) {
    let mut contents: BTreeMap<_, _> = files
        .iter_mut()
        .map(|file| {
            (
                (file.day.as_str(), file.segment.as_str()),
                &mut file.contents,
            )
        })
        .collect();
    for record in records {
        let before = record.block.clone();
        for a in &record.assets {
            for placement in &a.placements {
                let link = format!(
                    "/app/transcripts/{}?stream={}#{}/transcript",
                    placement.day, placement.stream, placement.segment
                );
                // Every kind is labelled by its entry, never by the export's
                // generated member name. A record saved before attachments
                // carried titles takes the entry-derived title.
                let fallback_label;
                let raw_label = if let Some(title) =
                    a.title.as_deref().map(str::trim).filter(|s| !s.is_empty())
                {
                    title
                } else {
                    fallback_label = fallback_attachment_title_for_record(record);
                    &fallback_label
                };
                let label = raw_label.replace(['[', ']', '\n', '\r'], " ");
                let markdown = format!("[{label}]({link})");
                let inline = format!("![](dayone-moment://{})", a.id);
                if record.block.contains(&inline) {
                    record.block = record.block.replace(&inline, &markdown);
                } else {
                    let destination = format!("(dayone-moment://{})", a.id);
                    if record.block.contains(&destination) {
                        record.block = record.block.replace(&destination, &format!("({link})"));
                    } else if !record.block.contains(&link) {
                        let end = record
                            .block
                            .rfind("\n<!-- /Day One ")
                            .unwrap_or(record.block.len());
                        record.block.insert_str(end, &format!("\n\n{markdown}"));
                    }
                }
            }
        }
        if record.block != before
            && let Some(file) = contents.get_mut(&(record.day.as_str(), record.segment.as_str()))
            && let Some(start) = file.find(&before)
        {
            file.replace_range(start..start + before.len(), &record.block);
        }
    }
}

pub fn commit(
    journal: &Path,
    records: &[Record],
) -> std::result::Result<(), solstone_core_journal_io::AtomicWriteError> {
    use solstone_core_journal_io::AtomicWriteError;
    if records.is_empty() {
        return Ok(());
    }
    let root = record_dir(journal);
    solstone_core_journal_io::create_directory_with_mode(&root, 0o700).map_err(|e| {
        AtomicWriteError::Io {
            path: root.clone(),
            source: std::io::Error::other(e),
        }
    })?;
    for record in records {
        let path = root.join(format!("{}.json", record.uuid));
        let bytes = serde_json::to_vec(record).map_err(|e| AtomicWriteError::Io {
            path: path.clone(),
            source: e.into(),
        })?;
        atomic_replace(&path, &bytes, AtomicWriteOptions { mode: Some(0o600) })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;

pub struct MediaReader(archive::Archive);
impl MediaReader {
    pub fn open(path: &Path) -> Result<Self> {
        archive::open(path).map(|(zip, _)| Self(zip))
    }
    pub fn read(&mut self, asset: &Asset) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        let digest = archive::verified_media(
            &mut self.0,
            &asset.member,
            &asset.md5,
            media::MAX_MEDIA,
            &mut bytes,
        )?;
        if digest != asset.sha256 {
            return Err(message("journal.window.import.day.one.verify"));
        }
        Ok(bytes)
    }
}
