// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The archive view: whole copies of an owner's drives, exports and folders.
//!
//! Only the page and its files are here. What it reads and does is answered
//! under `/app/archive/api/` by another crate. The dashboard shell answers for
//! the whole prefix while the archive is hidden (`hidden_app` in its registry),
//! so no route here asks.

use axum::{Router, routing::get};

mod assets;

pub fn routes() -> Router {
    Router::new()
        .route("/app/archive/", get(assets::shell))
        .route("/app/archive/workspace", get(assets::workspace))
        .route("/app/archive/static/{*name}", get(assets::static_asset))
}
