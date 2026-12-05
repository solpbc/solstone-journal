// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::archive::{Archive, verified_media};
use crate::journal_photo_title::AttachmentKind;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub member: String,
    pub id: String,
    pub md5: String,
    pub sha256: String,
    pub stamp: Timestamp,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub placements: Vec<solstone_core_import::size::Recording>,
}
impl Asset {
    pub fn placement_key(&self) -> (String, Timestamp, String) {
        (self.sha256.clone(), self.stamp, self.kind.clone())
    }
}
pub(super) const FIELDS: &[&str] = &[
    "photos",
    "audios",
    "videos",
    "pdfs",
    "attachments",
    "relatedMedia",
];
pub const MAX_MEDIA: u64 = 128 << 20;
#[derive(Default)]
pub(super) struct Media {
    pub assets: Vec<Asset>,
    pub missing: usize,
    pub unsupported: usize,
    pub damaged: usize,
}
fn embedded(v: &Value, ids: &mut BTreeSet<String>) {
    match v {
        Value::Object(obj) => {
            if let Some(array) = obj.get("embeddedObjects").and_then(Value::as_array) {
                ids.extend(
                    array
                        .iter()
                        .filter_map(|item| item["identifier"].as_str().map(str::to_owned)),
                );
            }
            for value in obj.values() {
                embedded(value, ids);
            }
        }
        Value::Array(xs) => {
            for value in xs {
                embedded(value, ids)
            }
        }
        _ => {}
    }
}
/// One title slot per distinct attachment an entry declares, in entry order.
#[derive(Default)]
struct Slots {
    by_key: HashMap<(AttachmentKind, String), usize>,
    declared: Vec<(AttachmentKind, Option<String>)>,
}
impl Slots {
    fn register(&mut self, kind: AttachmentKind, key: &str, caption: Option<String>) -> usize {
        if let Some(&existing) = self.by_key.get(&(kind, key.to_owned())) {
            if self.declared[existing].1.is_none() && caption.is_some() {
                self.declared[existing].1 = caption;
            }
            return existing;
        }
        let idx = self.declared.len();
        self.declared.push((kind, caption));
        self.by_key.insert((kind, key.to_owned()), idx);
        idx
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn inspect(
    zip: &mut Archive,
    paths: &BTreeMap<String, Vec<String>>,
    cache: &mut BTreeMap<String, Option<String>>,
    name: &str,
    v: &Value,
    stamp: Timestamp,
    entry_base_title: Option<&str>,
    entry_iso_date: &str,
) -> Media {
    let mut result = Media::default();
    let mut ids = BTreeSet::new();
    let rich = super::rich(v);
    embedded(&rich, &mut ids);
    let mut slots = Slots::default();
    let mut asset_slots: Vec<Option<usize>> = Vec::new();
    for &field in FIELDS {
        for (raw_idx, item) in v[field].as_array().into_iter().flatten().enumerate() {
            let id = item["identifier"].as_str().unwrap_or_default();
            ids.remove(id);
            let md5 = item["md5"]
                .as_str()
                .unwrap_or_default()
                .to_ascii_lowercase();
            let slot_key = if !md5.is_empty() {
                format!("md5:{md5}")
            } else if !id.is_empty() {
                format!("id:{field}:{id}")
            } else {
                format!("pos:{field}:{raw_idx}")
            };
            let item_caption = item["caption"]
                .as_str()
                .and_then(|c| crate::journal_photo_title::extract_prose_title(c, true));
            let category = match field {
                "photos" => Some("image"),
                "audios" => Some("audio"),
                "videos" => Some("video"),
                "pdfs" => Some("pdf"),
                _ => None,
            };
            // A declared kind takes its slot before its bytes are found, so
            // numbering stays stable across runs that miss a member.
            let declared_slot = category
                .and_then(AttachmentKind::from_media_kind)
                .map(|kind| slots.register(kind, &slot_key, item_caption.clone()));
            let Some(candidates) = paths.get(&md5) else {
                result.missing += 1;
                continue;
            };
            let root = Path::new(name).parent().unwrap_or(Path::new(""));
            let same_root: Vec<_> = candidates
                .iter()
                .filter(|p| Path::new(p).parent().and_then(Path::parent) == Some(root))
                .collect();
            let path = match same_root.as_slice() {
                [p] => *p,
                [] if candidates.len() == 1 => &candidates[0],
                _ => {
                    result.missing += 1;
                    continue;
                }
            };
            let kind = match path
                .rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str()
            {
                "jpg" | "jpeg" | "png" | "gif" | "webp" => "image",
                "aac" | "mp3" | "m4a" | "ogg" | "wav" | "flac" => "audio",
                "mp4" | "mov" | "m4v" => "video",
                "pdf" => "pdf",
                _ => {
                    result.unsupported += 1;
                    continue;
                }
            };
            if category.is_some_and(|expected| expected != kind) {
                result.damaged += 1;
                continue;
            }
            let bytes_hash = cache.entry(path.clone()).or_insert_with(|| {
                verified_media(zip, path, &md5, MAX_MEDIA, std::io::sink()).ok()
            });
            let Some(sha256) = bytes_hash else {
                result.damaged += 1;
                continue;
            };
            let slot = declared_slot.or_else(|| {
                AttachmentKind::from_media_kind(kind)
                    .map(|kind| slots.register(kind, &slot_key, item_caption))
            });
            result.assets.push(Asset {
                member: path.clone(),
                id: id.into(),
                md5,
                sha256: sha256.clone(),
                stamp: super::index::instant(item, "date").unwrap_or(stamp),
                kind: kind.into(),
                title: None,
                placements: Vec::new(),
            });
            asset_slots.push(slot);
        }
    }
    if !slots.declared.is_empty() {
        let untitled = crate::journal_photo_title::untitled_photo_title(
            crate::journal_photo_title::day_one_source_key(),
            entry_iso_date,
        );
        let slot_bases: Vec<String> = slots
            .declared
            .iter()
            .map(|(_, caption)| {
                entry_base_title
                    .map(str::to_owned)
                    .or_else(|| caption.clone())
                    .unwrap_or_else(|| untitled.clone())
            })
            .collect();
        // Attachments that would read the same are numbered, each in its own
        // kind's words and counted within its kind. A photo is numbered only
        // among photos, so its title is the same whatever else the entry holds;
        // any other kind is numbered when it shares its base with anything.
        let mut base_counts: HashMap<&str, usize> = HashMap::new();
        let mut photo_base_counts: HashMap<&str, usize> = HashMap::new();
        for (base, (kind, _)) in slot_bases.iter().zip(&slots.declared) {
            *base_counts.entry(base.as_str()).or_insert(0) += 1;
            if *kind == AttachmentKind::Photo {
                *photo_base_counts.entry(base.as_str()).or_insert(0) += 1;
            }
        }
        let mut seen: HashMap<AttachmentKind, usize> = HashMap::new();
        let kind_index: Vec<usize> = slots
            .declared
            .iter()
            .map(|(kind, _)| {
                let n = seen.entry(*kind).or_insert(0);
                *n += 1;
                *n
            })
            .collect();
        for (asset, maybe_slot) in result.assets.iter_mut().zip(asset_slots) {
            if let Some(slot_idx) = maybe_slot {
                let base = &slot_bases[slot_idx];
                let sharing = if slots.declared[slot_idx].0 == AttachmentKind::Photo {
                    photo_base_counts[base.as_str()]
                } else {
                    base_counts[base.as_str()]
                };
                let final_title = if sharing > 1 {
                    crate::journal_photo_title::numbered_attachment_title(
                        slots.declared[slot_idx].0,
                        base,
                        kind_index[slot_idx],
                    )
                } else {
                    base.clone()
                };
                asset.title = Some(final_title);
            }
        }
    }
    result.missing += ids.len();
    result
}
