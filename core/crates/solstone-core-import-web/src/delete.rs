// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Deleting a whole import: its record and everything it brought in move to
//! the trash as one thing, at once. A set of imports chosen together moves
//! under one confirmation, each as its own thing.

use std::path::Path;

use axum::extract::{Path as AxumPath, State};
use axum::http::header::USER_AGENT;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::{Extension, body::Bytes};
use serde_json::{Value, json};
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    window_catalog::{ENGLISH, strings, text},
};
use solstone_core_import::import_trash::{
    ImportThings, Imports, STILL_IMPORTING, deletes_here, failure_key, import_label, import_things,
    is_import_id, kept_originals, paths_in_turn, source_of,
};
use solstone_core_import::read_import_metadata;
use solstone_core_indexer_store::RetentionIndex;
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_trash::{Chosen, SetResult, TrashError};

use crate::AppState;
use crate::http::{error, import_not_found, json as json_response};

/// The most imports one set may hold.
const SET_LIMIT: usize = 200;

#[derive(Debug, Default, serde::Deserialize)]
struct DeleteBody {
    /// Erase it now rather than leave it in the trash.
    #[serde(default)]
    erase: bool,
    /// And remove it from the backups too, as the owner chose with erase now.
    #[serde(default)]
    backups: bool,
}

#[derive(Debug, serde::Deserialize)]
struct SetBody {
    ids: Vec<String>,
    #[serde(default)]
    erase: bool,
    #[serde(default)]
    backups: bool,
}

fn bad_body() -> Response {
    error(
        StatusCode::BAD_REQUEST,
        "journal.window.import.response.error.that.delete.couldn.t.be.read",
        "invalid_request",
        "Invalid delete body".to_owned(),
        None,
    )
}

fn surface_of(headers: &HeaderMap) -> Surface {
    Surface::of_request(
        Page::Import,
        headers
            .get(USER_AGENT)
            .and_then(|value| value.to_str().ok()),
    )
}

fn imported_at(root: &Path, id: &str) -> Option<String> {
    let dir = root.join("imports").join(id);
    ["manifest.json", "import.json"].iter().find_map(|name| {
        let value: Value = serde_json::from_slice(&std::fs::read(dir.join(name)).ok()?).ok()?;
        ["imported_at", "created_at", "processed_timestamp"]
            .iter()
            .find_map(|key| value.get(*key).map(Value::to_string))
            .map(|text| text.trim_matches('"').to_owned())
    })
}

fn preview_of(root: &Path, id: &str, things: &ImportThings) -> Value {
    let bytes: u64 = things
        .paths()
        .iter()
        .map(|path| tree_bytes(&root.join(path)))
        .sum();
    let days = things.days();
    let read = solstone_core_import::project_import_result(root, id);
    let mut preview = json!({
        "id": id,
        "source": things.source,
        "imported_at": imported_at(root, id),
        "segments": things.segments.len(),
        "days": days.map(|(first, last)| json!([first, last])),
        "originals": kept_originals(root, things),
        "kept": solstone_core_import::import_trash::kept_uploads(root, things),
        "shared": things.shared.len(),
        "bytes": bytes,
        "deletes_here": deletes_here(&things.source),
        // One that never started brought nothing in, and the dialog says so.
        "never_started": read.status == solstone_core_import::ProjectionStatus::Pending
            && things.segments.is_empty(),
        // Its segments deleted earlier, waiting in the trash: an erase now of
        // it erases them too.
        "waiting": solstone_core_import::segment_trash::waiting_by_import(root)
            .get(id)
            .copied()
            .unwrap_or(0),
    });
    // A Strava import is its workouts; an Apple Health or Oura import can leave
    // some of what it wrote on days another import here also wrote to.
    if things.source == solstone_core_import::body_trash::STRAVA {
        preview["workouts"] = json!(things.workouts.len());
    } else if solstone_core_import::body_trash::is_body_source(&things.source) {
        preview["shared_days"] = json!(things.shared_days);
    }
    preview
}

fn tree_bytes(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    std::fs::read_dir(path)
        .map(|listing| {
            listing
                .flatten()
                .map(|entry| tree_bytes(&entry.path()))
                .sum()
        })
        .unwrap_or(0)
}

/// What deleting an import would take: its source, when it came in, and how
/// much of the journal it brought.
pub(crate) async fn preview(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    if !is_import_id(&id) {
        return import_not_found("Import not found");
    }
    let root = state.root.clone();
    match tokio::task::spawn_blocking(move || {
        import_things(&root, &id).map(|things| {
            if things.source == "daylio" && things.unreadable > 0 {
                Err(TrashError::Held(
                    solstone_core_import::import_trash::PART_UNREADABLE.to_owned(),
                ))
            } else {
                Ok(preview_of(&root, &id, &things))
            }
        })
    })
    .await
    {
        Ok(Some(Ok(preview))) => json_response(StatusCode::OK, preview),
        Ok(Some(Err(err))) => trash_error(&err, None),
        Ok(None) => import_not_found("Import not found"),
        Err(_) => failed("the delete preview stopped"),
    }
}

fn failed(detail: &str) -> Response {
    error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "journal.window.import.response.error.your.journal.couldn.t.finish.that",
        "import_delete_failed",
        detail.to_owned(),
        None,
    )
}

/// The shared note that keeps a Daylio import here, for the words that name it. None for any other
/// refusal.
fn kept_by(root: &Path, id: &str, error: &TrashError) -> Option<Value> {
    if failure_key(error) != "note_unreadable" {
        return None;
    }
    let things = import_things(root, id)?;
    let mut place = things.unreadable_notes.first()?.split('/').skip(1);
    Some(json!({"day": place.next()?, "segment": place.nth(1)?}))
}

fn trash_error(error_value: &TrashError, kept_by: Option<Value>) -> Response {
    match error_value {
        TrashError::Missing(_) | TrashError::NotInTrash => import_not_found("Import not found"),
        TrashError::Held(_) | TrashError::InFlight => {
            let mut body =
                crate::http::error_body("", "import_delete_held", error_value.to_string(), None);
            body["key"] = json!(failure_key(error_value));
            if let Some(note) = kept_by {
                body["note"] = note;
            }
            crate::http::refusal(
                StatusCode::CONFLICT,
                body,
                "journal.window.import.response.error.that.import.couldn.t.be.moved",
            )
        }
        other => error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "journal.window.import.response.error.your.journal.couldn.t.move.that",
            "import_delete_failed",
            other.to_string(),
            None,
        ),
    }
}

/// What keeps an import from being deleted whole, as it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stays {
    /// It runs, or a start of it waits its turn.
    Importing,
    /// It goes another way. A merge isn't one thing, a recording folder goes
    /// with the archive it was read into, and an upload waiting for review is
    /// started or discarded on its own page, where a ZIP may still be coming in
    /// for it.
    Elsewhere,
}

/// Whether anything keeps import `id` here, read as its `status` says it stands.
/// A delete asks again holding the import's start lock: a start is on its
/// record by then, or waits and finds the import gone.
pub(crate) fn stays(state: &AppState, id: &str, status: Option<&str>) -> Option<Stays> {
    let root = &state.root;
    if !deletes_here(&source_of(root, id)) {
        return Some(Stays::Elsewhere);
    }
    let retained = state.route.as_ref().is_some_and(|slot| slot.retains(id));
    if retained || status == Some("running") {
        return Some(Stays::Importing);
    }
    if status != Some("pending") {
        return None;
    }
    let goes_elsewhere = read_import_metadata(root, id).map_or(true, |metadata| {
        // A file read where it lies has no review on its page.
        let reviewed = metadata.get("is_local_path").and_then(Value::as_bool) != Some(true);
        (reviewed && crate::lifecycle::still_waiting(root, id, &metadata))
            || (crate::audio_archive::selected(&metadata)
                && !matches!(crate::audio_archive::run_id(root, &metadata), Ok(None)))
    });
    goes_elsewhere.then_some(Stays::Elsewhere)
}

/// The same, with the status read now.
fn stays_now(state: &AppState, id: &str) -> Option<Stays> {
    let status = solstone_core_import::project_import_result(&state.root, id).status;
    stays(state, id, status.as_str())
}

fn elsewhere() -> Response {
    error(
        StatusCode::CONFLICT,
        "journal.window.import.response.error.this.import.can.t.be.deleted",
        "import_delete_elsewhere",
        "not deleted as a whole here".to_owned(),
        None,
    )
}

/// Move one import to the trash; `{"erase": true}` erases it at once.
pub(crate) async fn delete(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    solstone_core_import_sources::daylio::ensure_daylio_recomposer_registered();
    if !is_import_id(&id) {
        return import_not_found("Import not found");
    }
    let request: DeleteBody = if body.iter().all(u8::is_ascii_whitespace) {
        DeleteBody::default()
    } else {
        match serde_json::from_slice(&body) {
            Ok(request) => request,
            Err(_) => return bad_body(),
        }
    };
    let surface = surface_of(&headers);
    let root = state.root.clone();
    let asked = (root.clone(), id.clone());
    let guard = crate::start_lock::acquire(&root, &id).await;
    let outcome = tokio::task::spawn_blocking(move || {
        let _guard = guard;
        if import_things(&root, &id).is_none() {
            return Err(TrashError::Missing("import".to_owned()));
        }
        match stays_now(&state, &id) {
            Some(Stays::Importing) => return Err(TrashError::Held(STILL_IMPORTING.to_owned())),
            Some(Stays::Elsewhere) => return Ok(None),
            None => {}
        }
        let index = RetentionIndex::new(&root);
        let made = solstone_core_import::made_from::MadeFromIt::new();
        let item =
            match Imports::new(&index, &made).trash(&root, &id, Action::ImportDelete, surface) {
                Ok(item) => item,
                Err(TrashError::Unfinished(item_id)) => solstone_core_trash::item(&root, &item_id)?
                    .ok_or(TrashError::Unfinished(item_id))?,
                Err(error) => return Err(error),
            };
        let erased = request.erase
            && match solstone_core_import::trash_kinds::with_kinds(&root, |kinds| {
                solstone_core_import::trash_kinds::erased(
                    &root,
                    &item.id,
                    solstone_core_trash::erase_with(
                        &root,
                        kinds,
                        &item.id,
                        Action::ImportDelete,
                        surface,
                        None,
                        request.backups,
                    ),
                )
            }) {
                Ok(()) => true,
                Err(error) => {
                    log::warn!("trash item {}: erase now was refused: {error}", item.id);
                    false
                }
            };
        // Its holds are released: search may wait for its writer now.
        Ok(Some((item, erased, made.refresh_search(&root))))
    })
    .await;
    match outcome {
        Ok(Ok(Some((item, erased, search)))) => {
            let mut body = moved(&item.id, &item.erase_at, request.erase, erased);
            body["search"] = json!(search);
            json_response(StatusCode::OK, body)
        }
        Ok(Ok(None)) => elsewhere(),
        Ok(Err(refused)) => tokio::task::spawn_blocking(move || {
            let note = kept_by(&asked.0, &asked.1, &refused);
            trash_error(&refused, note)
        })
        .await
        .unwrap_or_else(|_| failed("the delete task stopped")),
        Err(_) => failed("the delete task stopped"),
    }
}

fn moved(id: &str, erase_at: &str, asked: bool, erased: bool) -> Value {
    match (asked, erased) {
        (true, true) => json!({"success": true, "erased": true}),
        (true, false) => json!({
            "success": true,
            "erased": false,
            "erase_failed": true,
            "trash": {"id": id, "erase_at": erase_at},
        }),
        (false, _) => json!({"success": true, "trash": {"id": id, "erase_at": erase_at}}),
    }
}

/// Move a set of imports to the trash under one confirmation, each as its own
/// thing. One refused never stops the rest; a stop part-way through finishes
/// when the journal starts again.
pub(crate) async fn delete_set(
    State(state): State<AppState>,
    selected_locale: Option<Extension<ResponseLocale>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    solstone_core_import_sources::daylio::ensure_daylio_recomposer_registered();
    let locale = selected_locale.map_or(ENGLISH, |Extension(locale)| locale.0);
    let Ok(request) = serde_json::from_slice::<SetBody>(&body) else {
        return bad_body();
    };
    if request.ids.is_empty() || request.ids.len() > SET_LIMIT {
        return bad_body();
    }
    let surface = surface_of(&headers);
    let root = state.root.clone();
    let mut ids: Vec<String> = Vec::new();
    for id in request.ids {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    // As for one import, each waits for a start of it already under way. In
    // one order, so two sets can't wait on each other.
    let mut gates: Vec<String> = ids.iter().filter(|id| is_import_id(id)).cloned().collect();
    gates.sort();
    let mut guards = Vec::with_capacity(gates.len());
    for id in &gates {
        guards.push(crate::start_lock::acquire(&root, id).await);
    }
    let outcome = tokio::task::spawn_blocking(move || {
        let _guards = guards;
        let mut failed = Vec::new();
        let mut chosen = Vec::new();
        let mut order = Vec::new();
        for id in ids {
            let things = is_import_id(&id)
                .then(|| import_things(&root, &id))
                .flatten();
            match things {
                None => failed.push(json!({"id": id, "key": "other", "reason": text(locale, "journal.window.import.response.error.that.import.isn.t.in.your")})),
                Some(things) => {
                    match stays_now(&state, &id) {
                        Some(Stays::Importing) => {
                            let held = TrashError::Held(STILL_IMPORTING.to_owned());
                            failed.push(json!({"id": id, "key": failure_key(&held), "reason": crate_reason(locale, &held)}));
                            continue;
                        }
                        Some(Stays::Elsewhere) => {
                            failed.push(json!({"id": id, "key": "other", "reason": text(locale, "journal.window.import.response.removal.set.not.allowed")}));
                            continue;
                        }
                        None => {}
                    }
                    if things.unreadable > 0 {
                        failed.push(json!({"id": id, "key": "other", "reason": text(locale, "journal.window.import.response.removal.set.unreadable")}));
                        continue;
                    }
                    chosen.push(Chosen {
                        unit: Unit::Import {
                            source: things.source.clone(),
                            id: id.clone(),
                        },
                        paths: things.paths(),
                        label: import_label(&root, &id),
                    });
                    order.push(id);
                }
            }
        }
        let mut done = Vec::new();
        let mut search = None;
        if !chosen.is_empty() {
            let (results, now) =
                solstone_core_import::trash_kinds::with_kinds_search(&root, |kinds| {
                    solstone_core_trash::detach_set_with(
                        &root,
                        kinds,
                        chosen,
                        Action::ImportDelete,
                        surface,
                        request.erase,
                        request.backups,
                    )
                });
            let results = results?;
            search = Some(now);
            for (id, result) in order.into_iter().zip(results) {
                match result {
                    SetResult::Moved { item, erased } => done.push(json!({
                        "id": id,
                        "result": moved(&item.id, &item.erase_at, request.erase, erased),
                    })),
                    SetResult::Refused(error) => {
                        failed.push(json!({
                            "id": id,
                            "key": failure_key(&error),
                            "note": kept_by(&root, &id, &error),
                            "reason": crate_reason(locale, &error),
                        }));
                    }
                }
            }
        }
        Ok::<_, TrashError>(json!({"done": done, "failed": failed, "search": search}))
    })
    .await;
    match outcome {
        Ok(Ok(payload)) => json_response(StatusCode::OK, payload),
        Ok(Err(error_value)) => trash_error(&error_value, None),
        Err(_) => failed("the delete task stopped"),
    }
}

/// What erasing these imports now does with originals of theirs that wait in the
/// trash, for the delete dialog: for the ones the erase would take, in the order
/// it takes them. Reads only.
pub(crate) async fn originals(State(state): State<AppState>, body: Bytes) -> Response {
    let Ok(SetBody { ids, .. }) = serde_json::from_slice(&body) else {
        return bad_body();
    };
    let read = move || {
        solstone_core_trash::originals_within(&state.root, &[], || {
            let goes: Vec<String> = ids
                .into_iter()
                .filter(|id| is_import_id(id) && stays_now(&state, id).is_none())
                .collect();
            Ok(paths_in_turn(&state.root, &goes))
        })
    };
    let detail = match tokio::task::spawn_blocking(read).await {
        Ok(Ok(originals)) => return json_response(StatusCode::OK, json!(originals)),
        Ok(Err(error)) => error.cause(),
        Err(error) => error.to_string(),
    };
    error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "journal.window.transcripts.response.error.your.journal.couldn.t.read.what",
        "originals_unchecked",
        detail,
        None,
    )
}

/// Why one thing of a set didn't move, in words the owner can read.
fn crate_reason(locale: &str, error: &TrashError) -> String {
    match error {
        TrashError::Missing(_) | TrashError::NotInTrash => text(
            locale,
            "journal.window.import.response.error.that.import.isn.t.in.your",
        ),
        TrashError::Held(reason) => strings(
            locale,
            "journal.window.import.response.removal.set.held",
            [("reason", reason)],
        ),
        _ => text(locale, "journal.window.import.response.removal.set.failed"),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, reason = "test code")]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, StatusCode};
    use serde_json::{Value, json};
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;
    use tower::ServiceExt;

    const ID: &str = "20260801_090000";
    const SEGMENT: &str = "chronicle/20260801/import.document/090000_0";

    fn write(root: &Path, rel: &str, bytes: &[u8]) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn journal() -> TempDir {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        write(
            root.path(),
            &format!("imports/{ID}/import.json"),
            json!({"import_id": ID, "original_filename": "report.pdf", "source_hint": "document"})
                .to_string()
                .as_bytes(),
        );
        write(
            root.path(),
            &format!("imports/{ID}/content_manifest.jsonl"),
            json!({"id": "1", "segments": [{"day": "20260801", "key": "090000_0"}]})
                .to_string()
                .as_bytes(),
        );
        write(
            root.path(),
            &format!("imports/{ID}/manifest.json"),
            br#"{"source_type": "document"}"#,
        );
        write(root.path(), &format!("{SEGMENT}/original.pdf"), b"%PDF");
        write(
            root.path(),
            &format!("{SEGMENT}/document_transcript.md"),
            b"text",
        );
        root
    }

    async fn call(root: &Path, method: Method, uri: &str, body: Value) -> (StatusCode, Value) {
        let response = crate::routes(root.to_path_buf())
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[tokio::test]
    async fn the_preview_says_what_the_import_holds() {
        let root = journal();
        let (status, preview) = call(
            root.path(),
            Method::GET,
            &format!("/app/import/api/imports/{ID}/delete"),
            Value::Null,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{preview}");
        assert_eq!(preview["source"], "document");
        assert_eq!(preview["segments"], 1);
        assert_eq!(preview["originals"], 1);
        assert_eq!(preview["days"], json!(["20260801", "20260801"]));
        assert_eq!(preview["deletes_here"], true);
    }

    #[tokio::test]
    async fn a_delete_moves_the_whole_import_to_the_trash_with_its_file_name() {
        let root = journal();
        let (status, body) = call(
            root.path(),
            Method::DELETE,
            &format!("/app/import/api/imports/{ID}"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body["trash"]["id"].is_string());
        assert!(!root.path().join("imports").join(ID).exists());
        assert!(!root.path().join(SEGMENT).join("original.pdf").exists());
        let items = solstone_core_trash::list(root.path()).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label.as_deref(), Some("report.pdf"));
        // Gone from the page, so a second delete finds nothing.
        let (again, _) = call(
            root.path(),
            Method::DELETE,
            &format!("/app/import/api/imports/{ID}"),
            json!({}),
        )
        .await;
        assert_eq!(again, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_prior_audio_folder_recording_can_still_be_moved_to_the_trash() {
        let root = journal();
        let path = root.path();
        let segment = "chronicle/20260801/import.audio/090000_300";
        let original = format!("{segment}/imported_audio.opus");
        write(path, &original, b"synthetic audio");
        let checkpoint = br#"{"backend":"audio","files":{"voice-memo.opus":{"status":"imported","hash":"fixture"}}}"#;
        write(path, "imports/audio.json", checkpoint);
        std::fs::remove_file(path.join(format!("imports/{ID}/content_manifest.jsonl"))).unwrap();
        write(
            path,
            &format!("imports/{ID}/manifest.json"),
            br#"{"source_type":"audio"}"#,
        );
        write(
            path,
            &format!("imports/{ID}/import.json"),
            br#"{"original_filename":"voice-memo.opus","import_id":"20260801_090000"}"#,
        );
        write(
            path, &format!("imports/{ID}/imported.json"),
            br#"{"schema":"solstone.import.publication.v1","status":"success","segments":[{"day":"20260801","segment":"090000_300","stream":"import.audio"}],"indexing":[],"day_markers":[]}"#,
        );
        let (status, preview) = call(
            path,
            Method::GET,
            &format!("/app/import/api/imports/{ID}/delete"),
            Value::Null,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{preview}");
        assert_eq!(preview["source"], "audio");
        assert_eq!(preview["segments"], 1);

        let (status, body) = call(
            path,
            Method::DELETE,
            &format!("/app/import/api/imports/{ID}"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(!path.join(&original).exists());
        assert!(!path.join("imports").join(ID).exists());
        let items = solstone_core_trash::list(path).unwrap();
        assert_eq!(items[0].label.as_deref(), Some("voice-memo.opus"));
        assert_eq!(
            std::fs::read(path.join("imports/audio.json")).unwrap(),
            checkpoint
        );
    }

    #[tokio::test]
    async fn a_file_whose_import_is_in_the_trash_imports_again() {
        let root = journal();
        let file = root.path().join("report.pdf");
        fs::write(&file, b"%PDF report").unwrap();
        let hash = solstone_core_import::hash_source(&file).unwrap();
        write(
            root.path(),
            &format!("imports/{ID}/manifest.json"),
            json!({"source_type": "document", "source_hash": hash.as_str(), "entry_count": 1})
                .to_string()
                .as_bytes(),
        );
        let save = |item: &str| json!({"client_item_id": item, "path": file});

        // While its import is still in the journal, the same file is refused.
        let (status, live) = call(
            root.path(),
            Method::POST,
            "/app/import/api/save-path",
            save("again"),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{live}");
        assert_eq!(live["kind"], "already_imported");

        let (status, body) = call(
            root.path(),
            Method::DELETE,
            &format!("/app/import/api/imports/{ID}"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");

        // In the trash, it is no longer what's in the journal: the file comes back.
        let (status, again) = call(
            root.path(),
            Method::POST,
            "/app/import/api/save-path",
            save("back"),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{again}");
        assert_ne!(again["timestamp"], ID);
    }

    #[tokio::test]
    async fn erase_now_leaves_nothing_in_the_trash() {
        let root = journal();
        let (status, body) = call(
            root.path(),
            Method::DELETE,
            &format!("/app/import/api/imports/{ID}"),
            json!({"erase": true}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["erased"], true);
        assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_set_reports_each_import_and_keys_what_it_refused() {
        let root = journal();
        let (status, body) = call(
            root.path(),
            Method::POST,
            "/app/import/api/imports/delete",
            json!({"ids": [ID, "20260802_090000"]}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["done"].as_array().unwrap().len(), 1);
        assert_eq!(body["done"][0]["id"], ID);
        assert_eq!(body["failed"][0]["id"], "20260802_090000");
        assert_eq!(body["failed"][0]["key"], "other");
    }

    const FILE: &str = "imports/20260801_090000/20260801_090000_memo.m4a";

    /// An upload from before saved starts were kept: it was never started.
    fn never_started() -> TempDir {
        let root = TempDir::new().unwrap();
        write(
            root.path(),
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        write(root.path(), FILE, b"synthetic audio");
        write(
            root.path(),
            &format!("imports/{ID}/import.json"),
            json!({
                "original_filename": "memo.m4a",
                "file_size": 15,
                "file_path": root.path().join(FILE),
                "mime_type": "audio/mp4",
                "upload_timestamp": 1_785_574_800_000_u64,
            })
            .to_string()
            .as_bytes(),
        );
        root
    }

    fn change(root: &Path, change: impl FnOnce(&mut Value)) {
        let path = root.join(format!("imports/{ID}/import.json"));
        let mut record: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        change(&mut record);
        fs::write(path, record.to_string()).unwrap();
    }

    async fn deletable(root: &Path) -> (Value, bool, bool) {
        let one = format!("/app/import/api/{ID}");
        let (status, detail) = call(root, Method::GET, &one, Value::Null).await;
        assert_eq!(status, StatusCode::OK, "{detail}");
        let (status, list) = call(root, Method::GET, "/app/import/api/list", Value::Null).await;
        assert_eq!(status, StatusCode::OK, "{list}");
        (
            detail["status"].clone(),
            detail["deletable"].as_bool().unwrap(),
            list["imports"][0]["deletable"].as_bool().unwrap(),
        )
    }

    async fn delete_one(root: &Path, body: Value) -> (StatusCode, Value) {
        let one = format!("/app/import/api/imports/{ID}");
        call(root, Method::DELETE, &one, body).await
    }

    async fn delete_as_set(root: &Path) -> (StatusCode, Value) {
        let set = "/app/import/api/imports/delete";
        call(root, Method::POST, set, json!({"ids": [ID]})).await
    }

    #[tokio::test]
    async fn an_import_that_never_started_goes_to_the_trash_and_comes_back_as_it_was() {
        let root = never_started();
        let path = root.path();
        let record = fs::read(path.join(format!("imports/{ID}/import.json"))).unwrap();
        assert_eq!(deletable(path).await, (json!("pending"), true, true));
        let one = format!("/app/import/api/imports/{ID}/delete");
        let (_, preview) = call(path, Method::GET, &one, Value::Null).await;
        assert_eq!(preview["never_started"], true, "{preview}");
        assert_eq!(preview["segments"], 0);
        assert_eq!(preview["kept"], 1);

        let (status, body) = delete_one(path, json!({})).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(!path.join("imports").join(ID).exists());
        let item = body["trash"]["id"].as_str().unwrap().to_owned();
        let back = solstone_core_import::trash_kinds::with_kinds(path, |kinds| {
            solstone_core_trash::attach(
                path,
                kinds,
                &item,
                super::Action::Recover,
                super::Surface::Web {
                    page: super::Page::Settings,
                },
            )
        });
        assert!(back.is_ok(), "{back:?}");
        assert_eq!(
            fs::read(path.join(format!("imports/{ID}/import.json"))).unwrap(),
            record
        );
        assert_eq!(fs::read(path.join(FILE)).unwrap(), b"synthetic audio");
        assert_eq!(deletable(path).await, (json!("pending"), true, true));
    }

    #[tokio::test]
    async fn an_import_that_never_started_can_be_erased_now() {
        let root = never_started();
        let (status, body) = delete_one(root.path(), json!({"erase": true})).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["erased"], true, "{body}");
        assert!(!root.path().join("imports").join(ID).exists());
        assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
    }

    async fn stays_as_importing(root: &Path) {
        assert_eq!(deletable(root).await, (json!("running"), false, false));
        let (status, body) = delete_one(root, json!({})).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["key"], "importing");
        let (status, body) = delete_as_set(root).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["done"], json!([]));
        assert_eq!(body["failed"][0]["key"], "importing");
        assert!(root.join(FILE).is_file());
    }

    fn now_ms() -> u64 {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        u64::try_from(now.unwrap().as_millis()).unwrap()
    }

    #[tokio::test]
    async fn an_import_whose_start_waits_its_turn_is_not_deleted() {
        let root = never_started();
        change(root.path(), |record| {
            record["task_id"] = json!(now_ms().to_string());
        });
        stays_as_importing(root.path()).await;
    }

    #[tokio::test]
    async fn a_running_import_is_not_deleted() {
        let root = never_started();
        solstone_core_import::admit_running_attempt(root.path(), ID, now_ms(), None).unwrap();
        stays_as_importing(root.path()).await;
        solstone_core_import::metadata::release_attempt(root.path(), ID);
    }

    #[tokio::test]
    async fn an_import_the_app_holds_as_accepted_work_is_not_deleted() {
        let root = never_started();
        let slot = std::sync::Arc::new(crate::ImportRouteSlot::new());
        slot.remember(ID);
        let app = crate::routes_with_embedded(root.path().to_path_buf(), slot);
        for (method, uri, body) in [
            (Method::GET, format!("/app/import/api/{ID}"), Value::Null),
            (
                Method::DELETE,
                format!("/app/import/api/imports/{ID}"),
                json!({}),
            ),
        ] {
            let request = Request::builder().method(&method).uri(uri);
            let request = request.header("content-type", "application/json");
            let answer = app
                .clone()
                .oneshot(request.body(Body::from(body.to_string())).unwrap())
                .await
                .unwrap();
            let status = answer.status();
            let bytes = to_bytes(answer.into_body(), usize::MAX).await.unwrap();
            let answer: Value = serde_json::from_slice(&bytes).unwrap();
            if method == Method::GET {
                assert_eq!(answer["deletable"], false, "{answer}");
            } else {
                assert_eq!(status, StatusCode::CONFLICT, "{answer}");
                assert_eq!(answer["key"], "importing");
            }
        }
        assert!(root.path().join(FILE).is_file());
    }

    /// Its own page starts it or discards it, and may be adding a ZIP to it.
    #[tokio::test]
    async fn an_upload_waiting_for_review_is_not_deleted_here() {
        let root = never_started();
        let review = |record: &mut Value| {
            record["import_id"] = json!(ID);
            record["source_hash"] = json!("a".repeat(64));
            let mut map = record.as_object().unwrap().clone().into_iter().collect();
            solstone_core_import::saved_start::initialize_saved_start(&mut map, ID).unwrap();
            *record = json!(map);
        };
        change(root.path(), review);
        assert_eq!(
            deletable(root.path()).await,
            (json!("pending"), false, false)
        );
        let (status, body) = delete_one(root.path(), json!({})).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        let (_, body) = delete_as_set(root.path()).await;
        assert_eq!(body["done"], json!([]), "{body}");
        assert!(root.path().join(FILE).is_file());
        // A file read where it lies has no review on its page.
        change(root.path(), |record| record["is_local_path"] = json!(true));
        assert_eq!(deletable(root.path()).await, (json!("pending"), true, true));
    }

    #[tokio::test]
    async fn a_strava_import_moves_its_own_workouts_and_a_merge_stays_out() {
        let root = journal();
        write(
            root.path(),
            &format!("imports/{ID}/manifest.json"),
            br#"{"source_type": "strava"}"#,
        );
        // Its own tile, and one an earlier import wrote that this one listed.
        let own = "chronicle/20260801/import.strava/070000_300";
        let earlier = "chronicle/20260801/import.strava/080000_300";
        write(
            root.path(),
            &format!("{own}/workout.json"),
            json!({"import_id": ID, "activity_id": 11})
                .to_string()
                .as_bytes(),
        );
        write(
            root.path(),
            &format!("{earlier}/workout.json"),
            json!({"import_id": "20260701_090000", "activity_id": 12})
                .to_string()
                .as_bytes(),
        );
        let (_, preview) = call(
            root.path(),
            Method::GET,
            &format!("/app/import/api/imports/{ID}/delete"),
            json!({}),
        )
        .await;
        assert_eq!(preview["workouts"], 1, "{preview}");
        assert_eq!(preview["segments"], 1, "{preview}");
        let (status, body) = call(
            root.path(),
            Method::DELETE,
            &format!("/app/import/api/imports/{ID}"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(!root.path().join("imports").join(ID).exists());
        assert!(root.path().join(own).join("tombstone.json").is_file());
        assert!(root.path().join(earlier).join("workout.json").is_file());

        // A journal archive merge still isn't one thing.
        let merged = "20260803_090000";
        write(
            root.path(),
            &format!("imports/{merged}/manifest.json"),
            br#"{"source_type": "journal_archive"}"#,
        );
        let (status, body) = call(
            root.path(),
            Method::DELETE,
            &format!("/app/import/api/imports/{merged}"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["reason_code"], "import_delete_elsewhere");
    }

    #[tokio::test]
    async fn test_daylio_trash_recomposes_shared_segment_and_restores() {
        let root = TempDir::new().unwrap();
        let path = root.path();
        write(
            path,
            "config/journal.json",
            br#"{"identity":{"timezone":"UTC"}}"#,
        );

        let id1 = "20260401_100000";
        let id2 = "20260401_120000";
        let seg_rel = "chronicle/20260401/import.daylio/100000_300";

        let occ_a = solstone_core_import::daylio_entries::Occurrence {
            id: "a1b2c3d4:0".to_owned(),
            fingerprint: "a1b2c3d4".to_owned(),
            ordinal: 0,
            source_civil_date: "2026-04-01".to_owned(),
            source_civil_minute: "10:00".to_owned(),
            display_date: "April 1, 2026".to_owned(),
            display_weekday: "Wednesday".to_owned(),
            display_clock: "10:00".to_owned(),
            source_zone_name: "UTC".to_owned(),
            fold_side: None,
            journal_zone_name: "UTC".to_owned(),
            journal_day: "20260401".to_owned(),
            segment_key: "100000_300".to_owned(),
            window_start_epoch: 0,
            mood: "good".to_owned(),
            activities: "work".to_owned(),
            title: "Note A".to_owned(),
            body: "Body A".to_owned(),
            extras: Vec::new(),
            edit_lineage: Vec::new(),
        };
        let occ_b = solstone_core_import::daylio_entries::Occurrence {
            id: "e5f6a7b8:0".to_owned(),
            fingerprint: "e5f6a7b8".to_owned(),
            ordinal: 0,
            source_civil_date: "2026-04-01".to_owned(),
            source_civil_minute: "10:00".to_owned(),
            display_date: "April 1, 2026".to_owned(),
            display_weekday: "Wednesday".to_owned(),
            display_clock: "10:00".to_owned(),
            source_zone_name: "UTC".to_owned(),
            fold_side: None,
            journal_zone_name: "UTC".to_owned(),
            journal_day: "20260401".to_owned(),
            segment_key: "100000_300".to_owned(),
            window_start_epoch: 0,
            mood: "great".to_owned(),
            activities: "play".to_owned(),
            title: "Note B".to_owned(),
            body: "Body B".to_owned(),
            extras: Vec::new(),
            edit_lineage: Vec::new(),
        };

        let stored_a = solstone_core_import::daylio_entries::StoredOccurrence {
            day: "20260401".to_owned(),
            segment: "100000_300".to_owned(),
            import_id: id1.to_owned(),
            occurrence: occ_a.clone(),
        };
        let stored_b = solstone_core_import::daylio_entries::StoredOccurrence {
            day: "20260401".to_owned(),
            segment: "100000_300".to_owned(),
            import_id: id2.to_owned(),
            occurrence: occ_b.clone(),
        };

        // Write entries
        write(
            path,
            "config/daylio-imports/entries/a1b2c3d4_0.json",
            &serde_json::to_vec(&stored_a).unwrap(),
        );
        write(
            path,
            "config/daylio-imports/entries/e5f6a7b8_0.json",
            &serde_json::to_vec(&stored_b).unwrap(),
        );

        // Write imports metadata
        write(
            path,
            &format!("imports/{id1}/import.json"),
            json!({"import_id": id1, "source": "daylio", "source_hint": "daylio"})
                .to_string()
                .as_bytes(),
        );
        write(
            path,
            &format!("imports/{id1}/manifest.json"),
            json!({"source_type": "daylio", "entry_count": 1, "days_affected": ["20260401"], "files_created": [format!("{seg_rel}/note_transcript.md")]})
                .to_string()
                .as_bytes(),
        );
        write(
            path,
            &format!("imports/{id1}/content_manifest.jsonl"),
            json!({"id": "a1b2c3d4:0", "title": "Note A", "date": "20260401", "type": "note", "preview": "Body A", "segments": [{"day": "20260401", "key": "100000_300", "stream": "import.daylio"}]})
                .to_string()
                .as_bytes(),
        );

        write(
            path,
            &format!("imports/{id2}/import.json"),
            json!({"import_id": id2, "source": "daylio", "source_hint": "daylio"})
                .to_string()
                .as_bytes(),
        );
        write(
            path,
            &format!("imports/{id2}/manifest.json"),
            json!({"source_type": "daylio", "entry_count": 1, "days_affected": ["20260401"], "files_created": [format!("{seg_rel}/note_transcript.md")]})
                .to_string()
                .as_bytes(),
        );
        write(
            path,
            &format!("imports/{id2}/content_manifest.jsonl"),
            json!({"id": "e5f6a7b8:0", "title": "Note B", "date": "20260401", "type": "note", "preview": "Body B", "segments": [{"day": "20260401", "key": "100000_300", "stream": "import.daylio"}]})
                .to_string()
                .as_bytes(),
        );

        // Render combined note_transcript.md containing both
        let placed_files =
            solstone_core_import_sources::daylio::render_placed(&[occ_a.clone(), occ_b.clone()]);
        let note_path = path.join(format!("{seg_rel}/note_transcript.md"));
        write(
            path,
            &format!("{seg_rel}/note_transcript.md"),
            placed_files[0].contents.as_bytes(),
        );

        let initial_text = fs::read_to_string(&note_path).unwrap();
        assert!(initial_text.contains("Body A"));
        assert!(initial_text.contains("Body B"));

        // With the other entry damaged, neither route moves it, and both say which note to delete.
        let other = "config/daylio-imports/entries/e5f6a7b8_0.json";
        let damaged = json!({"import_id": id2, "day": "20260401", "segment": "100000_300"});
        write(path, other, damaged.to_string().as_bytes());
        for erase in [false, true] {
            let import = format!("/app/import/api/imports/{id1}");
            let (status, body) = call(path, Method::DELETE, &import, json!({"erase": erase})).await;
            assert_eq!(status, StatusCode::CONFLICT, "{body}");
            assert_eq!(body["key"], "note_unreadable");
            let note = json!({"day": "20260401", "segment": "100000_300"});
            assert_eq!(body["note"], note);
            let set = json!({"ids": [id1, id2], "erase": erase});
            let (_, body) = call(path, Method::POST, "/app/import/api/imports/delete", set).await;
            for at in 0..2 {
                assert_eq!(body["failed"][at]["key"], "note_unreadable", "{body}");
                assert_eq!(body["failed"][at]["note"], note, "{body}");
            }
        }
        assert_eq!(fs::read_to_string(&note_path).unwrap(), initial_text);
        assert!(solstone_core_trash::list(path).unwrap().is_empty());
        write(path, other, &serde_json::to_vec(&stored_b).unwrap());

        // DELETE the first import through the web delete route
        let (status, body) = call(
            path,
            Method::DELETE,
            &format!("/app/import/api/imports/{id1}"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let trash_id = body["trash"]["id"].as_str().unwrap().to_owned();

        // The live note contains the neighbor and not the deleted occurrence
        let text_after_delete = fs::read_to_string(&note_path).unwrap();
        assert!(
            !text_after_delete.contains("Body A"),
            "deleted occurrence must be removed from live note"
        );
        assert!(
            text_after_delete.contains("Body B"),
            "neighbor occurrence must remain in live note"
        );

        // indexer/todo has a hint for that note path (RetentionIndex enqueues it)
        let todo_dir = path.join("indexer/todo");
        assert!(todo_dir.is_dir());
        let todo_entries = fs::read_dir(&todo_dir).unwrap();
        let has_hint = todo_entries.flatten().any(|e| {
            if let Ok(content) = fs::read_to_string(e.path())
                && let Ok(entry) = serde_json::from_str::<serde_json::Value>(&content)
            {
                entry["key"]
                    .as_str()
                    .is_some_and(|k| k.contains("note_transcript.md"))
            } else {
                false
            }
        });
        assert!(has_hint, "indexer/todo must have a hint for the note path");

        // Restore the trashed import through the same process's recover path
        solstone_core_import::trash_kinds::with_kinds(path, |kinds| {
            solstone_core_trash::attach(
                path,
                kinds,
                &trash_id,
                solstone_core_removals::Action::Recover,
                solstone_core_removals::Surface::Web {
                    page: solstone_core_removals::Page::Import,
                },
            )
        })
        .unwrap();

        // The note contains both again, and the neighbor's text is still there
        let text_after_restore = fs::read_to_string(&note_path).unwrap();
        assert!(
            text_after_restore.contains("Body A"),
            "restored occurrence must be back"
        );
        assert!(
            text_after_restore.contains("Body B"),
            "neighbor text must still be there"
        );
    }

    #[tokio::test]
    async fn test_unreadable_daylio_preview() {
        let root = TempDir::new().unwrap();
        let path = root.path();
        write(
            path,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );

        let id = "20260407_120000";
        write(
            path,
            &format!("imports/{id}/import.json"),
            json!({"import_id": id, "source": "daylio", "source_hint": "daylio"})
                .to_string()
                .as_bytes(),
        );
        write(
            path,
            &format!("imports/{id}/manifest.json"),
            json!({"source_type": "daylio", "entry_count": 1, "days_affected": ["20260407"]})
                .to_string()
                .as_bytes(),
        );

        write(
            path,
            "config/daylio-imports/entries/occ.json",
            json!({"import_id": id, "day": "20260407", "segment": "101500_300"})
                .to_string()
                .as_bytes(),
        );
        write(path, "config/daylio-imports/entries/bad.json", b"{");

        let note_path = path.join("chronicle/20260407/import.daylio/101500_300/note_transcript.md");
        write(
            path,
            "chronicle/20260407/import.daylio/101500_300/note_transcript.md",
            b"## Note\n\ncontent\n",
        );

        let (status, body) = call(
            path,
            Method::GET,
            &format!("/app/import/api/imports/{id}/delete"),
            Value::Null,
        )
        .await;

        assert_eq!(status, StatusCode::CONFLICT);
        assert!(
            body.to_string()
                .contains(solstone_core_import::import_trash::PART_UNREADABLE)
        );
        assert!(note_path.is_file(), "notes must still be on disk");
    }

    // What the dialog is told about originals in the trash, and what the erase
    // then does with them.

    const LATER: &str = "20260802_090000";
    const LAST: &str = "20260803_090000";

    fn segment(key: &str) -> String {
        format!("chronicle/20260801/import.document/{key}")
    }

    fn journal_of(imports: &[(&str, &[&str])]) -> TempDir {
        let root = TempDir::new().unwrap();
        let path = root.path();
        write(
            path,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000},"backup":{"enabled":true}}"#,
        );
        for (id, segments) in imports {
            let record = json!({"import_id": id, "source_hint": "document"}).to_string();
            write(
                path,
                &format!("imports/{id}/import.json"),
                record.as_bytes(),
            );
            write(
                path,
                &format!("imports/{id}/manifest.json"),
                br#"{"source_type": "document"}"#,
            );
            let keys: Vec<Value> = segments
                .iter()
                .map(|key| json!({"day": "20260801", "key": key}))
                .collect();
            let row = json!({"id": "1", "segments": keys}).to_string();
            write(
                path,
                &format!("imports/{id}/content_manifest.jsonl"),
                row.as_bytes(),
            );
            for key in *segments {
                write(path, &format!("{}/transcript.md", segment(key)), b"text");
            }
        }
        root
    }

    fn originals(key: &str, file: &str) -> super::Unit {
        super::Unit::Originals {
            day: "20260801".into(),
            stream: "import.document".into(),
            segment: key.into(),
            files: vec![file.into()],
        }
    }

    fn settings() -> super::Surface {
        super::Surface::Web {
            page: super::Page::Settings,
        }
    }

    /// The real kind that moves `unit`.
    fn with_kind<T>(
        root: &Path,
        unit: &super::Unit,
        act: impl FnOnce(&dyn solstone_core_trash::Kind) -> T,
    ) -> T {
        solstone_core_import::trash_kinds::with_kinds(root, |kinds| {
            act(*kinds.iter().find(|kind| kind.handles(unit)).unwrap())
        })
    }

    /// An original retention released, settled in the trash. An erase of its
    /// segment takes it.
    fn release(root: &Path, key: &str) -> String {
        let path = format!("{}/released.pdf", segment(key));
        write(root, &path, b"synthetic");
        let unit = originals(key, "released.pdf");
        with_kind(root, &unit.clone(), |kind| {
            let linked = solstone_core_trash::detach_linked(
                root,
                kind,
                unit,
                super::Action::OriginalsRelease,
                settings(),
                vec![path.clone()],
                &[],
                None,
            )
            .unwrap();
            fs::remove_file(root.join(&path)).unwrap();
            let settled = solstone_core_trash::finish_linked(root, kind, linked).unwrap();
            settled.unwrap().id
        })
    }

    fn to_trash(root: &Path, unit: super::Unit, path: String) -> String {
        with_kind(root, &unit.clone(), |kind| {
            solstone_core_trash::detach(
                root,
                kind,
                unit,
                super::Action::SegmentDelete,
                settings(),
                vec![path],
            )
            .unwrap()
            .id
        })
    }

    /// A damaged original moved on its own. It stays until its own date.
    fn set_aside(root: &Path, key: &str) -> String {
        let path = format!("{}/damaged.pdf", segment(key));
        write(root, &path, b"synthetic");
        to_trash(root, originals(key, "damaged.pdf"), path)
    }

    fn trash_segment(root: &Path, key: &str) -> String {
        let unit = super::Unit::Segment {
            day: "20260801".into(),
            stream: "import.document".into(),
            segment: key.into(),
        };
        to_trash(root, unit, segment(key))
    }

    async fn asked(root: &Path, ids: &[&str]) -> (StatusCode, Value) {
        let uri = "/app/import/api/imports/originals";
        call(root, Method::POST, uri, json!({"ids": ids})).await
    }

    fn waiting(root: &Path) -> Vec<String> {
        let mut ids: Vec<String> = solstone_core_trash::list(root)
            .unwrap()
            .into_iter()
            .map(|item| item.id)
            .collect();
        ids.sort();
        ids
    }

    /// Ask, erase through the page's own route, and check that exactly `left`
    /// is still in the trash.
    async fn told_then_erased(root: &Path, ids: &[&str], told: Value, left: &[&String]) {
        let before = waiting(root);
        assert_eq!(asked(root, ids).await, (StatusCode::OK, told));
        assert_eq!(waiting(root), before, "asking changes nothing");
        let (status, body) = if let [id] = ids {
            let one = format!("/app/import/api/imports/{id}");
            call(root, Method::DELETE, &one, json!({"erase": true})).await
        } else {
            let set = "/app/import/api/imports/delete";
            call(root, Method::POST, set, json!({"ids": ids, "erase": true})).await
        };
        assert_eq!(status, StatusCode::OK, "{body}");
        let mut left: Vec<String> = left.iter().map(|id| (*id).clone()).collect();
        left.sort();
        assert_eq!(waiting(root), left, "{body}");
    }

    #[tokio::test]
    async fn erasing_an_import_does_what_its_dialog_was_told_about_originals() {
        for (released, damaged) in [(false, false), (true, false), (false, true), (true, true)] {
            // Its first segment is still here, or was deleted earlier.
            for earlier in [false, true] {
                let root = journal_of(&[
                    (ID, &["090000_300", "093000_300"]),
                    (LATER, &["100000_300"]),
                ]);
                let path = root.path();
                let elsewhere = [release(path, "100000_300"), set_aside(path, "100000_300")];
                if released {
                    release(path, "090000_300");
                }
                let stays = damaged.then(|| set_aside(path, "090000_300"));
                if earlier {
                    trash_segment(path, "090000_300");
                }
                let told = json!({"goes": released, "stays": damaged});
                let left: Vec<&String> = elsewhere.iter().chain(&stays).collect();
                told_then_erased(path, &[ID], told, &left).await;
            }
        }
    }

    #[tokio::test]
    async fn a_set_is_told_only_about_the_imports_its_erase_takes() {
        // The last is still importing, so the erase leaves it where it is, with
        // the segment the first lists too.
        for (chosen, skipped) in [(true, false), (false, true), (true, true)] {
            let root = journal_of(&[
                (ID, &["090000_300"]),
                (LATER, &["093000_300"]),
                (LAST, &["090000_300", "100000_300"]),
            ]);
            let path = root.path();
            let record = json!({"import_id": LAST, "source_hint": "document", "task_id": now_ms().to_string()});
            write(
                path,
                &format!("imports/{LAST}/import.json"),
                record.to_string().as_bytes(),
            );
            if chosen {
                release(path, "093000_300");
            }
            let mut left = Vec::new();
            if skipped {
                for key in ["090000_300", "100000_300"] {
                    left.extend([release(path, key), set_aside(path, key)]);
                }
            }
            let told = json!({"goes": chosen, "stays": false});
            let left: Vec<&String> = left.iter().collect();
            told_then_erased(path, &[ID, LATER, LAST], told, &left).await;
            let here = [ID, LATER, LAST].map(|id| path.join("imports").join(id).is_dir());
            assert_eq!(here, [false, false, true]);
        }
    }

    #[tokio::test]
    async fn a_segment_a_set_shares_goes_with_the_last_import_that_lists_it() {
        let shared: &[(&str, &[&str])] = &[
            (ID, &["090000_300", "093000_300"]),
            (LATER, &["090000_300"]),
            (LAST, &["090000_300", "100000_300"]),
        ];
        let text = format!("{}/transcript.md", segment("090000_300"));
        // Two of the three: another import still has the segment.
        let root = journal_of(shared);
        let left = [
            release(root.path(), "090000_300"),
            set_aside(root.path(), "090000_300"),
        ];
        let neither = json!({"goes": false, "stays": false});
        told_then_erased(root.path(), &[ID, LATER], neither, &[&left[0], &left[1]]).await;
        assert!(root.path().join(&text).is_file());

        // Then the last one that has it, on its own.
        let both = json!({"goes": true, "stays": true});
        told_then_erased(root.path(), &[LAST], both.clone(), &[&left[1]]).await;

        // All three at once.
        let root = journal_of(shared);
        release(root.path(), "090000_300");
        let stays = set_aside(root.path(), "090000_300");
        told_then_erased(root.path(), &[LAST, ID, LATER], both, &[&stays]).await;
        assert!(!root.path().join(&text).exists());
    }

    #[tokio::test]
    async fn a_trash_record_that_cant_be_read_matters_only_to_the_import_it_holds_files_of() {
        let root = journal_of(&[(ID, &["090000_300"]), (LATER, &["093000_300"])]);
        let path = root.path();
        release(path, "093000_300");
        let item = set_aside(path, "090000_300");
        write(
            path,
            &format!("{}/{item}/item.json", solstone_core_trash::TRASH_DIR),
            b"{",
        );
        let (status, body) = asked(path, &[ID]).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
        assert_eq!(body["reason_code"], "originals_unchecked", "{body}");
        assert!(!body["detail"].as_str().unwrap().is_empty(), "{body}");
        let (status, _) = asked(path, &[LATER, ID]).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        let goes = json!({"goes": true, "stays": false});
        assert_eq!(asked(path, &[LATER]).await, (StatusCode::OK, goes));
    }

    #[tokio::test]
    async fn a_question_about_imports_the_erase_wont_take_has_nothing_to_tell() {
        let root = journal();
        // Its own, which none of these questions is about.
        let unit = super::Unit::Originals {
            day: "20260801".into(),
            stream: "import.document".into(),
            segment: "090000_0".into(),
            files: vec!["original.pdf".into()],
        };
        to_trash(root.path(), unit, format!("{SEGMENT}/original.pdf"));
        let neither = json!({"goes": false, "stays": false});
        for ids in [&[LATER][..], &["../20260801_090000"], &[]] {
            assert_eq!(
                asked(root.path(), ids).await,
                (StatusCode::OK, neither.clone()),
                "{ids:?}"
            );
        }
        let uri = "/app/import/api/imports/originals";
        let (status, _) = call(root.path(), Method::POST, uri, json!({"ids": ID})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}
