// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::Path;

use serde_json::json;
use solstone_core_import::RegistrySource;
use solstone_core_import_sources::{NullDocumentModelClient, NullPdfWorker};
use solstone_core_removals::{Action, Page, Surface};
use solstone_core_retention::NoIndex;

use super::{IndexScan, SourceSeams, run_with_seams};
use crate::cli_argv::{ImportFacet, RegistryDispatch};

pub(super) struct DescribedImage;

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

pub(super) const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08, 0xd7, 0x63, 0xf8, 0xcf, 0xc0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xdd, 0x8d, 0xb0, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

/// Valid 1.0-second 44.1 kHz mono AAC `.m4a` (5109 bytes, base64-encoded).
const TINY_M4A_B64: &str = concat!(
    "AAAAHGZ0eXBNNEEgAAACAE00QSBpc29taXNvMgAAA65tb292AAAAbG12aGQAAAAAAAAAAAAAAAAAAAPoAAAD6AABAAAB",
    "AAAAAAAAAAAAAAAAAQAAAAAAAAAAAAAAAAAAAAEAAAAAAAAAAAAAAAAAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
    "AAAAAAACAAAC2XRyYWsAAABcdGtoZAAAAAMAAAAAAAAAAAAAAAEAAAAAAAAD6AAAAAAAAAAAAAAAAQEAAAAAAQAAAAAA",
    "AAAAAAAAAAAAAAEAAAAAAAAAAAAAAAAAAEAAAAAAAAAAAAAAAAAAACRlZHRzAAAAHGVsc3QAAAAAAAAAAQAAA+gAAAQA",
    "AAEAAAAAAlFtZGlhAAAAIG1kaGQAAAAAAAAAAAAAAAAAAKxEAACwRFXEAAAAAAAtaGRscgAAAAAAAAAAc291bgAAAAAA",
    "AAAAAAAAAFNvdW5kSGFuZGxlcgAAAAH8bWluZgAAABBzbWhkAAAAAAAAAAAAAAAkZGluZgAAABxkcmVmAAAAAAAAAAEA",
    "AAAMdXJsIAAAAAEAAAHAc3RibAAAAGpzdHNkAAAAAAAAAAEAAABabXA0YQAAAAAAAAABAAAAAAAAAAAAAQAQAAAAAKxE",
    "AAAAAAA2ZXNkcwAAAAADgICAJQABAASAgIAXQBUAAAAAAH3rAAB96wWAgIAFEghW5QAGgICAAQIAAAAgc3R0cwAAAAAA",
    "AAACAAAALAAABAAAAAABAAAARAAAABxzdHNjAAAAAAAAAAEAAAABAAAALQAAAAEAAADIc3RzegAAAAAAAAAAAAAALQAA",
    "AJkAAACiAAAAPAAAAD4AAABBAAAAQgAAAF0AAABdAAAASwAAAFQAAABcAAAAcQAAAEcAAABdAAAAdwAAAEgAAAB4AAAA",
    "XQAAAE4AAABWAAAAagAAAGEAAABLAAAAXgAAAFIAAABqAAAAWAAAAGkAAABjAAAATQAAAF0AAABvAAAAcAAAAGQAAABS",
    "AAAAVAAAAFkAAABXAAAAagAAAFoAAABbAAAATAAAAFsAAAB/AAAABQAAABRzdGNvAAAAAAAAAAEAAAPaAAAAGnNncGQB",
    "AAAAcm9sbAAAAAIAAAAB//8AAAAcc2JncAAAAAByb2xsAAAAAQAAAC0AAAABAAAAYXVkdGEAAABZbWV0YQAAAAAAAAAh",
    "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",
    "gbRw"
);

fn decode_b64(input: &str) -> Vec<u8> {
    fn val(b: u8) -> u8 {
        match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => 0,
        }
    }
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for chunk in bytes.chunks_exact(4) {
        let n = (u32::from(val(chunk[0])) << 18)
            | (u32::from(val(chunk[1])) << 12)
            | (u32::from(val(chunk[2])) << 6)
            | u32::from(val(chunk[3]));
        out.push((n >> 16) as u8);
        if chunk[2] != b'=' {
            out.push((n >> 8) as u8);
        }
        if chunk[3] != b'=' {
            out.push(n as u8);
        }
    }
    out
}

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

fn build_stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let offset = u32::try_from(out.len()).unwrap();
        let crc = crc32(data);
        let len = u32::try_from(data.len()).unwrap();
        let name_bytes = name.as_bytes();
        let name_len = u16::try_from(name_bytes.len()).unwrap();

        out.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
        out.extend_from_slice(&20_u16.to_le_bytes());
        out.extend_from_slice(&0x0800_u16.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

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
fn apple_journal_preview_run_audio_image_and_trash_companions_round_trip() {
    let journal = tempfile::tempdir().unwrap();
    let upload_dir = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());

    let m4a = decode_b64(TINY_M4A_B64);
    let entry_html = r#"<!DOCTYPE html>
<html>
<body>
<div class="pageContainer">
  <div class="pageHeader">Wednesday, November 18, 2026</div>
  <div class="assetGrid">
    <div id="AUDIO-1" class="gridItem assetType_audio">
      <audio controls><source src="../Resources/VOICE-42.m4a" type="audio/mp4"></audio>
    </div>
    <div id="STATE-1" class="gridItem assetType_stateOfMind">
      <div>Grateful</div>
    </div>
  </div>
  <div class="title">Morning Walk</div>
  <div class='bodyText'>
    <p>Walked by the creek before sunrise.</p>
    <div class="anchoredAttachment leading">
      <div id="IMG-1" class="gridItem assetType_photo">
        <img src="../Resources/PHOTO-42.png" />
      </div>
    </div>
  </div>
</div>
</body>
</html>"#;
    // 2026-11-18T14:02:00Z = Unix 1795010520 = Cocoa 816703320.0
    let photo_sidecar = br#"{"date":816703320.0}"#;
    // 2026-11-18T14:03:00Z = Cocoa 816703380.0
    let audio_sidecar = br#"{"date":816703380.0}"#;

    let archive_path = upload_dir.path().join("AppleJournalEntries.zip");
    fs::write(
        &archive_path,
        build_stored_zip(&[
            (
                "AppleJournalEntries/Entries/2026-11-18_Morning_Walk.html",
                entry_html.as_bytes(),
            ),
            ("AppleJournalEntries/Resources/PHOTO-42.png", TINY_PNG),
            ("AppleJournalEntries/Resources/PHOTO-42.json", photo_sidecar),
            ("AppleJournalEntries/Resources/VOICE-42.m4a", &m4a),
            ("AppleJournalEntries/Resources/VOICE-42.json", audio_sidecar),
        ]),
    )
    .unwrap();

    let pdf = NullPdfWorker;
    let model = NullDocumentModelClient;
    let image = DescribedImage;
    let reindex = IndexScan {
        journal: journal.path().to_path_buf(),
    };
    let seams = SourceSeams {
        pdf: &pdf,
        model: &model,
        image: &image,
        reindex: &reindex,
    };

    // 1. Preview dry-run.
    let (preview_run, preview_id) = run_with_seams(
        RegistryDispatch {
            media: archive_path.clone(),
            source: RegistrySource::AppleJournal,
            timestamp: "20261202_000100".to_owned(),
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
    assert_eq!(preview_run.exit_code, 0, "stderr={}", preview_run.stderr);
    assert!(preview_id.is_none());
    let size: serde_json::Value = serde_json::from_str(&preview_run.stdout).unwrap();
    assert_eq!(size["schema"], "solstone.import.size.v1");
    assert_eq!(size["recordings"], 1);
    assert_eq!(size["skipped"], 0);

    // 2. Full run: text + PNG image + real AAC .m4a voice recording.
    let (run, selected) = run_with_seams(
        RegistryDispatch {
            media: archive_path.clone(),
            source: RegistrySource::AppleJournal,
            timestamp: "20261202_000100".to_owned(),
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
    assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
    let import_id = selected.expect("import id");

    let transcript_path = journal
        .path()
        .join("chronicle/20261118/import.apple_journal/140200_300/note_transcript.md");
    assert!(
        transcript_path.is_file(),
        "missing {}",
        transcript_path.display()
    );
    let transcript = fs::read_to_string(&transcript_path).unwrap();
    assert!(transcript.contains("Morning Walk"));
    assert!(transcript.contains("Walked by the creek before sunrise."));
    assert!(transcript.contains("- Mood: Grateful"));

    assert!(
        journal
            .path()
            .join("streams/import.apple_journal.json")
            .is_file()
    );
    assert!(journal.path().join("streams/import.audio.json").is_file());

    // Verify image segment created under import.image.
    let image_day = journal.path().join("chronicle/20261118/import.image");
    assert!(image_day.is_dir(), "expected import.image day dir");
    let image_segs: Vec<_> = fs::read_dir(&image_day)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .collect();
    assert_eq!(image_segs.len(), 1);
    // The photo is listed under its name from the export, not a temporary file's.
    let photo_doc = fs::read_to_string(image_segs[0].path().join("image_transcript.md")).unwrap();
    assert_eq!(photo_doc.lines().next(), Some("# PHOTO-42"), "{photo_doc}");

    // Verify real FFmpeg remuxed .m4a segment created under import.audio.
    let audio_day = journal.path().join("chronicle/20261118/import.audio");
    assert!(audio_day.is_dir(), "expected import.audio day dir");
    let audio_segs: Vec<_> = fs::read_dir(&audio_day)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .collect();
    assert_eq!(audio_segs.len(), 1);
    assert!(audio_segs[0].path().join("imported_audio.m4a").is_file());

    let state_dir = journal.path().join("config/apple-journal-imports/entries");
    assert_eq!(fs::read_dir(&state_dir).unwrap().count(), 1);

    // 3. Repeat forced run does not duplicate entry, image, or audio.
    let (repeat_run, _) = run_with_seams(
        RegistryDispatch {
            media: archive_path.clone(),
            source: RegistrySource::AppleJournal,
            timestamp: "20261202_000200".to_owned(),
            dry_run: false,
            json: true,
            force: true,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(repeat_run.exit_code, 0, "stderr={}", repeat_run.stderr);
    let image_segs_after: Vec<_> = fs::read_dir(&image_day)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .collect();
    let audio_segs_after: Vec<_> = fs::read_dir(&audio_day)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .collect();
    assert_eq!(image_segs_after.len(), 1);
    assert_eq!(audio_segs_after.len(), 1);

    // 4. Trashing the import moves entry, image, audio, and companion state together; restore returns them.
    let surface = Surface::Web { page: Page::Import };
    let item = solstone_core_import::import_trash::Imports::new(
        &NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(journal.path(), &import_id, Action::ImportDelete, surface)
    .expect("trash apple journal import");
    assert!(
        item.paths
            .iter()
            .any(|path| path.starts_with("config/apple-journal-imports/entries/"))
    );
    assert!(!transcript_path.exists());
    assert_eq!(fs::read_dir(&state_dir).unwrap().count(), 0);

    solstone_core_import::trash_kinds::with_kinds(journal.path(), |kinds| {
        solstone_core_trash::attach(journal.path(), kinds, &item.id, Action::Recover, surface)
    })
    .expect("restore apple journal import");
    assert!(transcript_path.is_file());
    assert_eq!(fs::read_dir(&state_dir).unwrap().count(), 1);

    // 5. Trashing + erasing the single note segment clears its companion so re-import brings it back.
    let seg_item = solstone_core_retention::recording_trash::Recordings::new(
        &NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(
        journal.path(),
        &solstone_core_retention::Target {
            day: "20261118".into(),
            stream: "import.apple_journal".into(),
            dir: "140200_300".into(),
        },
        solstone_core_removals::Unit::Segment {
            day: "20261118".into(),
            stream: "import.apple_journal".into(),
            segment: "140200_300".into(),
        },
        Action::SegmentDelete,
        surface,
    )
    .expect("trash single apple journal segment");
    assert!(
        seg_item
            .paths
            .iter()
            .any(|path| path.starts_with("config/apple-journal-imports/entries/"))
    );
    assert_eq!(fs::read_dir(&state_dir).unwrap().count(), 0);
    solstone_core_import::trash_kinds::with_kinds(journal.path(), |kinds| {
        solstone_core_trash::erase(journal.path(), kinds, &seg_item.id, Action::Erase, surface)
    })
    .expect("erase trashed apple journal segment");

    let (reimport_run, reimport_id) = run_with_seams(
        RegistryDispatch {
            media: archive_path,
            source: RegistrySource::AppleJournal,
            timestamp: "20261202_000300".to_owned(),
            dry_run: false,
            json: true,
            force: true,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: ImportFacet::Unattended,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        },
        journal.path(),
        &seams,
    );
    assert_eq!(reimport_run.exit_code, 0, "stderr={}", reimport_run.stderr);
    assert!(reimport_id.is_some());
    assert!(transcript_path.is_file());
    assert_eq!(fs::read_dir(&state_dir).unwrap().count(), 1);
}

#[test]
fn day_one_registry_publishes_notes_and_reports_what_was_missing() {
    let journal = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let archive = files.path().join("export.zip");
    let manifest = json!({"metadata":{"version":"1.0"},"entries":[
        {"uuid":"00000000000000000000000000000001","creationDate":"2025-01-01T12:00:00Z","modifiedDate":"2025-01-04T12:00:00Z","isPinned":true,"text":"one ![](dayone-moment://p)","photos":[{"identifier":"p","md5":"bd454c7c241d392688d5ea42322030f2","date":"2025-01-01T12:00:00Z"}]},
        {"uuid":"00000000000000000000000000000002","creationDate":"2025-01-02T12:00:00Z","isPinned":false,"text":"two ![](dayone-moment://q)","photos":[{"identifier":"q","md5":"bd454c7c241d392688d5ea42322030f2","date":"2025-01-01T12:00:00Z"}]}
    ]});
    fs::write(
        &archive,
        build_stored_zip(&[("Memories.json", manifest.to_string().as_bytes())]),
    )
    .unwrap();
    let reindex = IndexScan {
        journal: journal.path().to_owned(),
    };
    struct CountImages(std::sync::atomic::AtomicUsize);
    impl solstone_core_import_sources::image::WireClient for CountImages {
        fn execute(
            &self,
            _request: &solstone_core_generate::GenerateRequest,
        ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
        {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Err(solstone_core_generate::ClientError::Decode(
                "offline".into(),
            ))
        }
    }
    let image = CountImages(Default::default());
    let seams = SourceSeams {
        pdf: &NullPdfWorker,
        model: &NullDocumentModelClient,
        image: &image,
        reindex: &reindex,
    };
    let command = |dry: bool, range: bool| RegistryDispatch {
        source: RegistrySource::DayOne,
        media: archive.clone(),
        timestamp: "20261201_150000".into(),
        dry_run: dry,
        json: true,
        force: false,
        owner_timestamp: None,
        fallback_timestamp: None,
        facet: ImportFacet::Unattended,
        listed_moves_shown: None,
        bulk_selection: if range {
            [("through".to_owned(), "2025-01-01".to_owned())].into()
        } else {
            Default::default()
        },
    };
    let (review, _) = run_with_seams(command(true, true), journal.path(), &seams);
    assert_eq!(review.exit_code, 0, "{}", review.stderr);
    let size: serde_json::Value = serde_json::from_str(&review.stdout).unwrap();
    assert_eq!(size["entries"], 1);
    assert_eq!(size["estimated_thoughts"], 1);
    assert!(
        size["review_lines"][0]
            .as_str()
            .unwrap()
            .contains("missing")
    );
    let (run, id) = run_with_seams(command(false, true), journal.path(), &seams);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    let receipt = fs::read_to_string(
        journal
            .path()
            .join("imports")
            .join(id.unwrap())
            .join("finish.txt"),
    )
    .unwrap();
    assert!(receipt.contains("missing"), "{receipt}");
    let (more, _) = run_with_seams(command(true, false), journal.path(), &seams);
    assert_eq!(more.exit_code, 0, "{}", more.stderr);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&more.stdout).unwrap()["entries"],
        1
    );
    assert!(!journal.path().join("chronicle/20250102").exists());
    // The second export has the missing bytes and a second reference to the
    // same photo. Both entries must link to the single published placement.
    fs::write(
        &archive,
        build_stored_zip(&[
            ("Memories.json", manifest.to_string().as_bytes()),
            ("photos/bd454c7c241d392688d5ea42322030f2.png", TINY_PNG),
        ]),
    )
    .unwrap();
    let (next, _) = run_with_seams(command(true, false), journal.path(), &seams);
    let projected: serde_json::Value = serde_json::from_str(&next.stdout).unwrap();
    assert_eq!(projected["entries"], 2);
    assert_eq!(projected["estimated_thoughts"], 3);
    let (run, id) = run_with_seams(command(false, false), journal.path(), &seams);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    assert_eq!(image.0.load(std::sync::atomic::Ordering::Relaxed), 1);
    let publication = solstone_core_import::read_publication_record(
        &journal.path().join("imports").join(id.unwrap()),
    )
    .unwrap()
    .unwrap();
    assert_eq!(publication.segments.len(), 3);
    // An offline description leaves the decoded photo facts and its source
    // reference available without retaining a second copy of the photo.
    let image = publication
        .segments
        .iter()
        .find(|s| s.stream == "import.image")
        .unwrap();
    let dir = journal
        .path()
        .join("chronicle")
        .join(&image.day)
        .join(&image.stream)
        .join(&image.segment);
    assert!(dir.join("image_source.json").is_file());
    assert!(fs::read_dir(dir).unwrap().all(|f| {
        !f.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("original.")
    }));
    let records = (1..=2)
        .map(|id| {
            let file = journal
                .path()
                .join(format!("config/day-one-imports/entries/{id:032x}.json"));
            let r: serde_json::Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
            assert!(r["block"].as_str().unwrap().contains("/app/transcripts/"));
            assert!(!r["block"].as_str().unwrap().contains("dayone-moment://"));
            r["assets"][0]["placements"].clone()
        })
        .collect::<Vec<_>>();
    assert_eq!(records[0].as_array().unwrap().len(), 1);
    assert_eq!(records[0], records[1]);
    let (again, _) = run_with_seams(command(true, false), journal.path(), &seams);
    let zero: serde_json::Value = serde_json::from_str(&again.stdout).unwrap();
    assert_eq!(zero["entries"], 0);
    assert_eq!(zero["estimated_thoughts"], 0);

    let silent = include_bytes!("../../../fixtures/describe_corpus/single_frame_h264_screen.mov");
    let entry = json!({"metadata":{"version":"1.0"},"entries":[{
        "uuid":"00000000000000000000000000000003", "creationDate":"2025-01-03T12:00:00Z",
        "isPinned":false, "videos":[{"identifier":"v","md5":"c7aab6ff1697ce2442af475f1c695241","caption":"quiet walk"}]
    }]});
    fs::write(
        &archive,
        build_stored_zip(&[
            ("Notes.json", entry.to_string().as_bytes()),
            ("videos/c7aab6ff1697ce2442af475f1c695241.mov", silent),
        ]),
    )
    .unwrap();
    let (run, id) = run_with_seams(command(false, false), journal.path(), &seams);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);
    let receipt = fs::read_to_string(
        journal
            .path()
            .join("imports")
            .join(id.unwrap())
            .join("finish.txt"),
    )
    .unwrap();
    assert!(receipt.contains("no audio track"), "{receipt}");
    let saved = fs::read_to_string(
        journal
            .path()
            .join("config/day-one-imports/entries/00000000000000000000000000000003.json"),
    )
    .unwrap();
    assert!(saved.contains("quiet walk"));
    let (again, _) = run_with_seams(command(true, false), journal.path(), &seams);
    let after: serde_json::Value = serde_json::from_str(&again.stdout).unwrap();
    assert_eq!(after["entries"], 0);
    assert_eq!(after["estimated_thoughts"], 0);
}
