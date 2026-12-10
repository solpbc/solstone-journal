// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Offline-capable transfer and disk-space planning for speech pack installs.

use std::io;
use std::path::Path;

use solstone_core_artifact_download::generation::{Member, reusable_member};
use solstone_core_artifact_download::retained_prefix_bytes;
use solstone_core_journal_io::disk_space::{available_disk_bytes, same_filesystem_volume};

use crate::catalog::FamilyDescriptor;
use crate::paths::SpeechPackPaths;
use crate::types::PackTransferEstimate;

/// Default safety headroom reserved outside model/runtime bytes (512 MiB).
pub const DEFAULT_HEADROOM_BYTES: u64 = 512 * 1024 * 1024;

/// Abstraction over filesystem capacity and volume checks so tests can verify
/// low-disk and cross-volume branches deterministically without filling disks.
pub trait DiskSpaceProvider: Send + Sync {
    fn available_bytes(&self, path: &Path) -> io::Result<u64>;
    fn same_volume(&self, a: &Path, b: &Path) -> io::Result<bool>;
}

/// Real OS disk-space provider backed by `solstone-core-journal-io::disk_space`.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsDiskSpaceProvider;

impl DiskSpaceProvider for OsDiskSpaceProvider {
    fn available_bytes(&self, path: &Path) -> io::Result<u64> {
        let anchor = existing_ancestor(path).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("no existing ancestor for {}", path.display()),
            )
        })?;
        available_disk_bytes(anchor)
    }

    fn same_volume(&self, a: &Path, b: &Path) -> io::Result<bool> {
        let Some(aa) = existing_ancestor(a) else {
            return Ok(false);
        };
        let Some(bb) = existing_ancestor(b) else {
            return Ok(false);
        };
        same_filesystem_volume(aa, bb)
    }
}

fn existing_ancestor(path: &Path) -> Option<&Path> {
    let mut current = Some(path);
    while let Some(candidate) = current {
        if candidate.is_dir() {
            return Some(candidate);
        }
        current = candidate.parent();
    }
    None
}

/// Detailed offline install plan for one physical family revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPlan {
    pub family_id: String,
    pub revision: String,
    pub descriptor_digest: String,
    pub model_bytes: u64,
    pub notices_bytes: u64,
    pub runtime_bytes: Option<u64>,
    pub reusable_sealed_bytes: u64,
    pub retained_partial_bytes: u64,
    pub model_and_notice_network_bytes: u64,
    pub staging_same_volume: bool,
    pub headroom_bytes: u64,
    pub required_space_bytes: u64,
    pub free_space_bytes: Option<u64>,
    pub transfer: PackTransferEstimate,
}

impl PackPlan {
    /// Whether available disk space satisfies `required_space_bytes`.
    #[must_use]
    pub fn has_enough_disk_space(&self) -> bool {
        self.free_space_bytes
            .is_some_and(|free| free >= self.required_space_bytes)
    }
}

/// Compute an offline, strictly read-only transfer and disk-space plan.
///
/// Never creates directories, never touches the network, and never credits
/// active or predecessor generations as speculative free space. If reused
/// sealed members would require a copy (cross-volume or hard-link support not
/// verified), their full byte size is charged conservatively.
pub fn compute_pack_plan(
    paths: &SpeechPackPaths,
    descriptor: &FamilyDescriptor,
    runtime_bytes: Option<u64>,
    headroom_bytes: u64,
    hard_links_supported: bool,
    disk: &dyn DiskSpaceProvider,
    bytes_received_override: Option<u64>,
) -> PackPlan {
    compute_pack_plan_with_member_resumable(
        paths,
        descriptor,
        runtime_bytes,
        headroom_bytes,
        hard_links_supported,
        disk,
        bytes_received_override,
        true,
    )
    .0
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_pack_plan_with_member_resumable(
    paths: &SpeechPackPaths,
    descriptor: &FamilyDescriptor,
    runtime_bytes: Option<u64>,
    headroom_bytes: u64,
    hard_links_supported: bool,
    disk: &dyn DiskSpaceProvider,
    bytes_received_override: Option<u64>,
    allow_already_sealed_fast: bool,
) -> (PackPlan, Vec<u64>) {
    let model_bytes = descriptor.model_bytes();
    let notices_bytes = descriptor.notices_bytes();
    let data_total = descriptor.total_member_bytes();

    let generations_root = paths.generations_root();
    let fetch_root = paths.fetch_root();
    let staging_same_volume = disk
        .same_volume(&fetch_root, &generations_root)
        .unwrap_or(false);

    let generation_dir = descriptor
        .to_artifact_generation()
        .ok()
        .map(|g| g.directory(&generations_root));

    let mut reusable_sealed_bytes = 0_u64;
    let mut retained_partial_bytes = 0_u64;
    let mut copy_bytes_for_reused = 0_u64;
    let mut move_copy_bytes_for_fetch = 0_u64;
    let mut member_resumable_bytes = Vec::with_capacity(descriptor.members.len());

    let already_sealed_fast = allow_already_sealed_fast
        && generation_dir
            .as_deref()
            .is_some_and(|dir| generation_structurally_complete(descriptor, dir));

    if already_sealed_fast {
        reusable_sealed_bytes = data_total;
        member_resumable_bytes.extend(descriptor.members.iter().map(|m| m.size_bytes));
    } else {
        for member in &descriptor.members {
            let gen_member = Member {
                file: member.filename.clone(),
                sha256: member.sha256.clone(),
                size_bytes: member.size_bytes,
            };
            if reusable_member(&generations_root, &gen_member).is_some() {
                reusable_sealed_bytes = reusable_sealed_bytes.saturating_add(member.size_bytes);
                member_resumable_bytes.push(member.size_bytes);
                if !staging_same_volume || !hard_links_supported {
                    copy_bytes_for_reused = copy_bytes_for_reused.saturating_add(member.size_bytes);
                }
                continue;
            }
            let fetch_dest = paths.fetch_member_destination(&member.sha256, &member.filename);
            let retained = retained_prefix_bytes(&fetch_dest, &member.sha256, member.size_bytes)
                .min(member.size_bytes);
            retained_partial_bytes = retained_partial_bytes.saturating_add(retained);
            member_resumable_bytes.push(retained);
            if !staging_same_volume {
                // Cross-volume promotion from `.fetch/` into `generations/` copies the full member.
                move_copy_bytes_for_fetch =
                    move_copy_bytes_for_fetch.saturating_add(member.size_bytes);
            }
        }
    }

    let resumable_bytes = reusable_sealed_bytes
        .saturating_add(retained_partial_bytes)
        .min(data_total);
    let model_and_notice_network_bytes = data_total.saturating_sub(resumable_bytes);

    let incremental_bytes =
        runtime_bytes.map(|rt| model_and_notice_network_bytes.saturating_add(rt));
    let bytes_total = runtime_bytes.map(|rt| data_total.saturating_add(rt));
    let total_bytes_complete = runtime_bytes.is_some();

    let new_data_disk_bytes = if already_sealed_fast {
        0
    } else {
        model_and_notice_network_bytes
            .saturating_add(copy_bytes_for_reused)
            .saturating_add(move_copy_bytes_for_fetch)
    };
    let required_space_bytes = if already_sealed_fast && runtime_bytes.unwrap_or(0) == 0 {
        0
    } else {
        new_data_disk_bytes
            .saturating_add(runtime_bytes.unwrap_or(0))
            .saturating_add(headroom_bytes)
    };
    let free_space_bytes = disk.available_bytes(&paths.cache_root).ok();

    let transfer = PackTransferEstimate {
        model_bytes: Some(model_bytes),
        runtime_bytes,
        notices_bytes: Some(notices_bytes),
        incremental_bytes,
        bytes_received: bytes_received_override,
        bytes_total,
        total_bytes_complete,
        resumable_bytes,
        free_space_bytes,
        required_space_bytes: Some(required_space_bytes),
    };

    let plan = PackPlan {
        family_id: descriptor.family_id.clone(),
        revision: descriptor.revision.clone(),
        descriptor_digest: descriptor.descriptor_digest(),
        model_bytes,
        notices_bytes,
        runtime_bytes,
        reusable_sealed_bytes,
        retained_partial_bytes,
        model_and_notice_network_bytes,
        staging_same_volume,
        headroom_bytes,
        required_space_bytes,
        free_space_bytes,
        transfer,
    };
    (plan, member_resumable_bytes)
}

/// Fast O(members) read-only structural check for `probe()` / `plan()`.
///
/// Verifies `.generation.json` matches the expected `Generation`, directory has
/// exact flat entries with zero extra or symlink entries, and every member file
/// has exact expected byte size. Does NOT hash hundreds of megabytes on HTTP
/// GETs and NEVER authorizes native parsing (use `Generation::is_sealed` in
/// `acquire_generation_lease` / `verify_generation` for full digest proof).
#[must_use]
pub fn generation_structurally_complete(descriptor: &FamilyDescriptor, directory: &Path) -> bool {
    let Ok(expected) = descriptor.to_artifact_generation() else {
        return false;
    };
    generation_structurally_complete_for_inventory(&expected, directory)
}

#[must_use]
pub fn generation_structurally_complete_for_inventory(
    expected: &solstone_core_artifact_download::generation::Generation,
    directory: &Path,
) -> bool {
    let Ok(dir_meta) = std::fs::symlink_metadata(directory) else {
        return false;
    };
    if !is_plain_meta(&dir_meta) || !dir_meta.is_dir() {
        return false;
    }
    let manifest_path = directory.join(".generation.json");
    let Ok(manifest_meta) = std::fs::symlink_metadata(&manifest_path) else {
        return false;
    };
    if !is_plain_meta(&manifest_meta) || !manifest_meta.is_file() || manifest_meta.len() > 65_536 {
        return false;
    }
    let Ok(manifest_bytes) = std::fs::read(&manifest_path) else {
        return false;
    };
    let Ok(parsed) = serde_json::from_slice::<
        solstone_core_artifact_download::generation::Generation,
    >(&manifest_bytes) else {
        return false;
    };
    if &parsed != expected {
        return false;
    }

    let Ok(entries) = std::fs::read_dir(directory) else {
        return false;
    };
    let mut matched = 0_usize;
    let mut saw_manifest = false;
    for entry in entries {
        let Ok(entry) = entry else {
            return false;
        };
        let Ok(meta) = std::fs::symlink_metadata(entry.path()) else {
            return false;
        };
        if !is_plain_meta(&meta) || !meta.is_file() {
            return false;
        }
        let name = entry.file_name();
        if name == ".generation.json" {
            saw_manifest = true;
            continue;
        }
        let Some(member) = expected.files.iter().find(|m| name == m.file.as_str()) else {
            return false;
        };
        if meta.len() != member.size_bytes {
            return false;
        }
        matched += 1;
    }
    saw_manifest && matched == expected.files.len()
}

fn is_plain_meta(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !meta.file_type().is_symlink()
}
