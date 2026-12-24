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
    // The photo is titled after its entry, not its export asset ID, while preserving provenance.
    let photo_doc = fs::read_to_string(image_segs[0].path().join("image_transcript.md")).unwrap();
    assert_eq!(
        photo_doc.lines().next(),
        Some("# Morning Walk"),
        "{photo_doc}"
    );
    let photo_obs: serde_json::Value = serde_json::from_slice(
        &fs::read(image_segs[0].path().join("photo_observation.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(photo_obs["source"]["original_filename"], "PHOTO-42.png");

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
fn a_recording_that_could_not_be_read_is_said_and_comes_in_the_next_time() {
    let journal = tempfile::tempdir().unwrap();
    let uploads = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let entry = r#"<html><body><div class="pageContainer">
<div class="pageHeader">Wednesday, November 18, 2026</div>
<div class="assetGrid">
<div id="A" class="gridItem assetType_audio"><audio controls><source src="../Resources/GOOD.m4a" type="audio/mp4"></audio></div>
<div id="B" class="gridItem assetType_audio"><audio controls><source src="../Resources/BAD.m4a" type="audio/mp4"></audio></div>
<div id="C" class="gridItem assetType_photo"><img src="../Resources/PHOTO.png" /></div>
</div>
<div class="title">Morning Walk</div>
<div class='bodyText'><p>Walked by the creek.</p></div>
</div></body></html>"#;
    let archive = uploads.path().join("AppleJournalEntries.zip");
    let at = br#"{"date":816703380.0}"#;
    // Each export of the same entries is a file of its own.
    let import = |timestamp: &str| {
        fs::write(
            &archive,
            build_stored_zip(&[
                (
                    "AppleJournalEntries/Entries/2026-11-18_Morning_Walk.html",
                    entry.as_bytes(),
                ),
                (
                    "AppleJournalEntries/Resources/GOOD.m4a",
                    &decode_b64(TINY_M4A_B64),
                ),
                ("AppleJournalEntries/Resources/GOOD.json", at),
                (
                    "AppleJournalEntries/Resources/BAD.m4a",
                    b"ftypM4A not a recording",
                ),
                ("AppleJournalEntries/Resources/BAD.json", at),
                ("AppleJournalEntries/Resources/PHOTO.png", TINY_PNG),
                ("AppleJournalEntries/Resources/PHOTO.json", at),
                (
                    "AppleJournalEntries/Resources/exported.txt",
                    timestamp.as_bytes(),
                ),
            ]),
        )
        .unwrap();
        let reindex = IndexScan {
            journal: journal.path().to_path_buf(),
        };
        let (run, id) = run_with_seams(
            RegistryDispatch {
                media: archive.clone(),
                source: RegistrySource::AppleJournal,
                timestamp: timestamp.to_owned(),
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
            &SourceSeams {
                pdf: &NullPdfWorker,
                model: &NullDocumentModelClient,
                image: &DescribedImage,
                reindex: &reindex,
            },
        );
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        let id = id.expect("import id");
        let said = fs::read_to_string(journal.path().join("imports").join(&id).join("finish.txt"))
            .unwrap();
        (id, said)
    };
    let day = journal.path().join("chronicle/20261118");
    let segments = |stream: &str| match fs::read_dir(day.join(stream)) {
        Ok(found) => found
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_dir())
            // A deleted segment leaves its folder, with only the mark of the delete.
            .filter(|entry| !solstone_core_segment::owner_deleted(&entry.path()).unwrap())
            .count(),
        Err(_) => 0,
    };

    // Recordings have nowhere to go this time.
    fs::create_dir_all(&day).unwrap();
    fs::write(day.join("import.audio"), b"in the way").unwrap();
    let (first, said) = import("20261202_000100");
    assert!(
        said.contains("1 attachment came in"),
        "the photo alone: {said}"
    );
    assert!(
        said.contains("attachments that could not be read · 2"),
        "{said}"
    );
    fs::remove_file(day.join("import.audio")).unwrap();

    // The next export brings only the recording that can be read.
    let (second, said) = import("20261202_000200");
    assert_ne!(first, second);
    assert!(said.contains("1 attachment came in"), "{said}");
    assert!(
        said.contains("attachments that could not be read · 1"),
        "{said}"
    );
    let counts = || ["import.apple_journal", "import.image", "import.audio"].map(segments);
    assert_eq!(counts(), [1, 1, 1]);
    let note = fs::read_dir(day.join("import.apple_journal"))
        .unwrap()
        .filter_map(Result::ok)
        .find_map(|entry| fs::read_to_string(entry.path().join("note_transcript.md")).ok())
        .unwrap();
    assert_eq!(note.matches("Walked by the creek.").count(), 1);
    let (_, said) = import("20261202_000300");
    assert!(!said.contains("came in"), "{said}");
    assert_eq!(counts(), [1, 1, 1]);

    // An import that missed something is still deleted whole.
    solstone_core_import::import_trash::Imports::new(
        &NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(
        journal.path(),
        &first,
        Action::ImportDelete,
        Surface::Web { page: Page::Import },
    )
    .expect("trash the first import");
    assert_eq!(counts(), [0, 0, 1]);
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
    let image_source: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("image_source.json")).unwrap()).unwrap();
    assert_eq!(
        image_source["source_name"],
        "bd454c7c241d392688d5ea42322030f2.png"
    );
    let image_transcript = fs::read_to_string(dir.join("image_transcript.md")).unwrap();
    assert_eq!(
        image_transcript.lines().next(),
        Some("# one"),
        "{image_transcript}"
    );
    assert!(
        !image_transcript.contains("bd454c7c241d392688d5ea42322030f2"),
        "{image_transcript}"
    );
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
            let block = r["block"].as_str().unwrap();
            assert!(block.contains("/app/transcripts/"), "{block}");
            assert!(!block.contains("dayone-moment://"), "{block}");
            assert!(
                !block.contains("bd454c7c241d392688d5ea42322030f2"),
                "inline link must not leak MD5 hash: {block}"
            );
            let expected_label = if id == 1 { "[one](" } else { "[two](" };
            assert!(
                block.contains(expected_label),
                "expected {expected_label} in {block}"
            );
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

// Distinct 1x1 PNG fixtures with precomputed lowercase MD5 digests for Day One tests.
const PNG_RED: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0xc9, 0xfe, 0x92, 0xef, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];
const PNG_RED_MD5: &str = "ee76702403cd15dbc71587365494cbe5";

const PNG_GREEN: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x60, 0xf8, 0xcf, 0x00,
    0x00, 0x02, 0x02, 0x01, 0x00, 0x7b, 0x09, 0x81, 0x78, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];
const PNG_GREEN_MD5: &str = "de8889485b29bf5b442f171df8fcbf4b";

const PNG_BLUE: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x60, 0x60, 0xf8, 0x0f,
    0x00, 0x01, 0x03, 0x01, 0x00, 0x08, 0x89, 0xc2, 0xec, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];
const PNG_BLUE_MD5: &str = "6c0cf0948e03090bd23e53d44953fbfe";

const PNG_YELLOW: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xff, 0x9f, 0x01,
    0x00, 0x04, 0xff, 0x01, 0xff, 0x5d, 0x7d, 0x02, 0x87, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];
const PNG_YELLOW_MD5: &str = "0e953773c6c6375155eb35896df50a2c";

const PNG_MAGENTA: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xf0, 0x1f,
    0x00, 0x04, 0x00, 0x01, 0xff, 0x22, 0x0a, 0x3a, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];
const PNG_MAGENTA_MD5: &str = "db0b7938988417a1cedbe4657b8fd968";

const PNG_CYAN: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x60, 0xf8, 0xff, 0x1f,
    0x00, 0x03, 0x01, 0x01, 0xff, 0xb6, 0x12, 0xa2, 0xd5, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];
const PNG_CYAN_MD5: &str = "6b232a2413b0aa05f057a586e412acba";

const PNG_BROWN: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x68, 0x70, 0x50, 0x00,
    0x00, 0x02, 0x24, 0x00, 0xe1, 0xab, 0x59, 0x62, 0x27, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];
const PNG_BROWN_MD5: &str = "aa7354d3d905767340b5a73b2debbb8b";

const PNG_NAVY: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x50, 0x70, 0x68, 0x00,
    0x00, 0x01, 0x64, 0x00, 0xe1, 0xc7, 0x13, 0xc9, 0xf6, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];
const PNG_NAVY_MD5: &str = "6af5ad4d04e4ad25bff7708b74d74ade";

fn image_headings_on_day(journal: &Path, day: &str) -> Vec<(std::path::PathBuf, String)> {
    let day_dir = journal.join("chronicle").join(day).join("import.image");
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(&day_dir) else {
        return out;
    };
    let mut dirs: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        let tx = fs::read_to_string(dir.join("image_transcript.md")).unwrap();
        let heading = tx.lines().next().unwrap_or_default().to_owned();
        out.push((dir, heading));
    }
    out
}

#[test]
fn apple_journal_photo_titles_cover_titled_untitled_and_multi_photo_entries() {
    let journal = tempfile::tempdir().unwrap();
    let upload_dir = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());

    // 1. Titled entry, single photo with UUID filename.
    let titled_html = r#"<!DOCTYPE html><html><body><div class="pageContainer">
  <div class="pageHeader">Wednesday, November 18, 2026</div>
  <div class="title">Morning Walk</div>
  <div class="bodyText"><p>Walked by the creek.</p>
    <div class="gridItem assetType_photo"><img src="../Resources/E4A2F01B-1234-5678-90AB-CDEF12345678.png" /></div>
  </div>
</div></body></html>"#;

    // 2. Untitled entry with prose and Apple's same-day space collision filename `2026-11-19 (1).html`.
    let untitled_prose_html = r#"<!DOCTYPE html><html><body><div class="pageContainer">
  <div class="pageHeader">Thursday, November 19, 2026</div>
  <div class="bodyText"><p><strong>Sunday hike</strong> by the river</p>
    <div class="gridItem assetType_photo"><img src="../Resources/9A8B7C6D-0001-0002-0003-000000000001.png" /></div>
  </div>
</div></body></html>"#;

    // 3. Untitled photo-only entry (no title, no body text, only mood card + photo).
    let untitled_photo_only_html = r#"<!DOCTYPE html><html><body><div class="pageContainer">
  <div class="pageHeader">Friday, November 20, 2026</div>
  <div class="assetGrid">
    <div id="STATE-1" class="gridItem assetType_stateOfMind"><div>Calm</div></div>
    <div id="IMG-ONLY" class="gridItem assetType_photo"><img src="../Resources/11223344-5566-7788-99AA-BBCCDDEEFF00.png" /></div>
  </div>
</div></body></html>"#;

    // 4. Titled entry with 3 distinct photos plus a duplicate reference to photo 1's bytes.
    let multi_html = r#"<!DOCTYPE html><html><body><div class="pageContainer">
  <div class="pageHeader">Saturday, November 21, 2026</div>
  <div class="title">Canyon Trip</div>
  <div class="assetGrid">
    <div id="M-1" class="gridItem assetType_photo"><img src="../Resources/AAAA0001.png" /></div>
    <div id="M-2" class="gridItem assetType_photo"><img src="../Resources/AAAA0002.png" /></div>
    <div id="M-3" class="gridItem assetType_photo"><img src="../Resources/AAAA0003.png" /></div>
    <div id="M-DUP" class="gridItem assetType_photo"><img src="../Resources/AAAA0001-DUP.png" /></div>
  </div>
</div></body></html>"#;

    // 5. Single-photo entry referencing identical bytes under two asset names must stay unnumbered.
    let dup_single_html = r#"<!DOCTYPE html><html><body><div class="pageContainer">
  <div class="pageHeader">Sunday, November 22, 2026</div>
  <div class="title">Mirror Pond</div>
  <div class="assetGrid">
    <div id="D-1" class="gridItem assetType_photo"><img src="../Resources/BBBB0001.png" /></div>
    <div id="D-2" class="gridItem assetType_photo"><img src="../Resources/BBBB0002.png" /></div>
  </div>
</div></body></html>"#;

    let archive_path = upload_dir.path().join("AppleJournalEntries.zip");
    fs::write(
        &archive_path,
        build_stored_zip(&[
            (
                "AppleJournalEntries/Entries/2026-11-18_Morning_Walk.html",
                titled_html.as_bytes(),
            ),
            (
                "AppleJournalEntries/Entries/2026-11-19 (1).html",
                untitled_prose_html.as_bytes(),
            ),
            (
                "AppleJournalEntries/Entries/2026-11-20.html",
                untitled_photo_only_html.as_bytes(),
            ),
            (
                "AppleJournalEntries/Entries/2026-11-21_Canyon_Trip.html",
                multi_html.as_bytes(),
            ),
            (
                "AppleJournalEntries/Entries/2026-11-22_Mirror_Pond.html",
                dup_single_html.as_bytes(),
            ),
            (
                "AppleJournalEntries/Resources/E4A2F01B-1234-5678-90AB-CDEF12345678.png",
                PNG_RED,
            ),
            (
                "AppleJournalEntries/Resources/9A8B7C6D-0001-0002-0003-000000000001.png",
                PNG_GREEN,
            ),
            (
                "AppleJournalEntries/Resources/11223344-5566-7788-99AA-BBCCDDEEFF00.png",
                PNG_BLUE,
            ),
            ("AppleJournalEntries/Resources/AAAA0001.png", PNG_YELLOW),
            ("AppleJournalEntries/Resources/AAAA0002.png", PNG_MAGENTA),
            ("AppleJournalEntries/Resources/AAAA0003.png", PNG_CYAN),
            ("AppleJournalEntries/Resources/AAAA0001-DUP.png", PNG_YELLOW),
            ("AppleJournalEntries/Resources/BBBB0001.png", PNG_BROWN),
            ("AppleJournalEntries/Resources/BBBB0002.png", PNG_BROWN),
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

    let (run, _) = run_with_seams(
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

    // Titled entry: heading is entry title, photo_observation.json keeps real UUID member filename.
    let day18 = image_headings_on_day(journal.path(), "20261118");
    assert_eq!(day18.len(), 1);
    assert_eq!(day18[0].1, "# Morning Walk");
    let obs18: serde_json::Value =
        serde_json::from_slice(&fs::read(day18[0].0.join("photo_observation.json")).unwrap())
            .unwrap();
    assert_eq!(
        obs18["source"]["original_filename"],
        "E4A2F01B-1234-5678-90AB-CDEF12345678.png"
    );

    // Untitled with prose: cleaned first line, not "(1)" or "Journal Entry" or UUID.
    let day19 = image_headings_on_day(journal.path(), "20261119");
    assert_eq!(day19.len(), 1);
    assert_eq!(day19[0].1, "# Sunday hike by the river");

    // Untitled photo-only: deliberate source + date fallback, never "Journal Entry" / "Photo entry" / UUID.
    let day20 = image_headings_on_day(journal.path(), "20261120");
    assert_eq!(day20.len(), 1);
    assert_eq!(day20[0].1, "# Apple Journal · 2026-11-20");

    // Multi-photo entry: 3 distinct photos numbered 1..=3; duplicate bytes collapsed.
    let day21 = image_headings_on_day(journal.path(), "20261121");
    let day21_headings: Vec<&str> = day21.iter().map(|(_, h)| h.as_str()).collect();
    assert_eq!(
        day21_headings,
        vec![
            "# Canyon Trip (photo 1)",
            "# Canyon Trip (photo 2)",
            "# Canyon Trip (photo 3)",
        ]
    );

    // Duplicate-byte single photo stays unnumbered.
    let day22 = image_headings_on_day(journal.path(), "20261122");
    assert_eq!(day22.len(), 1);
    assert_eq!(day22[0].1, "# Mirror Pond");

    // Re-import non-retitling check: mutate existing heading to a sentinel and force re-import.
    let tx18 = day18[0].0.join("image_transcript.md");
    let old_doc = fs::read_to_string(&tx18).unwrap();
    let mutated = old_doc.replacen("# Morning Walk", "# LEGACY-UUID", 1);
    fs::write(&tx18, mutated).unwrap();

    let (repeat, _) = run_with_seams(
        RegistryDispatch {
            media: archive_path,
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
    assert_eq!(repeat.exit_code, 0, "stderr={}", repeat.stderr);
    assert_eq!(image_headings_on_day(journal.path(), "20261118").len(), 1);
    assert_eq!(
        fs::read_to_string(&tx18).unwrap().lines().next(),
        Some("# LEGACY-UUID"),
        "re-import must not retitle already-imported photos"
    );
}

#[test]
fn day_one_photo_titles_cover_titled_untitled_and_multi_photo_entries() {
    let journal = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let archive = files.path().join("DayOneExport.zip");

    let manifest = json!({
        "metadata": {"version": "1.0"},
        "entries": [
            {
                "uuid": "10000000000000000000000000000001",
                "creationDate": "2025-01-01T12:00:00Z",
                "isPinned": false,
                "text": "# Morning Walk\n\nWalked by the creek.\n![](dayone-moment://p1)",
                "photos": [{"identifier": "p1", "md5": PNG_RED_MD5, "date": "2025-01-01T12:00:00Z"}]
            },
            {
                "uuid": "10000000000000000000000000000002",
                "creationDate": "2025-01-02T12:00:00Z",
                "isPinned": false,
                "text": "![](dayone-moment:/audio/a1)\n---\nWalked by the creek\n![](dayone-moment://p2)",
                "photos": [{"identifier": "p2", "md5": PNG_GREEN_MD5, "date": "2025-01-02T12:00:00Z"}]
            },
            {
                "uuid": "10000000000000000000000000000003",
                "creationDate": "2025-01-03T12:00:00Z",
                "isPinned": false,
                "text": "![](dayone-moment://p3)",
                "photos": [{"identifier": "p3", "md5": PNG_BLUE_MD5, "date": "2025-01-03T12:00:00Z"}]
            },
            {
                "uuid": "10000000000000000000000000000004",
                "creationDate": "2025-01-04T12:00:00Z",
                "isPinned": false,
                "title": "Canyon Trip",
                "text": "![](dayone-moment://m1)\n![](dayone-moment://m2)\n![](dayone-moment://m3)",
                "photos": [
                    {"identifier": "m1", "md5": PNG_YELLOW_MD5, "date": "2025-01-04T12:00:00Z"},
                    {"identifier": "m2", "md5": PNG_MAGENTA_MD5, "date": "2025-01-04T12:01:00Z"},
                    {"identifier": "m3", "md5": PNG_CYAN_MD5, "date": "2025-01-04T12:02:00Z"}
                ]
            },
            {
                "uuid": "10000000000000000000000000000005",
                "creationDate": "2025-01-05T12:00:00Z",
                "isPinned": false,
                "text": "![](dayone-moment://c1)\n![](dayone-moment://c2)",
                "photos": [
                    {"identifier": "c1", "md5": PNG_BROWN_MD5, "date": "2025-01-05T12:00:00Z", "caption": "Dock at dawn"},
                    {"identifier": "c2", "md5": PNG_NAVY_MD5, "date": "2025-01-05T12:01:00Z", "caption": "Campfire"}
                ]
            }
        ]
    });

    let p_red = format!("photos/{PNG_RED_MD5}.png");
    let p_green = format!("photos/{PNG_GREEN_MD5}.png");
    let p_blue = format!("photos/{PNG_BLUE_MD5}.png");
    let p_yellow = format!("photos/{PNG_YELLOW_MD5}.png");
    let p_magenta = format!("photos/{PNG_MAGENTA_MD5}.png");
    let p_cyan = format!("photos/{PNG_CYAN_MD5}.png");
    let p_brown = format!("photos/{PNG_BROWN_MD5}.png");
    let p_navy = format!("photos/{PNG_NAVY_MD5}.png");

    fs::write(
        &archive,
        build_stored_zip(&[
            ("Journal.json", manifest.to_string().as_bytes()),
            (&p_red, PNG_RED),
            (&p_green, PNG_GREEN),
            (&p_blue, PNG_BLUE),
            (&p_yellow, PNG_YELLOW),
            (&p_magenta, PNG_MAGENTA),
            (&p_cyan, PNG_CYAN),
            (&p_brown, PNG_BROWN),
            (&p_navy, PNG_NAVY),
        ]),
    )
    .unwrap();

    let reindex = IndexScan {
        journal: journal.path().to_owned(),
    };
    let seams = SourceSeams {
        pdf: &NullPdfWorker,
        model: &NullDocumentModelClient,
        image: &DescribedImage,
        reindex: &reindex,
    };
    let dispatch = |dry: bool| RegistryDispatch {
        source: RegistrySource::DayOne,
        media: archive.clone(),
        timestamp: "20261202_150000".into(),
        dry_run: dry,
        json: true,
        force: false,
        owner_timestamp: None,
        fallback_timestamp: None,
        facet: ImportFacet::Unattended,
        listed_moves_shown: None,
        bulk_selection: Default::default(),
    };

    let (review, _) = run_with_seams(dispatch(true), journal.path(), &seams);
    assert_eq!(review.exit_code, 0, "{}", review.stderr);
    let (run, _) = run_with_seams(dispatch(false), journal.path(), &seams);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);

    // 1. Titled entry: heading + inline link + source_name provenance.
    let day01 = image_headings_on_day(journal.path(), "20250101");
    assert_eq!(day01.len(), 1);
    assert_eq!(day01[0].1, "# Morning Walk");
    let src01: serde_json::Value =
        serde_json::from_slice(&fs::read(day01[0].0.join("image_source.json")).unwrap()).unwrap();
    assert_eq!(src01["source_name"], format!("{PNG_RED_MD5}.png"));
    let rec01: serde_json::Value = serde_json::from_slice(
        &fs::read(
            journal
                .path()
                .join("config/day-one-imports/entries/10000000000000000000000000000001.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let block01 = rec01["block"].as_str().unwrap();
    assert!(
        block01.contains("[Morning Walk](/app/transcripts/"),
        "{block01}"
    );
    assert!(!block01.contains(PNG_RED_MD5), "{block01}");

    // 2. Untitled entry with prose past audio embed & divider.
    let day02 = image_headings_on_day(journal.path(), "20250102");
    assert_eq!(day02.len(), 1);
    assert_eq!(day02[0].1, "# Walked by the creek");

    // 3. Untitled photo-only entry: never "Journal" (manifest stem) or MD5.
    let day03 = image_headings_on_day(journal.path(), "20250103");
    assert_eq!(day03.len(), 1);
    assert_eq!(day03[0].1, "# Day One · 2025-01-03");
    let rec03: serde_json::Value = serde_json::from_slice(
        &fs::read(
            journal
                .path()
                .join("config/day-one-imports/entries/10000000000000000000000000000003.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert!(
        rec03["block"]
            .as_str()
            .unwrap()
            .contains("[Day One · 2025-01-03](/app/transcripts/")
    );

    // 4. Multi-photo titled entry: numbered 1..=3 in image_transcript.md and inline links.
    let day04 = image_headings_on_day(journal.path(), "20250104");
    let day04_headings: Vec<&str> = day04.iter().map(|(_, h)| h.as_str()).collect();
    assert_eq!(
        day04_headings,
        vec![
            "# Canyon Trip (photo 1)",
            "# Canyon Trip (photo 2)",
            "# Canyon Trip (photo 3)",
        ]
    );
    let rec04: serde_json::Value = serde_json::from_slice(
        &fs::read(
            journal
                .path()
                .join("config/day-one-imports/entries/10000000000000000000000000000004.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let block04 = rec04["block"].as_str().unwrap();
    assert!(
        block04.contains("[Canyon Trip (photo 1)](/app/transcripts/"),
        "{block04}"
    );
    assert!(
        block04.contains("[Canyon Trip (photo 2)](/app/transcripts/"),
        "{block04}"
    );
    assert!(
        block04.contains("[Canyon Trip (photo 3)](/app/transcripts/"),
        "{block04}"
    );

    // 5. Textless entry with distinct per-photo captions stays unnumbered.
    let day05 = image_headings_on_day(journal.path(), "20250105");
    let day05_headings: Vec<&str> = day05.iter().map(|(_, h)| h.as_str()).collect();
    assert_eq!(day05_headings, vec!["# Dock at dawn", "# Campfire"]);

    // 6. Re-import non-retitling + legacy Asset compatibility (without "title" field):
    //    mutate day 1 photo heading to sentinel and remove "title" from saved Asset record.
    let tx01 = day01[0].0.join("image_transcript.md");
    let old_doc = fs::read_to_string(&tx01).unwrap();
    fs::write(&tx01, old_doc.replacen("# Morning Walk", "# LEGACY-MD5", 1)).unwrap();

    let rec01_path = journal
        .path()
        .join("config/day-one-imports/entries/10000000000000000000000000000001.json");
    let mut legacy_rec: serde_json::Value =
        serde_json::from_slice(&fs::read(&rec01_path).unwrap()).unwrap();
    if let Some(obj) = legacy_rec["assets"][0].as_object_mut() {
        obj.remove("title");
    }
    fs::write(&rec01_path, serde_json::to_vec_pretty(&legacy_rec).unwrap()).unwrap();

    // Same export reports 0 entries and leaves sentinel heading untouched.
    let (again, _) = run_with_seams(dispatch(true), journal.path(), &seams);
    assert_eq!(again.exit_code, 0, "{}", again.stderr);
    let zero: serde_json::Value = serde_json::from_str(&again.stdout).unwrap();
    assert_eq!(zero["entries"], 0);
    assert_eq!(
        fs::read_to_string(&tx01).unwrap().lines().next(),
        Some("# LEGACY-MD5")
    );

    // A new Day One entry referencing the already-imported photo reuses its placement without retitling it.
    let shared_manifest = json!({
        "metadata": {"version": "1.0"},
        "entries": [
            {
                "uuid": "10000000000000000000000000000006",
                "creationDate": "2025-01-06T12:00:00Z",
                "isPinned": false,
                "title": "Throwback",
                "text": "![](dayone-moment://p6)",
                "photos": [{"identifier": "p6", "md5": PNG_RED_MD5, "date": "2025-01-01T12:00:00Z"}]
            }
        ]
    });
    fs::write(
        &archive,
        build_stored_zip(&[
            ("Journal.json", shared_manifest.to_string().as_bytes()),
            (&p_red, PNG_RED),
        ]),
    )
    .unwrap();
    let (shared_run, _) = run_with_seams(dispatch(false), journal.path(), &seams);
    assert_eq!(shared_run.exit_code, 0, "{}", shared_run.stderr);
    assert_eq!(
        fs::read_to_string(&tx01).unwrap().lines().next(),
        Some("# LEGACY-MD5"),
        "shared photo already in journal must not be retitled"
    );
    let rec06: serde_json::Value = serde_json::from_slice(
        &fs::read(
            journal
                .path()
                .join("config/day-one-imports/entries/10000000000000000000000000000006.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let block06 = rec06["block"].as_str().unwrap();
    assert!(
        block06.contains("[Throwback](/app/transcripts/"),
        "{block06}"
    );
    assert!(!block06.contains(PNG_RED_MD5), "{block06}");
}

#[test]
fn install_journal_images_empty_title_falls_back_to_source_and_date_never_id() {
    let journal = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let zone = jiff::tz::TimeZone::UTC;
    let reindex = IndexScan {
        journal: journal.path().to_owned(),
    };
    let seams = SourceSeams {
        pdf: &NullPdfWorker,
        model: &NullDocumentModelClient,
        image: &DescribedImage,
        reindex: &reindex,
    };
    let planned = [solstone_core_import_sources::apple_journal::PlannedImage {
        file_name: format!("{PNG_RED_MD5}.png"),
        title: "   \n\t  ".to_owned(),
        bytes: PNG_RED.to_vec(),
        owner_timestamp: "20250107_120000".to_owned(),
    }];
    let (segments, _) = super::install_journal_images(
        journal.path(),
        "imp-empty",
        &zone,
        &seams,
        &planned,
        solstone_core_import_sources::journal_photo_title::day_one_source_key(),
        super::JournalPhotoStorage::Extract,
    )
    .unwrap();
    assert_eq!(segments.len(), 1);
    let tx = fs::read_to_string(
        journal
            .path()
            .join("chronicle")
            .join(&segments[0].day)
            .join(&segments[0].stream)
            .join(&segments[0].segment)
            .join("image_transcript.md"),
    )
    .unwrap();
    assert_eq!(tx.lines().next(), Some("# Day One · 2025-01-07"), "{tx}");
    assert!(!tx.contains(PNG_RED_MD5), "{tx}");

    // ExtractWithDescription mode also applies the entry title while keeping the real export filename in image_source.json.
    let extracted = [solstone_core_import_sources::apple_journal::PlannedImage {
        file_name: "E4A2F01B-1234-5678-90AB-CDEF12345678.png".to_owned(),
        title: "Morning Walk".to_owned(),
        bytes: PNG_GREEN.to_vec(),
        owner_timestamp: "20250108_120000".to_owned(),
    }];
    let (ext_segs, _) = super::install_journal_images(
        journal.path(),
        "imp-extract-desc",
        &zone,
        &seams,
        &extracted,
        solstone_core_import_sources::journal_photo_title::apple_journal_source_key(),
        super::JournalPhotoStorage::ExtractWithDescription,
    )
    .unwrap();
    assert_eq!(ext_segs.len(), 1);
    let ext_dir = journal
        .path()
        .join("chronicle")
        .join(&ext_segs[0].day)
        .join(&ext_segs[0].stream)
        .join(&ext_segs[0].segment);
    let ext_tx = fs::read_to_string(ext_dir.join("image_transcript.md")).unwrap();
    assert_eq!(ext_tx.lines().next(), Some("# Morning Walk"), "{ext_tx}");
    let ext_src: serde_json::Value =
        serde_json::from_slice(&fs::read(ext_dir.join("image_source.json")).unwrap()).unwrap();
    assert_eq!(
        ext_src["source_name"],
        "E4A2F01B-1234-5678-90AB-CDEF12345678.png"
    );
}

#[test]
fn day_one_pdf_and_recording_are_titled_by_their_entry_not_their_md5() {
    use solstone_core_import_sources::document::{
        PdfPage, PdfPayload, PdfWorker, PdfWorkerRequest, WorkerFailure,
    };
    struct TextPdf;
    impl PdfWorker for TextPdf {
        fn execute(&self, _request: &PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure> {
            Ok(PdfPayload {
                schema: "sol-pdf/1".to_owned(),
                page_count: 1,
                pages: vec![PdfPage {
                    index: 1,
                    chars: 64,
                    text: Some(
                        "a page of text that is long enough to stand in the journal without a model"
                            .to_owned(),
                    ),
                    ..PdfPage::default()
                }],
                ..PdfPayload::default()
            })
        }
    }
    const PDF: &[u8] = b"%PDF-1.4 note";
    const PDF_MD5: &str = "d5c4275571fefdc8ef063247b9cca9eb";
    const M4A: &[u8] = include_bytes!("../../../fixtures/allowlist_codec_corpus/alac.m4a");
    const M4A_MD5: &str = "b86dec57f25d2087fee463a411ff8324";

    let journal = tempfile::tempdir().unwrap();
    let files = tempfile::tempdir().unwrap();
    write_utc_zone(journal.path());
    let archive = files.path().join("DayOneExport.zip");
    let manifest = json!({"metadata": {"version": "1.0"}, "entries": [{
        "uuid": "20000000000000000000000000000001",
        "creationDate": "2025-03-01T12:00:00Z",
        "isPinned": false,
        "title": "Harbor Walk",
        "text": "Boats in the fog.",
        "pdfs": [{"identifier": "d", "md5": PDF_MD5, "date": "2025-03-01T12:00:00Z"}],
        "audios": [{"identifier": "a", "md5": M4A_MD5, "date": "2025-03-01T12:05:00Z"}]
    }]});
    let pdf_member = format!("pdfs/{PDF_MD5}.pdf");
    let m4a_member = format!("audios/{M4A_MD5}.m4a");
    fs::write(
        &archive,
        build_stored_zip(&[
            ("Journal.json", manifest.to_string().as_bytes()),
            (&pdf_member, PDF),
            (&m4a_member, M4A),
        ]),
    )
    .unwrap();
    let reindex = IndexScan {
        journal: journal.path().to_owned(),
    };
    let seams = SourceSeams {
        pdf: &TextPdf,
        model: &NullDocumentModelClient,
        image: &DescribedImage,
        reindex: &reindex,
    };
    let dispatch = RegistryDispatch {
        source: RegistrySource::DayOne,
        media: archive.clone(),
        timestamp: "20261204_150000".into(),
        dry_run: false,
        json: true,
        force: false,
        owner_timestamp: None,
        fallback_timestamp: None,
        facet: ImportFacet::Unattended,
        listed_moves_shown: None,
        bulk_selection: Default::default(),
    };
    let (run, _) = run_with_seams(dispatch, journal.path(), &seams);
    assert_eq!(run.exit_code, 0, "{}", run.stderr);

    // The PDF's page opens with its entry's title; where it came from still
    // names the export's file.
    let documents = journal.path().join("chronicle/20250301/import.document");
    let segment = fs::read_dir(&documents)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.join("document_transcript.md").is_file())
        .unwrap_or_else(|| panic!("no document under {}", documents.display()));
    let transcript = fs::read_to_string(segment.join("document_transcript.md")).unwrap();
    let heading = transcript.lines().next().unwrap();
    assert!(heading.starts_with("# "), "{transcript}");
    assert!(heading.contains("Harbor Walk"), "{transcript}");
    assert!(!transcript.contains(PDF_MD5), "{transcript}");
    // Whether the original stays in the import's container or beside the
    // page, the source name is the export member's name.
    let source: serde_json::Value =
        serde_json::from_slice(&fs::read(segment.join("document_source.json")).unwrap()).unwrap();
    assert_eq!(source["source_name"], format!("{PDF_MD5}.pdf"));

    // The note links the PDF and the recording by their entry, told apart,
    // never by their file names.
    let record: serde_json::Value = serde_json::from_slice(
        &fs::read(
            journal
                .path()
                .join("config/day-one-imports/entries/20000000000000000000000000000001.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let block = record["block"].as_str().unwrap();
    let labels: Vec<&str> = block
        .match_indices("](/app/transcripts/")
        .map(|(end, _)| &block[block[..end].rfind('[').unwrap() + 1..end])
        .collect();
    assert_eq!(labels.len(), 2, "{block}");
    assert_ne!(labels[0], labels[1], "{block}");
    assert!(labels.iter().all(|l| l.contains("Harbor Walk")), "{block}");
    assert!(
        !block.contains(PDF_MD5) && !block.contains(M4A_MD5),
        "{block}"
    );
}

/// The first part of a ten-minute recording: its header still says 605 seconds, and the rest of
/// it isn't in the file.
fn cut_short() -> Vec<u8> {
    let whole = include_bytes!("../../../fixtures/long_audio_remux_corpus/long-remux.mp3");
    whole[..whole.len() * 55 / 100].to_vec()
}

#[test]
fn a_journal_keeps_what_a_cut_recording_has_and_says_which_part_is_missing() {
    // The cut recording's own MD5, which Day One names it by.
    const MD5: &str = "954003549b8d989c91e1e26f406c194f";
    let audio = cut_short();
    let apple = r#"<html><body><div class="pageContainer">
<div class="pageHeader">Wednesday, November 18, 2026</div>
<div class="assetGrid">
<div id="A" class="gridItem assetType_audio"><audio controls><source src="../Resources/TALK.mp3" type="audio/mpeg"></audio></div>
</div>
<div class="title">Morning Walk</div>
<div class='bodyText'><p>Walked by the creek.</p></div>
</div></body></html>"#;
    let day_one = json!({"metadata": {"version": "1.0"}, "entries": [{
        "uuid": "30000000000000000000000000000001",
        "creationDate": "2026-11-18T14:03:00Z",
        "isPinned": false,
        "text": "Walked by the creek.",
        "audios": [{"identifier": "a", "md5": MD5, "date": "2026-11-18T14:03:00Z"}]
    }]})
    .to_string();
    let member = format!("audios/{MD5}.mp3");
    type Members<'a> = Vec<(&'a str, &'a [u8])>;
    let archives: [(RegistrySource, &str, Members<'_>); 2] = [
        (
            RegistrySource::AppleJournal,
            "import.apple_journal",
            vec![
                (
                    "AppleJournalEntries/Entries/2026-11-18_Morning_Walk.html",
                    apple.as_bytes(),
                ),
                ("AppleJournalEntries/Resources/TALK.mp3", audio.as_slice()),
                (
                    "AppleJournalEntries/Resources/TALK.json",
                    br#"{"date":816703380.0}"#.as_slice(),
                ),
            ],
        ),
        (
            RegistrySource::DayOne,
            "import.day_one",
            vec![
                ("Journal.json", day_one.as_bytes()),
                (member.as_str(), audio.as_slice()),
            ],
        ),
    ];
    for (source, stream, archive_members) in archives {
        let journal = tempfile::tempdir().unwrap();
        let files = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let media = files.path().join("export.zip");
        fs::write(&media, build_stored_zip(&archive_members)).unwrap();
        let reindex = IndexScan {
            journal: journal.path().to_owned(),
        };
        let import = |timestamp: &str| {
            run_with_seams(
                RegistryDispatch {
                    source,
                    media: media.clone(),
                    timestamp: timestamp.into(),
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
                &SourceSeams {
                    pdf: &NullPdfWorker,
                    model: &NullDocumentModelClient,
                    image: &DescribedImage,
                    reindex: &reindex,
                },
            )
        };
        let (run, id) = import("20261204_150000");
        assert_eq!(run.exit_code, 0, "{stream}: {}", run.stderr);
        let id = id.unwrap();
        // The entry and the recording's good parts are in.
        let day = journal.path().join("chronicle/20261118");
        assert!(day.join(stream).is_dir(), "{stream}");
        assert!(day.join("import.audio").is_dir(), "{stream}");
        // The import says which part isn't, and why, in its records and the terminal.
        let gaps = solstone_core_import::projection::audio_gaps(journal.path(), &id);
        assert_eq!(gaps.len(), 1, "{stream}: {gaps:?}");
        let gap = &gaps[0];
        assert_eq!(gap.recorded_at.as_deref(), Some("20261118_140300"));
        // The file's audio stops partway through its second part.
        assert!(
            (330.0..335.0).contains(&gap.start_offset_seconds),
            "{gap:?}"
        );
        let end = gap.start_offset_seconds + gap.duration_seconds;
        assert!((604.0..606.0).contains(&end), "{gap:?}");
        assert!(run.stderr.contains(&gap.reason), "{}", run.stderr);
        assert!(run.stderr.contains("2026-11-18 14:03"), "{}", run.stderr);
        let shown = solstone_core_import::project_import_result(journal.path(), &id);
        assert!(shown.has_gaps, "{stream}");
        // The recording is in, so the next export doesn't bring it a second time.
        let parts = || fs::read_dir(day.join("import.audio")).unwrap().count();
        let brought = parts();
        let mut later = archive_members.clone();
        later.push(("exported.txt", b"later"));
        fs::write(&media, build_stored_zip(&later)).unwrap();
        let (again, _) = import("20261205_150000");
        assert_eq!(again.exit_code, 0, "{stream}: {}", again.stderr);
        assert_eq!(parts(), brought, "{stream}");
    }
}

#[test]
fn a_run_holds_its_journals_lock_while_it_works() {
    for (source, name) in [
        (RegistrySource::AppleJournal, "apple_journal"),
        (RegistrySource::DayOne, "day_one"),
    ] {
        /// Describes the entry's photo, and tries that journal's delete then.
        struct DeleteNow<'a>(&'a Path, &'a str, std::sync::Mutex<Vec<bool>>);
        impl solstone_core_import_sources::image::WireClient for DeleteNow<'_> {
            fn execute(
                &self,
                request: &solstone_core_generate::GenerateRequest,
            ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
            {
                let held =
                    solstone_core_retention::recording_trash::hold_entry_import(self.0, self.1)
                        .is_err();
                self.2.lock().unwrap().push(held);
                solstone_core_import_sources::image::WireClient::execute(&DescribedImage, request)
            }
        }
        let journal = tempfile::tempdir().unwrap();
        let files = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let media = files.path().join("export.zip");
        let entry = json!({"metadata": {"version": "1.0"}, "entries": [{
            "uuid": "30000000000000000000000000000002",
            "creationDate": "2026-11-18T14:03:00Z",
            "isPinned": false,
            "text": "Walked by the creek. ![](dayone-moment://p)",
            "photos": [{"identifier": "p", "md5": "bd454c7c241d392688d5ea42322030f2",
                "date": "2026-11-18T14:03:00Z"}]
        }]})
        .to_string();
        let page = br#"<html><body><div class="pageContainer">
<div class="pageHeader">Wednesday, November 18, 2026</div>
<div class="assetGrid"><div id="C" class="gridItem assetType_photo"><img src="../Resources/PHOTO.png" /></div></div>
<div class="title">Morning Walk</div>
<div class='bodyText'><p>Walked by the creek.</p></div>
</div></body></html>"#;
        let export: Vec<(&str, &[u8])> = if name == "day_one" {
            vec![
                ("Journal.json", entry.as_bytes()),
                ("photos/bd454c7c241d392688d5ea42322030f2.png", TINY_PNG),
            ]
        } else {
            vec![
                (
                    "AppleJournalEntries/Entries/2026-11-18_Morning_Walk.html",
                    page,
                ),
                ("AppleJournalEntries/Resources/PHOTO.png", TINY_PNG),
                (
                    "AppleJournalEntries/Resources/PHOTO.json",
                    br#"{"date":816703380.0}"#,
                ),
            ]
        };
        fs::write(&media, build_stored_zip(&export)).unwrap();
        let probe = DeleteNow(journal.path(), name, Default::default());
        let reindex = IndexScan {
            journal: journal.path().to_path_buf(),
        };
        let (run, _) = run_with_seams(
            RegistryDispatch {
                source,
                media,
                timestamp: "20261204_150000".into(),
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
            &SourceSeams {
                pdf: &NullPdfWorker,
                model: &NullDocumentModelClient,
                image: &probe,
                reindex: &reindex,
            },
        );
        assert_eq!(run.exit_code, 0, "{name}: {}", run.stderr);
        let refused = probe.2.into_inner().unwrap();
        assert_eq!(
            refused,
            [true],
            "{name}: asked once, for its photo, and refused"
        );
        // Done, so the delete goes ahead.
        assert!(
            solstone_core_retention::recording_trash::hold_entry_import(journal.path(), name)
                .unwrap()
                .is_some()
        );
    }
}
