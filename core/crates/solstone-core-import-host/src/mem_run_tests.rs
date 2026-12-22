// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::apple_journal_run_tests::{DescribedImage, TINY_PNG};
use super::{CliRun, IndexScan, RegistryDispatch, RegistrySource, SourceSeams, run_with_seams};
use serde_json::{Value, json};
use solstone_core_import::{import_trash::Imports, trash_kinds::with_kinds};
use solstone_core_import_sources::image::WireClient;
use solstone_core_import_sources::{NullDocumentModelClient, NullPdfWorker, NullWireClient};
use solstone_core_removals::{Action, Page, Surface};
use solstone_core_retention::{NoIndex, made_from::NothingMade};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const FIRST: &str = "20261220_010000";
const SECOND: &str = "20261220_020000";
const THIRD: &str = "20261220_030000";
const ZIP: &str = "mem-export.zip";

/// Each note's name, its day, and what it says after its title.
fn export(path: &Path, notes: &[(&str, &str, &str)], files: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let mut add = |name: &str, bytes: &[u8]| {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(bytes).unwrap();
    };
    let rows: Vec<Value> = notes
        .iter()
        .map(|(name, day, _)| {
            json!({"path": format!("notes/{name}.md"), "title": name, "collections": ["Garden"],
                "created_at": format!("{day}T15:00:00.123456+00:00"),
                "modified_at": "2026-12-01T09:00:00+00:00"})
        })
        .collect();
    let manifest = json!({"status": "Complete", "notes": rows, "issues": [], "attachments": []});
    add("manifest.json", &serde_json::to_vec(&manifest).unwrap());
    for (name, _, words) in notes {
        add(
            &format!("notes/{name}.md"),
            format!("{name}\n\n{words}\n\n\n").as_bytes(),
        );
    }
    for (name, bytes) in files {
        add(name, bytes);
    }
    zip.finish().unwrap();
}

fn run(journal: &Path, media: &Path, id: &str, dry_run: bool, image: &dyn WireClient) -> CliRun {
    let reindex = IndexScan {
        journal: journal.to_path_buf(),
    };
    let seams = SourceSeams {
        pdf: &NullPdfWorker,
        model: &NullDocumentModelClient,
        image,
        reindex: &reindex,
    };
    let dispatch = RegistryDispatch {
        media: media.into(),
        source: RegistrySource::Mem,
        timestamp: id.into(),
        dry_run,
        json: true,
        force: false,
        owner_timestamp: None,
        fallback_timestamp: None,
        facet: Default::default(),
        listed_moves_shown: None,
        bulk_selection: BTreeMap::new(),
    };
    run_with_seams(dispatch, journal, &seams).0
}

fn review(journal: &Path, media: &Path, id: &str) -> Value {
    let result = run(journal, media, id, true, &NullWireClient);
    assert_eq!(result.exit_code, 0, "{}", result.stderr);
    serde_json::from_str(&result.stdout).unwrap()
}

/// An uploaded export, reviewed and started as the Import page does it.
fn bring_in(journal: &Path, id: &str, source: &Path, image: &dyn WireClient) -> Value {
    let dir = journal.join("imports").join(id);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(ZIP);
    fs::copy(source, &file).unwrap();
    // The owner's keep choice for other sources has no say over this one.
    let mut meta = json!({"source_type": "mem", "source_hint": "mem", "timestamp": id,
        "file_path": file, "source_hash": solstone_core_import::hash_source(&file).unwrap().as_str(),
        "confirmation_required": true, "bulk_selection": {}, "bulk_keep_original": true});
    solstone_core_import::originals::record_staged_upload(meta.as_object_mut().unwrap(), &file);
    let write = |meta: &Value| {
        fs::write(dir.join("import.json"), serde_json::to_vec(meta).unwrap()).unwrap();
    };
    write(&meta);
    let snapshot = solstone_core_import::snapshot::create(journal, id, &file).unwrap();
    let media = dir.join(&snapshot.relative);
    let size = review(journal, &media, id);
    meta["preview"] = json!({"size": size, "source": file, "relative": snapshot.relative,
        "digest": snapshot.digest, "token": "reviewed"});
    write(&meta);
    let saved = run(journal, &media, id, false, image);
    assert_eq!(saved.exit_code, 0, "{}", saved.stderr);
    assert!(!file.exists(), "the uploaded export is still on disk");
    assert!(!media.exists(), "the reviewed copy is still on disk");
    size
}

/// The live segments of a stream; the trash leaves a marker where one was.
fn segments(journal: &Path, stream: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for day in fs::read_dir(journal.join("chronicle")).unwrap().flatten() {
        if let Ok(rows) = fs::read_dir(day.path().join(stream)) {
            found.extend(
                rows.flatten()
                    .map(|row| row.path())
                    .filter(|p| p.is_dir() && !solstone_core_segment::owner_deleted(p).unwrap()),
            );
        }
    }
    found.sort();
    found
}

fn day_of(segment: &Path) -> &str {
    let day = segment.parent().unwrap().parent().unwrap();
    day.file_name().unwrap().to_str().unwrap()
}

fn journal() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config/journal.json"),
        br#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
    (tmp, journal)
}

const BEANS: (&str, &str, &str) = (
    "Beans",
    "2024-04-09",
    "Sow after the frost. ![row](../attachments/row%201.png)",
);
const KALE: (&str, &str, &str) = ("Kale", "2025-06-01", "Slugs again.");
const LEEKS: (&str, &str, &str) = ("Leeks", "2025-08-20", "Earth them up.");

#[test]
fn notes_land_on_their_own_days_once_and_leave_with_their_import() {
    let (tmp, journal) = journal();
    let zip = tmp.path().join(ZIP);
    let picture: &[(&str, &[u8])] = &[("attachments/row 1.png", TINY_PNG)];
    export(&zip, &[BEANS, KALE], picture);
    let size = bring_in(&journal, FIRST, &zip, &DescribedImage);
    assert_eq!(size["entries"], 2);
    let notes = segments(&journal, "import.mem");
    let days: Vec<_> = notes.iter().map(|segment| day_of(segment)).collect();
    assert_eq!(days, ["20240409", "20250601"]);
    let text = fs::read_to_string(notes[0].join("note_transcript.md")).unwrap();
    assert!(text.contains("Beans") && text.contains("Sow after the frost. row"));
    assert!(text.contains("Garden"));
    let pictures = segments(&journal, "import.image");
    assert_eq!(pictures.len(), 1);
    assert_eq!(day_of(&pictures[0]), "20240409");
    assert_eq!(
        fs::read(pictures[0].join("original.png")).unwrap(),
        TINY_PNG
    );

    let again = review(&journal, &zip, SECOND);
    assert_eq!(
        (&again["entries"], &again["ready"]),
        (&json!(0), &json!(false))
    );

    export(&zip, &[BEANS, KALE, LEEKS], picture);
    assert_eq!(
        bring_in(&journal, SECOND, &zip, &DescribedImage)["entries"],
        1
    );
    assert_eq!(segments(&journal, "import.mem").len(), 3);
    assert_eq!(segments(&journal, "import.image").len(), 1);

    let surface = Surface::Web { page: Page::Import };
    let imports = Imports::new(&NoIndex, &NothingMade);
    let removed = imports
        .trash(&journal, FIRST, Action::ImportDelete, surface)
        .unwrap();
    assert_eq!(segments(&journal, "import.mem").len(), 1);
    assert!(segments(&journal, "import.image").is_empty());
    assert_eq!(review(&journal, &zip, THIRD)["entries"], 2);
    with_kinds(&journal, |kinds| {
        solstone_core_trash::attach(&journal, kinds, &removed.id, Action::Recover, surface)
    })
    .unwrap();
    assert_eq!(review(&journal, &zip, THIRD)["ready"], false);
}

struct NoFaces;

impl solstone_core_import_sources::photo_faces::PhotoFaceDetector for NoFaces {
    fn detect_photo(
        &self,
        _image: &Path,
        _journal: Option<&Path>,
        _crops: bool,
    ) -> Result<
        solstone_core_import_sources::photo_faces::DetectedPhotoFaces,
        solstone_core_import_sources::photo_faces::PhotoFaceError,
    > {
        Ok(
            solstone_core_import_sources::photo_faces::DetectedPhotoFaces {
                encoder: solstone_core_entity::faceprints::Encoder {
                    id: "test".to_owned(),
                    sha256: "0".repeat(64),
                    width: solstone_core_entity::faceprints::WIDTH,
                },
                width: 1,
                height: 1,
                faces: Vec::new(),
            },
        )
    }
}

/// Asking a model during the import would hold every note back behind it.
struct NeverAsked;

impl WireClient for NeverAsked {
    fn execute(
        &self,
        _request: &solstone_core_generate::GenerateRequest,
    ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError> {
        panic!("the import asked a model about a picture")
    }
}

#[test]
fn pictures_come_in_undescribed_and_are_described_after() {
    use solstone_core_segment::photo_observation::{
        PhotoObservationState, photo_observation_needs_retry_at, read_photo_observation,
    };
    let (tmp, journal) = journal();
    let zip = tmp.path().join(ZIP);
    export(&zip, &[BEANS, KALE], &[("attachments/row 1.png", TINY_PNG)]);
    bring_in(&journal, FIRST, &zip, &NeverAsked);
    assert_eq!(segments(&journal, "import.mem").len(), 2);
    let picture = &segments(&journal, "import.image")[0];
    let seen = read_photo_observation(picture).unwrap();
    assert_eq!(seen.state, PhotoObservationState::Pending);
    assert!(photo_observation_needs_retry_at(
        &seen,
        jiff::Timestamp::now().as_second()
    ));
    let key = picture.file_name().unwrap().to_str().unwrap();
    solstone_core_import_sources::image::retry_photo_observation_checked(
        &journal,
        day_of(picture),
        "import.image",
        key,
        &DescribedImage,
        &NoFaces,
        false,
        &|| false,
    )
    .unwrap()
    .unwrap();
    let seen = read_photo_observation(picture).unwrap();
    assert_eq!(seen.state, PhotoObservationState::Ready);
    assert!(seen.description.is_some() && seen.faces_checked);
    assert_eq!(review(&journal, &zip, SECOND)["ready"], false);
}

#[test]
fn many_pictures_can_share_a_moment_and_one_picture_two_notes() {
    let (tmp, journal) = journal();
    let zip = tmp.path().join(ZIP);
    let pictures: Vec<(String, Vec<u8>)> = (0..70u8)
        .map(|shade| {
            // A reader stops at the picture's end, so this makes each file its own.
            let bytes = [TINY_PNG, &[shade]].concat();
            (format!("attachments/{shade}.png"), bytes)
        })
        .collect();
    let files: Vec<(&str, &[u8])> = pictures
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let all: String = files
        .iter()
        .map(|(name, _)| format!("![a](../{name}) "))
        .collect();
    // Both notes carry the same second, and the second repeats a picture.
    let notes = [
        ("Beds", "2024-04-09", all.as_str()),
        ("Again", "2024-04-09", "![a](../attachments/3.png)"),
    ];
    export(&zip, &notes, &files);
    bring_in(&journal, FIRST, &zip, &NeverAsked);
    assert_eq!(segments(&journal, "import.image").len(), 70);
    assert_eq!(review(&journal, &zip, SECOND)["ready"], false);
    // A later export's picture steps past the ones already there.
    let mut later = files.clone();
    later.push(("attachments/new.png", TINY_PNG));
    let more = format!("{all}![n](../attachments/new.png)");
    export(&zip, &[("Beds", "2024-04-09", more.as_str())], &later);
    bring_in(&journal, SECOND, &zip, &NeverAsked);
    assert_eq!(segments(&journal, "import.image").len(), 71);
}

#[test]
fn a_fuller_export_adds_only_the_picture_the_first_one_lacked() {
    let (tmp, journal) = journal();
    let zip = tmp.path().join(ZIP);
    export(&zip, &[BEANS], &[]);
    let size = bring_in(&journal, FIRST, &zip, &DescribedImage);
    assert_eq!(size["ready"], true);
    assert!(segments(&journal, "import.image").is_empty());
    export(&zip, &[BEANS], &[("attachments/row 1.png", TINY_PNG)]);
    let size = bring_in(&journal, SECOND, &zip, &DescribedImage);
    assert_eq!(size["entries"], 0);
    assert_eq!(segments(&journal, "import.mem").len(), 1);
    assert_eq!(day_of(&segments(&journal, "import.image")[0]), "20240409");
}
