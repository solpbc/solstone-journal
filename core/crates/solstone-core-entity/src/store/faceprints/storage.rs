// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
use super::*;
use solstone_core_journal_io::{JournalRoot, LockOptions, contained_path, hold_lock, read_bytes};
use std::path::{Path, PathBuf};

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn hold_directory(dir: &Path) -> Result<(JournalRoot, solstone_core_journal_io::FileLock)> {
    let binding = JournalRoot::open(dir).map_err(err)?;
    let lock = hold_lock(dir.join(ARCHIVE), LockOptions::default()).map_err(err)?;
    binding.revalidate_canonical_binding().map_err(err)?;
    Ok((binding, lock))
}
pub fn entity_directory(journal: &Path, entity: &str) -> Result<PathBuf> {
    super::super::entity_paths::entity_memory_path(journal, entity, false).map_err(err)
}
fn optional(path: &Path) -> Result<Option<Vec<u8>>> {
    if !solstone_core_journal_io::path_lexists(path).map_err(err)? {
        return Ok(None);
    }
    read_bytes(path, vec![]).map(Some).map_err(err)
}
pub(super) fn read_archive(dir: &Path) -> Result<Option<Archive>> {
    optional(&dir.join(ARCHIVE))?
        .map(|b| codec::read(&b))
        .transpose()
}
fn parse_state(bytes: &[u8]) -> Result<FacesState> {
    let state: FacesState = serde_json::from_slice(bytes).map_err(err)?;
    if state.schema_version != 1 {
        return Err("unsupported face owner-state version".into());
    }
    for photo in state
        .decision
        .photo
        .iter()
        .chain(state.last.iter().filter_map(|u| u.decision.photo.as_ref()))
    {
        if !valid_embedding(&photo.face.embedding) || photo.encoder.width != WIDTH {
            return Err("invalid confirmed face anchor".into());
        }
    }
    Ok(state)
}

fn read_state(dir: &Path) -> Result<FacesState> {
    match optional(&dir.join(STATE))? {
        Some(bytes) => parse_state(&bytes),
        None => Ok(FacesState::default()),
    }
}

/// Strictly read-only, folder-scoped lookup of an entity's authoritative
/// confirmed portrait JPEG from `faces_state.json`. Performs no `entities/`
/// directory scan, refuses symlinked components, and never writes `photo.jpg`.
pub fn read_confirmed_photo_in_dir(journal: &Path, folder: &str) -> Result<Option<Vec<u8>>> {
    if !crate::store::facet_links::is_folder_name(folder) {
        return Err("invalid entity folder name".into());
    }
    let root = JournalRoot::open(journal).map_err(err)?;
    let relative = PathBuf::from("entities").join(folder).join(STATE);
    let Some(observed) =
        solstone_core_journal_io::read_relative_file_bounded(&root, &relative, 16 * 1024 * 1024)
            .map_err(err)?
    else {
        return Ok(None);
    };
    let state = parse_state(&observed.bytes)?;
    Ok(state.decision.photo.map(|photo| photo.jpeg))
}
fn apply_rejections(archive: &mut Archive, state: &FacesState) {
    for f in &mut archive.faces {
        if let Some((_, rejected)) = state
            .decision
            .rejections
            .iter()
            .rev()
            .find(|(k, _)| k == &f.metadata.key)
        {
            f.metadata.rejected = *rejected;
        }
    }
}

/// Coherent read under the same trust and archive locks as every mutation.
/// Do not serialize the returned private state into an API response.
pub fn load(journal: &Path, entity: &str) -> Result<(Option<Archive>, FacesState)> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    let dir = entity_directory(journal, entity)?;
    load_directory(journal, &dir)
}

/// Batch readers resolve the identity map once, then use its folder coordinates.
pub fn load_in_dir(journal: &Path, entity_dir: &str) -> Result<(Option<Archive>, FacesState)> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    let path = super::super::paths::identity_path(journal, entity_dir).map_err(err)?;
    load_directory(
        journal,
        path.parent().expect("entity identity has a directory"),
    )
}

fn load_directory(journal: &Path, dir: &Path) -> Result<(Option<Archive>, FacesState)> {
    if !solstone_core_journal_io::path_lexists(&dir.join(ARCHIVE)).map_err(err)?
        && !solstone_core_journal_io::path_lexists(&dir.join(STATE)).map_err(err)?
    {
        return Ok((None, FacesState::default()));
    }
    let (binding, _lock) = hold_directory(dir)?;
    let mut archive = read_archive(dir)?;
    let state = read_state(dir)?;
    if let Some(a) = &mut archive {
        a.faces.retain(|f| {
            f.metadata.source != Source::Photo
                || segment_relative(&f.metadata.key)
                    .ok()
                    .and_then(|segment| contained_path(journal, &segment).ok())
                    .is_some_and(|segment| {
                        segment.is_dir()
                            && !solstone_core_segment::photo_observation::library_photo_is_private(
                                &segment,
                            )
                    })
        });
        apply_rejections(a, &state);
    }
    binding.revalidate_canonical_binding().map_err(err)?;
    Ok((archive, state))
}

/// Bound atomic publication, followed by an exact read-back check.
pub(super) fn publish(dir: &Path, root: &JournalRoot, name: &str, bytes: &[u8]) -> Result<()> {
    let admitted = || root.revalidate_canonical_binding().map_err(err);
    admitted()?;
    #[cfg(unix)]
    {
        let outcome = solstone_core_journal_io::atomic_replace_bound_checked(
            root,
            std::ffi::OsStr::new(name),
            bytes,
            0o600,
            &admitted,
        )
        .map_err(err)?;
        if !matches!(
            outcome,
            solstone_core_journal_io::BoundAtomicOutcome::Published { .. }
        ) {
            return Err("face publication durability uncertain".into());
        }
    }
    #[cfg(not(unix))]
    solstone_core_journal_io::atomic_replace_checked(
        dir.join(name),
        bytes,
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
        &admitted,
    )
    .map_err(err)?;
    admitted()?;
    if read_bytes(dir.join(name), vec![]).map_err(err)? != bytes {
        return Err("face publication changed after write".into());
    }
    Ok(())
}
pub(super) fn save_archive(dir: &Path, binding: &JournalRoot, archive: &Archive) -> Result<()> {
    publish(dir, binding, ARCHIVE, &codec::write(archive)?)
}
fn save_state(dir: &Path, binding: &JournalRoot, state: &FacesState) -> Result<()> {
    publish(
        dir,
        binding,
        STATE,
        &serde_json::to_vec(state).map_err(err)?,
    )
}
fn publish_photo(dir: &Path, binding: &JournalRoot, state: &FacesState) -> Result<()> {
    binding.revalidate_canonical_binding().map_err(err)?;
    if let Some(photo) = &state.decision.photo {
        publish(dir, binding, PHOTO, &photo.jpeg)?;
    } else {
        #[expect(
            clippy::disallowed_methods,
            reason = "system internal: remove the photo projection; owner state retains the authoritative JPEG and undo"
        )]
        solstone_core_journal_io::remove_file(dir, PHOTO).map_err(err)?;
    }
    binding.revalidate_canonical_binding().map_err(err)
}

/// The photo the owner chose. It is read from their saved choice, which
/// `photo.jpg` only copies, and reading it repairs nothing.
pub fn confirmed_photo(journal: &Path, entity: &str) -> Result<Option<Vec<u8>>> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    let state = read_state(&entity_directory(journal, entity)?)?;
    Ok(state.decision.photo.map(|photo| photo.jpeg))
}

/// Put every `photo.jpg` right that a crash left behind or out of step with
/// the owner's choice. Lists of people go by whether that file is there. The
/// caller holds entity trust. One folder that can't be read or written
/// doesn't keep the others wrong.
pub(super) fn repair_photo_copies(journal: &Path) -> Result<()> {
    for identity in crate::store::entity_identity_files(journal).map_err(err)? {
        let dir = identity.parent().expect("an identity is in a folder");
        if let Err(error) = repair_photo_copy(&identity, dir) {
            log::warn!("photo copy left as it is: {}: {error}", dir.display());
        }
    }
    Ok(())
}

fn repair_photo_copy(identity: &Path, dir: &Path) -> Result<()> {
    let there = |path: &Path| solstone_core_journal_io::path_lexists(path).map_err(err);
    if !there(identity)? || !(there(&dir.join(STATE))? || there(&dir.join(PHOTO))?) {
        return Ok(());
    }
    let (binding, _lock) = hold_directory(dir)?;
    let state = read_state(dir)?;
    let chosen = state.decision.photo.as_ref().map(|photo| &photo.jpeg);
    if optional(&dir.join(PHOTO))?.as_ref() == chosen {
        return Ok(());
    }
    publish_photo(dir, &binding, &state)
}

pub fn crop_path(journal: &Path, key: &FaceKey, crop: &str) -> Result<PathBuf> {
    let segment = segment_relative(key)?;
    // Only the producer's private crop namespace, never a raw or arbitrary file.
    let prefix = accumulation::source_prefix(&key.source_name);
    let Some(file) = crop.strip_prefix(&format!("{prefix}-crops/")) else {
        return Err("invalid face crop reference".into());
    };
    if file.contains(['/', '\\']) || !file.ends_with(".jpg") || file.starts_with('.') {
        return Err("invalid face crop filename".into());
    }
    contained_path(journal, &format!("{segment}/{crop}")).map_err(err)
}
pub fn segment_relative(key: &FaceKey) -> Result<String> {
    for value in [&key.day, &key.stream, &key.segment_key, &key.source_name] {
        if value.is_empty() || value.contains(['/', '\\']) || value == "." || value == ".." {
            return Err("invalid face coordinate".into());
        }
    }
    match key.stream_layout.as_str() {
        "direct" => Ok(format!("chronicle/{}/{}", key.day, key.segment_key)),
        "named" => Ok(format!(
            "chronicle/{}/{}/{}",
            key.day, key.stream, key.segment_key
        )),
        _ => Err("invalid face stream layout".into()),
    }
}

/// One durable owner action. The returned token is required by undo.
fn action(
    journal: &Path,
    entity: &str,
    change: impl FnOnce(&mut FacesState, &Archive) -> ActionResult<()>,
) -> ActionResult<String> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    let dir = entity_directory(journal, entity)?;
    let (binding, _lock) = hold_directory(&dir)?;
    let mut state = read_state(&dir)?;
    let mut archive = read_archive(&dir)?.ok_or(ActionError::NoEvidence)?;
    apply_rejections(&mut archive, &state);
    let token =
        solstone_core_time::utc_z(jiff::Timestamp::now(), solstone_core_time::Precision::Nanos);
    let mut previous = state.decision.clone();
    change(&mut state, &archive)?;
    for (key, _) in state
        .decision
        .rejections
        .iter()
        .skip(previous.rejections.len())
    {
        let was = archive
            .faces
            .iter()
            .find(|f| &f.metadata.key == key)
            .is_some_and(|f| f.metadata.rejected);
        previous.rejections.push((key.clone(), was));
    }
    state.last = Some(Undo {
        token: token.clone(),
        decision: previous,
    });
    save_state(&dir, &binding, &state)?;
    apply_rejections(&mut archive, &state);
    save_archive(&dir, &binding, &archive)?;
    // A failed projection never loses the committed choice or undo snapshot.
    publish_photo(&dir, &binding, &state)?;
    Ok(token)
}

pub fn choose(journal: &Path, entity: &str, key: &FaceKey) -> ActionResult<String> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    // Busy producer claims are refused rather than waited for under entity trust.
    let (archive, _) = load(journal, entity)?;
    let face = archive
        .as_ref()
        .and_then(|a| a.faces.iter().find(|f| &f.metadata.key == key))
        .ok_or(ActionError::UnknownKey)?;
    // A face whose crop is gone can no longer be offered: the owner's page drops
    // it on refresh, so it answers as an unknown face rather than a failure.
    let crop = face
        .metadata
        .crop
        .as_deref()
        .ok_or(ActionError::UnknownKey)?;
    let path = crop_path(journal, key, crop)?;
    let segment = contained_path(journal, &segment_relative(key)?).map_err(err)?;
    let claims = solstone_core_segment::output_attempt::OutputClaims::discover(
        &segment,
        accumulation::claim_options(),
    )
    .map_err(ActionError::source)?;
    let jpeg = optional(&path)?
        .filter(|bytes| !bytes.is_empty())
        .ok_or(ActionError::UnknownKey)?;
    action(journal, entity, |state, archive| {
        claims.segment_identity(&segment).map_err(err)?;
        let current = archive
            .faces
            .iter()
            .find(|f| &f.metadata.key == key)
            .ok_or(ActionError::UnknownKey)?;
        // The face changed after the owner's page read it: refresh, then choose.
        if current != face {
            return Err(ActionError::StaleAction);
        }
        state.decision.photo = Some(ChosenPhoto {
            face: current.clone(),
            encoder: archive.envelope.encoder.clone(),
            chosen_at: solstone_core_time::utc_rfc3339(jiff::Timestamp::now()),
            jpeg,
        });
        state.decision.dismissed_at = None;
        Ok(())
    })
}
pub fn reject(journal: &Path, entity: &str, key: &FaceKey) -> ActionResult<String> {
    action(journal, entity, |state, archive| {
        if !archive.faces.iter().any(|f| &f.metadata.key == key) {
            return Err(ActionError::UnknownKey);
        }
        state.decision.rejections.push((key.clone(), true));
        Ok(())
    })
}
pub fn dismiss(journal: &Path, entity: &str) -> ActionResult<String> {
    action(journal, entity, |state, archive| {
        state.decision.photo = None;
        state.decision.dismissed_at = Some(solstone_core_time::utc_rfc3339(jiff::Timestamp::now()));
        state.decision.dismissed_looks =
            archive.faces.iter().map(|f| f.embedding.clone()).collect();
        Ok(())
    })
}
pub fn undo(journal: &Path, entity: &str, last: &str) -> ActionResult<()> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    let dir = entity_directory(journal, entity)?;
    let (binding, _lock) = hold_directory(&dir)?;
    let mut state = read_state(&dir)?;
    let undo = state
        .last
        .take()
        .filter(|u| u.token == last)
        .ok_or(ActionError::StaleAction)?;
    state.decision = undo.decision;
    save_state(&dir, &binding, &state)?;
    if let Some(mut a) = read_archive(&dir)? {
        apply_rejections(&mut a, &state);
        save_archive(&dir, &binding, &a)?;
    }
    publish_photo(&dir, &binding, &state)?;
    Ok(())
}

/// Replace only this activity's associations; other activities retain shared rows.
/// Caller holds the source claims and authoritative activity lock until return.
pub fn reconcile(
    journal: &Path,
    activity: &str,
    encoder: &Encoder,
    desired: &std::collections::BTreeMap<String, Vec<Face>>,
) -> Result<usize> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    let entities = crate::live_journal_entities(journal).map_err(err)?;
    reconcile_in_dirs(journal, activity, encoder, desired, &entities)
}

pub(super) fn reconcile_in_dirs(
    journal: &Path,
    activity: &str,
    encoder: &Encoder,
    desired: &std::collections::BTreeMap<String, Vec<Face>>,
    entities: &[(String, crate::JournalEntity)],
) -> Result<usize> {
    let mut active = vec![];
    for (folder, entity) in entities {
        let dir = journal.join("entities").join(folder);
        if desired.get(&entity.id).is_some_and(|v| !v.is_empty())
            || solstone_core_journal_io::path_lexists(&dir.join(ARCHIVE)).map_err(err)?
            || solstone_core_journal_io::path_lexists(&dir.join(STATE)).map_err(err)?
        {
            active.push((folder, entity));
        }
    }
    let entities = active;
    // Preflight all archives before moving any associations. Interrupted writes
    // are replayed from the current activity, never from an old desired snapshot.
    for (dir, _) in &entities {
        if let Some(a) = read_archive(&journal.join("entities").join(dir))?
            && a.envelope.encoder != *encoder
        {
            return Err("face encoder mismatch".into());
        }
        let state = read_state(&journal.join("entities").join(dir))?;
        if state
            .decision
            .photo
            .iter()
            .chain(state.last.iter().filter_map(|u| u.decision.photo.as_ref()))
            .any(|p| p.encoder != *encoder)
        {
            return Err("confirmed face encoder mismatch".into());
        }
    }
    let mut added = 0;
    for (folder, entity) in entities {
        let dir = journal.join("entities").join(folder);
        if desired.get(&entity.id).is_none_or(Vec::is_empty)
            && !solstone_core_journal_io::path_lexists(&dir.join(ARCHIVE)).map_err(err)?
        {
            continue;
        }
        let (binding, _lock) = hold_directory(&dir)?;
        let before = read_archive(&dir)?;
        let mut archive = before
            .clone()
            .unwrap_or_else(|| Archive::empty(encoder.clone()));
        let state = read_state(&dir)?;
        apply_rejections(&mut archive, &state);
        let wanted = desired
            .get(&entity.id)
            .map(Vec::as_slice)
            .unwrap_or_default();
        for f in &mut archive.faces {
            if f.metadata.source != Source::Photo {
                f.metadata.activities.remove(activity);
            }
        }
        for f in wanted {
            if let Some(old) = archive
                .faces
                .iter_mut()
                .find(|o| o.metadata.key == f.metadata.key)
            {
                let rejected = old.metadata.rejected;
                let added_at = old.metadata.added_at.clone();
                let mut activities = old.metadata.activities.clone();
                activities.insert(activity.to_owned());
                *old = f.clone();
                old.metadata.rejected |= rejected;
                old.metadata.activities = activities;
                old.metadata.added_at = added_at;
            } else {
                let mut f = f.clone();
                f.metadata.activities = BTreeSet::from([activity.to_owned()]);
                archive.faces.push(f);
                added += 1;
            }
        }
        archive
            .faces
            .retain(|f| f.metadata.source == Source::Photo || !f.metadata.activities.is_empty());
        if before.as_ref() != Some(&archive) && (before.is_some() || !archive.faces.is_empty()) {
            save_archive(&dir, &binding, &archive)?;
        }
    }
    Ok(added)
}

/// Replace `Source::Photo` rows for one photo segment across live entities.
///
/// Only runs when both `faces.enabled` and `faces.photo_match_enabled` are on.
/// Preserves all meeting rows (`Source::Anchored` and `Source::Box`) and any
/// owner rejection state on matching keys.
pub fn record_photo_faces(
    journal: &Path,
    segment_relative_path: &str,
    encoder: &Encoder,
    desired: &std::collections::BTreeMap<String, Vec<Face>>,
) -> Result<usize> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    if !photo_faces_active(journal)? {
        return Ok(0);
    }
    let entities = crate::live_journal_entities(journal).map_err(err)?;
    record_photo_faces_among(journal, segment_relative_path, encoder, desired, &entities)
}

/// [`record_photo_faces`] over `entities`, the journal's live entities as the
/// caller read them (each with its folder) under the entity trust lock it
/// still holds: reading them is a read of every identity in the journal, and a
/// photo pass has just read them to find its matches.
pub fn record_photo_faces_among(
    journal: &Path,
    segment_relative_path: &str,
    encoder: &Encoder,
    desired: &std::collections::BTreeMap<String, Vec<Face>>,
    entities: &[(String, crate::JournalEntity)],
) -> Result<usize> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    if !photo_faces_active(journal)? {
        return Ok(0);
    }
    let mut active = Vec::new();
    for (folder, entity) in entities {
        let dir = journal.join("entities").join(folder);
        if desired.get(&entity.id).is_some_and(|v| !v.is_empty())
            || solstone_core_journal_io::path_lexists(&dir.join(ARCHIVE)).map_err(err)?
            || solstone_core_journal_io::path_lexists(&dir.join(STATE)).map_err(err)?
        {
            active.push((folder, entity));
        }
    }
    for (folder, _) in &active {
        let dir = journal.join("entities").join(folder);
        if let Some(a) = read_archive(&dir)?
            && a.envelope.encoder != *encoder
        {
            return Err("face encoder mismatch".into());
        }
        let state = read_state(&dir)?;
        if state
            .decision
            .photo
            .iter()
            .chain(state.last.iter().filter_map(|u| u.decision.photo.as_ref()))
            .any(|p| p.encoder != *encoder)
        {
            return Err("confirmed face encoder mismatch".into());
        }
    }
    let mut added = 0;
    for (folder, entity) in active {
        let dir = journal.join("entities").join(folder);
        if desired.get(&entity.id).is_none_or(Vec::is_empty)
            && !solstone_core_journal_io::path_lexists(&dir.join(ARCHIVE)).map_err(err)?
        {
            continue;
        }
        let (binding, _lock) = hold_directory(&dir)?;
        let before = read_archive(&dir)?;
        let mut archive = before
            .clone()
            .unwrap_or_else(|| Archive::empty(encoder.clone()));
        let state = read_state(&dir)?;
        apply_rejections(&mut archive, &state);
        let prior_photo_rows: Vec<Face> = archive
            .faces
            .iter()
            .filter(|f| {
                f.metadata.source == Source::Photo
                    && segment_relative(&f.metadata.key).ok().as_deref()
                        == Some(segment_relative_path)
            })
            .cloned()
            .collect();
        archive.faces.retain(|f| {
            !(f.metadata.source == Source::Photo
                && segment_relative(&f.metadata.key).ok().as_deref() == Some(segment_relative_path))
        });
        let wanted = desired
            .get(&entity.id)
            .map(Vec::as_slice)
            .unwrap_or_default();
        for f in wanted {
            if f.metadata.source != Source::Photo
                || segment_relative(&f.metadata.key).ok().as_deref() != Some(segment_relative_path)
            {
                return Err("photo face row does not match target photo segment".into());
            }
            if !valid_embedding(&f.embedding) {
                return Err("invalid photo face embedding".into());
            }
            let mut row = f.clone();
            if let Some(old) = prior_photo_rows
                .iter()
                .find(|o| o.metadata.key == row.metadata.key)
            {
                row.metadata.rejected |= old.metadata.rejected;
                row.metadata.added_at = old.metadata.added_at.clone();
                row.metadata
                    .activities
                    .extend(old.metadata.activities.iter().cloned());
            }
            if archive
                .faces
                .iter()
                .any(|existing| existing.metadata.key == row.metadata.key)
            {
                continue;
            }
            archive.faces.push(row);
            added += 1;
        }
        apply_rejections(&mut archive, &state);
        if before.as_ref() != Some(&archive) && (before.is_some() || !archive.faces.is_empty()) {
            save_archive(&dir, &binding, &archive)?;
        }
    }
    Ok(added)
}

/// Enumerate real entity subdirectories under `entities/` that hold
/// `faceprints.npz` (`ARCHIVE`) without reading `entity.json` for the vast
/// majority of entities that hold no faceprint archive.
///
/// Only real directories are visited (never symlinks). Folders missing a
/// readable `entity.json` are skipped to match `live_journal_entities`.
pub(super) fn archive_entity_folders(journal: &Path) -> Result<Vec<String>> {
    let entities_dir = contained_path(journal, "entities").map_err(err)?;
    #[cfg(any(test, feature = "test-hooks"))]
    crate::store::test_counters::test_instrumentation::increment_entities_dir_listing();
    let mut folders = Vec::new();
    for entry in solstone_core_journal_io::list_dir_entries(&entities_dir).map_err(err)? {
        if entry.kind != solstone_core_journal_io::DirEntryKind::Directory {
            continue;
        }
        if !solstone_core_journal_io::path_lexists(&entry.path.join(ARCHIVE)).map_err(err)? {
            continue;
        }
        let folder = entry.name.to_string_lossy().into_owned();
        if matches!(
            crate::store::identity::read_entity_identity(journal, &folder),
            Ok(Some(_))
        ) {
            folders.push(folder);
        }
    }
    folders.sort();
    Ok(folders)
}

/// Remove one meeting activity coordinate from non-`Source::Photo` rows across
/// archive-holding folders without scanning non-face `entity.json` files.
/// Caller holds `entity_trust_lock`.
pub(super) fn remove_meeting_activity_coordinate(
    journal: &Path,
    coordinate: &str,
) -> Result<usize> {
    for folder in archive_entity_folders(journal)? {
        let dir = journal.join("entities").join(&folder);
        if !solstone_core_journal_io::path_lexists(&dir.join(ARCHIVE)).map_err(err)? {
            continue;
        }
        let (binding, _lock) = hold_directory(&dir)?;
        let Some(before) = read_archive(&dir)? else {
            continue;
        };
        let mut archive = before.clone();
        let state = read_state(&dir)?;
        apply_rejections(&mut archive, &state);
        for f in &mut archive.faces {
            if f.metadata.source != Source::Photo {
                f.metadata.activities.remove(coordinate);
            }
        }
        archive
            .faces
            .retain(|f| f.metadata.source == Source::Photo || !f.metadata.activities.is_empty());
        if archive != before {
            save_archive(&dir, &binding, &archive)?;
        }
    }
    Ok(0)
}

/// How one facet-day's activity coordinates change on a photo segment's
/// `Source::Photo` rows. Only coordinates naming that facet and day are
/// touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhotoFacetCoordinates {
    /// Exactly these: every other coordinate of the facet-day is removed.
    Replace(BTreeSet<String>),
    /// The facet-day's file has unreadable lines. `coordinates` are added; of
    /// the coordinates already present, only those in `removable` (the ones
    /// the readable rows account for) are removed when not in `coordinates`.
    Readable {
        coordinates: BTreeSet<String>,
        removable: BTreeSet<String>,
    },
}

/// Photo segment (relative path) -> `(facet, day)` -> how that facet-day's
/// coordinates change.
pub type PhotoFacetUpdates = std::collections::BTreeMap<
    String,
    std::collections::BTreeMap<(String, String), PhotoFacetCoordinates>,
>;

fn next_photo_coordinates(
    current: &BTreeSet<String>,
    by_facet_day: &std::collections::BTreeMap<(String, String), PhotoFacetCoordinates>,
) -> BTreeSet<String> {
    let any_replace = by_facet_day
        .values()
        .any(|change| matches!(change, PhotoFacetCoordinates::Replace(_)));
    let mut next: BTreeSet<String> = current
        .iter()
        .filter(|coord| {
            let Ok([facet, day, _]) = serde_json::from_str::<[String; 3]>(coord) else {
                return !any_replace;
            };
            match by_facet_day.get(&(facet, day)) {
                None => true,
                Some(PhotoFacetCoordinates::Replace(_)) => false,
                Some(PhotoFacetCoordinates::Readable {
                    coordinates,
                    removable,
                }) => coordinates.contains(*coord) || !removable.contains(*coord),
            }
        })
        .cloned()
        .collect();
    for change in by_facet_day.values() {
        let (PhotoFacetCoordinates::Replace(coordinates)
        | PhotoFacetCoordinates::Readable { coordinates, .. }) = change;
        next.extend(coordinates.iter().cloned());
    }
    next
}

/// Sync settled facet activity coordinates onto `Source::Photo` rows, for any
/// number of facet-days and photo segments, in one pass over archive-holding
/// entities: each archive is read once and written at most once. Facet-days
/// not named for a segment keep their coordinates. An archive that cannot be read
/// is skipped with a warning; these coordinates are derived, and the other
/// holders still get theirs.
pub fn sync_photo_face_activities(journal: &Path, updates: &PhotoFacetUpdates) -> Result<usize> {
    if updates.is_empty() {
        return Ok(0);
    }
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    let mut updated = 0;
    for folder in archive_entity_folders(journal)? {
        let dir = journal.join("entities").join(&folder);
        if !solstone_core_journal_io::path_lexists(&dir.join(ARCHIVE)).map_err(err)? {
            continue;
        }
        let (binding, _lock) = hold_directory(&dir)?;
        let mut archive = match read_archive(&dir) {
            Ok(Some(archive)) => archive,
            Ok(None) => continue,
            Err(error) => {
                log::warn!(
                    "photo face facet sync skipped an unreadable archive in {folder}: {error}"
                );
                continue;
            }
        };
        let mut changed = false;
        for face in &mut archive.faces {
            if face.metadata.source != Source::Photo {
                continue;
            }
            let Some(by_facet_day) = segment_relative(&face.metadata.key)
                .ok()
                .and_then(|rel| updates.get(&rel))
            else {
                continue;
            };
            let next = next_photo_coordinates(&face.metadata.activities, by_facet_day);
            if face.metadata.activities != next {
                face.metadata.activities = next;
                changed = true;
                updated += 1;
            }
        }
        if changed {
            save_archive(&dir, &binding, &archive)?;
        }
    }
    Ok(updated)
}

/// Photo segments present on `Source::Photo` rows across faceprint archives,
/// grouped by day, plus any `(facet, day)` pairs currently referenced on those
/// rows so maintenance can repair or clear stale facet coordinates.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PhotoArchiveTargets {
    pub segments_by_day: std::collections::BTreeMap<String, BTreeSet<String>>,
    pub referenced_facet_days: std::collections::BTreeMap<(String, String), BTreeSet<String>>,
}

/// Discover `Source::Photo` segments and referenced `(facet, day)` coordinates
/// across archive-holding entities, one person at a time.
pub fn photo_archive_targets(journal: &Path) -> Result<PhotoArchiveTargets> {
    let mut targets = PhotoArchiveTargets::default();
    let mut turn = ReconcileYield::default();
    for folder in archive_entity_folders(journal)? {
        if let Some(archive) = load_in_dir(journal, &folder)?.0 {
            for face in archive.faces {
                if face.metadata.source != Source::Photo {
                    continue;
                }
                let Ok(seg_rel) = segment_relative(&face.metadata.key) else {
                    continue;
                };
                targets
                    .segments_by_day
                    .entry(face.metadata.key.day.clone())
                    .or_default()
                    .insert(seg_rel.clone());
                for coord in &face.metadata.activities {
                    if let Ok([facet, coord_day, _]) = serde_json::from_str::<[String; 3]>(coord) {
                        targets
                            .referenced_facet_days
                            .entry((facet, coord_day))
                            .or_default()
                            .insert(seg_rel.clone());
                    }
                }
            }
        }
        turn.after_unit();
    }
    Ok(targets)
}

/// Lifecycle cleanup runs even when recognition is disabled. Confirmed state
/// and its undo copy deliberately survive the removal of inferred evidence.
/// Hold before a source can move; keep through inferred-row cleanup. Recovery
/// may take ordinary source-file locks, so call before the global trash lock.
pub fn hold_source_removal(journal: &Path) -> Result<crate::EntityTrustLock> {
    let trust = crate::trust_lock::hold_entity_trust_lock_with_options(
        journal,
        accumulation::claim_options(),
    )
    .map_err(err)?;
    crate::recover_interrupted_entity_merge(journal)?;
    Ok(trust)
}

pub fn remove_segment_rows(journal: &Path, relative: &str) -> Result<usize> {
    remove_source_rows(journal, relative, false)
}

/// Undo only photo-origin inferred rows left by an interrupted still publication.
pub fn remove_photo_rows(journal: &Path, relative: &str) -> Result<usize> {
    remove_source_rows(journal, relative, true)
}

fn remove_source_rows(journal: &Path, relative: &str, photo_only: bool) -> Result<usize> {
    // Lifecycle callers already fenced merges before moving the source. Never
    // recover a merge or wait for trust while holding the global trash lock.
    let _trust = crate::trust_lock::hold_entity_trust_lock_with_options(
        journal,
        accumulation::claim_options(),
    )
    .map_err(err)?;
    let mut removed = 0;
    for folder in archive_entity_folders(journal)? {
        let dir = journal.join("entities").join(folder);
        if !solstone_core_journal_io::path_lexists(&dir.join(ARCHIVE)).map_err(err)? {
            continue;
        }
        let (binding, _lock) = hold_directory(&dir)?;
        if let Some(mut archive) = read_archive(&dir)? {
            let before = archive.faces.len();
            archive.faces.retain(|f| {
                (photo_only && f.metadata.source != Source::Photo)
                    || segment_relative(&f.metadata.key).is_ok_and(|p| p != relative)
            });
            removed += before - archive.faces.len();
            if archive.faces.len() != before {
                save_archive(&dir, &binding, &archive)?;
            }
        }
    }
    Ok(removed)
}

/// A recovered person cannot revive inferred rows from absent recordings.
/// Owner choices and their undo snapshots remain independent of source rows.
pub fn prune_unavailable_segments(journal: &Path, entity: &str) -> Result<usize> {
    let _trust = crate::hold_entity_trust_lock(journal).map_err(err)?;
    let dir = entity_directory(journal, entity)?;
    if !solstone_core_journal_io::path_lexists(&dir.join(ARCHIVE)).map_err(err)? {
        return Ok(0);
    }
    let (binding, _lock) = hold_directory(&dir)?;
    let Some(mut archive) = read_archive(&dir)? else {
        return Ok(0);
    };
    let mut live = std::collections::BTreeMap::new();
    for face in &archive.faces {
        let rel = segment_relative(&face.metadata.key)?;
        if let std::collections::btree_map::Entry::Vacant(entry) = live.entry(rel) {
            let segment = contained_path(journal, entry.key()).map_err(err)?;
            let present = segment.is_dir()
                && solstone_core_segment::owner_deletion_state(&segment).map_err(err)?
                    == solstone_core_segment::OwnerDeletionState::Live;
            entry.insert(present);
        }
    }
    let before = archive.faces.len();
    archive.faces.retain(|f| {
        segment_relative(&f.metadata.key).is_ok_and(|rel| live.get(&rel) == Some(&true))
    });
    let removed = before - archive.faces.len();
    if removed > 0 {
        save_archive(&dir, &binding, &archive)?;
    }
    Ok(removed)
}

/// Referenced activity coordinates, discovered one person at a time. These are
/// hints only: callers must reread current activity authority before removal.
pub fn activity_coordinates(journal: &Path) -> Result<BTreeSet<String>> {
    let mut coordinates = BTreeSet::new();
    let mut turn = ReconcileYield::default();
    for folder in archive_entity_folders(journal)? {
        if let Some(archive) = load_in_dir(journal, &folder)?.0 {
            for face in archive.faces {
                coordinates.extend(face.metadata.activities);
            }
        }
        turn.after_unit();
    }
    Ok(coordinates)
}

pub(crate) fn preflight_merge(journal: &Path, source: &str, target: &str) -> Result<()> {
    let (a, sa) = load(journal, source)?;
    let (b, sb) = load(journal, target)?;
    let encoders: Vec<_> = a
        .iter()
        .chain(b.iter())
        .map(|a| &a.envelope.encoder)
        .chain(
            sa.decision
                .photo
                .iter()
                .chain(sb.decision.photo.iter())
                .map(|p| &p.encoder),
        )
        .collect();
    if encoders.windows(2).any(|e| e[0] != e[1]) {
        return Err("face encoder mismatch during merge".into());
    }
    Ok(())
}
pub(crate) fn merge(journal: &Path, source: &str, target: &str) -> Result<()> {
    preflight_merge(journal, source, target)?;
    let (a, sa) = load(journal, source)?;
    let (b, mut sb) = load(journal, target)?;
    if a.is_none() && b.is_none() && sa == FacesState::default() && sb == FacesState::default() {
        return Ok(());
    }
    let dir = entity_directory(journal, target)?;
    let (binding, _lock) = hold_directory(&dir)?;
    if let Some(a) = a {
        let mut b = b.unwrap_or_else(|| Archive::empty(a.envelope.encoder.clone()));
        for f in a.faces {
            if let Some(old) = b
                .faces
                .iter_mut()
                .find(|g| g.metadata.key == f.metadata.key)
            {
                old.metadata.rejected |= f.metadata.rejected;
                old.metadata.activities.extend(f.metadata.activities);
            } else {
                b.faces.push(f);
            }
        }
        for face in b.faces.iter().filter(|f| f.metadata.rejected) {
            sb.decision
                .rejections
                .push((face.metadata.key.clone(), true));
        }
        save_archive(&dir, &binding, &b)?;
    }
    if sb.decision.photo.is_none() {
        sb.decision.photo = sa.decision.photo;
    }
    sb.decision
        .rejections
        .extend(sa.decision.rejections.into_iter().filter(|(_, v)| *v));
    // "None of these" carries over: the looks either side dismissed stay
    // dismissed, and the survivor's own time stands. A photo ends it, as
    // choosing one does.
    if sb.decision.dismissed_at.is_none() {
        sb.decision.dismissed_at = sa.decision.dismissed_at;
    }
    sb.decision
        .dismissed_looks
        .extend(sa.decision.dismissed_looks);
    if sb.decision.photo.is_some() {
        sb.decision.dismissed_at = None;
    }
    sb.last = None; // a merge is permanent; old undo cannot restore pre-merge state.
    if sb != FacesState::default() {
        save_state(&dir, &binding, &sb)?;
    }
    if let Some(photo) = &sb.decision.photo {
        publish(&dir, &binding, PHOTO, &photo.jpeg)?;
    }
    Ok(())
}
