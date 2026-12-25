// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::borrow::Cow;
use std::io::Read;
#[cfg(test)]
use std::sync::Arc;
#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::body::{Body, Bytes};

/// Storage backing an [`EmbeddedAsset`].
#[derive(Clone, Copy)]
pub enum AssetPayload {
    Raw(&'static [u8]),
    Gzip {
        gzip: &'static [u8],
        uncompressed_len: usize,
    },
}

/// A compile-time embedded response asset.
pub struct EmbeddedAsset {
    pub path: &'static str,
    pub content_type: &'static str,
    pub payload: AssetPayload,
}

#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) struct DecompressionProbe(Arc<AtomicUsize>);

#[cfg(test)]
impl DecompressionProbe {
    pub(crate) fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

fn gunzip_embedded(gzip: &[u8]) -> Vec<u8> {
    let mut plain = Vec::new();
    flate2::read::GzDecoder::new(gzip)
        .read_to_end(&mut plain)
        .expect("build-time gzipped embedded asset decompresses");
    plain
}

impl EmbeddedAsset {
    pub fn uncompressed_len(&self) -> usize {
        match self.payload {
            AssetPayload::Raw(bytes) => bytes.len(),
            AssetPayload::Gzip {
                uncompressed_len, ..
            } => uncompressed_len,
        }
    }

    pub fn bytes(&self) -> Cow<'static, [u8]> {
        match self.payload {
            AssetPayload::Raw(bytes) => Cow::Borrowed(bytes),
            AssetPayload::Gzip {
                gzip,
                uncompressed_len,
            } => {
                let plain = gunzip_embedded(gzip);
                debug_assert_eq!(plain.len(), uncompressed_len);
                Cow::Owned(plain)
            }
        }
    }

    #[cfg(not(test))]
    pub(crate) fn to_body(&self) -> Body {
        match self.payload {
            AssetPayload::Raw(bytes) => Body::from(bytes),
            AssetPayload::Gzip {
                gzip,
                uncompressed_len,
            } => solstone_core_convey_http::serve::lazy_bytes_body(uncompressed_len, move || {
                Bytes::from(gunzip_embedded(gzip))
            }),
        }
    }

    #[cfg(test)]
    pub(crate) fn to_body_with_probe(&self) -> (Body, Option<DecompressionProbe>) {
        match self.payload {
            AssetPayload::Raw(bytes) => (Body::from(bytes), None),
            AssetPayload::Gzip {
                gzip,
                uncompressed_len,
            } => {
                let hits = Arc::new(AtomicUsize::new(0));
                let counter = Arc::clone(&hits);
                let body = solstone_core_convey_http::serve::lazy_bytes_body(
                    uncompressed_len,
                    move || {
                        counter.fetch_add(1, Ordering::SeqCst);
                        Bytes::from(gunzip_embedded(gzip))
                    },
                );
                (body, Some(DecompressionProbe(hits)))
            }
        }
    }
}

#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) enum AssetTestSource {
    Raw(&'static [u8]),
    Gzip(&'static [u8]),
}

/// How a dashboard asset's response relates to its embedded bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetKind {
    /// The response is exactly the bytes, with references rewritten.
    File,
    /// The owning crate fills in values fixed for this build at response time.
    Template,
    /// The response depends on the request or this computer; never cached.
    Dynamic,
}

/// Build-time metadata for every dashboard asset, from every crate that serves
/// one. Each crate's build script lists its own; this crate's build script
/// hashes the trees and computes the rewrites. Routes keep their own handlers.
pub struct AssetRecord {
    pub path: &'static str,
    pub content_type: &'static str,
    pub byte_len: usize,
    /// SHA-256 of the source bytes, before any rewrite or substitution.
    pub sha256: &'static str,
    pub kind: AssetKind,
    /// The hashed tree this file belongs to, if any.
    pub tree: Option<&'static str>,
    /// Where this file is served for good, under its tree's hash.
    pub hashed: Option<&'static str>,
    /// Strong validator of the bytes served (empty unless `File`).
    pub etag: &'static str,
    /// Byte ranges of the source rewritten to hashed paths, in order.
    pub edits: &'static [(usize, usize, &'static str)],
    /// The served bytes gzipped at build time, for a compressible `File` the
    /// server would gzip anyway; empty otherwise.
    pub gzip: &'static [u8],
    /// The Brotli copy of a cold Home asset; empty for every other asset.
    pub brotli: &'static [u8],
    #[cfg(test)]
    pub(crate) source: AssetTestSource,
}

#[cfg(test)]
impl AssetRecord {
    pub fn source_bytes(&self) -> Cow<'static, [u8]> {
        match self.source {
            AssetTestSource::Raw(bytes) => Cow::Borrowed(bytes),
            AssetTestSource::Gzip(gzip) => Cow::Owned(gunzip_embedded(gzip)),
        }
    }
}

include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

pub(crate) fn localized_shell(requested: &str) -> Option<(&'static str, &'static [u8])> {
    LOCALIZED_SHELL_PAGES
        .iter()
        .copied()
        .find(|(locale, _)| locale.eq_ignore_ascii_case(requested))
}

pub fn lookup(path: &str) -> Option<&'static EmbeddedAsset> {
    GENERATED_ASSETS
        .binary_search_by_key(&path, |asset| asset.path)
        .ok()
        .map(|index| &GENERATED_ASSETS[index])
}

pub(super) struct CopyTables {
    pub speakers: &'static str,
    pub network: &'static str,
    pub outcomes: &'static str,
    pub home_address: &'static str,
    pub not_in_new_voices: &'static str,
}

pub(crate) fn copy_tables(locale: &str) -> &'static CopyTables {
    COPY_TABLES
        .iter()
        .find_map(|(tag, table)| (*tag == locale).then_some(table))
        .expect("selected locale has packaged copy tables")
}

pub fn network_copy_json() -> &'static str {
    copy_tables(crate::window_catalog::ENGLISH).network
}

/// The record for a stable dashboard path.
pub fn record(path: &str) -> Option<&'static AssetRecord> {
    INVENTORY
        .binary_search_by_key(&path, |record| record.path)
        .ok()
        .map(|index| &INVENTORY[index])
}

/// The record served at a hashed path of this build.
pub fn hashed_record(path: &str) -> Option<&'static AssetRecord> {
    HASHED
        .binary_search_by_key(&path, |(hashed, _)| *hashed)
        .ok()
        .map(|index| &INVENTORY[HASHED[index].1])
}

/// Every hashed path of this build, sorted.
pub fn hashed_paths() -> impl Iterator<Item = &'static str> {
    HASHED.iter().map(|(hashed, _)| *hashed)
}

/// The name of this build of the dashboard. The shell page carries it, and the
/// stream reports it on each connect, so a page learns when the journal was
/// upgraded under it.
pub fn server_build() -> &'static str {
    SERVER_BUILD
}

/// Each file the shell page loads through a bundle: (bundle, file), in the
/// page's order, stylesheets first.
pub fn shell_bundle_segments() -> &'static [(&'static str, &'static str)] {
    SHELL_BUNDLE_SEGMENTS
}

/// Each asset tree and its hash.
pub fn trees() -> &'static [(&'static str, &'static str)] {
    TREES
}

/// The bytes the dashboard serves for a stable asset path: the source with its
/// references rewritten to this build's hashed paths.
#[cfg(test)]
pub fn served_bytes(path: &str) -> Vec<u8> {
    let record = record(path).unwrap_or_else(|| panic!("no asset record for {path}"));
    crate::asset_cache::rewrite_source(&record.source_bytes(), record.edits)
}

/// The bytes the composed dashboard serves for an embedded file, given the
/// file's own bytes: its references rewritten to this build's hashed paths.
/// Lets a crate's tests compare what the dashboard answers with its file.
pub fn served_from_source(source: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let hash = format!("{:x}", Sha256::digest(source));
    match INVENTORY
        .iter()
        .find(|record| record.byte_len == source.len() && record.sha256 == hash)
    {
        Some(record) => crate::asset_cache::rewrite_source(source, record.edits),
        None => source.to_vec(),
    }
}

/// The type the composed dashboard answers a path with, given the type an older
/// recording holds for it. A dashboard document says now that it can be prepared
/// out of sight. Its fragment, a redirect, a refusal and the raw file don't.
/// Lets a crate's tests replay such recordings.
pub fn served_type<'a>(path: &str, status: u16, recorded: &'a str) -> &'a str {
    let document = path == "/" || (path.starts_with("/app/") && !path.ends_with("/workspace"));
    if status == 200 && document && recorded == "text/html; charset=utf-8" {
        "text/html; charset=utf-8; solstone-continuity=1; solstone-window=1"
    } else {
        recorded
    }
}
