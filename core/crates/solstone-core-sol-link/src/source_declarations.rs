// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Full snapshots published by paired devices. The authorization ledger lock
//! serializes declaration changes with unpair and certificate replacement.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::client_description_store::read_descriptions;
use crate::ledger::{AuthorizedClientsRead, parse_rfc3339_utc, read_authorized_clients};
use serde::{Deserialize, Serialize};
use solstone_core_journal_io::{JsonWriteOptions, LockOptions, hold_lock, write_json};

const FILE: &str = "link/source-declarations.json";
pub const MAX_ENTRIES: usize = 64;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    On,
    Paused,
    NeedsAttention,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub source: String,
    pub state: State,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Declaration {
    pub sources: Vec<Source>,
    pub declared_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_declared_at: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub omitted_at: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub omitted_at_overflow: bool,
}

/// Maps a device-ledger ingest `source` key to the client declaration keys
/// that cover it in `link/source-declarations.json`.
///
/// Unmapped keys (including `"share"` and unrecognized future keys) return
/// `None` so callers fail closed.
#[must_use]
pub fn declaration_keys_for_ingest_source(source: &str) -> Option<&'static [&'static str]> {
    match source {
        "" => Some(&["screen", "audio"]),
        "mobile" | "mobile-segment" => Some(&["audio", "screen", "location", "camera"]),
        "browser" | "browsers" | "safari" => Some(&["browsers", "browser", "safari"]),
        "tmux" | "terminal" => Some(&["terminal", "tmux"]),
        "watch-audio" | "watch" => Some(&["watch", "watch-audio"]),
        "folder" | "folders" => Some(&["folder", "folders"]),
        // Watched-folder photos also ingest under `source: "photos"`, while
        // desktop folder clients declare `"folder"`, not `"photos"`.
        "photos" => Some(&["photos", "folder", "folders"]),
        "codex" => Some(&["codex"]),
        "claude_code" => Some(&["claude_code"]),
        "obsidian" => Some(&["obsidian"]),
        "screenshots" => Some(&["screenshots"]),
        "calendar" => Some(&["calendar"]),
        "audio" => Some(&["audio"]),
        "screen" => Some(&["screen"]),
        "location" => Some(&["location"]),
        "camera" => Some(&["camera"]),
        _ => None,
    }
}

#[derive(Debug)]
pub enum DeclarationError {
    Invalid(&'static str),
    Revoked,
    Unavailable,
}

pub fn validate(mut sources: Vec<Source>) -> Result<Vec<Source>, DeclarationError> {
    use DeclarationError::Invalid;
    if sources.len() > MAX_ENTRIES {
        return Err(Invalid("Send at most 64 sources."));
    }
    let mut seen = BTreeSet::new();
    for entry in &sources {
        let key = entry.source.as_bytes();
        if key.len() > 48
            || !key.first().is_some_and(u8::is_ascii_lowercase)
            || !key
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_' || *b == b'-')
        {
            return Err(Invalid(
                "Use a lowercase source identifier of 1 to 48 ASCII letters, digits, underscores or hyphens, starting with a letter.",
            ));
        }
        if let Some(detail) = &entry.detail
            && (detail.trim().is_empty()
                || detail.len() > 256
                || detail.chars().any(char::is_control))
        {
            return Err(Invalid(
                "Use a nonblank detail of at most 256 UTF-8 bytes without control characters.",
            ));
        }
        if !seen.insert((&entry.source, &entry.detail)) {
            return Err(Invalid("Send each source and detail combination once."));
        }
    }
    sources.sort_by(|a, b| (&a.source, &a.detail).cmp(&(&b.source, &b.detail)));
    Ok(sources)
}

pub fn read(root: &Path) -> Result<BTreeMap<String, Declaration>, DeclarationError> {
    match fs::read(root.join(FILE)) {
        // A malformed snapshot is regenerable on reconnect. I/O failures
        // must not cause one writer to overwrite another device's snapshot.
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(_) => Err(DeclarationError::Unavailable),
    }
}

fn write(root: &Path, rows: &BTreeMap<String, Declaration>) -> Result<(), DeclarationError> {
    write_json(
        root.join(FILE),
        rows,
        JsonWriteOptions {
            mode: Some(0o600),
            ..Default::default()
        },
    )
    .map_err(|_| DeclarationError::Unavailable)
}

// Called while holding the same authorization lock as replace.
pub(crate) fn remove_locked(root: &Path, cid: &str) -> Result<(), DeclarationError> {
    remove_from(root, cid, read(root)?)
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub(crate) fn retire_locked(root: &Path, cid: &str) -> Result<(), DeclarationError> {
    let rows = match fs::read(root.join(FILE)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| DeclarationError::Unavailable)?,
        Err(error)
            if error.kind() == ErrorKind::NotFound
                && fs::symlink_metadata(root.join(FILE))
                    .is_err_and(|e| e.kind() == ErrorKind::NotFound) =>
        {
            return Ok(());
        }
        Err(_) => return Err(DeclarationError::Unavailable),
    };
    remove_from(root, cid, rows)
}

fn remove_from(
    root: &Path,
    cid: &str,
    mut rows: BTreeMap<String, Declaration>,
) -> Result<(), DeclarationError> {
    if rows.remove(cid).is_some() {
        write(root, &rows)?;
    }
    Ok(())
}

pub fn replace(
    root: &Path,
    cid: &str,
    sources: Vec<Source>,
    now: String,
) -> Result<(), DeclarationError> {
    let sources = validate(sources)?;
    let auth = root.join("link/authorized_clients.json");
    let _guard = hold_lock(
        &auth,
        LockOptions {
            mode: Some(0o600),
            ..Default::default()
        },
    )
    .map_err(|_| DeclarationError::Unavailable)?;
    read_descriptions(root).map_err(|_| DeclarationError::Unavailable)?;
    match read_authorized_clients(&auth) {
        AuthorizedClientsRead::Present(entries) if entries.iter().any(|e| e.fingerprint == cid) => {
        }
        AuthorizedClientsRead::Present(_) | AuthorizedClientsRead::Missing => {
            return Err(DeclarationError::Revoked);
        }
        _ => return Err(DeclarationError::Unavailable),
    }
    let mut rows = read(root)?;
    if rows.get(cid).is_some_and(|row| row.sources == sources) {
        return Ok(());
    }
    let (first_declared_at, omitted_at, omitted_at_overflow) = match rows.get(cid) {
        None => (Some(now.clone()), BTreeMap::new(), false),
        Some(old) => {
            let baseline = old
                .first_declared_at
                .clone()
                .unwrap_or_else(|| old.declared_at.clone());
            let first = match (parse_rfc3339_utc(&baseline), parse_rfc3339_utc(&now)) {
                (Some(base_ts), Some(now_ts)) if now_ts < base_ts => Some(now.clone()),
                _ => Some(baseline),
            };
            let mut omitted = old.omitted_at.clone();
            let mut overflow = old.omitted_at_overflow;
            let old_keys: BTreeSet<&str> = old.sources.iter().map(|s| s.source.as_str()).collect();
            let new_keys: BTreeSet<&str> = sources.iter().map(|s| s.source.as_str()).collect();
            for key in &new_keys {
                omitted.remove(*key);
            }
            let now_is_valid = parse_rfc3339_utc(&now).is_some();
            for key in &old_keys {
                if !new_keys.contains(key) {
                    if now_is_valid {
                        omitted.insert((*key).to_owned(), now.clone());
                    } else {
                        omitted.remove(*key);
                        overflow = true;
                    }
                }
            }
            while omitted.len() > MAX_ENTRIES {
                overflow = true;
                let Some(evict_key) = omitted
                    .iter()
                    .filter_map(|(key, stamp)| parse_rfc3339_utc(stamp).map(|ts| (ts, key)))
                    .min_by(|(ts_a, key_a), (ts_b, key_b)| {
                        ts_a.cmp(ts_b).then_with(|| key_a.cmp(key_b))
                    })
                    .map(|(_, key)| key.clone())
                else {
                    break;
                };
                omitted.remove(&evict_key);
            }
            (first, omitted, overflow)
        }
    };
    rows.insert(
        cid.to_owned(),
        Declaration {
            sources,
            declared_at: now,
            first_declared_at,
            omitted_at,
            omitted_at_overflow,
        },
    );
    write(root, &rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(key: &str, detail: Option<&str>) -> Source {
        Source {
            source: key.into(),
            detail: detail.map(str::to_owned),
            state: State::On,
        }
    }

    #[test]
    fn declaration_keys_allow_future_sources_and_distinct_vaults() {
        let a = row("obsidian", Some("A"));
        let b = row("obsidian", Some("B"));
        let future = row("next_source-2", None);
        assert_eq!(
            validate(vec![b.clone(), future.clone(), a.clone()]).unwrap(),
            vec![future, a.clone(), b]
        );
        assert!(validate(vec![a.clone(), a]).is_err());
        assert!(validate(vec![]).unwrap().is_empty());
    }

    #[test]
    fn invalid_identifiers_and_details_are_rejected_as_a_unit() {
        for key in ["", "1source", "Upper", "a b", "日"] {
            assert!(validate(vec![row("calendar", None), row(key, None)]).is_err());
        }
        for detail in [" ", "a\nb", &"é".repeat(129)] {
            assert!(validate(vec![row("obsidian", Some(detail))]).is_err());
        }
        assert!(validate(vec![row("obsidian", None); 65]).is_err());
    }

    fn setup_journal(cid: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let mut ledger = crate::ledger::AuthorizationLedger::new(dir.path());
        ledger
            .add(crate::ledger::ClientEntry::new(
                cid,
                "workstation",
                "2026-06-01T00:00:00Z",
                "instance",
                crate::ledger::ClientRole::Roleless,
            ))
            .unwrap();
        dir
    }

    #[test]
    fn replace_tracks_omitted_at_lifecycle_and_partial_multi_instance_drops() {
        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let dir = setup_journal(cid);

        replace(
            dir.path(),
            cid,
            vec![
                row("screen", None),
                row("folder", Some("a")),
                row("folder", Some("b")),
            ],
            "2026-06-01T00:01:00Z".to_owned(),
        )
        .unwrap();
        let initial = read(dir.path()).unwrap();
        assert_eq!(
            initial[cid].first_declared_at.as_deref(),
            Some("2026-06-01T00:01:00Z")
        );
        assert!(initial[cid].omitted_at.is_empty());

        // Equal sources remain a no-op.
        replace(
            dir.path(),
            cid,
            vec![
                row("screen", None),
                row("folder", Some("a")),
                row("folder", Some("b")),
            ],
            "2026-06-01T00:02:00Z".to_owned(),
        )
        .unwrap();
        assert_eq!(
            read(dir.path()).unwrap()[cid].declared_at,
            "2026-06-01T00:01:00Z"
        );

        // Dropping one of two folders leaves "folder" out of omitted_at; dropping screen adds it.
        replace(
            dir.path(),
            cid,
            vec![row("folder", Some("b"))],
            "2026-06-01T00:03:00Z".to_owned(),
        )
        .unwrap();
        let after_partial = read(dir.path()).unwrap();
        assert_eq!(
            after_partial[cid]
                .omitted_at
                .get("screen")
                .map(String::as_str),
            Some("2026-06-01T00:03:00Z")
        );
        assert!(!after_partial[cid].omitted_at.contains_key("folder"));

        // Re-declaring screen removes it from omitted_at; dropping the last folder records folder.
        replace(
            dir.path(),
            cid,
            vec![row("screen", None)],
            "2026-06-01T00:04:00Z".to_owned(),
        )
        .unwrap();
        let after_redeclare = read(dir.path()).unwrap();
        assert!(!after_redeclare[cid].omitted_at.contains_key("screen"));
        assert_eq!(
            after_redeclare[cid]
                .omitted_at
                .get("folder")
                .map(String::as_str),
            Some("2026-06-01T00:04:00Z")
        );

        // Omitting screen again records the newer timestamp; folder keeps its original omission time.
        replace(dir.path(), cid, vec![], "2026-06-01T00:05:00Z".to_owned()).unwrap();
        let after_second_omit = read(dir.path()).unwrap();
        assert_eq!(
            after_second_omit[cid]
                .omitted_at
                .get("screen")
                .map(String::as_str),
            Some("2026-06-01T00:05:00Z")
        );
        assert_eq!(
            after_second_omit[cid]
                .omitted_at
                .get("folder")
                .map(String::as_str),
            Some("2026-06-01T00:04:00Z")
        );
    }

    #[test]
    fn replace_backfills_legacy_baseline_clamps_backward_clock_and_caps_overflow_fail_closed() {
        let cid = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let dir = setup_journal(cid);

        // Legacy on-disk declaration with no first_declared_at/omitted_at, plus a hand-corrupted entry.
        fs::write(
            dir.path().join(FILE),
            serde_json::json!({
                cid: {
                    "sources": [{"source": "obsidian", "state": "on", "detail": null}],
                    "declared_at": "2026-06-01T00:10:00Z",
                    "omitted_at": {"screen": "not-a-timestamp"}
                }
            })
            .to_string(),
        )
        .unwrap();

        // Backward clock step clamps first_declared_at to T5.
        replace(
            dir.path(),
            cid,
            vec![Source {
                source: "obsidian".into(),
                detail: None,
                state: State::Paused,
            }],
            "2026-06-01T00:05:00Z".to_owned(),
        )
        .unwrap();
        let clamped = read(dir.path()).unwrap();
        assert_eq!(
            clamped[cid].first_declared_at.as_deref(),
            Some("2026-06-01T00:05:00Z")
        );

        // Cycling >64 distinct source names caps omitted_at at MAX_ENTRIES, sets omitted_at_overflow,
        // and never evicts the unparseable "screen" entry.
        for idx in 0..70u32 {
            let name = format!("src-{idx:02}");
            let t_add = format!("2026-06-01T01:{:02}:00Z", idx % 60);
            let t_del = format!("2026-06-01T02:{:02}:00Z", idx % 60);
            replace(dir.path(), cid, vec![row(&name, None)], t_add).unwrap();
            replace(dir.path(), cid, vec![], t_del).unwrap();
        }
        let capped = read(dir.path()).unwrap();
        assert!(capped[cid].omitted_at.len() <= MAX_ENTRIES);
        assert!(capped[cid].omitted_at_overflow);
        assert_eq!(
            capped[cid].omitted_at.get("screen").map(String::as_str),
            Some("not-a-timestamp")
        );

        // Passing an unparseable `now` sets omitted_at_overflow instead of inserting an unparseable key.
        replace(
            dir.path(),
            cid,
            vec![row("calendar", None)],
            "2026-06-01T03:00:00Z".to_owned(),
        )
        .unwrap();
        replace(dir.path(), cid, vec![], "not-utc".to_owned()).unwrap();
        let after_bad_now = read(dir.path()).unwrap();
        assert!(after_bad_now[cid].omitted_at.len() <= MAX_ENTRIES);
        assert!(after_bad_now[cid].omitted_at_overflow);
        assert!(!after_bad_now[cid].omitted_at.contains_key("calendar"));
    }
}
