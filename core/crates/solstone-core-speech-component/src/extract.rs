// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded, manifest-driven archive extraction for optional native speech components.
//!
//! - Linux and macOS extract `.tar.zst` archives using pure-Rust `ruzstd` with
//!   explicit window-memory cap, unified decoded-byte cap across tar headers,
//!   members, and EOF padding, mandatory RFC 8878 XXH64 content checksum, and
//!   single-frame enforcement.
//! - Desktop platforms extract `.zip` archives using `zip` (Stored/Deflated only)
//!   with entry-count bounds, strict UTF-8 raw filename checks, Unix `S_IFMT`
//!   validation, and streaming `Read::take` caps against forged header sizes.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};
use solstone_core_speech_wire::{
    COMPONENT_MANIFEST_FILENAME, VerifiedComponent, verify_installed_component,
};

use crate::inspect::verify_manifest_raw_bytes;
use crate::paths::{create_private_dir_all, is_reparse_or_symlink, sync_dir_best_effort};
use crate::spec::{ComponentArchiveFormat, SpeechComponentSpec};

#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::spec::{MAX_TAR_TRAILING_ZERO_BYTES, MAX_ZSTD_WINDOW_BYTES};

const STREAM_CHUNK_BYTES: usize = 64 * 1024;
#[cfg(any(target_os = "linux", target_os = "macos"))]
const TAR_ENTRY_HEADER_OVERHEAD_BYTES: u64 = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ExtractError {
    Cancelled,
    Corrupt,
    Io,
}

impl ExtractError {
    #[must_use]
    pub(crate) const fn as_code(self) -> &'static str {
        match self {
            Self::Cancelled => "speech_runtime_cancelled",
            Self::Corrupt => "speech_runtime_archive_corrupt",
            Self::Io => "speech_runtime_install_failed",
        }
    }
}

struct ExpectedFile<'a> {
    bytes: u64,
    sha256: &'a str,
    #[cfg(unix)]
    executable: bool,
    is_manifest: bool,
}

struct ExpectedInventory<'a> {
    files: BTreeMap<&'a str, ExpectedFile<'a>>,
    expects_notices_dir: bool,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    max_decoded_bytes: u64,
}

impl<'a> ExpectedInventory<'a> {
    fn from_spec(spec: &'a SpeechComponentSpec) -> Self {
        let mut files = BTreeMap::new();
        files.insert(
            COMPONENT_MANIFEST_FILENAME,
            ExpectedFile {
                bytes: spec.manifest_raw_bytes_len(),
                sha256: spec.manifest_sha256(),
                #[cfg(unix)]
                executable: false,
                is_manifest: true,
            },
        );
        let mut expects_notices_dir = false;
        for member in &spec.manifest().files {
            if member.path.starts_with("notices/") {
                expects_notices_dir = true;
            }
            files.insert(
                member.path.as_str(),
                ExpectedFile {
                    bytes: member.bytes,
                    sha256: member.sha256.as_str(),
                    #[cfg(unix)]
                    executable: member.executable,
                    is_manifest: false,
                },
            );
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let max_decoded_bytes = {
            let entry_overhead = u64::try_from(files.len().saturating_add(2))
                .unwrap_or(u64::MAX)
                .saturating_mul(TAR_ENTRY_HEADER_OVERHEAD_BYTES);
            spec.unpacked_bytes()
                .saturating_add(entry_overhead)
                .saturating_add(MAX_TAR_TRAILING_ZERO_BYTES)
        };
        Self {
            files,
            expects_notices_dir,
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            max_decoded_bytes,
        }
    }
}

/// Extract a verified archive into a private `staging_dir`, validate every member
/// against `spec`, and run full sealed verification before returning.
pub(crate) fn extract_and_verify_archive(
    archive_path: &Path,
    staging_dir: &Path,
    spec: &SpeechComponentSpec,
    cancelled: &dyn Fn() -> bool,
) -> Result<VerifiedComponent, ExtractError> {
    if cancelled() {
        return Err(ExtractError::Cancelled);
    }

    let meta = fs::symlink_metadata(archive_path).map_err(|_| ExtractError::Corrupt)?;
    if !meta.file_type().is_file() || is_reparse_or_symlink(&meta) {
        return Err(ExtractError::Corrupt);
    }

    let inventory = ExpectedInventory::from_spec(spec);
    match spec.archive_format() {
        ComponentArchiveFormat::TarZst => {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            {
                extract_tar_zst(archive_path, staging_dir, &inventory, cancelled)?;
            }
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            {
                let _ = (staging_dir, &inventory);
                return Err(ExtractError::Corrupt);
            }
        }
        ComponentArchiveFormat::Zip => {
            extract_zip(archive_path, staging_dir, &inventory, cancelled)?;
        }
    }

    if cancelled() {
        return Err(ExtractError::Cancelled);
    }

    // Re-verify raw manifest bytes and complete sealed component integrity inside staging.
    verify_manifest_raw_bytes(staging_dir, spec).map_err(|_| ExtractError::Corrupt)?;
    let verified = verify_installed_component(staging_dir, spec.manifest())
        .map_err(|_| ExtractError::Corrupt)?;

    if inventory.expects_notices_dir {
        sync_dir_best_effort(&staging_dir.join("notices")).map_err(|_| ExtractError::Io)?;
    }
    sync_dir_best_effort(staging_dir).map_err(|_| ExtractError::Io)?;

    Ok(verified)
}

fn validate_safe_relative_entry_name(name: &str) -> Result<(), ExtractError> {
    if name.is_empty()
        || name.starts_with('/')
        || name.contains('\\')
        || name.contains('\0')
        || name.contains(':')
    {
        return Err(ExtractError::Corrupt);
    }
    for seg in name.split('/') {
        if seg == "." || seg == ".." {
            return Err(ExtractError::Corrupt);
        }
    }
    Ok(())
}

fn write_verified_member<R: Read>(
    reader: R,
    staging_dir: &Path,
    rel_path: &str,
    expected: &ExpectedFile<'_>,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), ExtractError> {
    if rel_path.starts_with("notices/") {
        create_private_dir_all(&staging_dir.join("notices")).map_err(|_| ExtractError::Io)?;
    }
    let dest = staging_dir.join(rel_path);
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&dest)
        .map_err(|_| ExtractError::Corrupt)?;

    let mut limited = reader.take(expected.bytes.saturating_add(1));
    let mut hasher = Sha256::new();
    let mut buf = [0u8; STREAM_CHUNK_BYTES];
    let mut total = 0u64;
    loop {
        if cancelled() {
            return Err(ExtractError::Cancelled);
        }
        let n = match limited.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {
                if cancelled() {
                    return Err(ExtractError::Cancelled);
                }
                continue;
            }
            Err(_) => return Err(ExtractError::Corrupt),
        };
        total = total.saturating_add(n as u64);
        if total > expected.bytes {
            return Err(ExtractError::Corrupt);
        }
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|_| ExtractError::Io)?;
    }

    if total != expected.bytes {
        return Err(ExtractError::Corrupt);
    }

    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    if hex != expected.sha256 {
        return Err(ExtractError::Corrupt);
    }

    file.sync_all().map_err(|_| ExtractError::Io)?;
    drop(file);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if expected.executable { 0o755 } else { 0o644 };
        fs::set_permissions(&dest, fs::Permissions::from_mode(mode))
            .map_err(|_| ExtractError::Io)?;
    }

    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
struct BoundedCancelReader<'a, R> {
    inner: R,
    remaining: u64,
    cancelled: &'a dyn Fn() -> bool,
    hit_cancel: bool,
    hit_limit: bool,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl<'a, R> BoundedCancelReader<'a, R> {
    fn new(inner: R, max_bytes: u64, cancelled: &'a dyn Fn() -> bool) -> Self {
        Self {
            inner,
            remaining: max_bytes,
            cancelled,
            hit_cancel: false,
            hit_limit: false,
        }
    }

    fn into_inner(self) -> R {
        self.inner
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl<R: Read> Read for BoundedCancelReader<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if (self.cancelled)() {
            self.hit_cancel = true;
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "extraction cancelled",
            ));
        }
        if buf.is_empty() {
            return Ok(0);
        }
        if self.remaining == 0 {
            let mut probe = [0u8; 1];
            match self.inner.read(&mut probe)? {
                0 => return Ok(0),
                _ => {
                    self.hit_limit = true;
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "decoded archive stream exceeded byte cap",
                    ));
                }
            }
        }
        let max_read = usize::try_from(self.remaining)
            .unwrap_or(usize::MAX)
            .min(buf.len());
        let n = self.inner.read(&mut buf[..max_read])?;
        self.remaining = self.remaining.saturating_sub(n as u64);
        Ok(n)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn extract_tar_zst(
    archive_path: &Path,
    staging_dir: &Path,
    inventory: &ExpectedInventory<'_>,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), ExtractError> {
    use std::io::{BufRead, BufReader};

    const ZSTD_DATA_FRAME_MAGIC: [u8; 4] = [0x28, 0xB5, 0x2F, 0xFD];

    let file = File::open(archive_path).map_err(|_| ExtractError::Corrupt)?;
    let mut buf_reader = BufReader::with_capacity(STREAM_CHUNK_BYTES, file);

    // Require standard Zstandard data-frame magic up front (refuses skippable frames
    // `0x184D2A50..=0x184D2A5F` and invalid headers before decoder initialization).
    let header_peek = buf_reader.fill_buf().map_err(|_| ExtractError::Corrupt)?;
    if header_peek.len() < 4 || header_peek[..4] != ZSTD_DATA_FRAME_MAGIC {
        return Err(ExtractError::Corrupt);
    }

    let decoder = ruzstd::decoding::StreamingDecoder::new_with_max_window_size(
        buf_reader,
        MAX_ZSTD_WINDOW_BYTES,
    )
    .map_err(|_| ExtractError::Corrupt)?;

    let bounded = BoundedCancelReader::new(decoder, inventory.max_decoded_bytes, cancelled);
    let mut archive = tar::Archive::new(bounded);

    let mut seen_lower = BTreeSet::new();
    let mut seen_manifest = false;
    let mut seen_member_count = 0usize;
    let mut seen_notices_dir = false;

    {
        let entries = archive.entries().map_err(|_| ExtractError::Corrupt)?;
        for entry_res in entries {
            if cancelled() {
                return Err(ExtractError::Cancelled);
            }
            let entry = entry_res.map_err(|_| {
                if cancelled() {
                    ExtractError::Cancelled
                } else {
                    ExtractError::Corrupt
                }
            })?;
            let entry_type = entry.header().entry_type();
            let path_str = {
                let raw_path = entry.path_bytes();
                std::str::from_utf8(&raw_path)
                    .map_err(|_| ExtractError::Corrupt)?
                    .to_owned()
            };
            validate_safe_relative_entry_name(&path_str)?;

            match entry_type {
                tar::EntryType::Directory => {
                    if !inventory.expects_notices_dir
                        || (path_str != "notices" && path_str != "notices/")
                        || seen_notices_dir
                        || entry.size() != 0
                    {
                        return Err(ExtractError::Corrupt);
                    }
                    seen_notices_dir = true;
                    create_private_dir_all(&staging_dir.join("notices"))
                        .map_err(|_| ExtractError::Io)?;
                }
                tar::EntryType::Regular => {
                    if path_str.ends_with('/') {
                        return Err(ExtractError::Corrupt);
                    }
                    let Some(expected) = inventory.files.get(path_str.as_str()) else {
                        return Err(ExtractError::Corrupt);
                    };
                    if !seen_lower.insert(path_str.to_ascii_lowercase()) {
                        return Err(ExtractError::Corrupt);
                    }
                    if entry.size() != expected.bytes {
                        return Err(ExtractError::Corrupt);
                    }
                    write_verified_member(entry, staging_dir, &path_str, expected, cancelled)?;
                    if expected.is_manifest {
                        seen_manifest = true;
                    } else {
                        seen_member_count += 1;
                    }
                }
                _ => return Err(ExtractError::Corrupt),
            }
        }
    }

    // Drain remaining tar EOF zero-padding through the SAME bounded cancellable reader
    // so both `max_decoded_bytes` and `cancelled()` remain enforced across padding.
    let mut bounded = archive.into_inner();
    if bounded.hit_cancel {
        return Err(ExtractError::Cancelled);
    }
    if bounded.hit_limit {
        return Err(ExtractError::Corrupt);
    }

    let mut zero_drained = 0u64;
    let mut pad_buf = [0u8; 4096];
    loop {
        if cancelled() {
            return Err(ExtractError::Cancelled);
        }
        let n = match bounded.read(&mut pad_buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) if bounded.hit_cancel || cancelled() => return Err(ExtractError::Cancelled),
            Err(_) => return Err(ExtractError::Corrupt),
        };
        zero_drained = zero_drained.saturating_add(n as u64);
        if zero_drained > MAX_TAR_TRAILING_ZERO_BYTES || pad_buf[..n].iter().any(|&b| b != 0) {
            return Err(ExtractError::Corrupt);
        }
    }

    let decoder = bounded.into_inner();
    if !decoder.decoder.is_finished() {
        return Err(ExtractError::Corrupt);
    }

    // Mandatory RFC 8878 XXH64 content checksum check (frames omitting the checksum fail closed).
    let Some(expected_crc) = decoder.decoder.get_checksum_from_data() else {
        return Err(ExtractError::Corrupt);
    };
    if decoder.decoder.get_calculated_checksum() != Some(expected_crc) {
        return Err(ExtractError::Corrupt);
    }

    // Single-frame enforcement: zero unread or buffered trailing bytes may remain.
    let mut buf_reader = decoder.into_inner();
    let leftover = buf_reader.fill_buf().map_err(|_| ExtractError::Corrupt)?;
    if !leftover.is_empty() {
        return Err(ExtractError::Corrupt);
    }

    if !seen_manifest || seen_member_count + 1 != inventory.files.len() {
        return Err(ExtractError::Corrupt);
    }

    Ok(())
}

fn extract_zip(
    archive_path: &Path,
    staging_dir: &Path,
    inventory: &ExpectedInventory<'_>,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), ExtractError> {
    let file = File::open(archive_path).map_err(|_| ExtractError::Corrupt)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| ExtractError::Corrupt)?;
    if archive.has_duplicate_names()
        || archive.offset() != 0
        || archive.validate_header_consistency().is_err()
    {
        return Err(ExtractError::Corrupt);
    }

    let max_entries = inventory.files.len().saturating_add(2);
    if archive.len() > max_entries {
        return Err(ExtractError::Corrupt);
    }

    let mut seen_lower = BTreeSet::new();
    let mut seen_manifest = false;
    let mut seen_member_count = 0usize;
    let mut seen_notices_dir = false;

    for idx in 0..archive.len() {
        if cancelled() {
            return Err(ExtractError::Cancelled);
        }
        let mut entry = archive.by_index(idx).map_err(|_| ExtractError::Corrupt)?;
        if entry.encrypted() || entry.is_symlink() {
            return Err(ExtractError::Corrupt);
        }
        match entry.compression() {
            zip::CompressionMethod::Stored | zip::CompressionMethod::Deflated => {}
            _ => return Err(ExtractError::Corrupt),
        }

        let name = std::str::from_utf8(entry.name_raw())
            .map_err(|_| ExtractError::Corrupt)?
            .to_owned();
        validate_safe_relative_entry_name(&name)?;

        let is_dir_entry = entry.is_dir() || name.ends_with('/');
        if let Some(mode) = entry.unix_mode() {
            let file_type_bits = mode & 0o170_000;
            if is_dir_entry {
                if file_type_bits != 0 && file_type_bits != 0o040_000 {
                    return Err(ExtractError::Corrupt);
                }
            } else if file_type_bits != 0 && file_type_bits != 0o100_000 {
                return Err(ExtractError::Corrupt);
            }
        }

        if is_dir_entry {
            if !inventory.expects_notices_dir
                || name != "notices/"
                || seen_notices_dir
                || entry.size() != 0
            {
                return Err(ExtractError::Corrupt);
            }
            let mut probe = [0u8; 1];
            match entry.read(&mut probe) {
                Ok(0) => {}
                _ => return Err(ExtractError::Corrupt),
            }
            seen_notices_dir = true;
            create_private_dir_all(&staging_dir.join("notices")).map_err(|_| ExtractError::Io)?;
            continue;
        }

        let Some(expected) = inventory.files.get(name.as_str()) else {
            return Err(ExtractError::Corrupt);
        };
        if !seen_lower.insert(name.to_ascii_lowercase()) {
            return Err(ExtractError::Corrupt);
        }
        if entry.size() != expected.bytes {
            return Err(ExtractError::Corrupt);
        }

        write_verified_member(entry, staging_dir, &name, expected, cancelled)?;
        if expected.is_manifest {
            seen_manifest = true;
        } else {
            seen_member_count += 1;
        }
    }

    if !seen_manifest || seen_member_count + 1 != inventory.files.len() {
        return Err(ExtractError::Corrupt);
    }

    Ok(())
}
