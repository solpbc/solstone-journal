// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Account-scoped host manager for on-demand regional OCR recognizer packs.
//!
//! Reconstructable model data lives inside the OS account cache directory;
//! durable host-local claims and operation state live in durable per-user
//! application data (`state_root`). Authoritative portable owner intent
//! (`ocr.packs`) stays inside each journal's `config/journal.json`.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod manager;
pub mod paths;
pub mod store;
pub mod types;

#[cfg(test)]
mod tests;

pub use catalog::{
    CatalogError, OcrPackCatalog, OcrPackDescriptor, OcrPackMember, OcrPackMemberKind,
    OcrPackResolution, OcrPackRoutingMode, PACKS_TOML, embedded_apache_license_bytes,
    embedded_notice_bytes, known_script_classes,
};
pub use manager::{
    DEFAULT_OCR_HEADROOM_BYTES, DiskSpaceProvider, FetchAuthority, FetchTransport,
    HostOcrPackManager, MeteredProvider, OcrPackError, OsDiskSpaceProvider,
    ProductionFetchAuthority, ProductionFetchTransport, StaticMeteredProvider,
};
#[cfg(feature = "runtime-fetch-test")]
pub use manager::{FixtureFetchAuthority, LoopbackFetchTransport};
pub use paths::OcrPackPaths;
pub use store::{
    FailureKind, FailureRecord, JobPhase, JobRecord, OcrPackStateFile, PackRecord,
    STATE_SCHEMA_VERSION, StoreError,
};
pub use types::{
    CancelPackOutcome, GenerationUseLease, InstalledOcrPack, JournalScope, MeteredConnectionState,
    NoticeSource, OcrPackNoticeDocument, OcrPackSnapshot, OcrPackState, ReconcileReport,
    RemovePackReport, format_operation_id, journal_binding_id_for_path, parse_operation_id,
};
