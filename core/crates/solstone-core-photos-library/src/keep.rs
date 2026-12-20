// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Copy validation, capture metadata, and chosen-set trash for library photos.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use image::{ImageFormat, ImageReader};
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use solstone_core_import::CaptureLocation;
#[cfg(test)]
use solstone_core_import::publish::PublicationOperations;
use solstone_core_import_sources::image::ImageImportOptions;
#[cfg(test)]
use solstone_core_import_sources::{image::WireClient, photo_faces::PhotoFaceDetector};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_segment::PHOTOS_SOURCE;
use solstone_core_segment::photo_observation::PhotoTimeProvenance;

use crate::holding::holding_root;
use crate::types::DeviceState;

const MAX_COPY_PIXELS: u64 = 25_000_000;
const MAX_TRASH_SET: usize = 500;
const PRIVATE_FILE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };

/// Decode a standard base64 JPEG payload delivered over JSON.
pub fn decode_copy_jpeg_base64(encoded: &str) -> Result<Vec<u8>, String> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .map_err(|e| format!("invalid base64 JPEG payload: {e}"))
}

/// Outcome of processing one delivered photo copy.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum CopyIngestOutcome {
    Received {
        day: String,
        stream: String,
        segment: String,
        duplicate: bool,
        receipt_id: String,
        #[serde(skip)]
        settled: Option<Box<CopyIngestOutcome>>,
    },
    Landed {
        day: String,
        stream: String,
        segment: String,
    },
    AlreadyReceived {
        day: String,
        stream: String,
        segment: String,
    },
    LeftOut {
        reason: String,
    },
}

/// Optional metadata override supplied alongside a copy upload (used when an
/// asset arrived between scans or in test fixtures).
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct CopyMetadataOverride {
    #[serde(default)]
    pub captured_at: Option<String>,
    #[serde(default)]
    pub caption: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub horizontal_accuracy_m: Option<f64>,
    #[serde(default)]
    pub original_filename: Option<String>,
    #[serde(default)]
    pub camera: Option<String>,
}

pub(crate) fn validate_jpeg(bytes: &[u8]) -> Result<(u32, u32), String> {
    if bytes.is_empty() {
        return Err("empty JPEG payload".to_owned());
    }
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| "unreadable image payload".to_owned())?;
    if reader.format() != Some(ImageFormat::Jpeg) {
        return Err("photo copy must be a valid JPEG".to_owned());
    }
    let (w, h) = reader
        .into_dimensions()
        .map_err(|_| "unreadable JPEG dimensions".to_owned())?;
    if w == 0 || h == 0 {
        return Err("photo copy has zero dimensions".to_owned());
    }
    if u64::from(w) * u64::from(h) > MAX_COPY_PIXELS {
        return Err(format!(
            "photo copy is {w}x{h}, exceeding {MAX_COPY_PIXELS} pixels"
        ));
    }
    Ok((w, h))
}

/// Full injectable Keep & Read pipeline for a single delivered photo copy.
#[allow(clippy::too_many_arguments)]
#[cfg(test)]
pub fn ingest_photo_copy_with(
    journal: &Path,
    cid: &str,
    asset_id: &str,
    cloud_id: Option<&str>,
    jpeg_bytes: &[u8],
    metadata_override: Option<&CopyMetadataOverride>,
    wire: &dyn WireClient,
    face_detector: &dyn PhotoFaceDetector,
    publication: &dyn PublicationOperations,
) -> Result<CopyIngestOutcome, String> {
    let outcome = crate::raw::receive_photo_copy(
        journal,
        cid,
        asset_id,
        cloud_id,
        jpeg_bytes,
        metadata_override,
    )
    .map_err(|e| e.to_string())?;
    let (day, segment) = match outcome {
        CopyIngestOutcome::Received {
            settled: Some(result),
            ..
        } => return Ok(*result),
        CopyIngestOutcome::Received {
            day,
            segment,
            settled: None,
            ..
        } => (day, segment),
        outcome @ (CopyIngestOutcome::Landed { .. }
        | CopyIngestOutcome::AlreadyReceived { .. }
        | CopyIngestOutcome::LeftOut { .. }) => return Ok(outcome),
    };
    let path = journal
        .join("chronicle")
        .join(&day)
        .join(PHOTOS_SOURCE)
        .join(&segment)
        .join(solstone_core_format::content::LIBRARY_PHOTO_RAW);
    if !crate::raw::process_with(journal, &path, wire, face_detector, publication, &|| false)? {
        return Err("photo processing was interrupted".into());
    }
    crate::raw::settled_photo_copy(journal, &day, &segment)?
        .ok_or_else(|| "photo processing was interrupted".to_owned())
}

/// Reconstruct the importer's metadata from the accepted revision.
pub(crate) fn photo_options(
    asset_id: Option<&str>,
    lookup: &Option<crate::holding::CopyAssetLookup>,
    metadata_override: Option<&CopyMetadataOverride>,
    time_provenance: Option<PhotoTimeProvenance>,
) -> (TimeZone, ImageImportOptions) {
    // 4. Prepare Part A observation (JPEG vision read + belonging class).
    let tz_name = lookup
        .as_ref()
        .and_then(|l| l.timezone.clone())
        .unwrap_or_else(|| "UTC".to_owned());
    let zone = TimeZone::get(&tz_name).unwrap_or(TimeZone::UTC);

    // Prefer exact local ISO derived from capture time + capture location timezone.
    let client_captured_at = lookup
        .as_ref()
        .and_then(|l| l.local_iso.clone().or_else(|| l.captured_at.clone()))
        .or_else(|| metadata_override.and_then(|m| m.captured_at.clone()));

    let caption = lookup
        .as_ref()
        .and_then(|l| l.caption.clone())
        .or_else(|| metadata_override.and_then(|m| m.caption.clone()))
        .map(|c| c.trim().to_owned())
        .filter(|c| !c.is_empty());

    let original_filename = lookup
        .as_ref()
        .and_then(|l| l.original_filename.clone())
        .or_else(|| metadata_override.and_then(|m| m.original_filename.clone()));

    let camera = lookup
        .as_ref()
        .and_then(|l| l.camera.clone())
        .or_else(|| metadata_override.and_then(|m| m.camera.clone()));

    let capture_location = lookup
        .as_ref()
        .and_then(|l| {
            Some(CaptureLocation {
                latitude: l.latitude?,
                longitude: l.longitude?,
                accuracy_m: l.horizontal_accuracy_m,
                camera_make: None,
                camera_model: camera.clone(),
            })
        })
        .or_else(|| {
            metadata_override.and_then(|m| {
                Some(CaptureLocation {
                    latitude: m.latitude?,
                    longitude: m.longitude?,
                    accuracy_m: m.horizontal_accuracy_m,
                    camera_make: None,
                    camera_model: camera.clone(),
                })
            })
        });

    let options = ImageImportOptions {
        caption,
        client_captured_at,
        original_filename,
        asset_id: asset_id.map(str::to_owned),
        time_provenance: Some(time_provenance.unwrap_or(PhotoTimeProvenance::LibraryMetadata)),
        capture_location,
        tz: Some(tz_name),
    };

    (zone, options)
}

pub(crate) fn enrich_image_meta(
    seg_dir: &Path,
    asset_id: Option<&str>,
    cloud_id: Option<&str>,
    collection_hash: Option<&str>,
    cid: &str,
    device_name: Option<&str>,
) -> Result<(), String> {
    let meta_path = seg_dir.join("image_meta.json");
    let bytes = fs::read(&meta_path).map_err(|e| e.to_string())?;
    let mut map: serde_json::Map<String, serde_json::Value> =
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if let Some(aid) = asset_id.map(str::trim).filter(|s| !s.is_empty()) {
        map.insert(
            "asset_id".to_owned(),
            serde_json::Value::String(aid.to_owned()),
        );
    }
    if let Some(cloud) = cloud_id {
        map.insert(
            "cloud_id".to_owned(),
            serde_json::Value::String(cloud.to_owned()),
        );
    }
    if let Some(chash) = collection_hash.map(str::trim).filter(|s| !s.is_empty()) {
        map.insert(
            "collection_hash".to_owned(),
            serde_json::Value::String(chash.to_owned()),
        );
    }
    map.insert(
        "device_cid".to_owned(),
        serde_json::Value::String(cid.to_owned()),
    );
    if let Some(name) = device_name
        && !name.trim().is_empty()
    {
        map.insert(
            "device_name".to_owned(),
            serde_json::Value::String(name.to_owned()),
        );
    }
    let mut bytes = serde_json::to_vec(&map).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    atomic_replace(&meta_path, &bytes, PRIVATE_FILE).map_err(|e| e.to_string())
}

#[derive(Deserialize, Serialize)]
struct DevicesFileSlim {
    schema: u32,
    devices: std::collections::BTreeMap<String, DeviceState>,
}

pub(crate) fn read_device_name(journal: &Path, cid: &str) -> Option<String> {
    let path = holding_root(journal).join("devices.json");
    let bytes = fs::read(&path).ok()?;
    let file: DevicesFileSlim = serde_json::from_slice(&bytes).ok()?;
    file.devices.get(cid).map(|d| d.name.clone())
}

pub(crate) fn update_device_last_upload(journal: &Path, cid: &str, now_iso: &str) {
    let path = holding_root(journal).join("devices.json");
    let Ok(bytes) = fs::read(&path) else {
        return;
    };
    let Ok(mut file) = serde_json::from_slice::<DevicesFileSlim>(&bytes) else {
        return;
    };
    if let Some(dev) = file.devices.get_mut(cid) {
        dev.connected = true;
        dev.last_seen_at = Some(now_iso.to_owned());
        dev.last_upload_at = Some(now_iso.to_owned());
        if let Ok(mut out) = serde_json::to_vec_pretty(&file) {
            out.push(b'\n');
            let _ = atomic_replace(&path, &out, PRIVATE_FILE);
        }
    }
    crate::holding::invalidate_photos_dashboard_cache(journal);
}

/// One segment coordinate requested for chosen-set trash.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct TrashSegmentRef {
    pub day: String,
    pub stream: String,
    pub segment: String,
}

/// Result of moving one chosen set of library photos to the journal's trash.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct TrashPhotosResult {
    pub moved: usize,
    pub failed: usize,
    pub trash_ids: Vec<String>,
}

/// Move a chosen set of `photos` segments to the journal's standard Trash
/// (honoring configured `erase_after_days`, 1–30 d, default 7 d) and ensure
/// durable `asset_id` suppression survives trash erase and turn-off.
pub fn trash_chosen_photos(
    journal: &Path,
    segments: &[TrashSegmentRef],
    user_agent: Option<&str>,
) -> Result<TrashPhotosResult, String> {
    if segments.is_empty() {
        return Ok(TrashPhotosResult::default());
    }
    if segments.len() > MAX_TRASH_SET {
        return Err(format!(
            "too many segments in one set (max {MAX_TRASH_SET})"
        ));
    }

    let mut chosen = Vec::new();
    let mut failed = 0usize;
    for seg in segments {
        if seg.stream != PHOTOS_SOURCE
            || seg.day.len() != 8
            || !seg.day.bytes().all(|b| b.is_ascii_digit())
            || seg.segment.is_empty()
            || seg.segment.contains('/')
            || seg.segment.contains('\\')
            || seg.segment.contains("..")
        {
            failed += 1;
            continue;
        }
        let dir = journal
            .join("chronicle")
            .join(&seg.day)
            .join(&seg.stream)
            .join(&seg.segment);
        if !dir.is_dir() || !crate::raw::listed_photo_dir(&dir) {
            failed += 1;
            continue;
        }
        chosen.push(solstone_core_trash::Chosen {
            unit: Unit::Segment {
                day: seg.day.clone(),
                stream: seg.stream.clone(),
                segment: seg.segment.clone(),
            },
            paths: vec![format!(
                "chronicle/{}/{}/{}",
                seg.day, seg.stream, seg.segment
            )],
            label: None,
        });
    }

    let mut moved = 0usize;
    let mut trash_ids = Vec::new();
    if !chosen.is_empty() {
        let surface = Surface::of_request(Page::Transcripts, user_agent);
        let results = solstone_core_import::trash_kinds::with_kinds(journal, |kinds| {
            solstone_core_trash::detach_set_with(
                journal,
                kinds,
                chosen,
                Action::SegmentDelete,
                surface,
                false,
                false,
            )
        })
        .map_err(|e| e.to_string())?;
        for res in results {
            match res {
                solstone_core_trash::SetResult::Moved { item, .. } => {
                    moved += 1;
                    trash_ids.push(item.id);
                }
                solstone_core_trash::SetResult::Refused(_) => {
                    failed += 1;
                }
            }
        }
    }

    if moved > 0 {
        crate::holding::invalidate_photos_dashboard_cache(journal);
    }

    Ok(TrashPhotosResult {
        moved,
        failed,
        trash_ids,
    })
}
