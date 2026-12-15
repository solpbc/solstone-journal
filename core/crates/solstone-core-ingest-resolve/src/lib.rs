// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Resolution and application of native cid/source ingest requests onto journal segments.
//!
//! This crate separates exploratory candidate evaluation from the later write
//! phase. `resolve` deliberately contains no journal write primitive.

mod apply;
mod held;
mod manifest;
mod notify;
mod quarantine;
mod resolve;
mod terminal_proof;

pub use apply::{
    AppliedDisposition, AppliedFile, ApplyError, ApplyFailure, ApplyResult, apply_plan,
};
pub use manifest::{
    complete_stream_advance, pending_ingest_notifications, record_ingest_notification,
    write_ingest_manifest,
};
pub use notify::{IngestNotice, IngestNotifier};
pub use quarantine::{QuarantineReceipt, quarantine_failed};
pub use resolve::{
    ApplyPlan, ConflictPlan, FailedPlan, FileDisposition, HeldEvidence, IngestFile,
    MAX_INGEST_SEGMENT_ATTEMPTS, MissingWriteReason, PlanStatus, PlannedFile, Resolution,
    ResolveError, UnwrittenReason, resolve_ingest, resolve_reserved, segment_key_candidates,
};
pub use solstone_core_journal_io::bump_stream_marker;
pub use terminal_proof::SegmentTerminalProof;
