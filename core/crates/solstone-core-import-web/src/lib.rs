// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native read routes for the Import Convey surface.

use std::path::PathBuf;
use std::sync::Arc;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};

mod add_zip;
mod apple_card;
mod assets;
mod audio_archive;
mod body_facet;
mod body_state;
mod bulk;
mod callosum;
mod content;
mod delete;
mod embedded_route;
mod for_journal;
mod http;
mod imports;
pub mod journal_archive;
pub mod kept_file;
mod lifecycle;
#[cfg(unix)]
pub use lifecycle::register_admitted_folder;
pub mod mobile_import_contract;
mod multipart;
mod originals;
mod preview;
mod progress;
mod save_stream;
pub(crate) mod start_lock;
pub mod uploads;

pub use embedded_route::{
    CapturedImport, ImportAdmission, ImportRouteRequest, ImportRouteSlot, RetainedImportRoute,
};
pub use imports::{
    active_uploads_count, catalog_categories, catalog_importers, catalog_staged_reviews,
    importer_name, pending_review_count, pending_review_summaries, pending_review_summaries_in,
};

#[cfg(all(test, unix))]
mod native_folder_tests;

#[cfg(test)]
mod corpus;
#[cfg(test)]
mod for_journal_tests;
#[cfg(test)]
mod test_support;

#[derive(Clone)]
pub(crate) struct AppState {
    root: PathBuf,
    route: Option<Arc<ImportRouteSlot>>,
}

pub fn routes(journal_root: PathBuf) -> Router {
    router(journal_root, None, true, true)
}

/// The same import paths as [`routes`], with a retained route installed.
pub fn routes_with_embedded(journal_root: PathBuf, route: Arc<ImportRouteSlot>) -> Router {
    router(journal_root, Some(route), true, true)
}

/// Import routes omitting `/app/import/api/journal-archive/export` when the
/// enclosing shell mounts a prepared-export-aware handler on that path.
pub fn routes_without_archive_export(journal_root: PathBuf) -> Router {
    router(journal_root, None, false, true)
}

/// Read-only variant of [`routes_without_archive_export`] that skips startup
/// upload/Strava/body-entry sweeps so mounting performs zero disk writes.
pub fn routes_without_archive_export_read_only(journal_root: PathBuf) -> Router {
    router(journal_root, None, false, false)
}

/// Embedded import routes omitting `/app/import/api/journal-archive/export`.
pub fn routes_with_embedded_without_archive_export(
    journal_root: PathBuf,
    route: Arc<ImportRouteSlot>,
) -> Router {
    router(journal_root, Some(route), false, true)
}

fn router(
    journal_root: PathBuf,
    route: Option<Arc<ImportRouteSlot>>,
    include_archive_export: bool,
    sweep_on_start: bool,
) -> Router {
    if sweep_on_start {
        uploads::sweep_startup_once(&journal_root);
        lifecycle::sweep_abandoned_strava_uploads(&journal_root);
        add_zip::finish_replaced(&journal_root);
        solstone_core_facets::queue_body_entries_once(&journal_root);
    }
    let mut r = Router::new()
        .route("/app/import/", get(assets::shell))
        .route("/app/import/workspace", get(assets::workspace))
        .route("/app/import/background", get(assets::background_not_found))
        .route("/app/import/static/{*path}", get(assets::static_asset))
        .route("/app/import/api/sources", get(imports::sources))
        .route(
            "/app/import/api/keep-originals",
            get(originals::read).put(originals::write),
        )
        .route("/app/import/api/list", get(imports::list))
        .route("/app/import/api/guide/{source}", get(assets::guide));
    if include_archive_export {
        r = r.route(
            "/app/import/api/journal-archive/export",
            get(journal_archive::export),
        );
    }
    r.route(
        "/app/import/api/journal-archive/preview",
        post(journal_archive::preview),
    )
    .route(
        mobile_import_contract::SAVE_PATH,
        post(lifecycle::save).layer(DefaultBodyLimit::max(
            solstone_core_convey_http::serve::REQUEST_BODY_LIMIT,
        )),
    )
    .route(
        uploads::UPLOAD_COLLECTION_PATH,
        get(uploads::list_active)
            .post(uploads::create)
            .layer(DefaultBodyLimit::max(uploads::MAX_JSON_CONTROL_BYTES)),
    )
    .route(
        uploads::UPLOAD_ITEM_PATH,
        get(uploads::status)
            .put(uploads::put_chunk)
            .delete(uploads::abort)
            .layer(DefaultBodyLimit::max(uploads::BRIDGE_DRAIN_CEILING_BYTES)),
    )
    .route(
        uploads::UPLOAD_COMMIT_PATH,
        post(uploads::commit).layer(DefaultBodyLimit::max(uploads::MAX_JSON_CONTROL_BYTES)),
    )
    .route("/app/import/api/save-path", post(lifecycle::save_path))
    .route("/app/import/api/meta", post(lifecycle::meta))
    .route(
        "/app/import/api/body-facet",
        get(body_facet::offer).post(body_facet::answer),
    )
    .route("/app/import/api/preview", post(preview::preview))
    .route(mobile_import_contract::START_PATH, post(lifecycle::start))
    .route(
        "/app/import/api/{timestamp}/content/{item_id}",
        get(content::detail),
    )
    .route("/app/import/api/{timestamp}/content", get(content::list))
    .route(
        "/app/import/api/note-asset/{day}/{segment}/{index}",
        get(content::note_asset),
    )
    .route("/app/import/api/imports/delete", post(delete::delete_set))
    .route("/app/import/api/imports/originals", post(delete::originals))
    .route(
        "/app/import/api/imports/{timestamp}/delete",
        get(delete::preview),
    )
    .route(
        "/app/import/api/imports/{timestamp}",
        axum::routing::delete(delete::delete),
    )
    .route(
        "/app/import/api/{timestamp}/discard",
        post(lifecycle::discard),
    )
    .route("/app/import/api/{timestamp}", get(imports::detail))
    .route("/app/import/{timestamp}", get(assets::shell))
    .layer(axum::middleware::from_fn(http::render_refusal))
    .layer(DefaultBodyLimit::max(multipart::MAX_BODY_BYTES))
    .with_state(AppState {
        root: journal_root,
        route,
    })
}
