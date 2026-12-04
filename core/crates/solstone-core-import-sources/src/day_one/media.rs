// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::archive::{Archive, verified_media};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub member: String,
    pub id: String,
    pub md5: String,
    pub sha256: String,
    pub stamp: Timestamp,
    pub kind: String,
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
pub(super) fn inspect(
    zip: &mut Archive,
    paths: &BTreeMap<String, Vec<String>>,
    cache: &mut BTreeMap<String, Option<String>>,
    name: &str,
    v: &Value,
    stamp: Timestamp,
) -> Media {
    let mut result = Media::default();
    let mut ids = BTreeSet::new();
    let rich = super::rich(v);
    embedded(&rich, &mut ids);
    for &field in FIELDS {
        for item in v[field].as_array().into_iter().flatten() {
            let id = item["identifier"].as_str().unwrap_or_default();
            ids.remove(id);
            let md5 = item["md5"]
                .as_str()
                .unwrap_or_default()
                .to_ascii_lowercase();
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
            result.assets.push(Asset {
                member: path.clone(),
                id: id.into(),
                md5,
                sha256: sha256.clone(),
                stamp: super::index::instant(item, "date").unwrap_or(stamp),
                kind: kind.into(),
                placements: Vec::new(),
            });
        }
    }
    result.missing += ids.len();
    result
}
