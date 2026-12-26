// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Deterministic discovery and code generation for compile-time pin snapshots.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotFile {
    pub version: String,
    pub file_name: String,
}

pub fn parse_canonical_version(version: &str) -> Result<(u64, u64, u64), String> {
    let mut parts = version.split('.');
    let major = parse_segment(parts.next(), version)?;
    let minor = parse_segment(parts.next(), version)?;
    let patch = parse_segment(parts.next(), version)?;
    if parts.next().is_some() {
        return Err(format!(
            "release version {version:?} must have exactly three numeric segments"
        ));
    }
    Ok((major, minor, patch))
}

fn parse_segment(segment: Option<&str>, version: &str) -> Result<u64, String> {
    let Some(segment) = segment else {
        return Err(format!(
            "release version {version:?} must have exactly three numeric segments"
        ));
    };
    if segment.is_empty() || !segment.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!(
            "release version {version:?} contains a non-numeric segment {segment:?}"
        ));
    }
    if segment.len() > 1 && segment.starts_with('0') {
        return Err(format!(
            "release version {version:?} must not use leading zeros in segment {segment:?}"
        ));
    }
    segment
        .parse::<u64>()
        .map_err(|error| format!("release version {version:?} segment out of range: {error}"))
}

pub fn discover_snapshots(pins_dir: &Path) -> Result<Vec<SnapshotFile>, String> {
    let dir_meta = fs::symlink_metadata(pins_dir).map_err(|error| {
        format!(
            "cannot inspect pin snapshots directory {}: {error}",
            pins_dir.display()
        )
    })?;
    if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
        return Err(format!(
            "pin snapshots path {} must be a regular directory",
            pins_dir.display()
        ));
    }

    let entries = fs::read_dir(pins_dir).map_err(|error| {
        format!(
            "cannot read pin snapshots directory {}: {error}",
            pins_dir.display()
        )
    })?;

    let mut discovered = Vec::new();
    let mut seen = BTreeSet::new();

    for entry in entries {
        let entry = entry.map_err(|error| {
            format!(
                "cannot read entry in pin snapshots directory {}: {error}",
                pins_dir.display()
            )
        })?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)
            .map_err(|error| format!("cannot inspect pin snapshot {}: {error}", path.display()))?;
        if meta.file_type().is_symlink() {
            return Err(format!(
                "pin snapshot entry {} must not be a symlink",
                path.display()
            ));
        }
        if !meta.file_type().is_file() {
            return Err(format!(
                "pin snapshot entry {} must be a regular file",
                path.display()
            ));
        }
        let file_name = entry.file_name().into_string().map_err(|_| {
            format!(
                "pin snapshot entry {} has a non-UTF-8 filename",
                path.display()
            )
        })?;
        let version = file_name
            .strip_prefix('v')
            .and_then(|rest| rest.strip_suffix(".json"))
            .ok_or_else(|| {
                format!(
                    "unexpected file {file_name:?} in {}; expected v<major>.<minor>.<patch>.json",
                    pins_dir.display()
                )
            })?;
        let sort_key = parse_canonical_version(version)?;
        if !seen.insert(version.to_owned()) {
            return Err(format!(
                "duplicate pin snapshot version {version:?} in {}",
                pins_dir.display()
            ));
        }
        discovered.push((
            sort_key,
            SnapshotFile {
                version: version.to_owned(),
                file_name,
            },
        ));
    }

    if discovered.is_empty() {
        return Err(format!(
            "pin snapshots directory {} contains no snapshot files",
            pins_dir.display()
        ));
    }

    discovered.sort_by_key(|(sort_key, _)| *sort_key);
    Ok(discovered.into_iter().map(|(_, file)| file).collect())
}

pub fn render_snapshots_module(entries: &[SnapshotFile]) -> Result<String, String> {
    if entries.is_empty() {
        return Err("pin snapshots list must not be empty".to_owned());
    }
    let mut seen = BTreeSet::new();
    let mut output = String::from("const SNAPSHOTS: &[(&str, &str)] = &[\n");
    for entry in entries {
        parse_canonical_version(&entry.version)?;
        let expected_name = format!("v{}.json", entry.version);
        if entry.file_name != expected_name {
            return Err(format!(
                "pin snapshot filename {:?} does not match version {:?}",
                entry.file_name, entry.version
            ));
        }
        if !seen.insert(entry.version.as_str()) {
            return Err(format!(
                "duplicate pin snapshot version {:?}",
                entry.version
            ));
        }
        let _ = writeln!(
            output,
            "    ({:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/pins/\", {:?}))),",
            entry.version, entry.file_name
        );
    }
    output.push_str("];\n");
    Ok(output)
}
