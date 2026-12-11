// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable data structures and strict schema validation for `tiles/registry.json`.

use std::collections::{BTreeMap, BTreeSet};

use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};

use crate::dasl::{CidCodec, parse_cid_with_codec};
use crate::manifest::{is_html_media_type, validate_color, validate_resource_path};
use crate::{
    MAX_DAILY_SAVE_ROWS, MAX_ICON_COUNT, MAX_IDEMPOTENCY_RECEIPTS, MAX_LIBRARY_TILES,
    MAX_MANIFEST_BYTES, MAX_MCP_DAILY_SAVES_PER_AGENT, MAX_RESOURCE_COUNT,
};

/// Current `tiles/registry.json` schema version.
pub const REGISTRY_SCHEMA_VERSION: u32 = 1;

/// Durable top-level document stored at `<journal_root>/tiles/registry.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TilesRegistry {
    pub schema: u32,
    pub tiles: Vec<TileRecord>,
    #[serde(default)]
    pub diagnostic_initialized: bool,
    #[serde(default)]
    pub idempotency: Vec<AgentOpReceipt>,
    #[serde(default)]
    pub daily_saves: Vec<DailySaveCount>,
}

impl Default for TilesRegistry {
    fn default() -> Self {
        Self {
            schema: REGISTRY_SCHEMA_VERSION,
            tiles: Vec::new(),
            diagnostic_initialized: false,
            idempotency: Vec::new(),
            daily_saves: Vec::new(),
        }
    }
}

/// Host approval of the active package, independent of Home pinning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReadPolicy {
    #[serde(rename = "personal-v1")]
    PersonalV1,
}

/// One durable tile entry in the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_policy: Option<ReadPolicy>,
    pub tile_id: String,
    pub state: TileState,
    pub origin: TileOrigin,
    pub active: TilePackageMeta,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<PendingVersion>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl TileRecord {
    #[must_use]
    pub const fn is_installed(&self) -> bool {
        matches!(self.state, TileState::Installed { .. })
    }

    #[must_use]
    pub const fn is_suggested(&self) -> bool {
        matches!(self.state, TileState::Suggested)
    }

    #[must_use]
    pub const fn is_pinned(&self) -> bool {
        matches!(self.state, TileState::Installed { pinned: true, .. })
    }

    #[must_use]
    pub const fn state_token(&self) -> &'static str {
        match self.state {
            TileState::Suggested => "suggested",
            TileState::Installed { .. } => "installed",
        }
    }

    #[must_use]
    pub fn agent_authority_id(&self) -> Option<&str> {
        match &self.origin {
            TileOrigin::Agent { authority_id, .. } => Some(authority_id.as_str()),
            _ => None,
        }
    }
}

/// Lifecycle state of a tile stored in the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TileState {
    Suggested,
    Installed {
        pinned: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pinned_at_ms: Option<i64>,
        installed_at_ms: i64,
    },
}

/// Verified provenance of how a tile entered the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TileOrigin {
    Agent {
        authority_id: String,
        source_key: String,
        label: String,
    },
    Bundled {
        filename_hint: String,
    },
    OwnerFile {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        filename_hint: Option<String>,
    },
    AtprotoRecord {
        uri: String,
        did: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        handle_hint: Option<String>,
        rkey: String,
        record_cid: String,
        fetched_at_ms: i64,
    },
}

/// Ingestion format of a verified MASL tile package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceFormat {
    CarV1,
    AtprotoRecord,
    InlineMasl,
}

/// Optional DASL `tp-size` layout hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileSizing {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
}

/// Icon descriptor extracted from a verified MASL manifest, resolved to a
/// resource CID inside the same package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileIcon {
    pub src: String,
    pub cid: String,
    pub content_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sizes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
}

/// One content-addressed resource inside a tile package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestResource {
    pub path: String,
    pub cid: String,
    pub size: u64,
    pub content_type: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, String>,
}

/// Snapshot of a verified MASL package manifest stored alongside its exact
/// canonical DRISL bytes at `tiles/manifests/<manifest_cid>.cbor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TilePackageMeta {
    pub manifest_cid: String,
    pub manifest_bytes: u64,
    pub source_format: SourceFormat,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub icons: Vec<TileIcon>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sizing: Option<TileSizing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    pub resources: Vec<ManifestResource>,
    pub total_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev_cid: Option<String>,
    pub has_wasm_asset: bool,
}

/// Newer verified version waiting for one-tap owner confirmation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingVersion {
    pub package: TilePackageMeta,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_cid: Option<String>,
    pub submitted_at_ms: i64,
    pub submitted_by: String,
}

/// Which mutating MCP tile operation recorded an idempotency receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentOpKind {
    SaveTile,
    SubmitTileVersion,
}

/// Bounded idempotency receipt for MCP `operation_id` replay deduplication.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentOpReceipt {
    pub authority_id: String,
    pub operation_id: String,
    pub op_kind: AgentOpKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_tile_id: Option<String>,
    pub request_digest: String,
    pub tile_id: String,
    pub manifest_cid: String,
    pub state: String,
    pub has_wasm_asset: bool,
    pub unchanged: bool,
    pub recorded_at_ms: i64,
}

/// Per-agent daily save counter in the journal's owner time zone (`YYYYMMDD`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DailySaveCount {
    pub authority_id: String,
    pub day: String,
    pub count: u32,
}

/// Validate a durable tile identifier (`"tl_"` + 24 lowercase hex characters).
#[must_use]
pub fn is_valid_tile_id(value: &str) -> bool {
    value.len() == 27
        && value.starts_with("tl_")
        && value.as_bytes()[3..]
            .iter()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Validate a server-minted staged upload identifier (`"tu_"` + 24 lowercase hex).
#[must_use]
pub fn is_valid_upload_id(value: &str) -> bool {
    value.len() == 27
        && value.starts_with("tu_")
        && value.as_bytes()[3..]
            .iter()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Validate an ephemeral in-memory session identifier (`"ts_"` + 32 lowercase hex).
#[must_use]
pub fn is_valid_session_id(value: &str) -> bool {
    value.len() == 35
        && value.starts_with("ts_")
        && value.as_bytes()[3..]
            .iter()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_lower_hex_64(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn random_hex<const N: usize>() -> Result<String, String> {
    let rng = SystemRandom::new();
    let mut raw = [0u8; N];
    rng.fill(&mut raw)
        .map_err(|_| "system randomness unavailable".to_owned())?;
    let mut out = String::with_capacity(N * 2);
    for b in raw {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    Ok(out)
}

/// Mint a new CSPRNG tile identifier (`"tl_"` + 24 lowercase hex, 96 bits).
pub fn mint_tile_id() -> Result<String, String> {
    Ok(format!("tl_{}", random_hex::<12>()?))
}

/// Mint a new CSPRNG staged upload identifier (`"tu_"` + 24 lowercase hex, 96 bits).
pub fn mint_upload_id() -> Result<String, String> {
    Ok(format!("tu_{}", random_hex::<12>()?))
}

/// Mint a new CSPRNG session identifier (`"ts_"` + 32 lowercase hex, 128 bits).
pub fn mint_session_id() -> Result<String, String> {
    Ok(format!("ts_{}", random_hex::<16>()?))
}

/// Sanitize an optional caller-supplied `.tile` filename hint: keep only the
/// final path component across `/` and `\`, strip control characters, reject
/// empty/dot names, and truncate safely to 120 Unicode scalar values.
#[must_use]
pub fn sanitize_filename_hint(raw: &str) -> Option<String> {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = base.chars().filter(|c| !c.is_control()).collect::<String>();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return None;
    }
    let capped: String = trimmed.chars().take(120).collect();
    if capped.is_empty() {
        None
    } else {
        Some(capped)
    }
}

/// Enforce all structural and uniqueness invariants on a `TilesRegistry`.
/// Invoked on every strict read AND immediately before every atomic write commit.
pub fn validate_registry(registry: &TilesRegistry) -> Result<(), String> {
    if registry.schema != REGISTRY_SCHEMA_VERSION {
        return Err(format!("unsupported registry schema {}", registry.schema));
    }
    if registry.tiles.len() > MAX_LIBRARY_TILES {
        return Err(format!(
            "tile count {} exceeds limit {MAX_LIBRARY_TILES}",
            registry.tiles.len()
        ));
    }
    let mut prev_id: Option<&str> = None;
    let mut active_cids: BTreeSet<&str> = BTreeSet::new();
    let mut atproto_keys: BTreeSet<(&str, &str)> = BTreeSet::new();

    for record in &registry.tiles {
        if !is_valid_tile_id(&record.tile_id) {
            return Err(format!("invalid tile_id {}", record.tile_id));
        }
        if let Some(prev) = prev_id
            && prev >= record.tile_id.as_str()
        {
            return Err("tiles must be strictly sorted with unique tile_id".to_owned());
        }
        prev_id = Some(record.tile_id.as_str());

        if let TileState::Installed {
            pinned,
            pinned_at_ms,
            ..
        } = record.state
            && pinned != pinned_at_ms.is_some()
        {
            return Err(format!(
                "inconsistent pinned/pinned_at_ms on {}",
                record.tile_id
            ));
        }

        if let TileOrigin::AtprotoRecord {
            did,
            rkey,
            record_cid,
            ..
        } = &record.origin
        {
            if did.is_empty() || rkey.is_empty() {
                return Err(format!("empty ATProto origin fields on {}", record.tile_id));
            }
            parse_cid_with_codec(record_cid, CidCodec::Drisl)
                .map_err(|_| format!("invalid record_cid on {}", record.tile_id))?;
            if !atproto_keys.insert((did.as_str(), rkey.as_str())) {
                return Err(format!("duplicate ATProto origin ({did}, {rkey})"));
            }
        }

        validate_package_meta(&record.active)
            .map_err(|e| format!("tile {} active: {e}", record.tile_id))?;
        if !active_cids.insert(record.active.manifest_cid.as_str()) {
            return Err(format!(
                "duplicate active manifest_cid {}",
                record.active.manifest_cid
            ));
        }
        if let Some(pending) = &record.pending {
            validate_package_meta(&pending.package)
                .map_err(|e| format!("tile {} pending: {e}", record.tile_id))?;
            if let Some(rcid) = &pending.record_cid {
                parse_cid_with_codec(rcid, CidCodec::Drisl)
                    .map_err(|_| format!("invalid pending record_cid on {}", record.tile_id))?;
            }
        }
    }

    if registry.idempotency.len() > MAX_IDEMPOTENCY_RECEIPTS {
        return Err(format!(
            "idempotency receipt count {} exceeds limit {MAX_IDEMPOTENCY_RECEIPTS}",
            registry.idempotency.len()
        ));
    }
    for receipt in &registry.idempotency {
        if !is_valid_tile_id(&receipt.tile_id) {
            return Err("invalid tile_id in idempotency receipt".to_owned());
        }
        if !is_lower_hex_64(&receipt.request_digest) {
            return Err("invalid request_digest in idempotency receipt".to_owned());
        }
        parse_cid_with_codec(&receipt.manifest_cid, CidCodec::Drisl)
            .map_err(|_| "invalid manifest_cid in idempotency receipt".to_owned())?;
    }

    if registry.daily_saves.len() > MAX_DAILY_SAVE_ROWS {
        return Err(format!(
            "daily_saves row count {} exceeds limit {MAX_DAILY_SAVE_ROWS}",
            registry.daily_saves.len()
        ));
    }
    let mut seen_days: BTreeSet<(&str, &str)> = BTreeSet::new();
    for row in &registry.daily_saves {
        if row.day.len() != 8 || !row.day.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("invalid daily_saves day {}", row.day));
        }
        if row.count > MAX_MCP_DAILY_SAVES_PER_AGENT {
            return Err(format!("daily_saves count {} exceeds limit", row.count));
        }
        if !seen_days.insert((row.authority_id.as_str(), row.day.as_str())) {
            return Err("duplicate (authority_id, day) in daily_saves".to_owned());
        }
    }
    Ok(())
}

fn validate_package_meta(meta: &TilePackageMeta) -> Result<(), String> {
    parse_cid_with_codec(&meta.manifest_cid, CidCodec::Drisl)
        .map_err(|_| "invalid manifest_cid".to_owned())?;
    if meta.manifest_bytes == 0 || meta.manifest_bytes > MAX_MANIFEST_BYTES as u64 {
        return Err(format!("invalid manifest_bytes {}", meta.manifest_bytes));
    }
    if meta.name.trim().is_empty() || meta.name.len() > 1_000 {
        return Err("invalid tile name".to_owned());
    }
    if meta.resources.is_empty() || meta.resources.len() > MAX_RESOURCE_COUNT {
        return Err("invalid resource count".to_owned());
    }
    if let Some(prev) = &meta.prev_cid {
        parse_cid_with_codec(prev, CidCodec::Drisl).map_err(|_| "invalid prev_cid".to_owned())?;
    }
    if let Some(color) = &meta.theme_color
        && !validate_color(color)
    {
        return Err("invalid theme_color".to_owned());
    }
    if let Some(color) = &meta.background_color
        && !validate_color(color)
    {
        return Err("invalid background_color".to_owned());
    }

    let mut prev_path: Option<&str> = None;
    let mut by_path: BTreeMap<&str, &str> = BTreeMap::new();
    let mut has_root_html = false;
    for res in &meta.resources {
        validate_resource_path(&res.path).map_err(|e| e.detail)?;
        if let Some(prev) = prev_path
            && prev >= res.path.as_str()
        {
            return Err("resources must be strictly sorted by path".to_owned());
        }
        prev_path = Some(res.path.as_str());
        parse_cid_with_codec(&res.cid, CidCodec::Raw)
            .map_err(|_| format!("invalid raw CID on {}", res.path))?;
        if res.path == "/" && is_html_media_type(&res.content_type) {
            has_root_html = true;
        }
        by_path.insert(res.path.as_str(), res.cid.as_str());
    }
    if !has_root_html {
        return Err("missing text/html root resource".to_owned());
    }
    if meta.icons.len() > MAX_ICON_COUNT {
        return Err("too many icon entries".to_owned());
    }
    for icon in &meta.icons {
        match by_path.get(icon.src.as_str()) {
            Some(&cid) if cid == icon.cid => {}
            _ => return Err(format!("icon {} does not match resource CID", icon.src)),
        }
    }
    Ok(())
}
