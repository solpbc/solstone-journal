// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::archive::{Archive, verified_media};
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
fn register_image_slot(
    slot_by_key: &mut HashMap<String, usize>,
    declared_slots: &mut Vec<Option<String>>,
    key: &str,
    caption: Option<String>,
) -> usize {
    if let Some(&existing) = slot_by_key.get(key) {
        if declared_slots[existing].is_none() && caption.is_some() {
            declared_slots[existing] = caption;
        }
        return existing;
    }
    let idx = declared_slots.len();
    declared_slots.push(caption);
    slot_by_key.insert(key.to_owned(), idx);
    idx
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
    let mut slot_by_key: HashMap<String, usize> = HashMap::new();
    let mut declared_slots: Vec<Option<String>> = Vec::new();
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
            let photo_slot = (field == "photos").then(|| {
                register_image_slot(
                    &mut slot_by_key,
                    &mut declared_slots,
                    &slot_key,
                    item_caption.clone(),
                )
            });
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
            let category = match field {
                "photos" => Some("image"),
                "audios" => Some("audio"),
                "videos" => Some("video"),
                "pdfs" => Some("pdf"),
                _ => None,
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
            let image_slot = if kind == "image" {
                Some(photo_slot.unwrap_or_else(|| {
                    register_image_slot(
                        &mut slot_by_key,
                        &mut declared_slots,
                        &slot_key,
                        item_caption,
                    )
                }))
            } else {
                None
            };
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
            asset_slots.push(image_slot);
        }
    }
    if !declared_slots.is_empty() {
        let untitled = crate::journal_photo_title::untitled_photo_title(
            crate::journal_photo_title::day_one_source_key(),
            entry_iso_date,
        );
        let slot_bases: Vec<String> = declared_slots
            .iter()
            .map(|caption| {
                entry_base_title
                    .map(str::to_owned)
                    .or_else(|| caption.clone())
                    .unwrap_or_else(|| untitled.clone())
            })
            .collect();
        let mut base_counts: HashMap<&str, usize> = HashMap::new();
        for base in &slot_bases {
            *base_counts.entry(base.as_str()).or_insert(0) += 1;
        }
        for (asset, maybe_slot) in result.assets.iter_mut().zip(asset_slots) {
            if let Some(slot_idx) = maybe_slot {
                let base = &slot_bases[slot_idx];
                let final_title = if base_counts[base.as_str()] > 1 {
                    crate::journal_photo_title::numbered_photo_title(base, slot_idx + 1)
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
