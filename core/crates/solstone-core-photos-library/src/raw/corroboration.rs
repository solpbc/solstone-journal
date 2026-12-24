// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A sender's original digest narrows the search. A live, matching reduced
//! picture is required before sharing an observation across import and library.

use super::*;
use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};

fn unavailable(error: impl std::fmt::Display) -> PhotoReceiptError {
    PhotoReceiptError::LedgerUnavailable(error.to_string())
}

fn preview(
    root: &JournalRoot,
    coord: &PhotoSegmentCoordinate,
    filename: &str,
    expected: &str,
) -> Result<Option<DynamicImage>, PhotoReceiptError> {
    let relative = Path::new("chronicle")
        .join(&coord.day)
        .join(PHOTOS_SOURCE)
        .join(&coord.segment)
        .join(filename);
    let Some(file) = read_relative_file_bounded(root, &relative, MAX_JPEG_BYTES as usize)
        .map_err(unavailable)?
    else {
        return Ok(None);
    };
    let bytes = file.bytes;
    if format!("{:x}", Sha256::digest(&bytes)) != expected {
        return Ok(None);
    }
    let (w, h) = validate_jpeg(&bytes).map_err(unavailable)?;
    if w.max(h) > PREVIEW_512_MAX_EDGE {
        return Ok(None);
    }
    image::load_from_memory_with_format(&bytes, ImageFormat::Jpeg)
        .map(Some)
        .map_err(unavailable)
}

// Decode an original outside the receipt lock. Recheck its identity and
// file stamp when the store decides whether it can still be shared.
struct OriginalPreview {
    record: PhotoReceiptRecord,
    selector: String,
    stamp: crate::holding::FileFingerprint,
    pixels: DynamicImage,
}

fn prepare_original(
    journal: &Path,
    store: &dyn PhotoReceiptStore,
    request: &PhotoReceiptRequest,
) -> Result<Option<OriginalPreview>, PhotoReceiptError> {
    if request.rendition.rendition_kind != RenditionKind::Preview
        || !matches!(
            request.source_ref.alias,
            ReceiptAliasKey::ImportRecord { .. }
        )
    {
        return Ok(None);
    }
    let lookup = PhotoReceiptLookup {
        original_digest: request.digests.original.clone(),
        ..Default::default()
    };
    let PhotoReceiptMatch::AdvisoryOriginalOverlap { record } =
        store.lookup_photo_receipt(&lookup, &|rec| ledger_suppresses_record(journal, rec))?
    else {
        return Ok(None);
    };
    let Some(expected) = record.verified_original_sha256() else {
        return Ok(None);
    };
    if record.stream != PHOTOS_SOURCE || record.owner_suppressed {
        return Ok(None);
    }
    let dir = segment_dir(journal, &PhotoReceipt::from(&record)).map_err(unavailable)?;
    if !eligible_directory(&dir)
        || !matches!(
            read_json::<Disposition>(&dir, LIBRARY_PHOTO_RESULT).map_err(unavailable)?,
            Some(Disposition::Kept { .. })
        )
    {
        return Ok(None);
    }
    let selector = kept_selector_for_dir(&dir);
    let Some(stamp) =
        crate::holding::file_fingerprint(&dir.join(&selector)).map_err(unavailable)?
    else {
        return Ok(None);
    };
    let root = JournalRoot::open(journal).map_err(unavailable)?;
    let relative = Path::new("chronicle")
        .join(&record.day)
        .join(PHOTOS_SOURCE)
        .join(&record.segment)
        .join(&selector);
    let Some(file) = read_relative_file_bounded(&root, &relative, ORIGINAL_MAX_BYTES as usize)
        .map_err(unavailable)?
    else {
        return Ok(None);
    };
    if format!("{:x}", Sha256::digest(&file.bytes)) != expected {
        return Ok(None);
    }
    let format = image::guess_format(&file.bytes).map_err(unavailable)?;
    let reduced = preview_from_original(&file.bytes, format).map_err(unavailable)?;
    if record.effective_preview_sha256() != Some(&format!("{:x}", Sha256::digest(&reduced))) {
        return Ok(None);
    }
    let pixels =
        image::load_from_memory_with_format(&reduced, ImageFormat::Jpeg).map_err(unavailable)?;
    Ok(Some(OriginalPreview {
        record,
        selector,
        stamp,
        pixels,
    }))
}

fn corroborate(
    journal: &Path,
    request: &PhotoReceiptRequest,
    existing: &PhotoReceiptRecord,
    prepared: Option<&OriginalPreview>,
) -> Result<bool, PhotoReceiptError> {
    if existing.stream != PHOTOS_SOURCE || existing.coordinate() == request.source_ref.coordinate {
        return Ok(false);
    }
    let from_export = matches!(
        request.source_ref.alias,
        ReceiptAliasKey::ImportRecord { .. }
    );
    let existing_export = existing
        .source_refs
        .iter()
        .any(|r| r.alias_namespace == "import" && r.collection_hash.is_some());
    let stored_kind = existing.rendition.as_ref().map(|r| r.rendition_kind);
    let compatible = match request.rendition.rendition_kind {
        RenditionKind::Edited => {
            from_export && existing_export && stored_kind == Some(RenditionKind::Edited)
        }
        RenditionKind::Preview => {
            (from_export || existing_export)
                && matches!(
                    stored_kind,
                    Some(RenditionKind::Preview | RenditionKind::Original)
                )
        }
        _ => false,
    };
    if !compatible {
        return Ok(false);
    }
    let (Some(incoming), Some(stored)) = (
        &request.digests.preview,
        existing.effective_preview_sha256(),
    ) else {
        return Ok(false);
    };
    let dir = segment_dir(journal, &PhotoReceipt::from(existing)).map_err(unavailable)?;
    if !eligible_directory(&dir) {
        return Ok(false);
    }
    let pending = match read_json::<Disposition>(&dir, LIBRARY_PHOTO_RESULT).map_err(unavailable)? {
        Some(Disposition::Pending) => true,
        Some(Disposition::Kept { .. }) => false,
        _ => return Ok(false),
    };
    let root = JournalRoot::open(journal).map_err(unavailable)?;
    let reduced;
    let a = if !pending && stored_kind == Some(RenditionKind::Original) {
        let Some(p) = prepared else { return Ok(false) };
        if p.record.coordinate() != existing.coordinate()
            || p.record.receipt_id != existing.receipt_id
            || p.record.verified_original_sha256() != existing.verified_original_sha256()
            || p.record.effective_preview_sha256() != Some(stored)
            || p.selector != kept_selector_for_dir(&dir)
            || crate::holding::file_fingerprint(&dir.join(&p.selector)).map_err(unavailable)?
                != Some(p.stamp)
        {
            return Ok(false);
        }
        &p.pixels
    } else {
        let file = if pending {
            LIBRARY_PHOTO_RAW
        } else {
            "original.jpg"
        };
        let Some(image) = preview(&root, &existing.coordinate(), file, stored)? else {
            return Ok(false);
        };
        reduced = image;
        &reduced
    };
    let Some(b) = preview(
        &root,
        &request.source_ref.coordinate,
        LIBRARY_PHOTO_RAW,
        &incoming.sha256,
    )?
    else {
        return Ok(false);
    };
    if !solstone_core_import_sources::image::previews_match(a, &b) {
        return Ok(false);
    }
    if pending && !existing_export {
        // A watched source may still revoke its pending copy. Do not promise
        // another import custody until that source has settled.
        return Err(PhotoReceiptError::WriteFailed(
            "matching library copy is still pending".into(),
        ));
    }
    Ok(true)
}

pub(super) fn record(
    journal: &Path,
    store: &dyn PhotoReceiptStore,
    request: &PhotoReceiptRequest,
    conditional: bool,
) -> Result<PhotoReceiptOutcome, PhotoReceiptError> {
    let live = |rec: &PhotoReceiptRecord| ledger_suppresses_record(journal, rec);
    if conditional
        || request.digests.original.is_none()
        || !matches!(
            request.rendition.rendition_kind,
            RenditionKind::Preview | RenditionKind::Edited
        )
    {
        return store.record_photo_receipt(request, &live);
    }
    let original = prepare_original(journal, store, request)?;
    store.record_with_preview_check(request, &live, &|rec| {
        corroborate(journal, request, rec, original.as_ref())
    })
}
