// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Keep JSON is the note. A same-stem HTML member is its export mirror.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use jiff::Timestamp;
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_doc_extract::{ExtractLimits, ExtractOutcome, extract_bytes};

use super::{Archive, Member, invalid, safe_path};

const MAX_NOTE: u64 = 8 * 1024 * 1024;
const MAX_NOTE_DATA: u64 = 128 * 1024 * 1024;
pub const MAX_ATTACHMENT: u64 = 256 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Attachment {
    pub file_name: String,
    pub member: Member,
    pub digest: String,
    pub media: Media,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Media {
    Image,
    Audio,
}

#[derive(Debug)]
pub struct Note {
    pub file: String,
    pub fields: Value,
    pub created: Option<Timestamp>,
    pub edited: Option<Timestamp>,
    pub body: String,
    pub attachments: Vec<Attachment>,
    pub omissions: Vec<String>,
    pub key: String,
}

#[derive(Debug, Default)]
pub struct Export {
    pub notes: Vec<Note>,
    pub omissions: Vec<String>,
    pub labels: BTreeSet<String>,
}

fn candidates(archive: &Archive) -> Vec<(String, Member)> {
    archive
        .members("Keep")
        .into_iter()
        .flatten()
        .filter(|(path, _)| !path.contains('/') && path.to_ascii_lowercase().ends_with(".json"))
        .map(|(path, member)| (path.clone(), member.clone()))
        .collect()
}

fn note_shape(value: &Value) -> bool {
    value.is_object()
        && (time(value, "createdTimestampUsec").is_some()
            || time(value, "userEditedTimestampUsec").is_some()
            || ["isArchived", "isTrashed", "isPinned"]
                .iter()
                .any(|key| value.get(key).is_some_and(Value::is_boolean)))
        && [
            "title",
            "textContent",
            "textContentHtml",
            "listContent",
            "attachments",
        ]
        .iter()
        .any(|key| value.get(key).is_some())
}

fn extension_stem<'a>(name: &'a str, ext: &str) -> Option<&'a str> {
    name.rsplit_once('.')
        .filter(|(_, suffix)| suffix.eq_ignore_ascii_case(ext))
        .map(|(stem, _)| stem)
}

fn known_fields_valid(v: &Value) -> bool {
    let texts = ["title", "textContent", "textContentHtml", "color"];
    let flags = ["isPinned", "isArchived", "isTrashed"];
    texts.iter().all(|k| v.get(k).is_none_or(Value::is_string))
        && flags.iter().all(|k| v.get(k).is_none_or(Value::is_boolean))
        && v.get("listContent").is_none_or(|a| {
            a.as_array().is_some_and(|rows| {
                rows.iter().all(|r| {
                    r.is_object()
                        && ["text", "textHtml"]
                            .iter()
                            .all(|k| r.get(k).is_none_or(Value::is_string))
                        && (r.get("text").is_some() || r.get("textHtml").is_some())
                        && ["isChecked", "isIndented"]
                            .iter()
                            .all(|k| r.get(k).is_none_or(Value::is_boolean))
                })
            })
        })
        && v.get("attachments").is_none_or(|a| {
            a.as_array().is_some_and(|rows| {
                rows.iter()
                    .all(|r| r["filePath"].is_string() && r["mimetype"].is_string())
            })
        })
        && v.get("labels").is_none_or(|a| {
            a.as_array()
                .is_some_and(|rows| rows.iter().all(|r| r["name"].is_string()))
        })
}

pub fn claims(archive: &mut Archive) -> bool {
    let mut budget = 32 * 1024 * 1024;
    for (_, member) in candidates(archive) {
        if member.size > MAX_NOTE {
            continue;
        }
        if member.size > budget {
            break;
        }
        budget -= member.size;
        if archive
            .read(&member, MAX_NOTE)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .is_some_and(|v| note_shape(&v) && known_fields_valid(&v))
        {
            return true;
        }
    }
    false
}

fn time(value: &Value, key: &str) -> Option<Timestamp> {
    value
        .get(key)?
        .as_i64()
        .and_then(|us| Timestamp::from_microsecond(us).ok())
}

fn words<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn formatted(value: &Value, plain: &str, rich: &str) -> String {
    let html = words(value, rich);
    let fallback = words(value, plain);
    if !html.is_empty()
        && let Ok(ExtractOutcome::Extracted(doc)) = extract_bytes(
            html.as_bytes(),
            Some("note.html"),
            &ExtractLimits::default(),
        )
        && !doc.truncated
        && !doc.markdown.trim().is_empty()
    {
        return doc.markdown.trim_end().to_owned();
    }
    fallback.to_owned()
}

fn note_words(value: &Value) -> String {
    let mut parts = Vec::new();
    let body = formatted(value, "textContent", "textContentHtml");
    if !body.is_empty() {
        parts.push(body);
    }
    if let Some(list) = value["listContent"].as_array() {
        let rows = list
            .iter()
            .map(|row| {
                let checked = if row["isChecked"].as_bool() == Some(true) {
                    'x'
                } else {
                    ' '
                };
                let indent = if row["isIndented"].as_bool() == Some(true) {
                    "  "
                } else {
                    ""
                };
                format!(
                    "{indent}- [{checked}] {}",
                    formatted(row, "text", "textHtml")
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        parts.push(rows);
    }
    parts.join("\n\n")
}

fn resolve<'a>(members: &'a BTreeMap<String, Member>, name: &str) -> Option<&'a Member> {
    if !safe_path(name) {
        return None;
    }
    if let Some(entry) = members.get(name) {
        return Some(entry);
    }
    let (stem, ext) = name.rsplit_once('.')?;
    if !["jpg", "jpeg"]
        .iter()
        .any(|other| ext.eq_ignore_ascii_case(other))
    {
        return None;
    }
    let mut hits = members.iter().filter(|(candidate, _)| {
        candidate.rsplit_once('.').is_some_and(|(base, extension)| {
            base == stem
                && ["jpg", "jpeg"]
                    .iter()
                    .any(|e| extension.eq_ignore_ascii_case(e))
        })
    });
    let (_, entry) = hits.next()?;
    hits.next().is_none().then_some(entry)
}

fn media_kind(bytes: &[u8], mime: &str) -> Option<Media> {
    if mime.starts_with("image/") && image::guess_format(bytes).is_ok() {
        return Some(Media::Image);
    }
    if (mime.starts_with("audio/") || mime == "video/3gpp")
        && (bytes.starts_with(b"#!AMR\n")
            || bytes.starts_with(b"#!AMR-WB\n")
            || bytes.get(4..8) == Some(b"ftyp")
            || bytes.starts_with(b"OggS")
            || bytes.starts_with(b"RIFF")
            || bytes.starts_with(b"ID3")
            || bytes.starts_with(b"fLaC"))
    {
        return Some(Media::Audio);
    }
    None
}

pub fn read(archive: &mut Archive) -> io::Result<Export> {
    read_selected(archive, |_| true)
}

pub(super) fn read_selected(
    archive: &mut Archive,
    included: impl Fn(&Value) -> bool,
) -> io::Result<Export> {
    let members = archive.members("Keep").cloned().unwrap_or_default();
    let mut export = Export::default();
    let mut html: BTreeSet<_> = members
        .keys()
        .filter_map(|p| extension_stem(p, "html"))
        .map(str::to_owned)
        .collect();
    let mut remaining = MAX_NOTE_DATA;
    if let Some(labels) = members.get("Labels.txt") {
        let bytes = archive.read(labels, MAX_NOTE)?;
        export.labels.extend(
            String::from_utf8_lossy(&bytes)
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
        );
    }
    let mut known_media = BTreeMap::<String, Option<Attachment>>::new();
    for (file, member) in candidates(archive) {
        if member.size > MAX_NOTE {
            export.omissions.push(file);
            continue;
        }
        if member.size > remaining {
            return Err(invalid("Keep notes exceed the preview limit"));
        }
        remaining -= member.size;
        let bytes = archive.read(&member, MAX_NOTE)?;
        let Ok(mut fields) = serde_json::from_slice::<Value>(&bytes) else {
            export.omissions.push(file);
            continue;
        };
        if !note_shape(&fields) || !known_fields_valid(&fields) {
            export.omissions.push(file);
            continue;
        }
        html.remove(extension_stem(&file, "json").unwrap_or(&file));
        fields.sort_all_objects();
        let mut attachments = Vec::new();
        let mut omissions = Vec::new();
        if included(&fields)
            && let Some(items) = fields["attachments"].as_array()
        {
            for item in items {
                let name = words(item, "filePath");
                let mime = words(item, "mimetype");
                let cache_key = format!("{mime}\0{name}");
                if !known_media.contains_key(&cache_key) {
                    let attachment = if let Some(entry) =
                        resolve(&members, name).filter(|entry| entry.size <= MAX_ATTACHMENT)
                    {
                        let bytes = archive.read(entry, MAX_ATTACHMENT)?;
                        media_kind(&bytes, mime).map(|media| Attachment {
                            file_name: name.to_owned(),
                            member: entry.clone(),
                            digest: format!("{:x}", Sha256::digest(&bytes)),
                            media,
                        })
                    } else {
                        None
                    };
                    known_media.insert(cache_key.clone(), attachment);
                }
                if let Some(attachment) = &known_media[&cache_key] {
                    attachments.push(attachment.clone());
                } else {
                    omissions.push(format!("{file} ({name})"));
                }
            }
        }
        let body = note_words(&fields);
        let key = format!(
            "{:x}",
            Sha256::new()
                .chain_update(b"google-keep-note-v1\0")
                .chain_update(serde_json::to_vec(&fields)?)
                .finalize()
        );
        export.notes.push(Note {
            file,
            created: time(&fields, "createdTimestampUsec"),
            edited: time(&fields, "userEditedTimestampUsec"),
            fields,
            body,
            attachments,
            omissions,
            key,
        });
    }
    export
        .omissions
        .extend(html.into_iter().map(|stem| format!("{stem}.html")));
    Ok(export)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zip_names::fixtures::{ascii, build_zip};
    use std::io::Write;
    use tempfile::Builder;

    #[test]
    fn json_mirrors_same_time_notes_and_old_edit_only_records() {
        let mut file = Builder::new().suffix(".zip").tempfile().unwrap();
        let first = br#"{"title":"Kitchen","isPinned":false,"userEditedTimestampUsec":1500000000000000,"textContent":"Blue"}"#;
        let second = br#"{"title":"Kitchen","isPinned":false,"userEditedTimestampUsec":1500000000000000,"textContent":"Green"}"#;
        file.write_all(&build_zip(&[
            ascii("Takeout/Keep/Kitchen.json", first),
            ascii("Takeout/Keep/Kitchen.html", b"mirror"),
            ascii("Takeout/Keep/Kitchen (1).json", second),
            ascii("Takeout/Calendar/event.ics", b"other"),
        ]))
        .unwrap();
        assert!(super::super::claims_path(file.path()));
        let mut zip = Archive::open(file.path()).unwrap();
        let export = read(&mut zip).unwrap();
        assert_eq!(export.notes.len(), 2);
        assert!(export.omissions.is_empty());
        let a = &export.notes[0];
        let b = &export.notes[1];
        assert_ne!(a.key, b.key);
        assert_eq!(a.edited, b.edited);
        assert!(a.created.is_none());
        assert_eq!(a.edited.unwrap().as_second(), 1_500_000_000);
        assert_eq!(
            super::super::other_products(&zip, &["Keep"]),
            BTreeSet::from(["Calendar".to_owned()])
        );
    }
}
