// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::obsidian::{NOTE_TRANSCRIPT_FILE, NoteEntry, render_transcript_document};
use solstone_core_format::stored_markdown::Document;

use super::keep::{self, Note};
use super::plan::{PlannedAsset, ProductPlan, live_records};
use super::{Archive, invalid};
use crate::save::SegmentFile;
use crate::shared;

pub const SOURCE: &str = "google_keep";
pub const STREAM: &str = "import.google_keep";
type Selection = BTreeMap<String, String>;

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Record {
    key: String,
    shape: String,
    at_us: i64,
    slots: BTreeMap<String, String>,
    occurrence: usize,
    identity: String,
    title: String,
    created_us: Option<i64>,
    edited_us: Option<i64>,
    day: String,
    segment: String,
    assets: BTreeSet<String>,
    originals: BTreeSet<String>,
}

pub fn copy(key: &str) -> String {
    solstone_core_cli_copy::text(&format!(
        "journal.cli.importer.keep.{}",
        key.replace('_', ".")
    ))
}
pub fn detail(key: &str, value: &str) -> String {
    solstone_core_cli_copy::strings(
        &format!("journal.cli.importer.keep.{}", key.replace('_', ".")),
        [("value", value)],
    )
}
pub fn sample(names: &[String]) -> String {
    let excerpt = names
        .iter()
        .take(12)
        .map(|n| n.chars().take(120).collect::<String>())
        .collect::<Vec<_>>()
        .join(", ");
    if names.len() > 12 {
        format!("{excerpt} … ({})", names.len())
    } else {
        excerpt
    }
}

pub fn yes_no(
    plan: &mut ProductPlan,
    selection: &Selection,
    key: &str,
    default: bool,
) -> io::Result<bool> {
    let selected = match selection.get(key).map(String::as_str) {
        Some("yes") => true,
        Some("no") => false,
        None => default,
        Some(_) => return Err(invalid("invalid Takeout selection")),
    };
    plan.choices.push(json!({"key":key,"label":copy(key),
        "options":[{"value":"yes","label":copy("yes")},{"value":"no","label":copy("no")}],
        "selected":if selected {"yes"} else {"no"}}));
    Ok(selected)
}
fn present(journal: &Path, record: &Record) -> io::Result<bool> {
    if !solstone_core_format::segment::is_date_key(&record.day)
        || solstone_core_format::segment::segment_key(&record.segment).as_ref()
            != Some(&record.segment)
    {
        return Err(invalid("invalid Keep receipt coordinate"));
    }
    let path = journal
        .join("chronicle")
        .join(&record.day)
        .join(STREAM)
        .join(&record.segment);
    Ok(path.join(NOTE_TRANSCRIPT_FILE).try_exists()?
        && !solstone_core_segment::owner_deleted(&path).map_err(io::Error::other)?)
}
fn live(journal: &Path) -> io::Result<BTreeMap<(String, usize), Record>> {
    let mut out = BTreeMap::<(String, usize), Record>::new();
    for raw in live_records(journal, SOURCE)? {
        let record: Record = serde_json::from_value(raw)?;
        if !present(journal, &record)? {
            continue;
        }
        let prior = out
            .entry((record.key.clone(), record.occurrence))
            .or_insert_with(|| record.clone());
        prior.slots.extend(record.slots);
        prior.assets.extend(record.assets);
        prior.originals.extend(record.originals);
    }
    let media = super::plan::live_media(journal, SOURCE)?;
    for record in out.values_mut() {
        record
            .assets
            .retain(|digest| media.processed.contains(&(record.at_us, digest.clone())));
        record
            .originals
            .retain(|digest| media.originals.contains(digest));
    }
    Ok(out)
}

pub(crate) fn placement(
    journal: &Path,
    stream: &str,
    day: &str,
    proposed: &str,
    reserved: &mut BTreeSet<(String, String)>,
) -> io::Result<String> {
    let (start, duration) = proposed
        .split_once('_')
        .ok_or_else(|| invalid("invalid segment"))?;
    let mut duration: u32 = duration
        .parse()
        .map_err(|_| invalid("invalid segment duration"))?;
    let parent = journal.join("chronicle").join(day).join(stream);
    loop {
        let key = format!("{start}_{duration}");
        if !reserved.contains(&(day.to_owned(), key.clone())) && !parent.join(&key).try_exists()? {
            reserved.insert((day.to_owned(), key.clone()));
            return Ok(key);
        }
        duration = duration
            .checked_add(1)
            .ok_or_else(|| invalid("no free segment coordinate"))?;
    }
}

fn choose_identity<'a>(
    note: &Note,
    occurrence: usize,
    prior: impl Iterator<Item = &'a Record>,
    selection: &Selection,
    plan: &mut ProductPlan,
) -> io::Result<(String, Timestamp)> {
    let title = note.fields["title"].as_str().unwrap_or("");
    let created = note.created.map(|t| t.as_microsecond());
    let at = note
        .created
        .or(note.edited)
        .ok_or_else(|| invalid("missing note date"))?;
    let fresh = format!("{:x}", Sha256::digest(format!("{}:{occurrence}", note.key)));
    let Some(edit) = note.edited else {
        return Ok((fresh, at));
    };
    let mut matches = BTreeMap::new();
    for other in prior {
        if (created.is_some() && created == other.created_us
            || !title.is_empty() && title == other.title)
            && other.key != note.key
            && other.edited_us.is_none_or(|us| us <= edit.as_microsecond())
        {
            matches.insert(other.identity.clone(), other);
            if matches.len() > 32 {
                return Ok((fresh, at));
            }
        }
    }
    if matches.is_empty() {
        return Ok((fresh, at));
    }
    let key = format!("match_{fresh}");
    let selected = selection.get(&key).map_or("separate", String::as_str);
    let mut options = vec![json!({"value":"separate","label":copy("separate")})];
    for (id, other) in &matches {
        let label = detail(
            "revision_of",
            &format!(
                "{} · {} · {}",
                other.title,
                other.day,
                &id[..8.min(id.len())]
            ),
        );
        options.push(json!({"value":id,"label":label}));
    }
    plan.choices.push(
        json!({"key":key,"label":detail("match",&note.file),"options":options,"selected":selected}),
    );
    if selected == "separate" {
        Ok((fresh, at))
    } else if matches.contains_key(selected) {
        Ok((selected.to_owned(), edit))
    } else {
        Err(invalid("unknown Keep note match"))
    }
}

fn include_assets(
    note: &Note,
    at: Timestamp,
    record: &mut Record,
    originals: bool,
    plan: &mut ProductPlan,
) {
    for asset in &note.attachments {
        let process = record.assets.insert(asset.digest.clone());
        let retain = originals && record.originals.insert(asset.digest.clone());
        if process || retain {
            plan.assets.push(PlannedAsset {
                member: asset.member.clone(),
                file_name: asset.file_name.clone(),
                digest: asset.digest.clone(),
                at,
                media: asset.media,
                keep_original: retain,
                process,
            });
        }
    }
}

pub fn plan(
    archive: &mut Archive,
    journal: &Path,
    selection: &Selection,
    zone: &TimeZone,
    today: Date,
) -> io::Result<ProductPlan> {
    let allowed = |flag: &str| selection.get(flag).map_or(flag != "trash", |s| s == "yes");
    let mut export = keep::read_selected(archive, |fields| {
        (allowed("archived") || fields["isArchived"] != true)
            && (allowed("trash") || fields["isTrashed"] != true)
    })?;
    let mut plan = ProductPlan::new(SOURCE);
    let previous = live(journal)?;
    let mut latest = BTreeMap::new();
    for record in previous.values() {
        let current = latest.entry(&record.identity).or_insert(record);
        if record.edited_us > current.edited_us {
            *current = record;
        }
    }
    let mut by_title: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    let mut by_created: BTreeMap<i64, Vec<&Record>> = BTreeMap::new();
    for prior in latest.into_values() {
        if !prior.title.is_empty() {
            by_title.entry(&prior.title).or_default().push(prior);
        }
        if let Some(us) = prior.created_us {
            by_created.entry(us).or_default().push(prior);
        }
    }
    let mut survivors: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
    let mut next = BTreeMap::<String, usize>::new();
    for record in previous.values() {
        survivors.entry(&record.shape).or_default().push(record);
        let n = next.entry(record.key.clone()).or_default();
        *n = (*n).max(record.occurrence.saturating_add(1));
    }
    let archived = export.notes.iter().any(|n| n.fields["isArchived"] == true);
    let trash = export.notes.iter().any(|n| n.fields["isTrashed"] == true);
    let media = export.notes.iter().any(|n| !n.attachments.is_empty());
    let include_archived = !archived || yes_no(&mut plan, selection, "archived", true)?;
    let include_trash = !trash || yes_no(&mut plan, selection, "trash", false)?;
    let originals = media && yes_no(&mut plan, selection, "keep_attachments", false)?;
    if media {
        plan.lines.push(copy("retention"));
    }
    let mut unknown = BTreeSet::new();
    let mut writes = Vec::new();
    let mut records = Vec::new();
    for mut note in export.notes {
        if (!include_archived && note.fields["isArchived"] == true)
            || (!include_trash && note.fields["isTrashed"] == true)
        {
            continue;
        }
        if let Some(fields) = note.fields.as_object() {
            for key in fields.keys().filter(|key| {
                !matches!(
                    key.as_str(),
                    "title"
                        | "textContent"
                        | "textContentHtml"
                        | "color"
                        | "isTrashed"
                        | "isArchived"
                        | "isPinned"
                        | "createdTimestampUsec"
                        | "userEditedTimestampUsec"
                        | "listContent"
                        | "attachments"
                        | "labels"
                        | "annotations"
                        | "collaborators"
                        | "sharees"
                        | "taskAssist"
                )
            }) {
                unknown.insert(key.clone());
            }
        }
        export.omissions.append(&mut note.omissions);
        let usable = |at: &Timestamp| at.to_zoned_datetime(zone.clone()).date() <= today;
        note.created = note.created.filter(usable);
        note.edited = note.edited.filter(usable);
        if note.created.or(note.edited).is_none() {
            export.omissions.push(note.file);
            continue;
        };
        let slots: BTreeMap<_, _> = note
            .attachments
            .iter()
            .map(|a| (a.file_name.clone(), a.digest.clone()))
            .collect();
        let shape = note.key.clone();
        let matched = survivors.get_mut(shape.as_str()).and_then(|list| {
            let i = list.iter().position(|r| {
                slots
                    .iter()
                    .all(|(name, digest)| r.slots.get(name).is_none_or(|old| old == digest))
            })?;
            Some(list.swap_remove(i))
        });
        if let Some(previous) = matched {
            let mut record = previous.clone();
            record.slots.extend(slots);
            let placed = Timestamp::from_microsecond(record.at_us).map_err(io::Error::other)?;
            include_assets(&note, placed, &mut record, originals, &mut plan);
            if record.assets != previous.assets
                || record.originals != previous.originals
                || record.slots != previous.slots
            {
                records.push(serde_json::to_value(record)?);
            }
            plan.skipped += 1;
            continue;
        }
        note.key = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&(&shape, &slots))?)
        );
        let n = next.entry(note.key.clone()).or_default();
        let occurrence = *n;
        *n += 1;
        let title = note.fields["title"].as_str().unwrap_or_default();
        let by_time = note
            .created
            .and_then(|t| by_created.get(&t.as_microsecond()))
            .into_iter()
            .flatten()
            .copied();
        let by_name = by_title.get(title).into_iter().flatten().copied();
        let (identity, at) = choose_identity(
            &note,
            occurrence,
            by_time.chain(by_name),
            selection,
            &mut plan,
        )?;
        let mut record = Record {
            key: note.key.clone(),
            shape,
            slots,
            at_us: at.as_microsecond(),
            occurrence,
            identity,
            title: note.fields["title"].as_str().unwrap_or("").to_owned(),
            created_us: note.created.map(|t| t.as_microsecond()),
            edited_us: note.edited.map(|t| t.as_microsecond()),
            day: String::new(),
            segment: String::new(),
            assets: BTreeSet::new(),
            originals: BTreeSet::new(),
        };
        include_assets(&note, at, &mut record, originals, &mut plan);
        writes.push((at, (note, record)));
    }
    let mut reserved = BTreeSet::new();
    for window in shared::window(writes, zone) {
        let segment = placement(
            journal,
            STREAM,
            &window.day,
            &window.segment_key,
            &mut reserved,
        )?;
        let mut notes = Vec::new();
        for (at, (note, mut record)) in window.items {
            let title = if record.title.is_empty() {
                copy("untitled")
            } else {
                record.title.clone()
            };
            let path = format!("Keep/{}.md", title.replace('/', "∕"));
            let mut body = note.body;
            if let Some(labels) = note.fields["labels"].as_array() {
                let labels = labels
                    .iter()
                    .filter_map(|label| label["name"].as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                if !labels.is_empty() {
                    body.push_str("\n\n");
                    body.push_str(&labels);
                }
            }
            // The complete source fields (including collaborative attribution and task
            // references) stay with their occurrence in the browsable import manifest.
            plan.items.push(json!({"id":format!("{}-{}",record.key,record.occurrence),"identity":record.identity,"body":body,"title":title,"date":window.day,"type":"note","preview":body.chars().take(200).collect::<String>(),
                "segments":[{"day":window.day,"key":segment,"stream":STREAM}],"source_us":at.as_microsecond(),
                "keep":note.fields,"attachments":note.attachments.iter().map(|a|(&a.file_name,&a.digest)).collect::<Vec<_>>() }));
            notes.push(NoteEntry {
                path,
                status: None,
                body: Document::plain(body),
            });
            record.day.clone_from(&window.day);
            record.segment.clone_from(&segment);
            records.push(serde_json::to_value(record)?);
        }
        let units = notes.len() as u64;
        let doc = render_transcript_document(&notes);
        let receipt = doc.display_receipt_bytes().map_err(io::Error::other)?;
        plan.files.push(SegmentFile {
            day: window.day,
            segment,
            name: NOTE_TRANSCRIPT_FILE.to_owned(),
            contents: doc.into_text(),
            units,
            calendar: false,
            display_receipt: receipt,
        });
    }
    plan.metadata =
        json!({"labels":export.labels,"omissions":export.omissions,"additional_fields":unknown});
    if !unknown.is_empty() {
        plan.lines.push(detail(
            "additional",
            &sample(&unknown.into_iter().collect::<Vec<_>>()),
        ));
    }
    if !export.omissions.is_empty() {
        plan.lines
            .push(detail("missing", &sample(&export.omissions)));
        plan.ready = yes_no(&mut plan, selection, "partial", false)?;
    }
    if plan.skipped > 0 {
        plan.lines
            .push(detail("already", &plan.skipped.to_string()));
    }
    if !export.labels.is_empty() {
        plan.lines.push(detail(
            "labels",
            &sample(&export.labels.into_iter().collect::<Vec<_>>()),
        ));
    }
    // Different notes in the same export can reference the same attachment at
    // the same instant. Both keep their association, with one media placement.
    let mut processed = BTreeSet::new();
    plan.assets.retain_mut(|asset| {
        if asset.process {
            asset.process = processed.insert((asset.at, asset.digest.clone()));
        }
        asset.process || asset.keep_original
    });
    plan.records = Value::Array(records);
    plan.entries = plan.items.len();
    Ok(plan)
}
