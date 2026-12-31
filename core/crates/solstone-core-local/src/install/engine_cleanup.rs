// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Retire older Linux engines at the first ready observation under the local install lease.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use super::{manifest, pins};

struct Engine {
    path: PathBuf,
    installed: SystemTime,
    release: u64,
}

fn plain_directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}

// Both Linux archives install flat bundles. A library link can name another
// inventoried entry here. Never descend into a directory or follow a link.
fn installed(path: PathBuf, key: &str, unit: &str, field: &str) -> Option<Engine> {
    if !plain_directory(&path) {
        return None;
    }
    let record = manifest::artifact_manifest_path(&path);
    let meta = fs::symlink_metadata(&record).ok()?;
    if !meta.is_file() {
        return None;
    }
    let data: Value = serde_json::from_slice(&fs::read(&record).ok()?).ok()?;
    let pin = data.pointer("/source/pin_identity")?;
    let digest = pin["sha256"].as_str()?;
    if data["schema_version"] != 1
        || data["provider"] != "local"
        || data["unit"] != unit
        || !data["external_root"].is_null()
        || pin["unit"] != unit
        || pin["artifact_key"] != key
        || pin["binary_name"] != "llama-server"
        || digest.len() != 64
        || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
        || pin[field].as_str()? != path.file_name()?.to_str()?
    {
        return None;
    }
    let release = pin["release_tag"]
        .as_str()?
        .strip_prefix('b')?
        .parse()
        .ok()?;
    let names = data["inventory"]
        .as_array()?
        .iter()
        .map(|entry| entry["relative_path"].as_str())
        .collect::<Option<BTreeSet<_>>>()?;
    if !names.contains("llama-server") {
        return None;
    }
    let mut count = 0;
    for entry in fs::read_dir(&path).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name();
        let name = name.to_str()?;
        if name == manifest::MANIFEST_NAME {
            continue;
        }
        if !names.contains(name) {
            return None;
        }
        let kind = entry.file_type().ok()?;
        if kind.is_symlink() && name != "llama-server" {
            let target = fs::read_link(entry.path()).ok()?;
            if target.file_name()? != target.as_os_str() || !names.contains(target.to_str()?) {
                return None;
            }
        } else if !kind.is_file() {
            return None;
        }
        count += 1;
    }
    (count == names.len()).then_some(Engine {
        path,
        installed: meta.modified().ok()?,
        release,
    })
}

// Linux refuses a non-truncating write open of a running executable (ETXTBSY).
// Hold every executable through removal so a new process cannot start between
// check and unlink. This also covers orphaned servers and private processes
// whose /proc entries even the same user cannot inspect.
fn retire(path: &Path) -> std::io::Result<()> {
    let mut holds = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        if meta.is_file() && (entry.file_name() == "llama-server" || meta.mode() & 0o111 != 0) {
            holds.push(
                fs::OpenOptions::new()
                    .write(true)
                    .custom_flags(nix::libc::O_NOFOLLOW)
                    .open(entry.path())?,
            );
        }
    }
    fs::remove_dir_all(path)
}

pub(super) fn collect(journal: &Path) {
    let root = pins::cache_root(journal);
    if ![
        journal.join("cache"),
        journal.join("cache/providers"),
        root.clone(),
    ]
    .iter()
    .all(|path| plain_directory(path))
    {
        return;
    }
    let key = pins::platform_key();
    for (kind, field, pin) in [
        ("bin", "release_tag", pins::vulkan_identity(&key)),
        ("cuda", "sha256", pins::cuda_identity(&key)),
    ] {
        let Some(pin) = pin else { continue };
        let backend = root.join(kind);
        let platform = backend.join(&key);
        if !plain_directory(&backend) || !plain_directory(&platform) {
            continue;
        }
        let Ok(entries) = fs::read_dir(platform) else {
            continue;
        };
        let current = pin[field].as_str().expect("engine pin");
        let unit = pin["unit"].as_str().expect("engine unit");
        let engines: Vec<_> = entries
            .flatten()
            .filter_map(|e| installed(e.path(), &key, unit, field))
            .collect();
        let alternatives = if engines.iter().any(|e| e.path.ends_with(current)) {
            1
        } else {
            2
        };
        for engine in &engines {
            if engine.path.ends_with(current) {
                continue;
            }
            let mut newer = 0;
            let ordered = engines.iter().all(|other| {
                if engine.path == other.path {
                    return true;
                }
                let order = other.release.cmp(&engine.release);
                if order.is_eq() || order != other.installed.cmp(&engine.installed) {
                    return false;
                }
                if order.is_gt() && !other.path.ends_with(current) {
                    newer += 1;
                }
                true
            });
            if ordered
                && newer >= alternatives
                && let Err(error) = retire(&engine.path)
                && error.kind() != std::io::ErrorKind::ExecutableFileBusy
            {
                log::warn!("could not remove an older local engine: {error}");
            }
        }
    }
}
