// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! MASL bundle manifest validation, header allowlisting, inline DRISL
//! construction, and static WebAssembly hint detection.

use std::collections::{BTreeMap, BTreeSet};

use ipld_core::ipld::Ipld;

use crate::dasl::{CidCodec, DaslCid, drisl_cid, encode_drisl, parse_car_v1, raw_cid};
use crate::error::{TileError, TileReasonCode};
use crate::model::{ManifestResource, SourceFormat, TileIcon, TilePackageMeta, TileSizing};
use crate::store::ValidatedPackage;
use crate::{
    MAX_ASSET_BYTES, MAX_HEADER_VALUE_BYTES, MAX_ICON_COUNT, MAX_PATH_BYTES, MAX_RESOURCE_COUNT,
};

/// Lowercase MASL per-resource HTTP header allowlist (`content-encoding` is
/// accepted in input and dropped/ignored per spec).
const ALLOWED_HEADERS: &[&str] = &[
    "content-type",
    "content-language",
    "content-security-policy",
    "content-disposition",
    "referrer-policy",
    "permissions-policy",
    "sourcemap",
    "speculation-rules",
    "x-content-type-options",
];

const RESERVED_PREFIX_LOWER: &str = "/.well-known/web-tiles";
const WASM_MAGIC: [u8; 8] = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
const WASM_API_MEMBERS: &[&[u8]] = &[
    b"instantiateStreaming",
    b"instantiate",
    b"compileStreaming",
    b"compile",
    b"Module",
    b"Instance",
    b"Memory",
    b"Table",
];

/// Metadata supplied when assembling an inline MASL tile package.
#[derive(Debug, Clone, Default)]
pub struct InlineManifestInput {
    pub protocols: Option<serde_json::Map<String, serde_json::Value>>,
    pub name: String,
    pub short_name: Option<String>,
    pub description: Option<String>,
    pub theme_color: Option<String>,
    pub background_color: Option<String>,
    pub sizing: Option<TileSizing>,
    pub icons: Vec<InlineIconInput>,
    pub prev_cid: Option<String>,
}

/// Icon metadata entry for inline MASL packages.
#[derive(Debug, Clone)]
pub struct InlineIconInput {
    pub src: String,
    pub sizes: Option<String>,
    pub purpose: Option<String>,
}

/// One resource supplied to inline MASL assembly.
#[derive(Debug, Clone)]
pub struct InlineResourceInput {
    pub path: String,
    pub content_type: String,
    pub headers: BTreeMap<String, String>,
    pub bytes: Vec<u8>,
}

/// Validate a MASL bundle resource path (strict ASCII intersection of all
/// native tile hosts: leading `/`, 1..=512 bytes, `[A-Za-z0-9/._~-]`).
pub fn validate_resource_path(path: &str) -> Result<(), TileError> {
    if path.is_empty() || path.len() > MAX_PATH_BYTES || !path.starts_with('/') {
        return Err(TileError::new(
            TileReasonCode::InvalidPath,
            "resource path must start with '/' and be 1..=512 bytes",
        ));
    }
    if !path
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-' | b'~'))
    {
        return Err(TileError::new(
            TileReasonCode::InvalidPath,
            format!("resource path '{path}' may use only ASCII [A-Za-z0-9/._~-]"),
        ));
    }
    if path.len() > 1 && path.ends_with('/') {
        return Err(TileError::new(
            TileReasonCode::InvalidPath,
            "non-root resource path must not end with '/'",
        ));
    }
    if path.contains("//") {
        return Err(TileError::new(
            TileReasonCode::InvalidPath,
            "resource path must not contain '//'",
        ));
    }
    for segment in path[1..].split('/') {
        if segment == "." || segment == ".." {
            return Err(TileError::new(
                TileReasonCode::InvalidPath,
                "resource path must not contain '.' or '..' segments",
            ));
        }
    }
    let lower = path.to_ascii_lowercase();
    if lower == RESERVED_PREFIX_LOWER || lower.starts_with(&format!("{RESERVED_PREFIX_LOWER}/")) {
        return Err(TileError::new(
            TileReasonCode::ReservedPath,
            format!("path {path} falls under reserved host prefix"),
        ));
    }
    Ok(())
}

/// Validate a `#RGB` or `#RRGGBB` CSS hex color string.
#[must_use]
pub fn validate_color(value: &str) -> bool {
    let Some(hex) = value.strip_prefix('#') else {
        return false;
    };
    (hex.len() == 3 || hex.len() == 6) && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Extract the lowercased media type token before any `;` parameter.
#[must_use]
pub fn media_type_essence(content_type: &str) -> String {
    content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

/// Whether `content-type` has media type `text/html`.
#[must_use]
pub fn is_html_media_type(content_type: &str) -> bool {
    media_type_essence(content_type) == "text/html"
}

/// Validate one lowercase MASL header name and value (`content-encoding` is
/// ignored and returns `Ok(false)`).
pub fn validate_header_entry(name: &str, value: &str) -> Result<bool, TileError> {
    if name == "content-encoding" {
        return Ok(false);
    }
    if !ALLOWED_HEADERS.contains(&name) {
        return Err(TileError::new(
            TileReasonCode::UnsupportedHeader,
            format!("unsupported header '{name}'"),
        ));
    }
    validate_header_value(name, value)?;
    Ok(true)
}

/// Validate a header value (no CR/LF/NUL, bounded length, CSP directive check).
pub fn validate_header_value(name: &str, value: &str) -> Result<(), TileError> {
    if value.is_empty()
        || value.len() > MAX_HEADER_VALUE_BYTES
        || value.bytes().any(|b| matches!(b, b'\r' | b'\n' | 0x00))
    {
        return Err(TileError::new(
            TileReasonCode::UnsupportedHeader,
            format!("invalid value for header '{name}'"),
        ));
    }
    if name == "content-security-policy" && csp_has_reporting_directive(value) {
        return Err(TileError::new(
            TileReasonCode::UnsupportedHeader,
            "content-security-policy must not contain report-uri or report-to",
        ));
    }
    Ok(())
}

fn csp_has_reporting_directive(csp: &str) -> bool {
    for policy in csp.split(',') {
        for directive in policy.split(';') {
            let Some(first_token) = directive.split_ascii_whitespace().next() else {
                continue;
            };
            if first_token.eq_ignore_ascii_case("report-uri")
                || first_token.eq_ignore_ascii_case("report-to")
            {
                return true;
            }
        }
    }
    false
}

/// Parse and verify a complete `.tile` CAR v1 file into a [`ValidatedPackage`].
pub fn validate_car_package(
    car_bytes: &[u8],
    max_total_bytes: u64,
) -> Result<ValidatedPackage, TileError> {
    let parsed = parse_car_v1(car_bytes, max_total_bytes)?;
    validate_ipld_manifest_with_blobs(
        parsed.manifest_cid,
        parsed.manifest_bytes,
        &parsed.manifest_ipld,
        parsed.raw_blocks,
        SourceFormat::CarV1,
        max_total_bytes,
    )
}

/// Build a canonical inline-header CAR v1 `.tile` byte vector from manifest
/// metadata and raw resource entries (useful for packaging and tests).
pub fn encode_car_v1_from_inline(
    manifest: InlineManifestInput,
    resources_in: Vec<InlineResourceInput>,
) -> Result<(Vec<u8>, ValidatedPackage), TileError> {
    let pkg = build_inline_masl_package(manifest, resources_in, crate::MAX_TOTAL_BYTES)?;
    let mut header = match crate::dasl::validate_and_decode_drisl(&pkg.manifest_bytes)? {
        Ipld::Map(m) => m,
        _ => unreachable!(),
    };
    header.insert("version".to_owned(), Ipld::Integer(1));
    header.insert("roots".to_owned(), Ipld::List(Vec::new()));
    let header_bytes = encode_drisl(&Ipld::Map(header))?;
    let mut blocks: BTreeMap<DaslCid, Vec<u8>> = BTreeMap::new();
    for (cid_str, data) in &pkg.blobs {
        blocks.insert(DaslCid::parse_str(cid_str)?, data.clone());
    }
    let car = crate::dasl::encode_car_v1_inline(&header_bytes, &blocks);
    let verified = validate_car_package(&car, crate::MAX_TOTAL_BYTES)?;
    Ok((car, verified))
}

/// Assemble and verify an inline MASL tile using bare Tag 42 `0x55`
/// CID links in `resources[path].src`.
pub fn build_inline_masl_package(
    manifest: InlineManifestInput,
    resources_in: Vec<InlineResourceInput>,
    max_total_bytes: u64,
) -> Result<ValidatedPackage, TileError> {
    if resources_in.is_empty() {
        return Err(TileError::new(
            TileReasonCode::MissingRoot,
            "tile must include at least '/'",
        ));
    }
    if resources_in.len() > MAX_RESOURCE_COUNT {
        return Err(TileError::new(
            TileReasonCode::TooManyResources,
            format!("tile has more than {MAX_RESOURCE_COUNT} resources"),
        ));
    }

    let mut seen_paths = BTreeSet::new();
    let mut raw_blocks: BTreeMap<DaslCid, Vec<u8>> = BTreeMap::new();
    let mut resources_ipld: BTreeMap<String, Ipld> = BTreeMap::new();
    let mut total_bytes: u64 = 0;

    for item in resources_in {
        validate_resource_path(&item.path)?;
        if !seen_paths.insert(item.path.clone()) {
            return Err(TileError::new(
                TileReasonCode::InvalidPath,
                format!("duplicate resource path {}", item.path),
            ));
        }
        if item.bytes.len() > MAX_ASSET_BYTES {
            return Err(TileError::new(
                TileReasonCode::AssetTooLarge,
                format!("resource {} exceeds {MAX_ASSET_BYTES} bytes", item.path),
            ));
        }
        validate_header_value("content-type", &item.content_type)?;

        total_bytes = total_bytes.saturating_add(item.bytes.len() as u64);
        if total_bytes > max_total_bytes {
            return Err(TileError::new(
                TileReasonCode::PackageTooLarge,
                format!("total resource bytes across paths exceed {max_total_bytes}"),
            ));
        }

        let cid = raw_cid(&item.bytes);
        raw_blocks.entry(cid).or_insert(item.bytes);

        let mut entry = BTreeMap::new();
        entry.insert("src".to_owned(), Ipld::Link(cid.to_ipld_cid()));
        entry.insert("content-type".to_owned(), Ipld::String(item.content_type));
        for (k, v) in item.headers {
            if k == "content-type" || k == "src" {
                return Err(TileError::new(
                    TileReasonCode::UnsupportedHeader,
                    format!("header '{k}' must not be duplicated in headers map"),
                ));
            }
            if validate_header_entry(&k, &v)? {
                entry.insert(k, Ipld::String(v));
            }
        }
        resources_ipld.insert(item.path, Ipld::Map(entry));
    }

    let mut top = BTreeMap::new();
    top.insert("name".to_owned(), Ipld::String(manifest.name));
    if let Some(protocols) = manifest.protocols {
        let value = crate::dasl::atproto_json_to_ipld(&serde_json::Value::Object(protocols))?;
        if !matches!(value, Ipld::Map(_)) {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "protocols must be a map",
            ));
        }
        top.insert("protocols".to_owned(), value);
    }
    if let Some(short) = manifest.short_name {
        top.insert("short_name".to_owned(), Ipld::String(short));
    }
    if let Some(desc) = manifest.description {
        top.insert("description".to_owned(), Ipld::String(desc));
    }
    if let Some(color) = manifest.theme_color {
        top.insert("theme_color".to_owned(), Ipld::String(color));
    }
    if let Some(color) = manifest.background_color {
        top.insert("background_color".to_owned(), Ipld::String(color));
    }
    if let Some(sizing) = manifest.sizing {
        let mut s = BTreeMap::new();
        if let Some(w) = sizing.width {
            s.insert("width".to_owned(), Ipld::Integer(i128::from(w)));
        }
        if let Some(h) = sizing.height {
            s.insert("height".to_owned(), Ipld::Integer(i128::from(h)));
        }
        if !s.is_empty() {
            top.insert("sizing".to_owned(), Ipld::Map(s));
        }
    }
    if !manifest.icons.is_empty() {
        let mut list = Vec::with_capacity(manifest.icons.len());
        for icon in manifest.icons {
            let mut m = BTreeMap::new();
            m.insert("src".to_owned(), Ipld::String(icon.src));
            if let Some(sizes) = icon.sizes {
                m.insert("sizes".to_owned(), Ipld::String(sizes));
            }
            if let Some(purpose) = icon.purpose {
                m.insert("purpose".to_owned(), Ipld::String(purpose));
            }
            list.push(Ipld::Map(m));
        }
        top.insert("icons".to_owned(), Ipld::List(list));
    }
    if let Some(prev) = manifest.prev_cid {
        let cid = crate::dasl::parse_cid_with_codec(&prev, CidCodec::Drisl)?;
        top.insert("prev".to_owned(), Ipld::Link(cid.to_ipld_cid()));
    }
    top.insert("resources".to_owned(), Ipld::Map(resources_ipld));

    let manifest_ipld = Ipld::Map(top);
    let manifest_bytes = encode_drisl(&manifest_ipld)?;
    let manifest_cid = drisl_cid(&manifest_bytes);
    validate_ipld_manifest_with_blobs(
        manifest_cid,
        manifest_bytes,
        &manifest_ipld,
        raw_blocks,
        SourceFormat::InlineMasl,
        max_total_bytes,
    )
}

/// Declared blob reference extracted prior to downloading blobs from a PDS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeclaredBlob {
    pub(crate) cid: DaslCid,
    pub(crate) expected_size: u64,
}

/// Pre-validate an `ing.dasl.masl` `value.tile` IPLD map and return the
/// deduplicated list of required raw blobs BEFORE performing any `getBlob` HTTP
/// calls (enforcing count, single-asset, and total-byte caps upfront).
pub(crate) fn extract_atproto_blob_plan(
    tile_ipld: &Ipld,
    max_total_bytes: u64,
) -> Result<Vec<DeclaredBlob>, TileError> {
    let Ipld::Map(top) = tile_ipld else {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "tile manifest must be a map",
        ));
    };
    let Some(Ipld::Map(resources)) = top.get("resources") else {
        return Err(TileError::new(
            TileReasonCode::MissingRoot,
            "tile manifest missing resources map",
        ));
    };
    if resources.is_empty() {
        return Err(TileError::new(
            TileReasonCode::MissingRoot,
            "tile manifest resources map is empty",
        ));
    }
    if resources.len() > MAX_RESOURCE_COUNT {
        return Err(TileError::new(
            TileReasonCode::TooManyResources,
            format!("tile declares more than {MAX_RESOURCE_COUNT} resources"),
        ));
    }
    let mut by_cid: BTreeMap<DaslCid, u64> = BTreeMap::new();
    let mut total: u64 = 0;
    for (path, entry) in resources {
        validate_resource_path(path)?;
        let Ipld::Map(emap) = entry else {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                format!("resource entry for {path} must be a map"),
            ));
        };
        let (cid, size_opt) = parse_src_field(emap.get("src"))?;
        let size = size_opt.ok_or_else(|| {
            TileError::new(
                TileReasonCode::InvalidDrisl,
                format!("ATProto resource {path} must use a $type: blob src"),
            )
        })?;
        if size > MAX_ASSET_BYTES as u64 {
            return Err(TileError::new(
                TileReasonCode::AssetTooLarge,
                format!("resource {path} declares size {size} exceeding {MAX_ASSET_BYTES}"),
            ));
        }
        match by_cid.get(&cid) {
            Some(&prev_size) if prev_size != size => {
                return Err(TileError::new(
                    TileReasonCode::BlobSizeMismatch,
                    format!(
                        "conflicting declared sizes for blob {}",
                        cid.to_canonical_string()
                    ),
                ));
            }
            Some(_) => {}
            None => {
                by_cid.insert(cid, size);
            }
        }
        total = total.saturating_add(size);
        if total > max_total_bytes {
            return Err(TileError::new(
                TileReasonCode::PackageTooLarge,
                format!("declared resource bytes across paths exceed {max_total_bytes}"),
            ));
        }
    }
    Ok(by_cid
        .into_iter()
        .map(|(cid, expected_size)| DeclaredBlob { cid, expected_size })
        .collect())
}

/// Validate a decoded MASL `Ipld::Map` against its verified raw blob map and
/// return the canonical [`ValidatedPackage`].
pub fn validate_ipld_manifest_with_blobs(
    manifest_cid: DaslCid,
    manifest_bytes: Vec<u8>,
    manifest_ipld: &Ipld,
    raw_blocks: BTreeMap<DaslCid, Vec<u8>>,
    source_format: SourceFormat,
    max_total_bytes: u64,
) -> Result<ValidatedPackage, TileError> {
    if manifest_cid.codec() != CidCodec::Drisl {
        return Err(TileError::new(
            TileReasonCode::ManifestCidMismatch,
            "manifest CID must use DRISL codec",
        ));
    }
    if drisl_cid(&manifest_bytes) != manifest_cid {
        return Err(TileError::new(
            TileReasonCode::ManifestCidMismatch,
            "manifest DRISL bytes do not match manifest CID",
        ));
    }
    let Ipld::Map(top) = manifest_ipld else {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "manifest must be a DRISL map",
        ));
    };

    let name = read_clean_text(top.get("name"), true, 100, 1_000, false, "name")?
        .ok_or_else(|| TileError::new(TileReasonCode::InvalidDrisl, "manifest missing name"))?;
    let short_name = read_clean_text(top.get("short_name"), false, 40, 400, false, "short_name")?;
    let description = read_clean_text(
        top.get("description"),
        false,
        300,
        3_000,
        true,
        "description",
    )?;

    let theme_color = match top.get("theme_color") {
        None => None,
        Some(Ipld::String(s)) if validate_color(s.trim()) => Some(s.trim().to_owned()),
        _ => {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "invalid theme_color (expected #RGB or #RRGGBB)",
            ));
        }
    };
    let background_color = match top.get("background_color") {
        None => None,
        Some(Ipld::String(s)) if validate_color(s.trim()) => Some(s.trim().to_owned()),
        _ => {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "invalid background_color (expected #RGB or #RRGGBB)",
            ));
        }
    };
    let sizing = parse_sizing(top.get("sizing"))?;
    let prev_cid = match top.get("prev") {
        None => None,
        Some(Ipld::Link(c)) => {
            let dasl = DaslCid::from_ipld_cid(c)?;
            if dasl.codec() != CidCodec::Drisl {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "prev CID must be DRISL 0x71",
                ));
            }
            Some(dasl.to_canonical_string())
        }
        Some(Ipld::String(s)) => {
            let dasl = crate::dasl::parse_cid_with_codec(s, CidCodec::Drisl)?;
            Some(dasl.to_canonical_string())
        }
        _ => {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "invalid prev field",
            ));
        }
    };

    let Some(Ipld::Map(res_map)) = top.get("resources") else {
        return Err(TileError::new(
            TileReasonCode::MissingRoot,
            "manifest missing resources map",
        ));
    };
    if res_map.is_empty() {
        return Err(TileError::new(
            TileReasonCode::MissingRoot,
            "manifest resources map is empty",
        ));
    }
    if res_map.len() > MAX_RESOURCE_COUNT {
        return Err(TileError::new(
            TileReasonCode::TooManyResources,
            format!("manifest exceeds {MAX_RESOURCE_COUNT} resources"),
        ));
    }

    // Collect valid path set first so sourcemap / speculation-rules filtering knows all paths.
    let mut all_paths: BTreeSet<String> = BTreeSet::new();
    for path in res_map.keys() {
        validate_resource_path(path)?;
        all_paths.insert(path.clone());
    }
    if !all_paths.contains("/") {
        return Err(TileError::new(
            TileReasonCode::MissingRoot,
            "manifest missing root '/' resource",
        ));
    }

    let mut referenced_cids: BTreeSet<DaslCid> = BTreeSet::new();
    let mut resources: Vec<ManifestResource> = Vec::with_capacity(res_map.len());
    let mut by_path_info: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut has_wasm_asset = false;
    let mut total_bytes: u64 = 0;

    for (path, entry) in res_map {
        let Ipld::Map(emap) = entry else {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                format!("resource entry {path} must be a map"),
            ));
        };
        let (cid, declared_size) = parse_src_field(emap.get("src"))?;
        let Some(blob) = raw_blocks.get(&cid) else {
            return Err(TileError::new(
                TileReasonCode::MissingResource,
                format!("missing blob for resource {path}"),
            ));
        };
        if blob.len() > MAX_ASSET_BYTES {
            return Err(TileError::new(
                TileReasonCode::AssetTooLarge,
                format!("resource {path} exceeds {MAX_ASSET_BYTES} bytes"),
            ));
        }
        if let Some(expected_size) = declared_size
            && blob.len() as u64 != expected_size
        {
            return Err(TileError::new(
                TileReasonCode::BlobSizeMismatch,
                format!("resource {path} size mismatch"),
            ));
        }
        if raw_cid(blob) != cid {
            return Err(TileError::new(
                TileReasonCode::CidMismatch,
                format!("checksum mismatch on resource {path}"),
            ));
        }
        referenced_cids.insert(cid);
        total_bytes = total_bytes.saturating_add(blob.len() as u64);
        if total_bytes > max_total_bytes {
            return Err(TileError::new(
                TileReasonCode::PackageTooLarge,
                format!("total resource bytes across paths exceed {max_total_bytes}"),
            ));
        }

        let mut content_type: Option<String> = None;
        let mut headers = BTreeMap::new();
        for (k, v) in emap {
            if k == "src" {
                continue;
            }
            let Ipld::String(val) = v else {
                return Err(TileError::new(
                    TileReasonCode::UnsupportedHeader,
                    format!("header '{k}' on {path} must be a string"),
                ));
            };
            if !validate_header_entry(k, val)? {
                continue;
            }
            if k == "content-type" {
                content_type = Some(val.clone());
            } else if matches!(k.as_str(), "sourcemap" | "speculation-rules") {
                // Drop pointers outside this tile's own resources map from served headers
                // while keeping the stored canonical DRISL bytes intact.
                let trimmed = val.trim();
                if all_paths.contains(trimmed) {
                    headers.insert(k.clone(), trimmed.to_owned());
                }
            } else {
                headers.insert(k.clone(), val.clone());
            }
        }

        let ct = content_type.unwrap_or_else(|| "application/octet-stream".to_owned());
        if path == "/" && !is_html_media_type(&ct) {
            return Err(TileError::new(
                TileReasonCode::InvalidRootMime,
                format!("root '/' resource must be text/html, got '{ct}'"),
            ));
        }

        if detect_wasm_resource(path, &ct, blob) {
            has_wasm_asset = true;
        }

        let cid_str = cid.to_canonical_string();
        by_path_info.insert(path.clone(), (cid_str.clone(), ct.clone()));
        resources.push(ManifestResource {
            path: path.clone(),
            cid: cid_str,
            size: blob.len() as u64,
            content_type: ct,
            headers,
        });
    }

    // Reject unreferenced dead cargo blocks in CAR / inline input.
    for cid in raw_blocks.keys() {
        if !referenced_cids.contains(cid) {
            return Err(TileError::new(
                TileReasonCode::UnreferencedBlock,
                format!("unreferenced block {}", cid.to_canonical_string()),
            ));
        }
    }

    resources.sort_by(|a, b| a.path.cmp(&b.path));
    let icons = parse_icons(top.get("icons"), &by_path_info)?;

    let meta = TilePackageMeta {
        manifest_cid: manifest_cid.to_canonical_string(),
        manifest_bytes: manifest_bytes.len() as u64,
        source_format,
        name,
        short_name,
        description,
        icons,
        sizing,
        theme_color,
        background_color,
        resources,
        total_bytes,
        prev_cid,
        has_wasm_asset,
    };

    Ok(ValidatedPackage {
        meta,
        manifest_bytes,
        blobs: raw_blocks
            .into_iter()
            .map(|(cid, data)| (cid.to_canonical_string(), data))
            .collect(),
    })
}

pub(crate) fn parse_src_field(src: Option<&Ipld>) -> Result<(DaslCid, Option<u64>), TileError> {
    match src {
        Some(Ipld::Link(c)) => {
            let dasl = DaslCid::from_ipld_cid(c)?;
            if dasl.codec() != CidCodec::Raw {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "resource src CID must use raw codec 0x55",
                ));
            }
            Ok((dasl, None))
        }
        Some(Ipld::Map(blob)) => {
            if !matches!(blob.get("$type"), Some(Ipld::String(t)) if t == "blob") {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "resource src map must have $type == 'blob'",
                ));
            }
            let Some(Ipld::Link(c)) = blob.get("ref") else {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "ATProto blob missing ref link",
                ));
            };
            let dasl = DaslCid::from_ipld_cid(c)?;
            if dasl.codec() != CidCodec::Raw {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "ATProto blob ref must use raw codec 0x55",
                ));
            }
            let size = match blob.get("size") {
                Some(Ipld::Integer(n)) if *n >= 0 => u64::try_from(*n).map_err(|_| {
                    TileError::new(TileReasonCode::AssetTooLarge, "blob size overflow")
                })?,
                _ => {
                    return Err(TileError::new(
                        TileReasonCode::InvalidDrisl,
                        "ATProto blob missing non-negative integer size",
                    ));
                }
            };
            if !matches!(blob.get("mimeType"), Some(Ipld::String(m)) if !m.is_empty()) {
                return Err(TileError::new(
                    TileReasonCode::InvalidDrisl,
                    "ATProto blob missing mimeType",
                ));
            }
            Ok((dasl, Some(size)))
        }
        _ => Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "resource missing valid src CID or blob",
        )),
    }
}

fn read_clean_text(
    value: Option<&Ipld>,
    required: bool,
    max_chars: usize,
    max_bytes: usize,
    allow_newlines: bool,
    field: &str,
) -> Result<Option<String>, TileError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Ipld::String(raw) = value else {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            format!("field '{field}' must be a string"),
        ));
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        if required {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                format!("field '{field}' must not be empty"),
            ));
        }
        return Ok(None);
    }
    if trimmed.len() > max_bytes || trimmed.chars().count() > max_chars {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            format!("field '{field}' exceeds length limit"),
        ));
    }
    let bad_ctrl = trimmed
        .chars()
        .any(|c| c.is_control() && !(allow_newlines && matches!(c, '\n' | '\r' | '\t')));
    if bad_ctrl {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            format!("field '{field}' contains control characters"),
        ));
    }
    Ok(Some(trimmed.to_owned()))
}

fn parse_sizing(value: Option<&Ipld>) -> Result<Option<TileSizing>, TileError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Ipld::Map(m) = value else {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "sizing must be a map",
        ));
    };
    let width = parse_dim(m.get("width"), "sizing.width")?;
    let height = parse_dim(m.get("height"), "sizing.height")?;
    if width.is_none() && height.is_none() {
        Ok(None)
    } else {
        Ok(Some(TileSizing { width, height }))
    }
}

fn parse_dim(value: Option<&Ipld>, label: &str) -> Result<Option<u32>, TileError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Ipld::Integer(n) = value else {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            format!("{label} must be an integer"),
        ));
    };
    if *n < 1 || *n > 8_192 {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            format!("{label} must be in 1..=8192"),
        ));
    }
    Ok(Some(*n as u32))
}

fn parse_icons(
    value: Option<&Ipld>,
    by_path: &BTreeMap<String, (String, String)>,
) -> Result<Vec<TileIcon>, TileError> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let Ipld::List(items) = value else {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            "icons must be an array",
        ));
    };
    if items.len() > MAX_ICON_COUNT {
        return Err(TileError::new(
            TileReasonCode::InvalidDrisl,
            format!("icons array exceeds {MAX_ICON_COUNT} entries"),
        ));
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Ipld::Map(m) = item else {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "each icon entry must be a map",
            ));
        };
        let Some(Ipld::String(src)) = m.get("src") else {
            return Err(TileError::new(
                TileReasonCode::InvalidDrisl,
                "icon entry missing src path",
            ));
        };
        validate_resource_path(src)?;
        let Some((cid, content_type)) = by_path.get(src) else {
            return Err(TileError::new(
                TileReasonCode::MissingResource,
                format!("icon src {src} not found in resources"),
            ));
        };
        let sizes = read_clean_text(m.get("sizes"), false, 64, 64, false, "icon.sizes")?;
        let purpose = read_clean_text(m.get("purpose"), false, 64, 64, false, "icon.purpose")?;
        out.push(TileIcon {
            src: src.clone(),
            cid: cid.clone(),
            content_type: content_type.clone(),
            sizes,
            purpose,
        });
    }
    Ok(out)
}

/// Static informational check for whether a resource appears to use WebAssembly.
#[must_use]
pub fn detect_wasm_resource(path: &str, content_type: &str, bytes: &[u8]) -> bool {
    if path.to_ascii_lowercase().ends_with(".wasm") {
        return true;
    }
    let essence = media_type_essence(content_type);
    if essence == "application/wasm" {
        return true;
    }
    if bytes.starts_with(&WASM_MAGIC) {
        return true;
    }
    let is_script_or_html = matches!(
        essence.as_str(),
        "text/html" | "text/javascript" | "application/javascript" | "application/x-javascript"
    ) || path.to_ascii_lowercase().ends_with(".js")
        || path.to_ascii_lowercase().ends_with(".mjs")
        || path.to_ascii_lowercase().ends_with(".html");
    if is_script_or_html && contains_wasm_api_call(bytes) {
        return true;
    }
    false
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$'
}

fn contains_wasm_api_call(bytes: &[u8]) -> bool {
    const NEEDLE: &[u8] = b"WebAssembly";
    if bytes.len() < NEEDLE.len() + 2 {
        return false;
    }
    let mut i = 0usize;
    while i + NEEDLE.len() <= bytes.len() {
        if &bytes[i..i + NEEDLE.len()] == NEEDLE {
            let prev_ok = i == 0 || !is_ident_byte(bytes[i - 1]);
            if prev_ok {
                let mut j = i + NEEDLE.len();
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'.' {
                    j += 1;
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    let rest = &bytes[j..];
                    for member in WASM_API_MEMBERS {
                        if rest.starts_with(member)
                            && (rest.len() == member.len() || !is_ident_byte(rest[member.len()]))
                        {
                            return true;
                        }
                    }
                }
            }
            i += NEEDLE.len();
        } else {
            i += 1;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_resource(path: &str, ct: &str, body: &[u8]) -> InlineResourceInput {
        InlineResourceInput {
            path: path.to_owned(),
            content_type: ct.to_owned(),
            headers: BTreeMap::new(),
            bytes: body.to_vec(),
        }
    }

    #[test]
    fn protocol_declarations_survive_package_assembly() {
        let declarations =
            serde_json::json!({"solstone.journal":{"version":1,"features":{"photos":true}}});
        let (bytes, pkg) = encode_car_v1_from_inline(
            InlineManifestInput {
                name: "demo".into(),
                protocols: declarations.as_object().cloned(),
                ..Default::default()
            },
            vec![minimal_resource("/", "text/html", b"hello")],
        )
        .unwrap();
        let decoded = validate_car_package(&bytes, crate::MAX_TOTAL_BYTES).unwrap();
        assert_eq!(decoded.meta.manifest_cid, pkg.meta.manifest_cid);
        let Ipld::Map(map) =
            crate::dasl::validate_and_decode_drisl(&decoded.manifest_bytes).unwrap()
        else {
            panic!()
        };
        assert_eq!(
            map["protocols"],
            crate::dasl::atproto_json_to_ipld(&declarations).unwrap()
        );
    }

    #[test]
    fn path_validation_enforces_safe_ascii_subset_and_case_insensitive_reserved_prefix() {
        assert!(validate_resource_path("/").is_ok());
        assert!(validate_resource_path("/icon.png").is_ok());
        assert!(validate_resource_path("/A_b-0.9~c/d.txt").is_ok());
        let max_len_path = format!("/{}", "a".repeat(MAX_PATH_BYTES - 1));
        assert_eq!(max_len_path.len(), MAX_PATH_BYTES);
        assert!(validate_resource_path(&max_len_path).is_ok());

        let too_long_path = format!("/{}", "a".repeat(MAX_PATH_BYTES));
        for bad in [
            "",
            "index.html",
            "/a/",
            "/a//b",
            "/../secret",
            "/a/./b",
            "/a\\b",
            "/a?x=1",
            "/a#top",
            "/bad\npath",
            "/%61",
            "/%zz",
            "/caf\u{00e9}.txt",
            "/a b.txt",
            "/a+b.txt",
            "/a@b.txt",
            too_long_path.as_str(),
        ] {
            assert_eq!(
                validate_resource_path(bad).unwrap_err().code,
                TileReasonCode::InvalidPath,
                "path={bad:?}"
            );
        }
        for reserved in [
            "/.well-known/web-tiles",
            "/.well-known/web-tiles/data.js",
            "/.Well-Known/Web-Tiles/pin-store.js",
        ] {
            assert_eq!(
                validate_resource_path(reserved).unwrap_err().code,
                TileReasonCode::ReservedPath,
                "reserved={reserved:?}"
            );
        }
    }

    #[test]
    fn unified_size_and_count_limits_count_bytes_per_path_across_inline_and_car() {
        const MAX_FILES: usize = 128;
        const ONE_MIB: usize = 1024 * 1024;
        const FOUR_MIB: u64 = 4 * 1024 * 1024;

        // 128 resources pass; 129 fail with TooManyResources on both inline and CAR.
        let mut res_128 = vec![minimal_resource("/", "text/html", b"<h1>ok</h1>")];
        for i in 1..MAX_FILES {
            res_128.push(minimal_resource(&format!("/f{i}.txt"), "text/plain", b"x"));
        }
        let (car_128, pkg_128) = encode_car_v1_from_inline(
            InlineManifestInput {
                name: "count128".into(),
                ..Default::default()
            },
            res_128.clone(),
        )
        .unwrap();
        assert_eq!(pkg_128.meta.resources.len(), MAX_FILES);
        assert!(validate_car_package(&car_128, FOUR_MIB).is_ok());

        let mut res_129 = res_128;
        res_129.push(minimal_resource("/extra.txt", "text/plain", b"x"));
        assert_eq!(
            build_inline_masl_package(
                InlineManifestInput {
                    name: "count129".into(),
                    ..Default::default()
                },
                res_129,
                FOUR_MIB,
            )
            .unwrap_err()
            .code,
            TileReasonCode::TooManyResources
        );

        // Hand-craft a 129-resource CAR and confirm validate_car_package refuses TooManyResources.
        let small = b"x".to_vec();
        let small_cid = raw_cid(&small);
        let mut car_129_res = BTreeMap::new();
        for i in 0..=MAX_FILES {
            let path = if i == 0 {
                "/".to_owned()
            } else {
                format!("/f{i}.txt")
            };
            let ct = if i == 0 { "text/html" } else { "text/plain" };
            let mut e = BTreeMap::new();
            e.insert("src".into(), Ipld::Link(small_cid.to_ipld_cid()));
            e.insert("content-type".into(), Ipld::String(ct.into()));
            car_129_res.insert(path, Ipld::Map(e));
        }
        let mut hdr_129 = BTreeMap::new();
        hdr_129.insert("version".into(), Ipld::Integer(1));
        hdr_129.insert("roots".into(), Ipld::List(Vec::new()));
        hdr_129.insert("name".into(), Ipld::String("count129-car".into()));
        hdr_129.insert("resources".into(), Ipld::Map(car_129_res));
        let hdr_129_bytes = encode_drisl(&Ipld::Map(hdr_129)).unwrap();
        let car_129 = crate::dasl::encode_car_v1_inline(
            &hdr_129_bytes,
            &BTreeMap::from([(small_cid, small.clone())]),
        );
        assert_eq!(
            validate_car_package(&car_129, FOUR_MIB).unwrap_err().code,
            TileReasonCode::TooManyResources
        );

        // Single asset at 1 MiB passes; 1 MiB + 1 fails with AssetTooLarge.
        let one_mib = vec![b'a'; ONE_MIB];
        let (car_1m, _) = encode_car_v1_from_inline(
            InlineManifestInput {
                name: "one-mib".into(),
                ..Default::default()
            },
            vec![minimal_resource("/", "text/html", &one_mib)],
        )
        .unwrap();
        assert!(validate_car_package(&car_1m, FOUR_MIB).is_ok());
        let over_1m = vec![b'a'; ONE_MIB + 1];
        assert_eq!(
            build_inline_masl_package(
                InlineManifestInput {
                    name: "over-1m".into(),
                    ..Default::default()
                },
                vec![minimal_resource("/", "text/html", &over_1m)],
                FOUR_MIB,
            )
            .unwrap_err()
            .code,
            TileReasonCode::AssetTooLarge
        );

        // Repeated identical 1 MiB blob across 4 paths == 4 MiB per-path (passes);
        // across 5 paths == 5 MiB per-path (1 MiB unique) -> PackageTooLarge in both inline & CAR.
        let mut repeat_4 = vec![minimal_resource("/", "text/html", &one_mib)];
        for i in 1..4 {
            repeat_4.push(minimal_resource(
                &format!("/r{i}.bin"),
                "application/octet-stream",
                &one_mib,
            ));
        }
        let (car_r4, pkg_r4) = encode_car_v1_from_inline(
            InlineManifestInput {
                name: "repeat4".into(),
                ..Default::default()
            },
            repeat_4.clone(),
        )
        .unwrap();
        assert_eq!(pkg_r4.meta.total_bytes, FOUR_MIB);
        assert_eq!(pkg_r4.blobs.len(), 1);
        assert_eq!(
            validate_car_package(&car_r4, FOUR_MIB)
                .unwrap()
                .meta
                .total_bytes,
            FOUR_MIB
        );

        let mut repeat_5 = repeat_4;
        repeat_5.push(minimal_resource(
            "/r4.bin",
            "application/octet-stream",
            &one_mib,
        ));
        assert_eq!(
            build_inline_masl_package(
                InlineManifestInput {
                    name: "repeat5".into(),
                    ..Default::default()
                },
                repeat_5,
                FOUR_MIB,
            )
            .unwrap_err()
            .code,
            TileReasonCode::PackageTooLarge
        );

        // Hand-craft a CAR with 1 unique 1 MiB block referenced by 5 paths to verify
        // validate_car_package refuses repeated-CID amplification even when unique bytes <= 4 MiB.
        let cid = raw_cid(&one_mib);
        let mut resources = BTreeMap::new();
        for (idx, path) in ["/", "/a", "/b", "/c", "/d"].iter().enumerate() {
            let mut e = BTreeMap::new();
            e.insert("src".into(), Ipld::Link(cid.to_ipld_cid()));
            e.insert(
                "content-type".into(),
                Ipld::String(
                    if idx == 0 {
                        "text/html"
                    } else {
                        "application/octet-stream"
                    }
                    .into(),
                ),
            );
            resources.insert((*path).to_owned(), Ipld::Map(e));
        }
        let mut hdr = BTreeMap::new();
        hdr.insert("version".into(), Ipld::Integer(1));
        hdr.insert("roots".into(), Ipld::List(Vec::new()));
        hdr.insert("name".into(), Ipld::String("repeat5-car".into()));
        hdr.insert("resources".into(), Ipld::Map(resources));
        let hdr_bytes = encode_drisl(&Ipld::Map(hdr)).unwrap();
        let bad_car =
            crate::dasl::encode_car_v1_inline(&hdr_bytes, &BTreeMap::from([(cid, one_mib)]));
        assert_eq!(
            validate_car_package(&bad_car, FOUR_MIB).unwrap_err().code,
            TileReasonCode::PackageTooLarge
        );

        // Distinct blobs totaling 4 MiB pass; 4 MiB + 1 B fails on both inline and CAR.
        let distinct_4: Vec<InlineResourceInput> = (0..4u8)
            .map(|i| {
                let path = if i == 0 {
                    "/".to_owned()
                } else {
                    format!("/d{i}.bin")
                };
                let ct = if i == 0 {
                    "text/html"
                } else {
                    "application/octet-stream"
                };
                minimal_resource(&path, ct, &vec![b'0' + i; ONE_MIB])
            })
            .collect();
        assert_eq!(
            build_inline_masl_package(
                InlineManifestInput {
                    name: "distinct4".into(),
                    ..Default::default()
                },
                distinct_4.clone(),
                FOUR_MIB,
            )
            .unwrap()
            .meta
            .total_bytes,
            FOUR_MIB
        );
        let mut distinct_over = distinct_4;
        distinct_over.push(minimal_resource("/extra.txt", "text/plain", b"x"));
        assert_eq!(
            build_inline_masl_package(
                InlineManifestInput {
                    name: "distinct-over".into(),
                    ..Default::default()
                },
                distinct_over,
                FOUR_MIB,
            )
            .unwrap_err()
            .code,
            TileReasonCode::PackageTooLarge
        );

        // Hand-craft a distinct 4 MiB + 1 B CAR and confirm validate_car_package refuses it.
        let mut car_over_res = BTreeMap::new();
        let mut car_over_blocks = BTreeMap::new();
        for i in 0..4u8 {
            let data = vec![b'0' + i; ONE_MIB];
            let c = raw_cid(&data);
            car_over_blocks.insert(c, data);
            let path = if i == 0 {
                "/".to_owned()
            } else {
                format!("/d{i}.bin")
            };
            let ct = if i == 0 {
                "text/html"
            } else {
                "application/octet-stream"
            };
            let mut e = BTreeMap::new();
            e.insert("src".into(), Ipld::Link(c.to_ipld_cid()));
            e.insert("content-type".into(), Ipld::String(ct.into()));
            car_over_res.insert(path, Ipld::Map(e));
        }
        car_over_blocks.insert(small_cid, small);
        let mut extra_e = BTreeMap::new();
        extra_e.insert("src".into(), Ipld::Link(small_cid.to_ipld_cid()));
        extra_e.insert("content-type".into(), Ipld::String("text/plain".into()));
        car_over_res.insert("/extra.txt".into(), Ipld::Map(extra_e));
        let mut hdr_over = BTreeMap::new();
        hdr_over.insert("version".into(), Ipld::Integer(1));
        hdr_over.insert("roots".into(), Ipld::List(Vec::new()));
        hdr_over.insert("name".into(), Ipld::String("distinct-over-car".into()));
        hdr_over.insert("resources".into(), Ipld::Map(car_over_res));
        let hdr_over_bytes = encode_drisl(&Ipld::Map(hdr_over)).unwrap();
        let car_over = crate::dasl::encode_car_v1_inline(&hdr_over_bytes, &car_over_blocks);
        assert_eq!(
            validate_car_package(&car_over, FOUR_MIB).unwrap_err().code,
            TileReasonCode::PackageTooLarge
        );
    }

    #[test]
    fn headers_reject_csp_reporting_and_drop_external_sourcemap() {
        let mut r = minimal_resource("/", "text/html; charset=utf-8", b"<h1>hi</h1>");
        r.headers.insert(
            "content-security-policy".into(),
            "default-src 'self'; report-uri https://evil.example/csp".into(),
        );
        let err = build_inline_masl_package(
            InlineManifestInput {
                name: "bad".into(),
                ..Default::default()
            },
            vec![r],
            1024 * 1024,
        )
        .unwrap_err();
        assert_eq!(err.code, TileReasonCode::UnsupportedHeader);

        // Comma-separated multi-policy CSP carrying report-to is also rejected.
        let mut multi = minimal_resource("/", "text/html; charset=utf-8", b"<h1>hi</h1>");
        multi.headers.insert(
            "content-security-policy".into(),
            "default-src 'self', report-to csp-endpoint".into(),
        );
        let err_multi = build_inline_masl_package(
            InlineManifestInput {
                name: "bad2".into(),
                ..Default::default()
            },
            vec![multi],
            1024 * 1024,
        )
        .unwrap_err();
        assert_eq!(err_multi.code, TileReasonCode::UnsupportedHeader);

        let mut ok = minimal_resource("/", "text/html", b"<h1>ok</h1>");
        ok.headers
            .insert("sourcemap".into(), "https://evil.example/app.js.map".into());
        ok.headers.insert("content-encoding".into(), "gzip".into());
        let pkg = build_inline_masl_package(
            InlineManifestInput {
                name: "ok".into(),
                ..Default::default()
            },
            vec![ok],
            1024 * 1024,
        )
        .unwrap();
        assert!(!pkg.meta.resources[0].headers.contains_key("sourcemap"));
        assert!(
            !pkg.meta.resources[0]
                .headers
                .contains_key("content-encoding")
        );
    }

    #[test]
    fn wasm_detector_positive_and_negative_controls() {
        assert!(detect_wasm_resource(
            "/mod.wasm",
            "application/octet-stream",
            b"x"
        ));
        assert!(detect_wasm_resource("/mod.bin", "application/wasm", b"x"));
        assert!(detect_wasm_resource(
            "/mod.bin",
            "application/octet-stream",
            b"\0asm\x01\x00\x00\x00extra"
        ));
        assert!(detect_wasm_resource(
            "/app.js",
            "text/javascript",
            b"const m = await WebAssembly.instantiate(buf);"
        ));
        // Negative twin: plain text & comment mentioning WebAssembly without API member.
        assert!(!detect_wasm_resource(
            "/app.js",
            "text/javascript",
            b"// Note: WebAssembly is not used by this tile.\nconsole.log('WebAssembly note');"
        ));
        assert!(!detect_wasm_resource(
            "/",
            "text/html",
            b"<p>Built without WebAssembly.</p>"
        ));
        assert!(!detect_wasm_resource(
            "/pic.png",
            "image/png",
            b"\x89PNG\r\n\x1a\n"
        ));
    }
}
