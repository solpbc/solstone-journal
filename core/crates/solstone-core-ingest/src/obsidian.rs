// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Turning note changes from a vault into a memory.
//!
//! The journal keeps each note's latest text so it can work out what changed.
//! That text lives in `config/obsidian-vaults/<vault id>/` and is never a
//! memory, never searched and never shown. An upload's lines are applied in
//! time order against it, and what they amount to becomes one transcript for
//! the window. The state is committed only after that transcript is durable:
//! a crash between the two recomputes the same bytes, and a resend, or a
//! second device reporting what the journal already has, changes nothing.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use axum::Json;
use axum::extract::{Extension, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_format::obsidian::{Change, NoteChange};
use solstone_core_format::stored_markdown::{Document, Message};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};
use solstone_core_sol_link::client_description_store::read_descriptions;
use solstone_core_sol_link::current_display_label;
use solstone_core_sol_link::source_declarations;
use solstone_core_time::{Precision, zoned_rfc3339};

use crate::note_changes::{
    NoteChanges, NoteKey, NoteState, Renamed, StoredRename, remember_renames,
};
use crate::router::{IngestState, refusal};
use crate::validation::{validate_access, validate_protocol};

const STATE_DIR: &str = "config/obsidian-vaults";

const PRIVATE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct VaultState {
    vault: String,
    #[serde(default)]
    devices: BTreeMap<String, String>,
    #[serde(default)]
    renames: Vec<StoredRename>,
}

fn digest(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

fn vault_dir(journal: &Path, vault: &str) -> PathBuf {
    journal.join(STATE_DIR).join(&digest(vault)[..32])
}

fn note_file(journal: &Path, vault: &str, path: &str) -> PathBuf {
    let id = digest(path);
    vault_dir(journal, vault)
        .join("notes")
        .join(&id[..2])
        .join(format!("{id}.json"))
}

fn read_note(journal: &Path, vault: &str, path: &str) -> Result<Option<NoteState>, String> {
    read_json(&note_file(journal, vault, path))
}

fn read_vault(journal: &Path, vault: &str) -> Result<VaultState, String> {
    Ok(
        read_json(&vault_dir(journal, vault).join("vault.json"))?.unwrap_or_else(|| VaultState {
            vault: vault.to_owned(),
            ..VaultState::default()
        }),
    )
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Option<T>, String> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| format!("{}: {error}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    atomic_replace(path, &bytes, PRIVATE).map_err(|error| format!("{}: {error}", path.display()))
}

/// What an upload amounts to, ready to commit once its memory is durable.
pub(crate) struct Prepared {
    /// The window's memory, or `None` when the upload changes nothing.
    pub(crate) transcript: Option<Document>,
    notes: HashMap<NoteKey, Option<NoteState>>,
    renames: BTreeMap<String, Vec<StoredRename>>,
    vaults: BTreeMap<String, VaultUpdate>,
}

struct VaultUpdate {
    last_synced_at: String,
    last_synced_ms: i64,
}

/// Apply an upload's lines against the journal's state, writing nothing.
pub(crate) fn prepare(journal: &Path, mut lines: Vec<NoteChange>) -> Result<Prepared, String> {
    // The sort is stable, so lines at one moment keep the file's order.
    lines.sort_by_key(NoteChange::changed_at_ms);
    let mut changes = NoteChanges::new(|vault, path| read_note(journal, vault, path));
    let mut vaults: BTreeMap<String, VaultUpdate> = BTreeMap::new();

    for line in lines {
        let changed_at_ms = line.changed_at_ms();
        let observed_ms = line.observed_at.timestamp().as_millisecond();
        let observed_at = || zoned_rfc3339(&line.observed_at, Precision::AutoSi, false);
        let update = vaults
            .entry(line.vault.clone())
            .or_insert_with(|| VaultUpdate {
                last_synced_at: observed_at(),
                last_synced_ms: observed_ms,
            });
        if observed_ms > update.last_synced_ms {
            update.last_synced_ms = observed_ms;
            update.last_synced_at = observed_at();
        }
        let note = NoteState {
            path: line.path,
            text: line.text.unwrap_or_default(),
            content_hash: line.content_hash.unwrap_or_default(),
            changed_at_ms,
        };
        match line.change {
            Change::Removed => changes.removed(&line.vault, &note.path, changed_at_ms)?,
            Change::Changed => {
                changes.written(&line.vault, note)?;
            }
            Change::Renamed => {
                let previous = line.previous_path.unwrap_or_default();
                // A second device reporting a rename the journal already has
                // changes nothing.
                if let Renamed::NotHeld(note) = changes.renamed(&line.vault, &previous, note)? {
                    changes.compared(&line.vault, note)?;
                }
            }
        }
    }

    let mut known: BTreeMap<&str, Vec<StoredRename>> = BTreeMap::new();
    for vault in vaults.keys() {
        known.insert(vault, read_vault(journal, vault)?.renames);
    }
    let transcript = changes.transcript(
        |vault| known.get(vault).map(Vec::as_slice).unwrap_or_default(),
        &Message::NoteRemoved,
    );
    Ok(Prepared {
        transcript,
        notes: changes.notes,
        renames: changes.renames,
        vaults,
    })
}

impl Prepared {
    /// Save what this upload left the journal knowing.
    pub(crate) fn commit(mut self, journal: &Path, cid: &str) -> Result<(), String> {
        for ((vault, path), state) in &self.notes {
            let file = note_file(journal, vault, path);
            match state {
                Some(state) => write_json(&file, state)?,
                None => match std::fs::remove_file(&file) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(format!("{}: {error}", file.display())),
                },
            }
        }
        for (vault, update) in self.vaults {
            let mut held = read_vault(journal, &vault)?;
            held.devices.insert(cid.to_owned(), update.last_synced_at);
            let renames = self.renames.remove(&vault).unwrap_or_default();
            remember_renames(&mut held.renames, renames);
            write_json(&vault_dir(journal, &vault).join("vault.json"), &held)?;
        }
        Ok(())
    }
}

/// The vaults this journal has from devices other than the caller.
pub(crate) async fn obsidian_vaults(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
) -> Response {
    let cid = match validate_access(&basis) {
        Ok(cid) => cid,
        Err((code, status, detail)) => return refusal(code, status, detail),
    };
    if let Err((code, status, detail)) = validate_protocol(&headers) {
        return refusal(code, status, detail);
    }
    spawn_blocking_response(
        OwnerReadRole::DeviceIngestSegments,
        move || match listed_vaults(&state.journal_root, &cid) {
            Ok(vaults) => Json(json!({ "vaults": vaults })).into_response(),
            Err(error) => {
                log::warn!("obsidian vault list unreadable: {error}");
                refusal(
                    crate::model::ReasonCode::JournalReadFailed,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cannot read the vault list",
                )
            }
        },
    )
    .await
}

fn listed_vaults(journal: &Path, cid: &str) -> Result<Vec<Value>, String> {
    let authorized =
        crate::known_sources::authorized(journal).map_err(|_| "cannot read paired devices")?;
    let descriptions = read_descriptions(journal).map_err(|_| "cannot read device descriptions")?;
    let declarations =
        source_declarations::read(journal).map_err(|_| "cannot read source declarations")?;
    let mut listed = Vec::new();
    let vaults = synced_vaults(journal)?;
    for device in authorized {
        let other = &device.fingerprint;
        if other == cid {
            continue;
        }
        let label = current_display_label(&device, descriptions.get(other));
        if let Some(rows) = vaults.get(other) {
            for (vault, stamp) in rows {
                if declarations.get(other).is_some_and(|decl| {
                    !decl.sources.iter().any(|s| {
                        s.source == "obsidian" && s.detail.as_ref().is_none_or(|d| d == vault)
                    })
                }) {
                    continue;
                }
                listed.push(json!({"vault":vault,"device":label,"last_synced_at":stamp}));
            }
        }
    }
    listed.sort_by_key(|v| v["vault"].as_str().map(str::to_owned));
    Ok(listed)
}

pub(crate) fn synced_vaults(
    journal: &Path,
) -> Result<BTreeMap<String, BTreeMap<String, String>>, String> {
    let root = journal.join(STATE_DIR);
    let entries = match std::fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(error.to_string()),
    };
    let mut vaults = BTreeMap::<String, BTreeMap<String, String>>::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let Some(held) = read_json::<VaultState>(&entry.path().join("vault.json"))? else {
            continue;
        };
        for (device, last_synced_at) in &held.devices {
            if last_synced_at.parse::<jiff::Timestamp>().is_ok() {
                vaults
                    .entry(device.clone())
                    .or_default()
                    .insert(held.vault.clone(), last_synced_at.clone());
            }
        }
    }
    Ok(vaults)
}

#[cfg(test)]
#[path = "obsidian_tests.rs"]
mod tests;
