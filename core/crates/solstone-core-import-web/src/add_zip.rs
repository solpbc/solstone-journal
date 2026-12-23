// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Adds one more ZIP of a split Facebook export to an import that is waiting for
//! review. The two become a new import, staged like any other, and only then is
//! the old one discarded. No waiting import is ever changed.

use std::path::Path;

use axum::http::StatusCode;
use axum::response::Response;
use serde_json::{Value, json};
use solstone_core_import::{ImportMetadata, SourceHash, read_import_metadata};
use solstone_core_import_sources::facebook::{NotCombined, SOURCE, combine};

use crate::AppState;
use crate::http::refusal;
use crate::lifecycle::{
    StagedCommitOutcome, VerifiedFileStageInput, VerifiedSourceFile, contained_import_file,
    discard_sync, metadata_failed, stage_verified_upload_file, staged_by_source_hash,
    still_waiting,
};

const COMBINED_FILE: &str = "combined.zip";

/// What a combined import takes over from the one it replaces.
pub(crate) struct Replaces {
    pub id: String,
    /// The choices already made, by their name in `import.json`.
    pub choices: Vec<(&'static str, Value)>,
}

/// Why a ZIP was not added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotAdded {
    /// The import has started, or is gone.
    NotWaiting,
    Not(NotCombined),
}

impl NotAdded {
    /// The ZIP was fine and brought nothing, so the page can ask for another.
    fn brought_nothing(self) -> bool {
        matches!(
            self,
            Self::Not(NotCombined::AlreadyThere | NotCombined::NoneWanted)
        )
    }

    pub(crate) fn response(self) -> Response {
        let (code, message) = match self {
            Self::NotWaiting => (
                "add_not_waiting",
                "journal.window.import.response.error.add.not.waiting",
            ),
            Self::Not(NotCombined::Unreadable) => (
                "add_unreadable",
                "journal.window.import.response.error.add.unreadable",
            ),
            Self::Not(NotCombined::HoldsRecords) => (
                "add_holds_records",
                "journal.window.import.response.error.add.holds.records",
            ),
            Self::Not(NotCombined::EncryptedChats) => (
                "add_encrypted_chats",
                "journal.window.import.response.error.add.encrypted.chats",
            ),
            Self::Not(NotCombined::SeveralFolders) => (
                "add_several_folders",
                "journal.window.import.response.error.add.several.folders",
            ),
            Self::Not(NotCombined::TooLarge) => (
                "add_too_large",
                "journal.window.import.response.error.add.too.large",
            ),
            Self::Not(NotCombined::NoSpace) => (
                "add_no_space",
                "journal.window.import.response.error.add.no.space",
            ),
            Self::Not(NotCombined::AlreadyThere) => (
                "add_already_there",
                "journal.window.import.response.error.add.already.there",
            ),
            Self::Not(NotCombined::NoneWanted) => (
                "add_none_wanted",
                "journal.window.import.response.error.add.none.wanted",
            ),
        };
        let status = if self == Self::Not(NotCombined::NoSpace) {
            StatusCode::INSUFFICIENT_STORAGE
        } else {
            StatusCode::CONFLICT
        };
        refusal(
            status,
            json!({"error": "", "reason_code": code, "brought_nothing": self.brought_nothing()}),
            message,
        )
    }
}

/// The import a ZIP can be added to: a Facebook export nobody has started.
pub(crate) fn waiting(root: &Path, id: &str) -> Option<ImportMetadata> {
    let metadata = read_import_metadata(root, id).ok()?;
    (metadata.get("source_hint").and_then(Value::as_str) == Some(SOURCE)
        && still_waiting(root, id, &metadata))
    .then_some(metadata)
}

/// Room for the combined file and the copy its review makes, beside the upload.
pub(crate) fn space_needed(metadata: &ImportMetadata, added: u64) -> u64 {
    let held = metadata
        .get("file_size")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    held.saturating_add(added).saturating_mul(2)
}

/// A checked upload to add, in its own private folder.
pub(crate) struct Addition<'a> {
    pub to: &'a str,
    pub zip: &'a Path,
    pub hash: &'a SourceHash,
    pub folder: &'a Path,
    pub client_item_id: String,
}

/// Combine and stage. The caller holds the start lock of the waiting import.
pub(crate) fn add(
    state: &AppState,
    addition: Addition<'_>,
) -> Result<StagedCommitOutcome, NotAdded> {
    let root = &state.root;
    let failed = |detail: String| StagedCommitOutcome {
        response: metadata_failed(detail),
        import_id: None,
    };
    let old = waiting(root, addition.to).ok_or(NotAdded::NotWaiting)?;
    let text = |key: &str| old.get(key).and_then(Value::as_str).map(str::to_owned);
    let held = text("file_path")
        .as_deref()
        .and_then(|path| Path::new(path).file_name()?.to_str())
        .and_then(|name| {
            Some((
                name.to_owned(),
                contained_import_file(root, addition.to, name).ok()?,
            ))
        });
    let Some((filename, held)) = held else {
        return Err(NotAdded::NotWaiting);
    };
    let selection = old
        .get("bulk_selection")
        .and_then(solstone_core_import::size::bulk_selection)
        .unwrap_or_default();
    let combined = addition.folder.join(COMBINED_FILE);
    // A stop can leave a partial one from an earlier try.
    if let Err(error) = std::fs::remove_file(&combined)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Ok(failed(error.to_string()));
    }
    let zone = solstone_core_journal_config::owner_zone(root);
    match combine(&held, addition.zip, &combined, &selection, &zone) {
        Ok(Ok(_)) => {}
        Ok(Err(reason)) => return Err(NotAdded::Not(reason)),
        // Its message can name a file, and files here are named for people.
        Err(error) => return Ok(failed(format!("could not combine: {:?}", error.kind()))),
    }
    let file_size = match std::fs::metadata(&combined) {
        Ok(metadata) => metadata.len(),
        Err(error) => return Ok(failed(error.to_string())),
    };
    let kept = |key: &'static str| Some((key, old.get(key)?.clone()));
    let mut data = json!({"source_hint": SOURCE});
    for key in [
        "setting",
        "area",
        "device_noun",
        "imported_via",
        "client",
        "observer_handle",
    ] {
        if let Some((_, value)) = kept(key) {
            data[key] = value;
        }
    }
    let outcome = stage_verified_upload_file(
        state,
        VerifiedFileStageInput {
            original_filename: text("original_filename").unwrap_or_else(|| filename.clone()),
            filename,
            mime_type: text("mime_type"),
            file_size,
            precomputed_hash: None,
            source_file: VerifiedSourceFile::UploadPart(combined),
            client_item_id: addition.client_item_id,
            data,
            context: None,
            replaces: Some(Replaces {
                id: addition.to.to_owned(),
                choices: ["bulk_selection", "bulk_keep_original"]
                    .into_iter()
                    .filter_map(kept)
                    .collect(),
            }),
        },
    );
    let Some(new) = outcome.import_id.as_deref() else {
        return Ok(outcome);
    };
    // Everything the old one held is in the new one. If this fails, the next
    // sweep finishes it.
    if new != addition.to {
        discard_sync(root, state.route.as_deref(), addition.to);
    }
    // The ZIP may also be waiting by itself, refused for having no posts.
    if let Some(alone) = staged_by_source_hash(root, addition.hash, Some(SOURCE))
        && let Some(id) = alone.get("import_id").and_then(Value::as_str)
        && id != new
        && id != addition.to
    {
        discard_sync(root, state.route.as_deref(), id);
    }
    Ok(outcome)
}

/// Discard an import whose combined one is there. A stop can leave both.
pub(crate) fn finish_replaced(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root.join("imports")) else {
        return;
    };
    for entry in entries.flatten() {
        let id = entry.file_name().to_string_lossy().into_owned();
        if id.starts_with('.') {
            continue;
        }
        if let Ok(metadata) = read_import_metadata(root, &id)
            && let Some(old) = metadata.get("replaces").and_then(Value::as_str)
            && old != id
            && waiting(root, old).is_some()
        {
            discard_sync(root, None, old);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::path::{Path, PathBuf};

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use solstone_core_import::{read_import_metadata, write_import_metadata};
    use tempfile::TempDir;
    use tower::ServiceExt;
    use zip::write::SimpleFileOptions;

    use super::finish_replaced;
    use crate::uploads::UPLOAD_COLLECTION_PATH as UPLOADS;

    const POSTS: &str =
        "your_facebook_activity/posts/your_posts__check_ins__photos_and_videos_1.json";
    const A: &str = "your_facebook_activity/posts/media/a.jpg";
    const B: &str = "your_facebook_activity/posts/media/b.jpg";
    const JPEG: &[u8] = b"\xff\xd8\xff\xe0 a made-up picture";

    fn journal() -> TempDir {
        let parent = std::fs::canonicalize(std::env::temp_dir()).unwrap();
        let dir = TempDir::new_in(parent).unwrap();
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"timezone":"America/Denver"}"#,
        )
        .unwrap();
        dir
    }

    fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, bytes) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    /// One post that names both pictures and holds neither.
    fn words() -> Vec<u8> {
        let posts = json!([{"timestamp": 1_500_000_000, "data": [{"post": "at the pier"}],
            "attachments": [{"data": [{"media": {"uri": A}}, {"media": {"uri": B}}]}]}]);
        zipped(&[(POSTS, posts.to_string().as_bytes())])
    }

    async fn ask(root: &Path, method: &str, uri: String, body: Vec<u8>) -> (StatusCode, Value) {
        let kind = if method == "PUT" {
            "application/octet-stream"
        } else {
            "application/json"
        };
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", kind)
            .header("content-length", body.len().to_string())
            .body(Body::from(body))
            .unwrap();
        let response = crate::routes(root.to_path_buf())
            .oneshot(request)
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn create(root: &Path, item: &str, zip: &[u8], to: Option<&str>) -> (StatusCode, Value) {
        let body = json!({"client_item_id": item, "filename": "facebook.zip",
            "total_bytes": zip.len(), "source_hint": "facebook", "adds_to": to,
            "sha256": format!("{:x}", Sha256::digest(zip))});
        ask(
            root,
            "POST",
            UPLOADS.to_owned(),
            body.to_string().into_bytes(),
        )
        .await
    }

    async fn send(root: &Path, upload: &str, zip: &[u8]) {
        let uri = format!("{UPLOADS}/{upload}?offset=0");
        let (status, sent) = ask(root, "PUT", uri, zip.to_vec()).await;
        assert_eq!(status, StatusCode::OK, "{sent}");
    }

    async fn commit(root: &Path, upload: &str) -> (StatusCode, Value) {
        ask(
            root,
            "POST",
            format!("{UPLOADS}/{upload}/commit"),
            Vec::new(),
        )
        .await
    }

    /// Upload a ZIP whole. Gives the upload's id with what its commit answered.
    async fn bring(
        root: &Path,
        item: &str,
        zip: &[u8],
        to: Option<&str>,
    ) -> (String, StatusCode, Value) {
        let (status, made) = create(root, item, zip, to).await;
        assert_eq!(status, StatusCode::CREATED, "{made}");
        let upload = made["upload_id"].as_str().unwrap().to_owned();
        send(root, &upload, zip).await;
        let (status, done) = commit(root, &upload).await;
        assert!(!root.join("imports/.uploads").join(&upload).exists());
        (upload, status, done)
    }

    fn id(answer: &Value) -> String {
        let path = PathBuf::from(answer["path"].as_str().unwrap());
        let folder = path.parent().unwrap().file_name().unwrap();
        folder.to_str().unwrap().to_owned()
    }

    fn waiting_imports(root: &Path) -> Vec<String> {
        let mut out: Vec<String> = std::fs::read_dir(root.join("imports"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| !name.starts_with('.'))
            .collect();
        out.sort();
        out
    }

    fn names(answer: &Value) -> Vec<String> {
        let file = std::fs::File::open(answer["path"].as_str().unwrap()).unwrap();
        let mut zip = zip::ZipArchive::new(file).unwrap();
        let mut out: Vec<String> = (0..zip.len())
            .map(|at| zip.by_index(at).unwrap().name().unwrap().into_owned())
            .collect();
        out.sort();
        out
    }

    #[tokio::test]
    async fn a_zip_takes_the_waiting_import_forward_with_its_choices() {
        let journal = journal();
        let root = journal.path();
        let (_, status, first) = bring(root, "words", &words(), None).await;
        assert_eq!(status, StatusCode::OK, "{first}");
        let old = id(&first);
        let mut metadata = read_import_metadata(root, &old).unwrap();
        let choices = json!({"from": "2017-01-01", "pictures": "posts"});
        metadata.insert("bulk_selection".into(), choices.clone());
        metadata.insert("bulk_keep_original".into(), json!(true));
        metadata.insert("setting".into(), json!("notes"));
        write_import_metadata(root, &old, &metadata).unwrap();

        let (upload, status, second) = bring(root, "more", &zipped(&[(A, JPEG)]), Some(&old)).await;
        assert_eq!(status, StatusCode::OK, "{second}");
        let new = id(&second);
        assert_ne!(new, old);
        assert_eq!(waiting_imports(root), [new.clone()]);
        assert_eq!(names(&second), [A, POSTS]);
        let kept = read_import_metadata(root, &new).unwrap();
        assert_eq!(kept["bulk_selection"], choices);
        assert_eq!(kept["bulk_keep_original"], true);
        assert_eq!(kept["setting"], "notes");
        assert_eq!(kept["original_filename"], "facebook.zip");
        assert_eq!(kept["client_item_id"], "more");
        assert_eq!(kept["replaces"], old.as_str());
        assert!(super::waiting(root, &new).is_some());

        // The answer was lost: asking again gives the same import.
        let (status, again) = commit(root, &upload).await;
        assert_eq!((status, id(&again)), (StatusCode::OK, new.clone()));
        let zip = zipped(&[(A, JPEG)]);
        let (status, again) = create(root, "more", &zip, Some(&old)).await;
        assert_eq!(status, StatusCode::OK, "{again}");
        assert_eq!(id(&again["save_response"]), new);

        // The next ZIP goes to the import the page moved to.
        let (_, status, third) = bring(root, "last", &zipped(&[(B, JPEG)]), Some(&new)).await;
        assert_eq!(status, StatusCode::OK, "{third}");
        assert_eq!(names(&third), [A, B, POSTS]);
        assert_eq!(waiting_imports(root), [id(&third)]);
    }

    #[tokio::test]
    async fn a_zip_that_brings_nothing_leaves_the_import_as_it_was() {
        let journal = journal();
        let root = journal.path();
        let (_, _, first) = bring(root, "words", &words(), None).await;
        let old = id(&first);
        let before = std::fs::read(first["path"].as_str().unwrap()).unwrap();
        let other = "your_facebook_activity/posts/media/other.jpg";
        for (item, zip, code, nothing) in [
            ("other", zipped(&[(other, JPEG)]), "add_none_wanted", true),
            ("records", words(), "add_holds_records", false),
            ("junk", b"not a zip".to_vec(), "add_unreadable", false),
        ] {
            let (upload, status, answer) = bring(root, item, &zip, Some(&old)).await;
            assert_eq!(status, StatusCode::CONFLICT, "{answer}");
            assert_eq!(answer["reason_code"], code);
            assert_eq!(answer["brought_nothing"], nothing);
            assert!(
                answer["error"]
                    .as_str()
                    .is_some_and(|text| !text.is_empty())
            );
            // Asked again after a lost answer, it says the same.
            let (status, again) = commit(root, &upload).await;
            assert_eq!((status, &again), (StatusCode::CONFLICT, &answer));
        }
        assert_eq!(waiting_imports(root), [old]);
        assert_eq!(
            std::fs::read(first["path"].as_str().unwrap()).unwrap(),
            before
        );
    }

    #[tokio::test]
    async fn the_same_zip_waiting_alone_neither_answers_for_it_nor_stays() {
        let journal = journal();
        let root = journal.path();
        let pictures = zipped(&[(A, JPEG)]);
        let (_, status, alone) = bring(root, "alone", &pictures, None).await;
        assert_eq!(status, StatusCode::OK, "{alone}");
        let (_, _, first) = bring(root, "words", &words(), None).await;
        assert_eq!(waiting_imports(root).len(), 2);
        let (_, status, both) = bring(root, "more", &pictures, Some(&id(&first))).await;
        assert_eq!(status, StatusCode::OK, "{both}");
        assert_eq!(waiting_imports(root), [id(&both)]);
    }

    #[tokio::test]
    async fn only_an_import_nobody_started_takes_a_zip() {
        let journal = journal();
        let root = journal.path();
        let pictures = zipped(&[(A, JPEG)]);
        let (status, answer) = create(root, "gone", &pictures, Some("20260101_000000")).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(answer["reason_code"], "add_not_waiting");
        // Discarded while the ZIP was on its way.
        let (_, _, first) = bring(root, "words", &words(), None).await;
        let old = id(&first);
        let (_, made) = create(root, "late", &pictures, Some(&old)).await;
        let upload = made["upload_id"].as_str().unwrap().to_owned();
        send(root, &upload, &pictures).await;
        let discard = format!("/app/import/api/{old}/discard");
        assert_eq!(
            ask(root, "POST", discard, Vec::new()).await.0,
            StatusCode::OK
        );
        let (status, answer) = commit(root, &upload).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(answer["reason_code"], "add_not_waiting");
        assert!(waiting_imports(root).is_empty());
    }

    #[tokio::test]
    async fn a_stop_before_the_old_import_goes_is_finished_later() {
        let journal = journal();
        let root = journal.path();
        let (_, _, first) = bring(root, "words", &words(), None).await;
        let posts = json!([{"timestamp": 1_500_000_000, "data": [{"post": "both"}]}]);
        let (_, _, second) = bring(
            root,
            "both",
            &zipped(&[(POSTS, posts.to_string().as_bytes())]),
            None,
        )
        .await;
        let new = id(&second);
        let mut metadata = read_import_metadata(root, &new).unwrap();
        metadata.insert("replaces".into(), json!(id(&first)));
        write_import_metadata(root, &new, &metadata).unwrap();
        finish_replaced(root);
        assert_eq!(waiting_imports(root), [new]);
        finish_replaced(root);
        assert_eq!(waiting_imports(root).len(), 1);
    }
}
