// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Repository tooling for verifying, mirroring, and retaining origin artifacts.

pub mod gate;
pub mod guard;
pub mod local_publish;
pub mod mirror;
pub mod pins;
pub mod v2_registry;

#[cfg(test)]
mod snapshot_index;
#[cfg(test)]
mod tests;
