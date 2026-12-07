// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Content-addressed DASL Web Tile storage, strict package verification,
//! read-only session dispatch, sealed record-open handles, isolated per-tile
//! key-value state, and generated wire contracts.
//!
//! Single write-owner for `<journal_root>/tiles/**`.

#![forbid(unsafe_code)]

pub mod atproto;
pub mod contracts;
pub mod dasl;
pub mod envelope;
pub mod error;
mod fs_util;
pub mod handles;
pub mod kv;
pub mod manifest;
pub mod model;
pub mod pins;
pub mod session;
pub mod staging;
pub mod store;

/// Maximum canonical DRISL manifest size (`1 MiB`, matching all native hosts).
pub const MAX_MANIFEST_BYTES: usize = 1_048_576;
/// Maximum number of resource entries per tile (`256`, host intersection cap).
pub const MAX_RESOURCE_COUNT: usize = 256;
/// Maximum raw byte size of a single tile resource (`8 MiB`).
pub const MAX_ASSET_BYTES: usize = 8 * 1024 * 1024;
/// Maximum unique raw blob sum for an owner-imported tile (`32 MiB`).
pub const MAX_TOTAL_BYTES: u64 = 32 * 1024 * 1024;
/// HTTP upload body limit for `.tile` CAR v1 files (`34 MiB`), accommodating a
/// `1 MiB` manifest, `32 MiB` of unique blobs, and `256` CAR block headers.
pub const MAX_CAR_UPLOAD_BYTES: usize = 34 * 1024 * 1024;
/// Maximum unique raw blob sum for an MCP agent-suggested tile (`4 MiB`).
pub const MAX_MCP_TOTAL_BYTES: u64 = 4 * 1024 * 1024;
/// Maximum decoded byte size of one `stage_tile_resource` chunk (`128 KiB`).
pub const MAX_MCP_CHUNK_BYTES: usize = 128 * 1024;
/// Maximum open staged MCP uploads per calling agent connection.
pub const MAX_MCP_OPEN_UPLOADS_PER_AGENT: usize = 4;
/// Maximum open staged MCP uploads across all agent connections.
pub const MAX_MCP_OPEN_UPLOADS_GLOBAL: usize = 32;
/// Idle expiration window for staged MCP uploads (`30 min`).
pub const MCP_STAGING_TTL_MS: i64 = 30 * 60 * 1_000;
/// Maximum unapproved suggested tiles held per calling agent connection.
pub const MAX_MCP_PENDING_PER_AGENT: usize = 20;
/// Maximum tile saves (`save_tile` + `submit_tile_version`) per agent per
/// owner-zone day.
pub const MAX_MCP_DAILY_SAVES_PER_AGENT: u32 = 50;
/// Maximum UTF-8 JSON bytes for a single `tp-data` message (`64 KiB`, host
/// intersection cap).
pub const MAX_MESSAGE_BYTES: usize = 65_536;
/// Default vocabulary page budget advertised during ready/discover (`48 KiB`).
pub const DEFAULT_PAGE_BYTES: usize = 49_152;
/// Maximum raw photo thumbnail bytes advertised during ready/discover (`44 KiB`).
pub const MAX_THUMBNAIL_RAW_BYTES: usize = 45_056;
/// Maximum UTF-8 bytes in a per-tile store key (`1..=128 B`).
pub const MAX_STORE_KEY_BYTES: usize = 128;
/// Maximum UTF-8 bytes in a per-tile store value (`0..=4,096 B`, host
/// intersection cap).
pub const MAX_STORE_VALUE_BYTES: usize = 4_096;
/// Maximum entries in one tile's isolated store.
pub const MAX_STORE_KEYS: usize = 64;
/// Maximum summed `key.len() + value.len()` bytes in one tile's store (`64 KiB`).
pub const MAX_STORE_TOTAL_BYTES: usize = 65_536;
/// Maximum total tiles (`suggested` + `installed`) in one journal.
pub const MAX_LIBRARY_TILES: usize = 128;
/// Maximum unique blob + manifest bytes stored across active and pending tiles (`512 MiB`).
pub const MAX_LIBRARY_BYTES: u64 = 512 * 1024 * 1024;
/// Maximum concurrent in-memory read-only tile sessions.
pub const MAX_SESSIONS: usize = 16;
/// Idle expiration window for an in-memory read-only tile session (`30 min`).
pub const SESSION_IDLE_TTL_MS: i64 = 30 * 60 * 1_000;
/// Maximum CBOR nesting depth accepted in DRISL manifests.
pub const MAX_DRISL_DEPTH: usize = 32;
/// Maximum UTF-8 byte length of a tile resource path.
pub const MAX_PATH_BYTES: usize = 512;
/// Maximum header value byte length in a MASL resource descriptor.
pub const MAX_HEADER_VALUE_BYTES: usize = 4_096;
/// Maximum icon entries retained from a MASL manifest.
pub const MAX_ICON_COUNT: usize = 16;
/// Maximum FIFO entries kept in `TilesRegistry.idempotency`.
pub const MAX_IDEMPOTENCY_RECEIPTS: usize = 200;
/// Maximum active `(authority_id, day)` rows in `TilesRegistry.daily_saves`.
pub const MAX_DAILY_SAVE_ROWS: usize = 256;
/// Maximum HTTPS `GET` redirect hops followed when fetching public ATProto blobs.
pub const MAX_REDIRECT_HOPS: usize = 3;
/// Default ATProto PLC directory base URL.
pub const DEFAULT_PLC_DIRECTORY: &str = "https://plc.directory";
/// Protocol identifier for the journal tile `tp-data` envelope.
pub const TILE_PROTO: &str = "solstone.journal.tile";
/// Protocol version for the journal tile `tp-data` envelope.
pub const TILE_PROTO_VERSION: u32 = 1;
/// Owner-facing path where tiles are managed in the dashboard.
pub const TILES_DASHBOARD_PATH: &str = "/app/tiles/";

pub use error::{TileError, TileReasonCode};
pub use handles::{TileHandleCodec, TileRecordTarget};
pub use kv::{KvStats, TileKvStore};
pub use model::{
    AgentOpKind, AgentOpReceipt, DailySaveCount, ManifestResource, PendingVersion, SourceFormat,
    TileIcon, TileOrigin, TilePackageMeta, TileRecord, TileSizing, TileState, TilesRegistry,
};
pub use pins::{PinItem, PinRevisionCache, PinsSnapshot};
pub use session::{TileSession, TileSessionTable};
pub use staging::{StagedChunkInput, StagedChunkReceipt, StagedPackageData, TileStagingStore};
pub use store::{
    AgentSaveOutcome, ImportResult, OwnerUpdateOutcome, RegistryStore, ValidatedPackage,
};
