// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Re-export of the owner access-notice fact file.
//!
//! The file lives in `solstone-core-journal-io` so the journal shell can record
//! a device grant without taking a dependency on this crate. Agent grants in
//! this crate write the same file.

pub use solstone_core_journal_io::access_facts::{
    AccessFact, FactsRead, RecordError, RecordedAccess, UnpublishedFact, mark_published,
    read_facts, record_agent, record_device, sha256_hex, unpublished,
};
