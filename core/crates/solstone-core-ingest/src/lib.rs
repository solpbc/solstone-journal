// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Segment-arrival routes for linked devices.
//!
//! D1: requests use one JSON multipart `envelope` field.  File bytes stay in
//! repeated `files` parts, while envelope metadata and per-file extension keys
//! are retained in the accepted event.  This avoids ambiguous scattered form
//! fields and preserves forward-compatible descriptors.
//!
//! D2: only a linked-device `AccessBasis` admits these routes.  Localhost has
//! no device identity and is refused rather than being implicitly attributed.
//!
//! D3: this crate serves two published device-ingest operations,
//! `ingestUpload` and `ingestSegments`. `register` and bearer-credential
//! issuance are removed by the hard cut; `ingestEvent` and `callosumStream`
//! await a Rust Callosum client; `health` has no settled semantics.
//! `deleteSource` is not served. The remaining deferred operations are an
//! intentional strand delta, not missing routes.
//!
//! Segment bytes and sidecars are written only through `solstone-core-segment`.

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

mod calendar;
mod carried;
#[cfg(feature = "email")]
pub mod email;
pub mod folder;
mod folder_photos;
#[cfg(feature = "glow-dev")]
mod glow;
mod health;
#[cfg(feature = "glow-dev")]
pub use glow::reap_staging;
pub mod known_sources;
mod listing;
mod model;
mod note_changes;
mod obsidian;
mod obsidian_display;
mod photos;
mod read_routes;
mod rejection_notice;
mod router;
mod screenshots;
mod stream_identity;
mod validation;

pub use carried::{
    CarriedKind, CarriedLookup, RecentKinds, carried_kinds, carried_kinds_with, recent_kinds,
};
pub use health::{
    DeviceDayFault, DeviceDayReadError, device_day_listing_checked, device_day_listing_faults,
};
pub use rejection_notice::notice_key as ingest_rejected_notice_key;
pub use router::{api_router, api_router_with_receipts, notify_ingested_files};

/// Set by the journal door only for a carrier with generation enforcement.
/// Keep the permit inside the blocking worker, even when its stream exits.
#[derive(Clone)]
pub struct DeviceWrites(pub solstone_core_sol_link::generations::carriers::Work);

pub type DeviceJob = Option<axum::Extension<DeviceWrites>>;

pub fn start_device_write(
    job: &DeviceJob,
) -> Result<Option<solstone_core_sol_link::generations::carriers::Writer>, axum::http::StatusCode> {
    job.as_ref()
        .map(|axum::Extension(device)| device.0.writer().ok_or(axum::http::StatusCode::FORBIDDEN))
        .transpose()
}
