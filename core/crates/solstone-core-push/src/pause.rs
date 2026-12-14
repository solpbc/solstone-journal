// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-pairing pause beside the push registry.
//!
//! The registry file cannot grow a field: an older binary refuses unknown
//! keys. This sibling is keyed by the ledger fingerprint. A missing file
//! pauses nobody. A file that cannot be parsed pauses every send.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use axum::Json;
use axum::body::to_bytes;
use axum::extract::{Extension, Request};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_journal_io::{JsonWriteOptions, LockOptions, hold_lock, write_json};
use solstone_core_sol_link::ledger::{AuthorizedClientsRead, ClientEntry, read_authorized_clients};

use crate::history::notifications_lock_path;
use crate::store::{PushRegistry, StoredDevice};

const OWNER_ONLY_MODE: u32 = 0o600;
const BODY_LIMIT: usize = 4096;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct PauseFile {
    version: u8,
    entries: Vec<PauseEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct PauseEntry {
    handle: String,
    fingerprint: String,
    paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    floor: Option<PauseFloor>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    withheld: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct PauseFloor {
    generation: String,
    revision: u64,
}

#[derive(Debug)]
enum PauseLoad {
    Ready(PauseFile),
    Missing,
    Damaged,
}

struct HistorySample {
    floor: Option<PauseFloor>,
    pending_ids: Vec<String>,
}

enum PostOutcome {
    Responded(Response),
    NeedsResumeSample,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PauseBody {
    handle: String,
    paused: bool,
}

struct Listed {
    fingerprint: String,
    label: String,
    registered_at: String,
    comparison: String,
}

pub(crate) fn paused_fingerprints(journal: &Path) -> Result<HashSet<String>, ()> {
    match load(journal) {
        PauseLoad::Missing => Ok(HashSet::new()),
        PauseLoad::Damaged => Err(()),
        PauseLoad::Ready(file) => Ok(file
            .entries
            .into_iter()
            .filter(|entry| entry.paused)
            .map(|entry| entry.fingerprint)
            .collect()),
    }
}

pub(crate) fn filter_committed(
    journal: &Path,
    occurrence: &str,
    hashes: Vec<String>,
) -> HashSet<String> {
    let Ok(_lock) = registry_lock(journal) else {
        return HashSet::new();
    };
    let blocked = match blocked_fingerprints_unlocked(journal, Some(occurrence)) {
        Ok(blocked) => blocked,
        Err(()) => return HashSet::new(),
    };
    if blocked.is_empty() {
        return hashes.into_iter().collect();
    }
    let Ok(devices) = read_registry(journal) else {
        return HashSet::new();
    };
    let allowed_unblocked: HashSet<String> = devices
        .iter()
        .filter(|device| !blocked.contains(device_cid(device)))
        .map(device_hash)
        .collect();
    hashes
        .into_iter()
        .filter(|hash| allowed_unblocked.contains(hash))
        .collect()
}

pub(crate) fn test_allowlist(journal: &Path) -> Option<HashSet<String>> {
    let Ok(_lock) = registry_lock(journal) else {
        return Some(HashSet::new());
    };
    let blocked = match blocked_fingerprints_unlocked(journal, None) {
        Err(()) => return Some(HashSet::new()),
        Ok(blocked) if blocked.is_empty() => return None,
        Ok(blocked) => blocked,
    };
    let Ok(devices) = read_registry(journal) else {
        return Some(HashSet::new());
    };
    Some(
        devices
            .iter()
            .filter(|device| !blocked.contains(device_cid(device)))
            .map(device_hash)
            .collect(),
    )
}

pub(crate) fn paired_registration_allowed(journal: &Path, fingerprint: &str) -> bool {
    let Ok(_lock) = registry_lock(journal) else {
        return false;
    };
    if blocked_fingerprints_unlocked(journal, None)
        .map(|blocked| blocked.contains(fingerprint))
        .unwrap_or(true)
    {
        return false;
    }
    let Ok(devices) = read_registry(journal) else {
        return false;
    };
    if devices
        .iter()
        .filter(|device| device_cid(device) == fingerprint)
        .count()
        != 1
    {
        return false;
    }
    let entries = match read_authorized_clients(&ledger_path(journal)) {
        AuthorizedClientsRead::Present(entries) => entries,
        _ => return false,
    };
    entries
        .iter()
        .filter(|entry| entry.fingerprint == fingerprint)
        .count()
        == 1
}

pub(crate) fn mask_alerts(
    journal: &Path,
    caller: Option<&str>,
    view_generation: &str,
    items: &mut [Value],
) {
    let entry = match (caller, load(journal)) {
        (_, PauseLoad::Damaged) => {
            force_alert_false(items);
            return;
        }
        (None, _) => return,
        (Some(caller), PauseLoad::Missing) => {
            let _ = caller;
            return;
        }
        (Some(caller), PauseLoad::Ready(file)) => file
            .entries
            .into_iter()
            .find(|entry| entry.fingerprint == caller),
    };
    let Some(entry) = entry else {
        return;
    };
    let floor = entry.floor.clone();
    let withheld: HashSet<String> = entry.withheld.iter().cloned().collect();
    let paused = entry.paused;
    for item in items.iter_mut() {
        let silenced = paused
            || item
                .get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| withheld.contains(id))
            || floor.as_ref().is_some_and(|floor| {
                floor.generation == view_generation
                    && item
                        .get("revision")
                        .and_then(Value::as_u64)
                        .is_some_and(|revision| revision <= floor.revision)
            });
        if silenced && let Some(alert) = item.get_mut("alert") {
            *alert = Value::Bool(false);
        }
    }
}

pub(crate) async fn list_paired(journal: &Path, basis: Option<Extension<AccessBasis>>) -> Response {
    let caller = caller_cid(basis.as_ref());
    if let Err(response) = admit(basis) {
        return *response;
    }
    let journal = journal.to_path_buf();
    tokio::task::spawn_blocking(move || list_paired_sync(&journal, caller.as_deref()))
        .await
        .unwrap_or_else(|_| unavailable())
}

fn list_paired_sync(journal: &Path, caller: Option<&str>) -> Response {
    let Ok(_lock) = registry_lock(journal) else {
        return unavailable();
    };
    let mut file = match load_unlocked(journal) {
        PauseLoad::Damaged => return unavailable(),
        PauseLoad::Missing => PauseFile {
            version: 1,
            entries: Vec::new(),
        },
        PauseLoad::Ready(file) => file,
    };
    let listed = match listed_rows(journal) {
        Ok(rows) => rows,
        Err(true) => return unavailable(),
        Err(false) => return ok_items(Vec::new()),
    };
    let mut dirty = false;
    let mut items = Vec::new();
    for row in &listed {
        let show = shows_handle(&row.comparison, &listed);
        let paused = file
            .entries
            .iter()
            .any(|entry| entry.fingerprint == row.fingerprint && entry.paused);
        let handle = if show {
            match ensure_handle(&mut file, &row.fingerprint, &mut dirty) {
                Ok(handle) => Some(handle),
                Err(()) => return unavailable(),
            }
        } else {
            None
        };
        items.push(item_json(
            handle.as_deref(),
            &row.label,
            &row.registered_at,
            show.then_some(paused),
            caller == Some(row.fingerprint.as_str()),
        ));
    }
    if dirty && save_unlocked(journal, &file).is_err() {
        return unavailable();
    }
    ok_items(items)
}

pub(crate) async fn set_paired(journal: &Path, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    let basis = parts
        .extensions
        .get::<AccessBasis>()
        .cloned()
        .map(Extension);
    let caller = caller_cid(basis.as_ref());
    if let Err(response) = admit(basis) {
        return *response;
    }
    let bytes = match to_bytes(body, BODY_LIMIT).await {
        Ok(bytes) => bytes,
        Err(_) => return invalid(),
    };
    let parsed = match serde_json::from_slice::<PauseBody>(&bytes) {
        Ok(parsed) if valid_handle(&parsed.handle) => parsed,
        _ => return invalid(),
    };
    let journal = journal.to_path_buf();
    tokio::task::spawn_blocking(move || set_paired_sync(&journal, &parsed, caller.as_deref()))
        .await
        .unwrap_or_else(|_| unavailable())
}

fn set_paired_sync(journal: &Path, parsed: &PauseBody, caller: Option<&str>) -> Response {
    let wants_resume = match load(journal) {
        PauseLoad::Damaged => return unavailable(),
        PauseLoad::Missing => false,
        PauseLoad::Ready(file) => file
            .entries
            .iter()
            .any(|entry| entry.handle == parsed.handle && entry.paused && !parsed.paused),
    };
    if !wants_resume {
        match apply_post(journal, parsed, None, caller) {
            PostOutcome::Responded(response) => return response,
            PostOutcome::NeedsResumeSample => {}
        }
    }
    let Ok(_history) = history_lock(journal) else {
        return unavailable();
    };
    let sample = history_sample(journal);
    match apply_post(journal, parsed, Some(sample), caller) {
        PostOutcome::Responded(response) => response,
        PostOutcome::NeedsResumeSample => unavailable(),
    }
}

fn apply_post(
    journal: &Path,
    parsed: &PauseBody,
    sample: Option<Result<HistorySample, ()>>,
    caller: Option<&str>,
) -> PostOutcome {
    let Ok(_lock) = registry_lock(journal) else {
        return PostOutcome::Responded(unavailable());
    };
    let mut file = match load_unlocked(journal) {
        PauseLoad::Damaged => return PostOutcome::Responded(unavailable()),
        PauseLoad::Missing => return PostOutcome::Responded(conflict()),
        PauseLoad::Ready(file) => file,
    };
    let Some(index) = file
        .entries
        .iter()
        .position(|entry| entry.handle == parsed.handle)
    else {
        return PostOutcome::Responded(conflict());
    };
    let fingerprint = file.entries[index].fingerprint.clone();
    let listed = match listed_rows(journal) {
        Ok(rows) => rows,
        Err(true) => return PostOutcome::Responded(unavailable()),
        Err(false) => return PostOutcome::Responded(conflict()),
    };
    let Some(row) = listed.iter().find(|row| row.fingerprint == fingerprint) else {
        return PostOutcome::Responded(conflict());
    };
    if !shows_handle(&row.comparison, &listed) {
        return PostOutcome::Responded(conflict());
    }
    let entry = &mut file.entries[index];
    if entry.paused == parsed.paused {
        let paused = entry.paused;
        return PostOutcome::Responded(ok_items(vec![item_json(
            Some(&parsed.handle),
            &row.label,
            &row.registered_at,
            Some(paused),
            caller == Some(row.fingerprint.as_str()),
        )]));
    }
    if parsed.paused {
        entry.paused = true;
    } else {
        let Some(sample) = sample else {
            return PostOutcome::NeedsResumeSample;
        };
        let Ok(sample) = sample else {
            return PostOutcome::Responded(unavailable());
        };
        entry.paused = false;
        entry.floor = sample.floor;
        for id in sample.pending_ids {
            if !entry.withheld.iter().any(|kept| kept == &id) {
                entry.withheld.push(id);
            }
        }
    }
    let paused = file.entries[index].paused;
    if save_unlocked(journal, &file).is_err() {
        return PostOutcome::Responded(unavailable());
    }
    PostOutcome::Responded(ok_items(vec![item_json(
        Some(&parsed.handle),
        &row.label,
        &row.registered_at,
        Some(paused),
        caller == Some(fingerprint.as_str()),
    )]))
}

fn blocked_fingerprints_unlocked(
    journal: &Path,
    occurrence: Option<&str>,
) -> Result<HashSet<String>, ()> {
    match load_unlocked(journal) {
        PauseLoad::Missing => Ok(HashSet::new()),
        PauseLoad::Damaged => Err(()),
        PauseLoad::Ready(file) => Ok(file
            .entries
            .into_iter()
            .filter(|entry| {
                entry.paused
                    || occurrence.is_some_and(|id| entry.withheld.iter().any(|kept| kept == id))
            })
            .map(|entry| entry.fingerprint)
            .collect()),
    }
}

fn is_newer_timestamp(candidate: &str, current: &str) -> bool {
    match (
        crate::store::parse_registered_at(candidate),
        crate::store::parse_registered_at(current),
    ) {
        (Some(left), Some(right)) => left > right,
        _ => candidate > current,
    }
}

fn listed_rows(journal: &Path) -> Result<Vec<Listed>, bool> {
    let devices = match read_registry(journal) {
        Ok(devices) => devices,
        Err(()) => return Err(true),
    };
    let entries = match read_authorized_clients(&ledger_path(journal)) {
        AuthorizedClientsRead::Present(entries) => entries,
        AuthorizedClientsRead::Missing => return Err(false),
        AuthorizedClientsRead::Unreadable
        | AuthorizedClientsRead::Malformed
        | AuthorizedClientsRead::DuplicateCid => return Err(true),
    };
    let mut by_cid: HashMap<String, String> = HashMap::new();
    for device in devices {
        let cid = device_cid(&device).to_owned();
        let registered_at = device_registered_at(&device).to_owned();
        by_cid
            .entry(cid)
            .and_modify(|current| {
                if is_newer_timestamp(&registered_at, current) {
                    *current = registered_at.clone();
                }
            })
            .or_insert(registered_at);
    }
    let mut rows = Vec::new();
    for (cid, registered_at) in by_cid {
        let matches: Vec<&ClientEntry> = entries
            .iter()
            .filter(|entry| entry.fingerprint == cid)
            .collect();
        if matches.len() != 1 {
            continue;
        }
        let label = matches[0].display_label();
        let comparison = label.trim().to_owned();
        rows.push(Listed {
            fingerprint: cid,
            label,
            registered_at,
            comparison,
        });
    }
    rows.sort_by(|left, right| left.fingerprint.cmp(&right.fingerprint));
    Ok(rows)
}

fn shows_handle(comparison: &str, rows: &[Listed]) -> bool {
    !comparison.is_empty()
        && rows
            .iter()
            .filter(|row| row.comparison == comparison)
            .count()
            == 1
}

fn ensure_handle(file: &mut PauseFile, fingerprint: &str, dirty: &mut bool) -> Result<String, ()> {
    if let Some(entry) = file
        .entries
        .iter()
        .find(|entry| entry.fingerprint == fingerprint)
    {
        return Ok(entry.handle.clone());
    }
    let handle = fresh_handle(&file.entries)?;
    file.entries.push(PauseEntry {
        handle: handle.clone(),
        fingerprint: fingerprint.to_owned(),
        paused: false,
        floor: None,
        withheld: Vec::new(),
    });
    *dirty = true;
    Ok(handle)
}

fn fresh_handle(entries: &[PauseEntry]) -> Result<String, ()> {
    for _ in 0..4 {
        let handle = random_hex()?;
        if !entries.iter().any(|entry| entry.handle == handle) {
            return Ok(handle);
        }
    }
    Err(())
}

fn history_sample(journal: &Path) -> Result<HistorySample, ()> {
    let path = journal.join("health/notifications.json");
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(HistorySample {
                floor: None,
                pending_ids: Vec::new(),
            });
        }
        Err(_) => return Err(()),
    };
    if bytes.is_empty() {
        return Err(());
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| ())?;
    let object = value.as_object().ok_or(())?;
    if object.get("version").and_then(Value::as_u64) != Some(1) {
        return Err(());
    }
    let generation = object
        .get("generation")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or(())?
        .to_owned();
    let revision = object.get("revision").and_then(Value::as_u64).ok_or(())?;
    let mut pending_ids = Vec::new();
    if let Some(pending) = object.get("pending") {
        let rows = pending.as_array().ok_or(())?;
        for row in rows {
            let id = row
                .get("id")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .ok_or(())?;
            pending_ids.push(id.to_owned());
        }
    }
    Ok(HistorySample {
        floor: Some(PauseFloor {
            generation,
            revision,
        }),
        pending_ids,
    })
}

fn load(journal: &Path) -> PauseLoad {
    let _lock = match registry_lock(journal) {
        Ok(lock) => lock,
        Err(_) => return PauseLoad::Damaged,
    };
    load_unlocked(journal)
}

fn pause_file_valid(file: &PauseFile) -> bool {
    if file.version != 1 {
        return false;
    }
    let mut fingerprints = HashSet::new();
    let mut handles = HashSet::new();
    for entry in &file.entries {
        if entry.fingerprint.is_empty()
            || !valid_handle(&entry.handle)
            || !fingerprints.insert(entry.fingerprint.as_str())
            || !handles.insert(entry.handle.as_str())
        {
            return false;
        }
        if let Some(floor) = &entry.floor
            && floor.generation.is_empty()
        {
            return false;
        }
    }
    true
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn revoke_locked(journal: &Path, cid: &str) -> Result<(), crate::PushStoreError> {
    let path = pause_path(journal);
    crate::store::check_cleanup_entry(&path, false)?;
    let mut file = match load_unlocked(journal) {
        PauseLoad::Ready(file) => file,
        PauseLoad::Missing => return Ok(()),
        PauseLoad::Damaged => return Err(crate::PushStoreError::Parse { path }),
    };
    let before = file.entries.len();
    file.entries.retain(|entry| entry.fingerprint != cid);
    if file.entries.len() != before {
        write_json(
            &path,
            &file,
            JsonWriteOptions {
                mode: Some(OWNER_ONLY_MODE),
                ..Default::default()
            },
        )
        .map_err(crate::PushStoreError::Write)?;
    }
    Ok(())
}

fn load_unlocked(journal: &Path) -> PauseLoad {
    let path = pause_path(journal);
    match fs::read(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => PauseLoad::Missing,
        Err(_) => PauseLoad::Damaged,
        Ok(bytes) => match serde_json::from_slice::<PauseFile>(&bytes) {
            Ok(file) if pause_file_valid(&file) => PauseLoad::Ready(file),
            _ => PauseLoad::Damaged,
        },
    }
}

fn save_unlocked(journal: &Path, file: &PauseFile) -> Result<(), ()> {
    let path = pause_path(journal);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| ())?;
    }
    write_json(
        &path,
        file,
        JsonWriteOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..JsonWriteOptions::default()
        },
    )
    .map_err(|_| ())
}

fn registry_lock(journal: &Path) -> Result<solstone_core_journal_io::FileLock, ()> {
    let registry = PushRegistry::new(journal);
    hold_lock(
        registry.path(),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    )
    .map_err(|_| ())
}

fn history_lock(journal: &Path) -> Result<solstone_core_journal_io::FileLock, ()> {
    hold_lock(
        notifications_lock_path(journal),
        LockOptions {
            mode: Some(OWNER_ONLY_MODE),
            ..LockOptions::default()
        },
    )
    .map_err(|_| ())
}

fn read_registry(journal: &Path) -> Result<Vec<StoredDevice>, ()> {
    PushRegistry::new(journal)
        .read_devices_unlocked()
        .map_err(|_| ())
}

fn pause_path(journal: &Path) -> PathBuf {
    journal.join("config/push-alert-pause.json")
}

fn ledger_path(journal: &Path) -> PathBuf {
    journal.join("link/authorized_clients.json")
}

fn device_cid(device: &StoredDevice) -> &str {
    match device {
        StoredDevice::Ios { cid, .. } | StoredDevice::Android { cid, .. } => cid,
    }
}

fn device_registered_at(device: &StoredDevice) -> &str {
    match device {
        StoredDevice::Ios { registered_at, .. } | StoredDevice::Android { registered_at, .. } => {
            registered_at
        }
    }
}

fn device_hash(device: &StoredDevice) -> String {
    match device {
        StoredDevice::Ios {
            cid, device_token, ..
        } => crate::router::registration_hash(b"ios\0", cid, device_token),
        StoredDevice::Android { cid, endpoint, .. } => {
            crate::router::registration_hash(b"android\0", cid, endpoint)
        }
    }
}

fn item_json(
    handle: Option<&str>,
    label: &str,
    registered_at: &str,
    paused: Option<bool>,
    this_device: bool,
) -> Value {
    let mut item = json!({
        "label": label,
        "registered_at": registered_at,
        "this_device": this_device,
    });
    if let Some(handle) = handle {
        item["handle"] = json!(handle);
    }
    if let Some(paused) = paused {
        item["paused"] = json!(paused);
    }
    item
}

fn ok_items(items: Vec<Value>) -> Response {
    let mut response = Json(json!({"items": items})).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn unavailable() -> Response {
    error_envelope(
        "unavailable",
        "unavailable",
        "",
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .into_response()
}

fn invalid() -> Response {
    error_envelope(
        "request_invalid",
        "request is invalid",
        "",
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}

fn conflict() -> Response {
    error_envelope("not_current", "not current", "", StatusCode::CONFLICT).into_response()
}

fn admit(basis: Option<Extension<AccessBasis>>) -> Result<(), Box<Response>> {
    match basis {
        Some(Extension(basis)) if require_access(&basis) => Ok(()),
        _ => Err(Box::new(
            error_envelope(
                "forbidden",
                "owner access is required",
                "",
                StatusCode::FORBIDDEN,
            )
            .into_response(),
        )),
    }
}

fn caller_cid(basis: Option<&Extension<AccessBasis>>) -> Option<String> {
    match basis.map(|Extension(value)| value) {
        Some(AccessBasis::LinkedDevice { cid, .. }) => Some(cid.as_str().to_owned()),
        _ => None,
    }
}

fn valid_handle(handle: &str) -> bool {
    handle.len() == 32
        && handle
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn force_alert_false(items: &mut [Value]) {
    for item in items {
        if let Some(alert) = item.get_mut("alert") {
            *alert = Value::Bool(false);
        }
    }
}

fn random_hex() -> Result<String, ()> {
    let mut bytes = [0u8; 16];
    SystemRandom::new().fill(&mut bytes).map_err(|_| ())?;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(32);
    for byte in bytes {
        out.push(char::from(HEX[(byte >> 4) as usize]));
        out.push(char::from(HEX[(byte & 0x0f) as usize]));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "pause_tests.rs"]
mod pause_tests;
