// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::Path;

use serde_json::json;
use solstone_core_import::RegistrySource;
use solstone_core_import_sources::apple_notes::{MANIFEST_ENTRY, SCHEMA_V1};
use solstone_core_import_sources::{NullDocumentModelClient, NullPdfWorker};
use solstone_core_removals::{Action, Page, Surface};
use solstone_core_retention::NoIndex;

use super::{IndexScan, SourceSeams, run_with_seams};
use crate::cli_argv::{ImportFacet, RegistryDispatch};

struct DescribedImage;

impl solstone_core_import_sources::image::WireClient for DescribedImage {
    fn execute(
        &self,
        _: &solstone_core_generate::GenerateRequest,
    ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError> {
        use solstone_core_generate::{GenerateResponse, GeneratedResponse};
        Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
            id: None,
            text: "a small red square".into(),
            model: "test".into(),
            usage: json!({}),
            finish_reason: "stop".into(),
            thinking: None,
            schema_validation: None,
            input_budget: None,
            request_budget: None,
            inference: None,
            hints_applied: Vec::new(),
        })))
    }
}

const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08, 0xd7, 0x63, 0xf8, 0xcf, 0xc0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xdd, 0x8d, 0xb0, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

/// Minimal PKWARE STORED ZIP writer matching what the macOS app writes.
fn build_stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let offset = u32::try_from(out.len()).unwrap();
        let crc = crc32(data);
        let len = u32::try_from(data.len()).unwrap();
        let name_bytes = name.as_bytes();
        let name_len = u16::try_from(name_bytes.len()).unwrap();

        // Local file header
        out.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
        out.extend_from_slice(&20_u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0x0800_u16.to_le_bytes()); // UTF-8 flag
        out.extend_from_slice(&0_u16.to_le_bytes()); // STORED
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory header
        central.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
        central.extend_from_slice(&20_u16.to_le_bytes());
        central.extend_from_slice(&20_u16.to_le_bytes());
        central.extend_from_slice(&0x0800_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&name_len.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }
    let cd_offset = u32::try_from(out.len()).unwrap();
    let cd_size = u32::try_from(central.len()).unwrap();
    let count = u16::try_from(entries.len()).unwrap();
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out
}

fn write_utc_zone(journal: &Path) {
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config/journal.json"),
        br#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
}

#[test]
fn apple_notes_preview_run_and_trash_companions_round_trip() {
    let journal = tempfile::tempdir().unwrap();
    let upload_dir = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());

    let manifest = json!({
        "schema": SCHEMA_V1,
        "exported_at": "2026-12-01T12:00:00Z",
        "notes": [
            {
                "id": "x-coredata://TEST/ICNote/p42",
                "account": "iCloud",
                "folder": ["Work"],
                "title": "Architecture Sketch",
                "created_at": "2026-11-18T14:00:00Z",
                "modified_at": "2026-11-18T14:02:00Z",
                "body_path": "notes/p42.md",
                "images": [
                    {
                        "file_name": "sketch.png",
                        "path": "assets/sketch.png",
                        "mime_type": "image/png"
                    }
                ]
            }
        ]
    })
    .to_string();
    let zip_bytes = build_stored_zip(&[
        (MANIFEST_ENTRY, manifest.as_bytes()),
        (
            "notes/p42.md",
            b"# Architecture Sketch\n\nClean zero-FDA path.\n",
        ),
        ("assets/sketch.png", TINY_PNG),
    ]);
    let archive_path = upload_dir.path().join("apple-notes-2026-12-01.zip");
    fs::write(&archive_path, &zip_bytes).unwrap();

    let reindex = IndexScan {
        journal: journal.path().to_path_buf(),
    };
    let seams = SourceSeams {
        pdf: &NullPdfWorker,
        model: &NullDocumentModelClient,
        image: &DescribedImage,
        reindex: &reindex,
    };

    // 1. Dry-run preview produces standard solstone.import.size.v1 JSON.
    let (preview_run, preview_id) = run_with_seams(
        RegistryDispatch {
            media: archive_path.clone(),
            source: RegistrySource::AppleNotes,
            timestamp: "20261201_120000".to_owned(),
            dry_run: true,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(preview_run.exit_code, 0, "stderr: {}", preview_run.stderr);
    assert!(preview_id.is_none());
    let size: serde_json::Value = serde_json::from_str(&preview_run.stdout).unwrap();
    assert_eq!(size["schema"], "solstone.import.size.v1");
    assert_eq!(size["recordings"], 1);
    assert_eq!(size["skipped"], 0);

    // 2. Full run writes chronicle note_transcript.md, image segment, stream record, and dedup state.
    let (run, import_id) = run_with_seams(
        RegistryDispatch {
            media: archive_path.clone(),
            source: RegistrySource::AppleNotes,
            timestamp: "20261201_120000".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(run.exit_code, 0, "stderr: {}", run.stderr);
    let import_id = import_id.expect("claimed import id");
    assert!(
        journal
            .path()
            .join("chronicle/20261118/import.apple_notes/140200_300/note_transcript.md")
            .is_file()
    );
    assert!(
        journal
            .path()
            .join("streams/import.apple_notes.json")
            .is_file()
    );
    // The note's image is listed under its name from the export, not a temporary file's.
    let image_docs: Vec<String> =
        fs::read_dir(journal.path().join("chronicle/20261118/import.image"))
            .unwrap()
            .filter_map(Result::ok)
            .filter_map(|segment| {
                fs::read_to_string(segment.path().join("image_transcript.md")).ok()
            })
            .collect();
    assert_eq!(image_docs.len(), 1);
    assert_eq!(
        image_docs[0].lines().next(),
        Some("# sketch"),
        "{}",
        image_docs[0]
    );
    let dedup_dir = journal.path().join("config/apple-notes-imports/notes");
    let dedup_count = fs::read_dir(&dedup_dir).unwrap().count();
    assert_eq!(dedup_count, 1);

    // 3. Trashing the import moves both segments and the private dedup companion record to trash.
    let surface = Surface::Web { page: Page::Import };
    let item = solstone_core_import::import_trash::Imports::new(
        &NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(journal.path(), &import_id, Action::ImportDelete, surface)
    .expect("trash apple notes import");
    assert!(
        item.paths
            .iter()
            .any(|path| path.starts_with("config/apple-notes-imports/notes/"))
    );
    assert_eq!(fs::read_dir(&dedup_dir).unwrap().count(), 0);

    // 4. Restoring brings the private dedup record back cleanly.
    solstone_core_import::trash_kinds::with_kinds(journal.path(), |kinds| {
        solstone_core_trash::attach(journal.path(), kinds, &item.id, Action::Recover, surface)
    })
    .expect("restore apple notes import");
    assert_eq!(fs::read_dir(&dedup_dir).unwrap().count(), 1);

    // 5. Trashing a single Apple Notes segment also moves its companion dedup record cleanly
    // (exercises Recordings::present + Recordings::companions) and erasing lets a re-import bring it back.
    let seg_item = solstone_core_retention::recording_trash::Recordings::new(
        &NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(
        journal.path(),
        &solstone_core_retention::Target {
            day: "20261118".into(),
            stream: "import.apple_notes".into(),
            dir: "140200_300".into(),
        },
        solstone_core_removals::Unit::Segment {
            day: "20261118".into(),
            stream: "import.apple_notes".into(),
            segment: "140200_300".into(),
        },
        Action::SegmentDelete,
        surface,
    )
    .expect("trash single apple notes segment");
    assert!(
        seg_item
            .paths
            .iter()
            .any(|path| path.starts_with("config/apple-notes-imports/notes/"))
    );
    assert_eq!(fs::read_dir(&dedup_dir).unwrap().count(), 0);
    solstone_core_import::trash_kinds::with_kinds(journal.path(), |kinds| {
        solstone_core_trash::erase(journal.path(), kinds, &seg_item.id, Action::Erase, surface)
    })
    .expect("erase trashed apple notes segment");
    let (reimport, reimport_id) = run_with_seams(
        RegistryDispatch {
            media: archive_path,
            source: RegistrySource::AppleNotes,
            timestamp: "20261201_120500".to_owned(),
            dry_run: false,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(reimport.exit_code, 0, "stderr: {}", reimport.stderr);
    assert!(reimport_id.is_some());
    assert!(
        journal
            .path()
            .join("chronicle/20261118/import.apple_notes/140200_300/note_transcript.md")
            .is_file()
    );
    assert_eq!(fs::read_dir(&dedup_dir).unwrap().count(), 1);
}
