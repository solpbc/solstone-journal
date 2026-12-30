// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native HTTP route surface for entities and facet curation.

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

mod id_shape;
mod model;
mod photo_routes;
pub mod photos;
mod router;
mod tidy;
mod trash_delete;
mod voice_samples;

pub use model::{
    ATTENDANCE_KINDS, ENTITIES_COPY, compose_connections_horizon_note, connections_horizon_note,
    edge_aliases, entities_copy,
};
pub use router::api_router;
#[cfg(test)]
pub(crate) use router::router;
pub use tidy::count_possible_duplicates;
pub use voice_samples::voice_sample_count;

#[cfg(test)]
mod chosen_tests;

#[cfg(test)]
mod router_tests;

#[cfg(all(test, feature = "full-tests"))]
mod photo_tests;

#[cfg(all(test, feature = "full-tests"))]
mod stopped_merge_tests;

#[cfg(all(test, feature = "full-tests"))]
mod voice_samples_tests;
