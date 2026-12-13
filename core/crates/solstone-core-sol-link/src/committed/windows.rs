// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{CommittedIdentity, from_explicit_material};
use solstone_core_journal_io::{
    JournalRoot, WindowsFlatDirectory, open_windows_flat_directory_bound,
    windows_sync_dir::{RetainedRead, read_single_link_file},
};
use std::{ffi::OsStr, io, path::Path};

fn directories(root: &JournalRoot) -> Option<(WindowsFlatDirectory, WindowsFlatDirectory)> {
    root.revalidate_canonical_binding().ok()?;
    let path = root.canonical_path();
    let link = open_windows_flat_directory_bound(root, OsStr::new("link"), path).ok()??;
    let ca =
        open_windows_flat_directory_bound(&link, OsStr::new("ca"), &path.join("link")).ok()??;
    Some((link, ca))
}

fn read(directory: &WindowsFlatDirectory, name: &str) -> Option<RetainedRead> {
    read_single_link_file(directory, OsStr::new(name)).ok()?
}

fn load(root: &JournalRoot) -> Option<CommittedIdentity> {
    let (link, ca) = directories(root)?;
    let cert = read(&ca, "cert.pem")?;
    let key = read(&ca, "private.pem")?;
    let name = OsStr::new("state.json");
    // A failed primary read is never permission to try the older layout.
    let (state, parent, path) = match read_single_link_file(&link, name).ok()? {
        Some(state) => (state, &link, Path::new("link/state.json")),
        None => (
            read(&ca, "state.json")?,
            &ca,
            Path::new("link/ca/state.json"),
        ),
    };
    let material = from_explicit_material(
        root.canonical_path().join("link/ca/cert.pem"),
        cert.bytes().to_vec(),
        std::str::from_utf8(key.bytes()).ok()?.to_owned(),
        root.canonical_path().join(path),
        std::str::from_utf8(state.bytes()).ok()?,
    )
    .ok()?;
    let _guards = [
        cert.verify_and_hold(&ca).ok()?,
        key.verify_and_hold(&ca).ok()?,
        state.verify_and_hold(parent).ok()?,
    ];
    if parent.identity() == ca.identity() && read_single_link_file(&link, name).ok()?.is_some() {
        return None;
    }
    let (current_link, current_ca) = directories(root)?;
    (link.identity() == current_link.identity() && ca.identity() == current_ca.identity())
        .then_some(material)
}

pub(crate) fn load_committed_identity_bound(root: &JournalRoot) -> io::Result<CommittedIdentity> {
    load(root).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))
}
