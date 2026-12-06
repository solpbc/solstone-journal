// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Package admission for downloaded and cached update archives.
//! Every update must be a signed full package satisfying cryptographic,
//! structural, and metadata requirements before handoff to the installer.

use std::io::{Read, Seek};
use std::path::Path;
use std::sync::mpsc::Sender;

use velopack::VelopackAsset;

use super::{FirstPartyFeed, asset_name_is_plain, request_without_redirects};

const MAX_SIDECAR_BYTES: u64 = 4096;
const MAX_NUSPEC_BYTES: u64 = 65536;
const MAX_HELPER_BYTES: u64 = 128 * 1024 * 1024;
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;

pub fn is_symlink_or_reparse(meta: &std::fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return true;
        }
    }
    false
}

#[cfg(windows)]
pub type FileIdentity = solstone_core_journal_io::WindowsFileIdentity;
#[cfg(not(windows))]
pub type FileIdentity = (u64, u64);

#[cfg(windows)]
pub fn file_handle_identity(file: &std::fs::File) -> Result<FileIdentity, velopack::Error> {
    solstone_core_journal_io::windows_file_identity(file)
        .map_err(|e| velopack::Error::Other(format!("could not query windows file identity: {e}")))
}

#[cfg(not(windows))]
pub fn file_handle_identity(file: &std::fs::File) -> Result<FileIdentity, velopack::Error> {
    use std::os::unix::fs::MetadataExt;
    let meta = file
        .metadata()
        .map_err(|e| velopack::Error::Other(format!("could not query file metadata: {e}")))?;
    Ok((meta.dev(), meta.ino()))
}

#[cfg(windows)]
pub fn path_file_identity(path: &Path) -> Result<FileIdentity, velopack::Error> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
    let symlink_meta = std::fs::symlink_metadata(path).map_err(|e| {
        velopack::Error::Other(format!(
            "could not query symlink metadata for {}: {e}",
            path.display()
        ))
    })?;
    if is_symlink_or_reparse(&symlink_meta) || !symlink_meta.file_type().is_file() {
        return Err(velopack::Error::Other(format!(
            "{} is a symlink, reparse point, or non-regular file",
            path.display()
        )));
    }
    let file = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|e| {
            velopack::Error::Other(format!(
                "could not open path for identity check {}: {e}",
                path.display()
            ))
        })?;
    let opened_meta = file.metadata().map_err(|e| {
        velopack::Error::Other(format!(
            "could not inspect opened path {}: {e}",
            path.display()
        ))
    })?;
    if is_symlink_or_reparse(&opened_meta) || !opened_meta.file_type().is_file() {
        return Err(velopack::Error::Other(format!(
            "{} is a symlink, reparse point, or non-regular file",
            path.display()
        )));
    }
    file_handle_identity(&file)
}

#[cfg(not(windows))]
pub fn path_file_identity(path: &Path) -> Result<FileIdentity, velopack::Error> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::symlink_metadata(path).map_err(|e| {
        velopack::Error::Other(format!(
            "could not query symlink metadata for {}: {e}",
            path.display()
        ))
    })?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(velopack::Error::Other(format!(
            "{} is a symlink or non-regular file",
            path.display()
        )));
    }
    Ok((meta.dev(), meta.ino()))
}

#[cfg(windows)]
pub fn open_regular_file(path: &Path) -> Result<std::fs::File, velopack::Error> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

    let symlink_meta = std::fs::symlink_metadata(path).map_err(|e| {
        velopack::Error::Other(format!(
            "could not query symlink metadata for {}: {e}",
            path.display()
        ))
    })?;
    if is_symlink_or_reparse(&symlink_meta) || !symlink_meta.file_type().is_file() {
        return Err(velopack::Error::Other(format!(
            "{} is a symlink, reparse point, or non-regular file",
            path.display()
        )));
    }
    let file = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|e| velopack::Error::Other(format!("could not open {}: {e}", path.display())))?;
    let opened_meta = file.metadata()?;
    if is_symlink_or_reparse(&opened_meta) || !opened_meta.file_type().is_file() {
        return Err(velopack::Error::Other(
            "opened file is a symlink, reparse point, or non-regular file".into(),
        ));
    }
    let handle_id = file_handle_identity(&file)?;
    let path_id = path_file_identity(path)?;
    if handle_id != path_id {
        return Err(velopack::Error::Other(format!(
            "file identity mismatch on open for {}",
            path.display()
        )));
    }
    Ok(file)
}

#[cfg(not(windows))]
pub fn open_regular_file(path: &Path) -> Result<std::fs::File, velopack::Error> {
    let symlink_meta = std::fs::symlink_metadata(path).map_err(|e| {
        velopack::Error::Other(format!(
            "could not query symlink metadata for {}: {e}",
            path.display()
        ))
    })?;
    if symlink_meta.file_type().is_symlink() || !symlink_meta.file_type().is_file() {
        return Err(velopack::Error::Other(format!(
            "{} is a symlink or non-regular file",
            path.display()
        )));
    }
    let file = std::fs::File::open(path)
        .map_err(|e| velopack::Error::Other(format!("could not open {}: {e}", path.display())))?;
    let handle_id = file_handle_identity(&file)?;
    let path_id = path_file_identity(path)?;
    if handle_id != path_id {
        return Err(velopack::Error::Other(format!(
            "file identity mismatch on open for {}",
            path.display()
        )));
    }
    Ok(file)
}

/// Run the prehash and trusted-comment gate on sidecar bytes before any package read.
pub fn check_sidecar_format(signature_path: &Path, bytes: &[u8]) -> Result<(), velopack::Error> {
    solstone_core_installed_payload::admit_prehashed_signature(signature_path, bytes).map_err(|e| {
        log::warn!("invalid sidecar format: {e}");
        velopack::Error::Other(e.to_string())
    })
}

/// Normalize a plain `.nupkg` or staged `.partial` filename back to its canonical
/// `.nupkg` filename so trusted comments never authorize `.partial` directly.
pub fn canonical_package_filename_from_entry(name: &str) -> Result<String, velopack::Error> {
    if !asset_name_is_plain(name) {
        return Err(velopack::Error::Other("filename is not plain".into()));
    }
    if let Some(stem) = name.strip_suffix(".partial") {
        let canonical = if stem.ends_with(".nupkg") {
            stem.to_owned()
        } else {
            format!("{stem}.nupkg")
        };
        if stem.is_empty() || !asset_name_is_plain(&canonical) {
            return Err(velopack::Error::Other("invalid partial filename".into()));
        }
        return Ok(canonical);
    }
    if name.ends_with(".nupkg") {
        return Ok(name.to_owned());
    }
    Err(velopack::Error::Other(
        "package filename must end with .nupkg or .partial".into(),
    ))
}

/// Run the prehash format gate and require exact minisign trusted comment
/// `package <canonical_file_name>` across the 4-line minisign box.
pub fn check_sidecar_trusted_comment(
    signature_path: &Path,
    bytes: &[u8],
    canonical_file_name: &str,
) -> Result<(), velopack::Error> {
    if !asset_name_is_plain(canonical_file_name) || !canonical_file_name.ends_with(".nupkg") {
        return Err(velopack::Error::Other(
            "canonical package filename is invalid".into(),
        ));
    }
    check_sidecar_format(signature_path, bytes)?;
    let text = std::str::from_utf8(bytes)
        .map_err(|e| velopack::Error::Other(format!("invalid sidecar utf-8: {e}")))?;
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() != 4 {
        return Err(velopack::Error::Other(
            "minisign sidecar must contain exactly 4 lines".into(),
        ));
    }
    let expected = format!("trusted comment: package {canonical_file_name}");
    if lines[2] != expected {
        log::warn!("unexpected minisign trusted comment for {canonical_file_name}");
        return Err(velopack::Error::Other(format!(
            "minisign trusted comment does not match package {canonical_file_name}"
        )));
    }
    Ok(())
}

/// Match `Squirrel.exe` strictly by path segment (`EvilSquirrel.exe` is rejected).
pub fn is_squirrel_helper_entry(name: &str) -> bool {
    name == "Squirrel.exe" || name.ends_with("/Squirrel.exe") || name.ends_with("\\Squirrel.exe")
}

/// Verify that a package archive holds exactly one `Squirrel.exe` entry (strict
/// path-segment match) and return its SHA-256 computed directly from the open handle.
pub fn single_squirrel_exe_sha256<R: Read + Seek>(
    mut reader: R,
) -> Result<[u8; 32], velopack::Error> {
    let mut archive = zip::ZipArchive::new(&mut reader).map_err(|e| {
        log::warn!("could not read package zip archive for helper check: {e}");
        velopack::Error::Other(format!("could not read package zip archive: {e}"))
    })?;
    let mut helper_index: Option<usize> = None;
    for i in 0..archive.len() {
        let file = archive
            .by_index(i)
            .map_err(|e| velopack::Error::Other(format!("could not read zip entry {i}: {e}")))?;
        let entry_name = file
            .name()
            .map_err(|e| velopack::Error::Other(format!("could not get entry name {i}: {e}")))?;
        if is_squirrel_helper_entry(&entry_name) {
            if helper_index.is_some() {
                log::warn!("multiple Squirrel.exe entries found in package zip");
                return Err(velopack::Error::Other(
                    "multiple Squirrel.exe entries found in package zip".into(),
                ));
            }
            helper_index = Some(i);
        }
    }
    let Some(index) = helper_index else {
        log::warn!("no Squirrel.exe entry found in package zip");
        return Err(velopack::Error::Other(
            "no Squirrel.exe entry found in package zip".into(),
        ));
    };
    let mut entry = archive
        .by_index(index)
        .map_err(|e| velopack::Error::Other(format!("could not open Squirrel.exe entry: {e}")))?;
    let declared_size = entry.size();
    if declared_size > MAX_HELPER_BYTES {
        return Err(velopack::Error::Other(
            "Squirrel.exe entry exceeds maximum size".into(),
        ));
    }
    let (actual_len, digest) = solstone_core_update::auth::stream_reader_sha256(
        &mut entry,
        Some(declared_size),
        "Squirrel.exe",
    )
    .map_err(|e| velopack::Error::Other(format!("could not hash Squirrel.exe entry: {e}")))?;
    if actual_len != declared_size {
        return Err(velopack::Error::Other(
            "Squirrel.exe entry length mismatch".into(),
        ));
    }
    Ok(digest)
}

/// Open `<root>/Update.exe` without following symlinks/reparse points, verify its
/// SHA-256 equals `expected_sha256` from the authenticated package's unique
/// `Squirrel.exe` entry, verify file identity still matches the path, and return
/// the held read-only handle.
pub fn open_and_verify_helper(
    update_exe_path: &Path,
    expected_sha256: &[u8; 32],
) -> Result<std::fs::File, velopack::Error> {
    let mut helper_file = open_regular_file(update_exe_path)?;
    let (_len, actual_sha) = solstone_core_update::auth::stream_open_file_sha256(
        &mut helper_file,
        Some(MAX_HELPER_BYTES),
    )
    .map_err(|e| velopack::Error::Other(format!("could not hash update helper: {e}")))?;
    if &actual_sha != expected_sha256 {
        return Err(velopack::Error::Other(
            "update helper digest does not match authenticated package Squirrel.exe".into(),
        ));
    }
    let handle_id = file_handle_identity(&helper_file)?;
    let path_id = path_file_identity(update_exe_path)?;
    if handle_id != path_id {
        return Err(velopack::Error::Other(
            "update helper identity changed immediately before spawn".into(),
        ));
    }
    Ok(helper_file)
}

fn read_sidecar_bounded(sidecar_path: &Path) -> Result<Vec<u8>, velopack::Error> {
    let mut sidecar_file = open_regular_file(sidecar_path)?;
    let mut sidecar_bytes = Vec::new();
    sidecar_file
        .by_ref()
        .take(MAX_SIDECAR_BYTES + 1)
        .read_to_end(&mut sidecar_bytes)
        .map_err(|e| {
            log::warn!("could not read sidecar: {e}");
            velopack::Error::Other(format!("could not read sidecar: {e}"))
        })?;
    if sidecar_bytes.len() as u64 > MAX_SIDECAR_BYTES {
        log::warn!("sidecar length {} exceeds limit", sidecar_bytes.len());
        return Err(velopack::Error::Other("sidecar exceeds size limit".into()));
    }
    Ok(sidecar_bytes)
}

/// Verify that the zip package contains exactly one .nuspec manifest,
/// and that the manifest contains the 7 required identity elements exactly once.
pub fn parse_and_validate_nuspec<R: Read + Seek>(
    reader: R,
    expected_version: &str,
) -> Result<(), velopack::Error> {
    parse_and_validate_nuspec_for_architecture(
        reader,
        Some(expected_version),
        solstone_core_installed_payload::compiled_windows_architecture(),
    )
    .map(|_| ())
}

fn parse_and_validate_nuspec_for_architecture<R: Read + Seek>(
    mut reader: R,
    expected_version: Option<&str>,
    architecture: solstone_core_installed_payload::WindowsArchitecture,
) -> Result<String, velopack::Error> {
    use quick_xml::events::Event;

    let identity = super::package_identity(architecture);
    let mut archive = zip::ZipArchive::new(&mut reader).map_err(|e| {
        log::warn!("could not read package zip archive: {e}");
        velopack::Error::Other(format!("could not read package zip archive: {e}"))
    })?;

    let mut nuspec_index = None;
    for i in 0..archive.len() {
        let file = archive.by_index(i).map_err(|e| {
            log::warn!("could not read zip entry {i}: {e}");
            velopack::Error::Other(format!("could not read zip entry: {e}"))
        })?;
        let entry_name = file.name().map_err(|e| {
            log::warn!("could not get entry name {i}: {e}");
            velopack::Error::Other(format!("could not get entry name: {e}"))
        })?;
        if entry_name.to_ascii_lowercase().ends_with(".nuspec") {
            if nuspec_index.is_some() {
                log::warn!("multiple .nuspec entries found in package zip");
                return Err(velopack::Error::Other(
                    "multiple .nuspec entries found in package zip".into(),
                ));
            }
            nuspec_index = Some(i);
        }
    }
    let Some(index) = nuspec_index else {
        log::warn!("no .nuspec entry found in package zip");
        return Err(velopack::Error::Other(
            "no .nuspec entry found in package zip".into(),
        ));
    };

    let mut nuspec_file = archive.by_index(index).map_err(|e| {
        log::warn!("could not access nuspec entry: {e}");
        velopack::Error::Other(format!("could not access nuspec entry: {e}"))
    })?;

    if nuspec_file.size() > MAX_NUSPEC_BYTES {
        log::warn!(
            "nuspec uncompressed size {} exceeds limit",
            nuspec_file.size()
        );
        return Err(velopack::Error::Other(
            "nuspec entry exceeds size limit".into(),
        ));
    }

    let mut text = String::new();
    nuspec_file
        .by_ref()
        .take(MAX_NUSPEC_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|e| {
            log::warn!("could not read nuspec content: {e}");
            velopack::Error::Other(format!("could not read nuspec content: {e}"))
        })?;

    if text.len() as u64 > MAX_NUSPEC_BYTES {
        log::warn!("nuspec read bytes {} exceed limit", text.len());
        return Err(velopack::Error::Other(
            "nuspec entry exceeds size limit".into(),
        ));
    }

    let mut xml_reader = quick_xml::Reader::from_str(&text);
    let mut counts = NuspecCounts::default();
    let mut extracted_version: Option<String> = None;

    let mut path = Vec::<String>::new();
    let mut current_tag: Option<String> = None;
    let mut value = String::new();
    let identity_tag = |tag: &str| {
        matches!(
            tag,
            "id" | "version" | "channel" | "os" | "rid" | "machineArchitecture" | "mainExe"
        )
    };
    loop {
        match xml_reader.read_event() {
            Ok(Event::Start(e)) => {
                if current_tag.is_some() {
                    return Err(velopack::Error::Other("nested identity element".into()));
                }
                let name = xml_reader
                    .decoder()
                    .decode(e.local_name().as_ref())
                    .map_err(|e| velopack::Error::Other(format!("xml decode error: {e}")))?
                    .into_owned();
                path.push(name.clone());
                if identity_tag(&name) {
                    if path.len() != 3 || path[0] != "package" || path[1] != "metadata" {
                        return Err(velopack::Error::Other(
                            "identity element outside package metadata".into(),
                        ));
                    }
                    current_tag = Some(name);
                    value.clear();
                }
            }
            Ok(Event::Empty(e)) => {
                let name = xml_reader
                    .decoder()
                    .decode(e.local_name().as_ref())
                    .map_err(|e| velopack::Error::Other(format!("xml decode error: {e}")))?
                    .into_owned();
                if identity_tag(&name) {
                    return Err(velopack::Error::Other("empty identity element".into()));
                }
            }
            Ok(Event::End(_)) => {
                if let Some(tag) = current_tag.take() {
                    process_nuspec_tag(
                        &tag,
                        value.trim(),
                        expected_version,
                        identity,
                        &mut counts,
                        &mut extracted_version,
                    )?;
                }
                path.pop();
            }
            Ok(Event::Text(e)) if current_tag.is_some() => {
                let decoded = xml_reader
                    .decoder()
                    .decode(e.as_ref())
                    .map_err(|e| velopack::Error::Other(format!("xml decode error: {e}")))?;
                value.push_str(
                    &quick_xml::escape::unescape(&decoded)
                        .map_err(|e| velopack::Error::Other(format!("xml unescape error: {e}")))?,
                );
            }
            Ok(Event::CData(e)) if current_tag.is_some() => {
                value.push_str(
                    &xml_reader
                        .decoder()
                        .decode(e.as_ref())
                        .map_err(|e| velopack::Error::Other(format!("xml decode error: {e}")))?,
                );
            }
            Ok(Event::DocType(_)) => {
                return Err(velopack::Error::Other(
                    "DTD is not valid package metadata".into(),
                ));
            }
            Ok(Event::Eof) => {
                if !path.is_empty() {
                    return Err(velopack::Error::Other("incomplete package metadata".into()));
                }
                break;
            }
            Err(e) => return Err(velopack::Error::Other(format!("xml parsing error: {e}"))),
            _ => {}
        }
    }

    if counts.id != 1
        || counts.version != 1
        || counts.channel != 1
        || counts.os != 1
        || counts.rid != 1
        || counts.machine_arch != 1
        || counts.main_exe != 1
    {
        log::warn!("missing required nuspec identity element(s)");
        return Err(velopack::Error::Other(
            "missing required nuspec identity element(s)".into(),
        ));
    }

    extracted_version.ok_or_else(|| velopack::Error::Other("missing nuspec version".into()))
}

#[derive(Default)]
struct NuspecCounts {
    id: usize,
    version: usize,
    channel: usize,
    os: usize,
    rid: usize,
    machine_arch: usize,
    main_exe: usize,
}

fn process_nuspec_tag(
    tag: &str,
    val_trimmed: &str,
    expected_version: Option<&str>,
    identity: super::PackageIdentity,
    counts: &mut NuspecCounts,
    extracted_version: &mut Option<String>,
) -> Result<(), velopack::Error> {
    match tag {
        "id" => {
            counts.id += 1;
            if counts.id > 1 || val_trimmed != "SolstoneJournal" {
                log::warn!("invalid or duplicate id: {val_trimmed}");
                return Err(velopack::Error::Other("invalid or duplicate id".into()));
            }
        }
        "version" => {
            counts.version += 1;
            if counts.version > 1 {
                log::warn!("invalid or duplicate version: {val_trimmed}");
                return Err(velopack::Error::Other(
                    "invalid or duplicate version".into(),
                ));
            }
            if expected_version.is_some_and(|expected| val_trimmed != expected) {
                log::warn!(
                    "invalid or duplicate version: {val_trimmed}, expected {expected_version:?}"
                );
                return Err(velopack::Error::Other(
                    "invalid or duplicate version".into(),
                ));
            }
            if val_trimmed.is_empty() {
                return Err(velopack::Error::Other("empty version in nuspec".into()));
            }
            *extracted_version = Some(val_trimmed.to_string());
        }
        "channel" => {
            counts.channel += 1;
            if counts.channel > 1 || val_trimmed != identity.channel {
                log::warn!("invalid or duplicate channel: {val_trimmed}");
                return Err(velopack::Error::Other(
                    "invalid or duplicate channel".into(),
                ));
            }
        }
        "os" => {
            counts.os += 1;
            if counts.os > 1 || val_trimmed != "win" {
                log::warn!("invalid or duplicate os: {val_trimmed}");
                return Err(velopack::Error::Other("invalid or duplicate os".into()));
            }
        }
        "rid" => {
            counts.rid += 1;
            if counts.rid > 1 || val_trimmed != identity.rid {
                log::warn!("invalid or duplicate rid: {val_trimmed}");
                return Err(velopack::Error::Other("invalid or duplicate rid".into()));
            }
        }
        "machineArchitecture" => {
            counts.machine_arch += 1;
            if counts.machine_arch > 1 || val_trimmed != identity.machine_architecture {
                log::warn!("invalid or duplicate machineArchitecture: {val_trimmed}");
                return Err(velopack::Error::Other(
                    "invalid or duplicate machineArchitecture".into(),
                ));
            }
        }
        "mainExe" => {
            counts.main_exe += 1;
            if counts.main_exe > 1 || val_trimmed != "bin/journal-app.exe" {
                log::warn!("invalid or duplicate mainExe: {val_trimmed}");
                return Err(velopack::Error::Other(
                    "invalid or duplicate mainExe".into(),
                ));
            }
        }
        _ => {}
    }
    Ok(())
}

/// Admit an already-present package and sidecar on disk (native layer:
/// prehashed minisign with exact `package <FileName>` trusted comment, exact
/// byte length/SHA-256, strict `.nuspec`, and unique `Squirrel.exe` helper).
pub fn admit_existing_package(
    package_path: &Path,
    sidecar_path: &Path,
    asset: &VelopackAsset,
) -> Result<Admitted, velopack::Error> {
    if !asset.Type.eq_ignore_ascii_case("Full") {
        log::warn!("asset type {} is not Full", asset.Type);
        return Err(velopack::Error::Other(
            "only full updates are supported".into(),
        ));
    }
    let sidecar_name = format!("{}.minisig", asset.FileName);
    if !asset_name_is_plain(&asset.FileName) || !asset_name_is_plain(&sidecar_name) {
        log::warn!("asset filename is not plain: {}", asset.FileName);
        return Err(velopack::Error::Other("asset filename is not plain".into()));
    }
    if asset.Size == 0 {
        log::warn!("asset size is zero");
        return Err(velopack::Error::Other("asset size is zero".into()));
    }

    let sidecar_bytes = read_sidecar_bounded(sidecar_path)?;
    check_sidecar_trusted_comment(sidecar_path, &sidecar_bytes, &asset.FileName)?;

    let mut package_file = open_regular_file(package_path)?;
    let (length, sha256) =
        solstone_core_update::auth::stream_open_file_sha256(&mut package_file, Some(asset.Size))
            .map_err(|e| {
                velopack::Error::Other(format!("package size/digest check failed: {e}"))
            })?;
    if length != asset.Size {
        log::warn!("package size mismatch: {length} vs {}", asset.Size);
        return Err(velopack::Error::Other("package size mismatch".into()));
    }
    package_file
        .rewind()
        .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

    solstone_core_installed_payload::verify_pinned_signature_reader(
        &mut package_file,
        sidecar_path,
        &sidecar_bytes,
    )
    .map_err(|e| {
        log::warn!("pinned signature verification failed: {e}");
        velopack::Error::Other(format!("signature verification failed: {e}"))
    })?;

    package_file
        .rewind()
        .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

    parse_and_validate_nuspec(&mut package_file, &asset.Version)?;

    package_file
        .rewind()
        .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

    let squirrel_sha256 = single_squirrel_exe_sha256(&mut package_file)?;

    package_file
        .rewind()
        .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

    Ok(Admitted {
        version: asset.Version.clone(),
        length,
        sha256,
        squirrel_sha256,
        file: package_file,
    })
}

#[derive(Debug)]
pub struct Admitted {
    pub version: String,
    pub length: u64,
    pub sha256: [u8; 32],
    pub squirrel_sha256: [u8; 32],
    pub file: std::fs::File,
}

pub fn is_deferral_error(err: &velopack::Error) -> bool {
    match err {
        velopack::Error::Other(msg) => msg.contains("download deferred"),
        _ => false,
    }
}

pub fn admit_cached_package(
    package_path: &Path,
    sidecar_path: &Path,
) -> Result<Admitted, velopack::Error> {
    let package_name = package_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| velopack::Error::Other("invalid package filename".into()))?;
    let sidecar_name = sidecar_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| velopack::Error::Other("invalid sidecar filename".into()))?;
    if !asset_name_is_plain(package_name) || !asset_name_is_plain(sidecar_name) {
        log::warn!("package or sidecar filename is not plain");
        return Err(velopack::Error::Other("filename is not plain".into()));
    }
    let canonical_name = canonical_package_filename_from_entry(package_name)?;
    let matches_final = sidecar_name == format!("{package_name}.minisig");
    let matches_temp = package_name.strip_suffix(".partial").is_some_and(|stem| {
        let base = stem.strip_suffix(".nupkg").unwrap_or(stem);
        sidecar_name == format!("{base}.nupkg.minisig.partial")
            || sidecar_name == format!("{stem}.minisig.partial")
    });
    if !matches_final && !matches_temp {
        log::warn!("sidecar filename does not match package filename");
        return Err(velopack::Error::Other(
            "sidecar filename does not match package filename".into(),
        ));
    }

    let sidecar_bytes = read_sidecar_bounded(sidecar_path)?;
    check_sidecar_trusted_comment(sidecar_path, &sidecar_bytes, &canonical_name)?;

    let mut package_file = open_regular_file(package_path)?;
    let (length, sha256) =
        solstone_core_update::auth::stream_open_file_sha256(&mut package_file, None)
            .map_err(|e| velopack::Error::Other(format!("could not hash cached package: {e}")))?;
    if length == 0 {
        return Err(velopack::Error::Other("cached package size is zero".into()));
    }
    package_file
        .rewind()
        .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

    solstone_core_installed_payload::verify_pinned_signature_reader(
        &mut package_file,
        sidecar_path,
        &sidecar_bytes,
    )
    .map_err(|e| {
        log::warn!("pinned signature verification failed: {e}");
        velopack::Error::Other(format!("signature verification failed: {e}"))
    })?;

    package_file
        .rewind()
        .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

    let version = parse_and_validate_nuspec_for_architecture(
        &mut package_file,
        None,
        solstone_core_installed_payload::compiled_windows_architecture(),
    )?;

    package_file
        .rewind()
        .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

    let squirrel_sha256 = single_squirrel_exe_sha256(&mut package_file)?;

    package_file
        .rewind()
        .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

    Ok(Admitted {
        version,
        length,
        sha256,
        squirrel_sha256,
        file: package_file,
    })
}

/// Download an HTTP package with strict length cap, SHA-256 verification,
/// prehashed minisign `package <FileName>` trusted-comment check, `.nuspec`
/// verification, and unique `Squirrel.exe` check.
pub fn download_http_package(
    feed: &FirstPartyFeed,
    asset: &VelopackAsset,
    expected_sha256: &[u8; 32],
    local_file: &Path,
    progress_sender: Option<Sender<i16>>,
    is_allowed: impl Fn() -> bool,
    promote_sidecar: bool,
) -> Result<(), velopack::Error> {
    if !asset.Type.eq_ignore_ascii_case("Full") {
        log::warn!("asset type {} is not Full", asset.Type);
        return Err(velopack::Error::Other(
            "only full updates are supported".into(),
        ));
    }
    let sidecar_name = format!("{}.minisig", asset.FileName);
    if !asset_name_is_plain(&asset.FileName) || !asset_name_is_plain(&sidecar_name) {
        log::warn!("asset filename is not plain: {}", asset.FileName);
        return Err(velopack::Error::Other("asset filename is not plain".into()));
    }
    if asset.Size == 0 {
        log::warn!("asset size is zero");
        return Err(velopack::Error::Other("asset size is zero".into()));
    }

    let sidecar_url = feed.asset_url(&sidecar_name)?;
    let mut sidecar_response = request_without_redirects(&sidecar_url)?;
    let mut sidecar_bytes = Vec::new();
    sidecar_response
        .body_mut()
        .as_reader()
        .take(MAX_SIDECAR_BYTES + 1)
        .read_to_end(&mut sidecar_bytes)
        .map_err(|e| {
            log::warn!("could not read http sidecar: {e}");
            velopack::Error::Other(format!("could not read http sidecar: {e}"))
        })?;
    if sidecar_bytes.len() as u64 > MAX_SIDECAR_BYTES {
        log::warn!("sidecar length {} exceeds limit", sidecar_bytes.len());
        return Err(velopack::Error::Other("sidecar exceeds size limit".into()));
    }

    check_sidecar_trusted_comment(Path::new(&sidecar_name), &sidecar_bytes, &asset.FileName)?;

    let package_url = feed.asset_url(&asset.FileName)?;
    let package_response = request_without_redirects(&package_url)?;
    let total = asset.Size;
    let mut received = 0_u64;
    let mut reader = package_response.into_body().into_reader();

    let parent = local_file
        .parent()
        .ok_or_else(|| velopack::Error::Other("local_file has no parent".into()))?;
    let sidecar_partial = parent.join(format!("{}.minisig.partial", asset.FileName));
    let sidecar_final = parent.join(&sidecar_name);

    let stream_result = (|| -> Result<(), velopack::Error> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(local_file)?;
        let mut buffer = [0_u8; 64 * 1024];
        loop {
            if !is_allowed() {
                return Err(velopack::Error::Other("download deferred".into()));
            }
            use std::io::Write;
            let size = reader.read(&mut buffer)?;
            if size == 0 {
                break;
            }
            received = received.saturating_add(size as u64);
            if received > total {
                log::warn!("download exceeded authorized size {total}");
                return Err(velopack::Error::Other("download size exceeded".into()));
            }
            file.write_all(&buffer[..size])?;
            let percent = ((u128::from(received) * 100 / u128::from(total)).min(100)) as i16;
            if let Some(sender) = &progress_sender {
                let _ = sender.send(percent);
            }
        }
        if received != total {
            log::warn!("download size mismatch: received {received}, expected {total}");
            return Err(velopack::Error::Other("download size mismatch".into()));
        }
        if let Some(sender) = &progress_sender {
            let _ = sender.send(100);
        }

        // Windows admission opens with FILE_SHARE_READ, so close the writer first.
        file.sync_all()?;
        drop(file);

        let mut regular_file = open_regular_file(local_file)?;
        let (actual_len, actual_sha) =
            solstone_core_update::auth::stream_open_file_sha256(&mut regular_file, Some(total))
                .map_err(|e| velopack::Error::Other(format!("package digest check failed: {e}")))?;
        if actual_len != total || &actual_sha != expected_sha256 {
            log::warn!("downloaded package digest or length disagrees with authorized offer");
            return Err(velopack::Error::Other(
                "downloaded package digest mismatch".into(),
            ));
        }
        regular_file
            .rewind()
            .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

        solstone_core_installed_payload::verify_pinned_signature_reader(
            &mut regular_file,
            &sidecar_final,
            &sidecar_bytes,
        )
        .map_err(|e| {
            log::warn!("pinned signature verification failed: {e}");
            velopack::Error::Other(format!("signature verification failed: {e}"))
        })?;

        regular_file
            .rewind()
            .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

        parse_and_validate_nuspec(&mut regular_file, &asset.Version)?;

        regular_file
            .rewind()
            .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

        let _ = single_squirrel_exe_sha256(&mut regular_file)?;

        {
            use std::io::Write;
            let mut sidecar = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&sidecar_partial)?;
            sidecar.write_all(&sidecar_bytes)?;
            sidecar.sync_all()?;
        }
        if promote_sidecar {
            std::fs::rename(&sidecar_partial, &sidecar_final)?;
        }
        Ok(())
    })();

    if stream_result.is_err() {
        let _ = std::fs::remove_file(local_file);
        let _ = std::fs::remove_file(&sidecar_partial);
    }
    stream_result
}

/// Download a directory-fed package with strict length cap, SHA-256 verification,
/// prehashed minisign `package <FileName>` trusted-comment check, `.nuspec`
/// verification, and unique `Squirrel.exe` check.
pub fn download_dir_package(
    dir: &Path,
    asset: &VelopackAsset,
    expected_sha256: &[u8; 32],
    local_file: &Path,
    progress_sender: Option<Sender<i16>>,
    is_allowed: impl Fn() -> bool,
    promote_sidecar: bool,
) -> Result<(), velopack::Error> {
    if !asset.Type.eq_ignore_ascii_case("Full") {
        log::warn!("asset type {} is not Full", asset.Type);
        return Err(velopack::Error::Other(
            "only full updates are supported".into(),
        ));
    }
    let sidecar_name = format!("{}.minisig", asset.FileName);
    if !asset_name_is_plain(&asset.FileName) || !asset_name_is_plain(&sidecar_name) {
        log::warn!("asset filename is not plain: {}", asset.FileName);
        return Err(velopack::Error::Other("asset filename is not plain".into()));
    }
    if asset.Size == 0 {
        log::warn!("asset size is zero");
        return Err(velopack::Error::Other("asset size is zero".into()));
    }

    let source_sidecar = dir.join(&sidecar_name);
    let sidecar_bytes = read_sidecar_bounded(&source_sidecar)?;
    check_sidecar_trusted_comment(&source_sidecar, &sidecar_bytes, &asset.FileName)?;

    let source_package = dir.join(&asset.FileName);
    let mut source_file = open_regular_file(&source_package)?;
    let source_meta = source_file.metadata().map_err(|e| {
        velopack::Error::Other(format!("could not read source package metadata: {e}"))
    })?;
    if source_meta.len() != asset.Size {
        log::warn!(
            "source package size mismatch: {} vs {}",
            source_meta.len(),
            asset.Size
        );
        return Err(velopack::Error::Other(
            "source package size mismatch".into(),
        ));
    }

    let total = asset.Size;
    let mut received = 0_u64;
    let parent = local_file
        .parent()
        .ok_or_else(|| velopack::Error::Other("local_file has no parent".into()))?;
    let sidecar_partial = parent.join(format!("{}.minisig.partial", asset.FileName));
    let sidecar_final = parent.join(&sidecar_name);

    let copy_result = (|| -> Result<(), velopack::Error> {
        let mut dest_file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(local_file)?;
        let mut buffer = [0_u8; 64 * 1024];
        loop {
            if !is_allowed() {
                return Err(velopack::Error::Other("download deferred".into()));
            }
            use std::io::Write;
            let size = source_file.read(&mut buffer)?;
            if size == 0 {
                break;
            }
            received = received.saturating_add(size as u64);
            if received > total {
                log::warn!("copy exceeded authorized size {total}");
                return Err(velopack::Error::Other("copy size exceeded".into()));
            }
            dest_file.write_all(&buffer[..size])?;
            let percent = ((u128::from(received) * 100 / u128::from(total)).min(100)) as i16;
            if let Some(sender) = &progress_sender {
                let _ = sender.send(percent);
            }
        }
        if received != total {
            log::warn!("copy size mismatch: received {received}, expected {total}");
            return Err(velopack::Error::Other("copy size mismatch".into()));
        }
        if let Some(sender) = &progress_sender {
            let _ = sender.send(100);
        }

        // Windows admission opens with FILE_SHARE_READ, so close the writer first.
        dest_file.sync_all()?;
        drop(dest_file);

        let mut regular_dest = open_regular_file(local_file)?;
        let (actual_len, actual_sha) =
            solstone_core_update::auth::stream_open_file_sha256(&mut regular_dest, Some(total))
                .map_err(|e| velopack::Error::Other(format!("package digest check failed: {e}")))?;
        if actual_len != total || &actual_sha != expected_sha256 {
            log::warn!("copied package digest or length disagrees with authorized offer");
            return Err(velopack::Error::Other(
                "copied package digest mismatch".into(),
            ));
        }
        regular_dest
            .rewind()
            .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

        solstone_core_installed_payload::verify_pinned_signature_reader(
            &mut regular_dest,
            &sidecar_final,
            &sidecar_bytes,
        )
        .map_err(|e| {
            log::warn!("pinned signature verification failed: {e}");
            velopack::Error::Other(format!("signature verification failed: {e}"))
        })?;

        regular_dest
            .rewind()
            .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

        parse_and_validate_nuspec(&mut regular_dest, &asset.Version)?;

        regular_dest
            .rewind()
            .map_err(|e| velopack::Error::Other(format!("could not rewind package file: {e}")))?;

        let _ = single_squirrel_exe_sha256(&mut regular_dest)?;

        {
            use std::io::Write;
            let mut sidecar = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&sidecar_partial)?;
            sidecar.write_all(&sidecar_bytes)?;
            sidecar.sync_all()?;
        }
        if promote_sidecar {
            std::fs::rename(&sidecar_partial, &sidecar_final)?;
        }
        Ok(())
    })();

    if copy_result.is_err() {
        let _ = std::fs::remove_file(local_file);
        let _ = std::fs::remove_file(&sidecar_partial);
    }
    copy_result
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};
    use std::path::Path;

    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::{
        asset_name_is_plain, check_sidecar_format, parse_and_validate_nuspec_for_architecture,
    };

    // These pre-existing fixtures deliberately describe the historical x64
    // package. Test both trusted expectations independently below.
    fn parse_and_validate_nuspec<R: std::io::Read + std::io::Seek>(
        reader: R,
        version: &str,
    ) -> Result<(), velopack::Error> {
        parse_and_validate_nuspec_for_architecture(
            reader,
            Some(version),
            solstone_core_installed_payload::WindowsArchitecture::X86_64,
        )
        .map(|_| ())
    }

    #[test]
    fn architecture_is_selected_by_the_caller_and_cannot_be_mixed() {
        use solstone_core_installed_payload::{WindowsArchitecture, compiled_windows_architecture};
        for architecture in WindowsArchitecture::ALL {
            let identity = super::super::package_identity(architecture);
            let nuspec = format!(
                "<package><metadata><id>SolstoneJournal</id><version>2.0.28</version><channel>{}</channel><os>win</os><rid>{}</rid><machineArchitecture>{}</machineArchitecture><mainExe>bin/journal-app.exe</mainExe></metadata></package>",
                identity.channel, identity.rid, identity.machine_architecture
            );
            let bytes = make_test_zip(&[("SolstoneJournal.nuspec", &nuspec)]);
            let extracted = parse_and_validate_nuspec_for_architecture(
                Cursor::new(&bytes),
                Some("2.0.28"),
                architecture,
            )
            .unwrap();
            assert_eq!(extracted, "2.0.28");
            let unverified_version =
                parse_and_validate_nuspec_for_architecture(Cursor::new(&bytes), None, architecture)
                    .unwrap();
            assert_eq!(unverified_version, "2.0.28");
            assert_eq!(
                super::parse_and_validate_nuspec(Cursor::new(&bytes), "2.0.28").is_ok(),
                architecture == compiled_windows_architecture()
            );
            let foreign = WindowsArchitecture::ALL
                .into_iter()
                .find(|other| *other != architecture)
                .unwrap();
            assert!(
                parse_and_validate_nuspec_for_architecture(
                    Cursor::new(&bytes),
                    Some("2.0.28"),
                    foreign
                )
                .is_err()
            );
            let foreign_identity = super::super::package_identity(foreign);
            for (tag, foreign_value) in [
                ("channel", foreign_identity.channel),
                ("rid", foreign_identity.rid),
                ("machineArchitecture", foreign_identity.machine_architecture),
            ] {
                let start = nuspec.find(&format!("<{tag}>")).unwrap() + tag.len() + 2;
                let end = nuspec.find(&format!("</{tag}>")).unwrap();
                let changed = format!("{}{}{}", &nuspec[..start], foreign_value, &nuspec[end..]);
                let bytes = make_test_zip(&[("SolstoneJournal.nuspec", &changed)]);
                assert!(
                    parse_and_validate_nuspec_for_architecture(
                        Cursor::new(bytes),
                        Some("2.0.28"),
                        architecture
                    )
                    .is_err(),
                    "{tag}"
                );
            }
        }
    }

    #[test]
    fn production_metadata_and_namespace_duplicates() {
        let stock = include_bytes!(
            "../../solstone-core-installed-payload/tests/fixtures/windows-update/journal-stock.nupkg"
        );
        parse_and_validate_nuspec(Cursor::new(stock), "2.0.49").unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(stock)).unwrap();
        let mut metadata = String::new();
        std::io::Read::read_to_string(
            &mut archive.by_name("SolstoneJournal.nuspec").unwrap(),
            &mut metadata,
        )
        .unwrap();
        for extra in [
            "<foo:mainExe xmlns:foo=\"urn:test\">other.exe</foo:mainExe>",
            "<mainExe/>",
            "<foo:version xmlns:foo=\"urn:test\">2.0.50</foo:version>",
        ] {
            let changed = metadata.replace("</metadata>", &format!("{extra}</metadata>"));
            let bytes = make_test_zip(&[("SolstoneJournal.nuspec", &changed)]);
            assert!(parse_and_validate_nuspec(Cursor::new(bytes), "2.0.49").is_err());
        }
    }

    fn make_test_zip(files: &[(&str, &str)]) -> Vec<u8> {
        let mut buf = Vec::new();
        let mut zip = ZipWriter::new(Cursor::new(&mut buf));
        for (name, content) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(content.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        buf
    }

    const VALID_NUSPEC: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
<metadata>
  <id>SolstoneJournal</id>
  <version>2.0.28</version>
  <channel>win</channel>
  <os>win</os>
  <rid>win-x64</rid>
  <machineArchitecture>x64</machineArchitecture>
  <mainExe>bin/journal-app.exe</mainExe>
</metadata>
</package>"#;

    #[test]
    fn one_valid_nuspec_admits() {
        let zip_bytes = make_test_zip(&[("SolstoneJournal.nuspec", VALID_NUSPEC)]);
        assert!(parse_and_validate_nuspec(Cursor::new(zip_bytes), "2.0.28").is_ok());
    }

    #[test]
    fn two_nuspec_entries_refuse() {
        let zip_bytes = make_test_zip(&[
            ("SolstoneJournal.nuspec", VALID_NUSPEC),
            ("Extra.nuspec", VALID_NUSPEC),
        ]);
        let err = parse_and_validate_nuspec(Cursor::new(zip_bytes), "2.0.28");
        assert!(err.is_err());
    }

    #[test]
    fn duplicated_id_refuses() {
        let nuspec = r#"<?xml version="1.0" encoding="utf-8"?>
<package>
<metadata>
  <id>SolstoneJournal</id>
  <id>SolstoneJournal</id>
  <version>2.0.28</version>
  <channel>win</channel>
  <os>win</os>
  <rid>win-x64</rid>
  <machineArchitecture>x64</machineArchitecture>
  <mainExe>bin/journal-app.exe</mainExe>
</metadata>
</package>"#;
        let zip_bytes = make_test_zip(&[("SolstoneJournal.nuspec", nuspec)]);
        assert!(parse_and_validate_nuspec(Cursor::new(zip_bytes), "2.0.28").is_err());
    }

    #[test]
    fn duplicated_version_refuses() {
        let nuspec = r#"<?xml version="1.0" encoding="utf-8"?>
<package>
<metadata>
  <id>SolstoneJournal</id>
  <version>2.0.28</version>
  <version>2.0.28</version>
  <channel>win</channel>
  <os>win</os>
  <rid>win-x64</rid>
  <machineArchitecture>x64</machineArchitecture>
  <mainExe>bin/journal-app.exe</mainExe>
</metadata>
</package>"#;
        let zip_bytes = make_test_zip(&[("SolstoneJournal.nuspec", nuspec)]);
        assert!(parse_and_validate_nuspec(Cursor::new(zip_bytes), "2.0.28").is_err());
    }

    #[test]
    fn well_formed_identity_then_malformed_xml_refuses() {
        let nuspec = r#"<?xml version="1.0" encoding="utf-8"?>
<package>
<metadata>
  <id>SolstoneJournal</id>
  <version>2.0.28</version>
  <channel>win</channel>
  <os>win</os>
  <rid>win-x64</rid>
  <machineArchitecture>x64</machineArchitecture>
  <mainExe>bin/journal-app.exe</mainExe>
  <malformed>
</metadata>
</package>"#;
        let zip_bytes = make_test_zip(&[("SolstoneJournal.nuspec", nuspec)]);
        assert!(parse_and_validate_nuspec(Cursor::new(zip_bytes), "2.0.28").is_err());
    }

    #[test]
    fn main_exe_solstone_exe_refuses() {
        let nuspec = r#"<?xml version="1.0" encoding="utf-8"?>
<package>
<metadata>
  <id>SolstoneJournal</id>
  <version>2.0.28</version>
  <channel>win</channel>
  <os>win</os>
  <rid>win-x64</rid>
  <machineArchitecture>x64</machineArchitecture>
  <mainExe>solstone.exe</mainExe>
</metadata>
</package>"#;
        let zip_bytes = make_test_zip(&[("SolstoneJournal.nuspec", nuspec)]);
        assert!(parse_and_validate_nuspec(Cursor::new(zip_bytes), "2.0.28").is_err());
    }

    struct PanicReader;
    impl std::io::Read for PanicReader {
        fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
            panic!("reader was read!");
        }
    }
    impl std::io::Seek for PanicReader {
        fn seek(&mut self, _pos: std::io::SeekFrom) -> std::io::Result<u64> {
            panic!("reader was seeked!");
        }
    }

    #[test]
    fn legacy_ed_refuses_without_reading_or_seeking() {
        // Algorithm "Ed" (0x45, 0x64), 74 bytes total, base64 encoded.
        let legacy_sig = "untrusted comment: signature from test secret key\n\
RWQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\n\
trusted comment: timestamp:0\n\
AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA==\n";
        assert!(check_sidecar_format(Path::new("test.minisig"), legacy_sig.as_bytes()).is_err());

        let result = solstone_core_installed_payload::verify_pinned_signature_reader(
            PanicReader,
            Path::new("test.minisig"),
            legacy_sig.as_bytes(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn plain_name_checks() {
        assert!(asset_name_is_plain("SolstoneJournal-2.0.28-full.nupkg"));
        assert!(asset_name_is_plain(
            "SolstoneJournal-2.0.28-full.nupkg.minisig"
        ));
        assert!(!asset_name_is_plain(""));
        assert!(!asset_name_is_plain(".hidden"));
        assert!(!asset_name_is_plain("../traversal.nupkg"));
        assert!(!asset_name_is_plain("sub/file.nupkg"));
        assert!(!asset_name_is_plain("sub\\file.nupkg"));
    }

    #[test]
    fn deferral_error_matching() {
        assert!(super::is_deferral_error(&velopack::Error::Other(
            "download deferred".into()
        )));
        assert!(super::is_deferral_error(&velopack::Error::Other(
            "the download deferred due to cost".into()
        )));
        assert!(!super::is_deferral_error(&velopack::Error::Other(
            "connection refused".into()
        )));
    }

    #[test]
    fn trusted_comment_normalization_and_exact_package_match() {
        assert_eq!(
            super::canonical_package_filename_from_entry("SolstoneJournal-2.0.100-full.nupkg")
                .unwrap(),
            "SolstoneJournal-2.0.100-full.nupkg"
        );
        assert_eq!(
            super::canonical_package_filename_from_entry("SolstoneJournal-2.0.100-full.partial")
                .unwrap(),
            "SolstoneJournal-2.0.100-full.nupkg"
        );
        assert_eq!(
            super::canonical_package_filename_from_entry(
                "SolstoneJournal-2.0.100-win-arm64-full.partial"
            )
            .unwrap(),
            "SolstoneJournal-2.0.100-win-arm64-full.nupkg"
        );
        assert_eq!(
            super::canonical_package_filename_from_entry(
                "SolstoneJournal-2.0.100-full.nupkg.partial"
            )
            .unwrap(),
            "SolstoneJournal-2.0.100-full.nupkg"
        );
        assert!(super::canonical_package_filename_from_entry("bad.txt").is_err());
        assert!(super::canonical_package_filename_from_entry("../x.nupkg").is_err());

        let kp = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let make_sig = |comment: &str| {
            minisign::sign(None, &kp.sk, Cursor::new(b"payload"), Some(comment), None)
                .unwrap()
                .to_string()
                .into_bytes()
        };
        let canonical = "SolstoneJournal-2.0.100-full.nupkg";
        let good = make_sig("package SolstoneJournal-2.0.100-full.nupkg");
        assert!(
            super::check_sidecar_trusted_comment(Path::new("s.minisig"), &good, canonical).is_ok()
        );

        for bad_comment in [
            "trusted comment",
            "package SolstoneJournal-2.0.100-full.partial",
            "package SolstoneJournal-2.0.99-full.nupkg",
            "package SolstoneJournal-2.0.100-full.nupkg extra",
            "SolstoneJournal-2.0.100-full.nupkg",
        ] {
            let sig = make_sig(bad_comment);
            assert!(
                super::check_sidecar_trusted_comment(Path::new("s.minisig"), &sig, canonical)
                    .is_err(),
                "must refuse trusted comment {bad_comment:?}"
            );
        }
    }

    #[test]
    fn squirrel_exe_segment_uniqueness_and_sha256() {
        assert!(super::is_squirrel_helper_entry("Squirrel.exe"));
        assert!(super::is_squirrel_helper_entry("lib/net45/Squirrel.exe"));
        assert!(super::is_squirrel_helper_entry("lib\\net45\\Squirrel.exe"));
        assert!(!super::is_squirrel_helper_entry("EvilSquirrel.exe"));
        assert!(!super::is_squirrel_helper_entry(
            "lib/net45/EvilSquirrel.exe"
        ));

        let none_zip = make_test_zip(&[
            ("SolstoneJournal.nuspec", VALID_NUSPEC),
            ("lib/net45/EvilSquirrel.exe", "evil"),
        ]);
        assert!(super::single_squirrel_exe_sha256(Cursor::new(none_zip)).is_err());

        let two_zip = make_test_zip(&[("Squirrel.exe", "one"), ("lib/net45/Squirrel.exe", "two")]);
        assert!(super::single_squirrel_exe_sha256(Cursor::new(two_zip)).is_err());

        let one_zip = make_test_zip(&[
            ("lib/net45/EvilSquirrel.exe", "ignored"),
            ("lib/net45/Squirrel.exe", "real-helper-bytes"),
        ]);
        let digest = super::single_squirrel_exe_sha256(Cursor::new(one_zip)).unwrap();
        assert_eq!(
            digest,
            solstone_core_update::auth::sha256(b"real-helper-bytes")
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn open_and_verify_helper_rejects_missing_tampered_and_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let helper = dir.path().join("Update.exe");
        let expected = solstone_core_update::auth::sha256(b"good-helper");

        // Missing helper refused.
        assert!(super::open_and_verify_helper(&helper, &expected).is_err());

        // Matching helper accepted.
        std::fs::write(&helper, b"good-helper").unwrap();
        assert!(super::open_and_verify_helper(&helper, &expected).is_ok());

        // 1-byte flip refused.
        std::fs::write(&helper, b"good-helpes").unwrap();
        assert!(super::open_and_verify_helper(&helper, &expected).is_err());

        // Symlink helper refused.
        #[cfg(unix)]
        {
            let real = dir.path().join("real.exe");
            let link = dir.path().join("link.exe");
            std::fs::write(&real, b"good-helper").unwrap();
            std::os::unix::fs::symlink(&real, &link).unwrap();
            assert!(super::open_and_verify_helper(&link, &expected).is_err());
        }
    }
}
