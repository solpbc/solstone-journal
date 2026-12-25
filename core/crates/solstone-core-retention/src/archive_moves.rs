// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which id an upload has now. Taking one erased file out of an upload gives
//! the upload another id, and the day ledgers keep the one it was recorded by.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Media archives a backup erase rewrote: each archive's first id, as the
/// ledger's witnesses name it, to the id it has now. Beside the day ledgers and
/// backed up with them; a `.json`, so the ledger listing passes over it.
const MOVES_FILE: &str = "health/offload/archive-moves.json";

/// The archive moves recorded so far.
pub fn archive_moves(journal: &Path) -> BTreeMap<String, String> {
    fs::read(journal.join(MOVES_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .and_then(|value| value.get("moves").cloned())
        .and_then(|moves| serde_json::from_value(moves).ok())
        .unwrap_or_default()
}

/// Record that archives were rewritten: `original` is now `current`. Later
/// records win. Ids are full restic snapshot ids.
pub fn record_archive_moves(journal: &Path, moves: &[(String, String)]) -> Result<(), String> {
    if moves.is_empty() {
        return Ok(());
    }
    let hex = |id: &str| id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit());
    if moves.iter().any(|(from, to)| !hex(from) || !hex(to)) {
        return Err("invalid archive move".into());
    }
    // A moves file that exists and can't be read is never overwritten.
    let mut all: BTreeMap<String, String> = match fs::read(journal.join(MOVES_FILE)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Default::default(),
        Err(error) => return Err(error.to_string()),
        Ok(bytes) => serde_json::from_slice::<serde_json::Value>(&bytes)
            .ok()
            .and_then(|value| value.get("moves").cloned())
            .and_then(|moves| serde_json::from_value(moves).ok())
            .ok_or_else(|| "archive moves unreadable".to_owned())?,
    };
    for (original, current) in moves {
        all.insert(original.clone(), current.clone());
    }
    fs::create_dir_all(journal.join("health/offload")).map_err(|error| error.to_string())?;
    let bytes = serde_json::to_vec_pretty(&serde_json::json!({"schema": 1, "moves": all}))
        .map_err(|error| error.to_string())?;
    solstone_core_journal_io::atomic::atomic_replace(
        journal.join(MOVES_FILE),
        &bytes,
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|error| error.to_string())
}

/// A witness's archive as it is now: the id a backup erase moved it to, found
/// by the original id, or by a prefix of it for a witness that names a short
/// one.
pub(crate) fn moved(moves: &BTreeMap<String, String>, id: &str) -> Option<String> {
    if id.len() < 8 {
        return None;
    }
    moves.get(id).cloned().or_else(|| {
        let mut found = moves
            .iter()
            .filter(|(original, _)| original.starts_with(id));
        match (found.next(), found.next()) {
            (Some((_, current)), None) => Some(current.clone()),
            _ => None,
        }
    })
}

/// The id restic knows a media archive by now: the one a backup erase moved
/// it to, or the id the ledger recorded. Witnesses keep the recorded id
/// everywhere else; only a call that hands the id to restic translates it.
pub fn current_archive_id(journal: &Path, recorded: &str) -> String {
    moved(&archive_moves(journal), recorded).unwrap_or_else(|| recorded.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_witness_id_moves_only_when_one_original_starts_with_it() {
        let mut moves = BTreeMap::new();
        moves.insert(format!("ab{}", "0".repeat(62)), "1".repeat(64));
        assert_eq!(moved(&moves, "ab000000"), Some("1".repeat(64)));
        moves.insert(format!("ab{}", "f".repeat(62)), "2".repeat(64));
        assert_eq!(moved(&moves, "ab"), None, "too short");
        assert_eq!(moved(&moves, "ab000000"), Some("1".repeat(64)));
        assert_eq!(moved(&moves, "abab"), None);
    }
}
