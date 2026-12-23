// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only home-dashboard readers and projections.
//!
//! # Declared divergences
//!
//! Day stats use `chronicle/<day>/stats.json`; the no-client CTA is
//! `/app/network/` and the no-client glance is `calm`/`neutral` rather than
//! the frozen `ok`/`green`; the card links to `/app/home/week/<sunday>`; awareness
//! reads never create `awareness/`; briefing lateness is a function of supplied phase
//! and time; client timestamps are milliseconds rather than bridge seconds;
//! pipeline `failed` and `outstanding_failed` stay distinct; and calendar math
//! runs on the journal's local day (`HomeContext::local_date`, in
//! `HomeContext::zone`) while every instant stays UTC.
//!
//! The populated connections projection is source-derived but unoracled pending
//! a captured oracle. `flow_updated_at` is host-dependent (`stat().st_mtime`) and
//! cannot be controlled by clock injection. `ENTITIES_COPY` and
//! `ATTENDANCE_KINDS` currently live in an axum-declaring crate; the long-term
//! shape is to move that data to an axum-free crate.

pub mod account_run;
pub mod briefing;
pub mod connections;
pub mod context;
pub mod first_minutes;
pub mod formatting;
pub mod health_glance;
pub mod model;
pub mod needs_you;
pub mod provenance;
pub mod pulse;
pub mod readers;
pub mod sources;
pub mod weekly;

#[cfg(test)]
mod corpus;
#[cfg(test)]
mod test_time;

pub use context::HomeContext;
