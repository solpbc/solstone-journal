// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_journal_io::durability::{ArtifactId, DurableRead, read_json_durable};
use solstone_core_journal_io::{
    DetailedAtomicOutcome, JsonWriteOptions, LockOptions, atomic_replace_detailed, hold_lock,
    write_json,
};
use solstone_core_segment::SegmentDir;

use crate::apply::{AppliedDisposition, AppliedFile, ApplyError};
use crate::held::{manifest_entries, manifest_fields};
use crate::{ApplyPlan, FileDisposition};

const ADVANCE_PENDING: &str = "stream_advance_pending";
const NOTIFIED_FILES: &str = "notified_files";

fn read_ingest_json(path: &Path) -> Result<Option<Value>, ApplyError> {
    match read_json_durable(ArtifactId::SegmentIngest, path).map_err(|e| {
        ApplyError::Read(solstone_core_journal_io::ReadError::Io {
            path: path.to_path_buf(),
            source: e,
        })
    })? {
        DurableRead::Present(value) => Ok(Some(value)),
        DurableRead::Absent => Ok(None),
        DurableRead::SetAside(aside) => {
            Err(ApplyError::Read(solstone_core_journal_io::ReadError::Io {
                path: path.to_path_buf(),
                source: io::Error::other(match aside {
                    Some(aside) => format!(
                        "ingest manifest was damaged and set aside as {}",
                        aside.display()
                    ),
                    None => "ingest manifest is damaged".to_owned(),
                }),
            }))
        }
        DurableRead::Unreadable { path, error } => {
            Err(ApplyError::Read(solstone_core_journal_io::ReadError::Io {
                path,
                source: io::Error::other(error),
            }))
        }
    }
}

/// Invalidate delivery receipts before restoring raw bytes. The source mutation
/// lock held by the ingest caller serializes this with notification completion.
/// A crash after a raw write must not leave an old receipt suppressing its retry.
pub(crate) fn prepare_ingest_notifications(plan: &ApplyPlan) -> Result<(), ApplyError> {
    if !plan
        .files
        .iter()
        .any(|file| matches!(file.disposition, FileDisposition::NeedsWrite { .. }))
    {
        return Ok(());
    }
    let path = plan.segment.path().join("ingest.json");
    let _lock = hold_lock(&path, LockOptions::default()).map_err(ApplyError::Lock)?;
    let Some(mut value) = read_ingest_json(&path)? else {
        return Ok(());
    };
    let mut changed = false;
    if let Some(receipts) = value.get_mut(NOTIFIED_FILES).and_then(Value::as_object_mut) {
        for file in &plan.files {
            if matches!(file.disposition, FileDisposition::NeedsWrite { .. }) {
                changed |= receipts.remove(file.name.as_str()).is_some();
            }
        }
    }
    if changed {
        publish_manifest_proof(&path, &value)?;
    }
    Ok(())
}

/// Select retained bytes with no matching successful delivery receipt. Missing
/// receipts require delivery; absent raw bytes with terminal proof never do.
pub fn pending_ingest_notifications(
    segment: &SegmentDir,
    files: &[AppliedFile],
) -> Result<Vec<String>, ApplyError> {
    let path = segment.path().join("ingest.json");
    let value = read_ingest_json(&path)?;
    let mut pending = Vec::new();
    for file in files {
        if file.disposition == AppliedDisposition::Unwritten {
            continue;
        }
        // AlreadyHeld also covers deliberately removed raw media whose native
        // terminal output proves completion. Never re-enqueue an absent input.
        let raw = segment.path().join(file.name.as_str());
        match fs::metadata(&raw) {
            Ok(metadata) if metadata.is_file() => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            result => {
                return Err(ApplyError::Io {
                    path: raw,
                    source: result
                        .err()
                        .unwrap_or_else(|| io::Error::other("ingest input is not a file")),
                });
            }
        }
        let notified = value
            .as_ref()
            .and_then(|value| value.get(NOTIFIED_FILES))
            .and_then(|receipts| receipts.get(file.name.as_str()))
            .is_some_and(|receipt| {
                receipt["sha256"].as_str() == Some(file.sha256.as_str())
                    && receipt["size"].as_u64() == Some(file.size)
            });
        if !notified {
            pending.push(file.name.as_str().to_owned());
        }
    }
    Ok(pending)
}

/// Record only files included in a successful send, not consumer completion.
/// Caller holds the
/// source mutation lock across apply, notify and this manifest publication.
pub fn record_ingest_notification(
    segment: &SegmentDir,
    files: &[AppliedFile],
    announced: &[String],
) -> Result<(), ApplyError> {
    let path = segment.path().join("ingest.json");
    let _lock = hold_lock(&path, LockOptions::default()).map_err(ApplyError::Lock)?;
    let mut value: Map<String, Value> = read_ingest_json(&path)?
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let receipts = value
        .entry(NOTIFIED_FILES)
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
        .ok_or_else(|| ApplyError::Io {
            path: path.clone(),
            source: io::Error::other("ingest notification receipts must be an object"),
        })?;
    for file in files {
        if announced.iter().any(|name| name == file.name.as_str()) {
            receipts.insert(
                file.name.as_str().to_owned(),
                serde_json::json!({"sha256": file.sha256, "size": file.size}),
            );
        }
    }
    publish_manifest_proof(&path, &Value::Object(value))
}

/// Record first-admission intent before raw writes. Existing manifests without
/// this field never acquire it; an empty pre-write directory can be retried.
pub(crate) fn prepare_stream_advance(
    segment: &SegmentDir,
    requested_segment: &str,
    fresh: bool,
    writes_bytes: bool,
) -> Result<bool, ApplyError> {
    let path = segment.path().join("ingest.json");
    let _lock = hold_lock(&path, LockOptions::default()).map_err(ApplyError::Lock)?;
    if let Some(value) = read_ingest_json(&path)? {
        let pending = value.get(ADVANCE_PENDING).and_then(Value::as_bool) == Some(true);
        if pending {
            // A prior attempt may have renamed this proof but failed its sync.
            publish_manifest_proof(&path, &value)?;
        }
        return Ok(pending);
    }
    let entries = fs::read_dir(segment.path()).map_err(|source| ApplyError::Io {
        path: segment.path().to_owned(),
        source,
    })?;
    let mut ambiguous = false;
    for entry in entries {
        let entry = entry.map_err(|source| ApplyError::Io {
            path: segment.path().to_owned(),
            source,
        })?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str == "ingest.json.lock"
            || name_str.contains(solstone_core_journal_io::durability::SET_ASIDE_MARKER)
        {
            continue;
        }
        // A freshly resolved target may contain directories that block a later
        // file write. They carry no accepted raw bytes or prior chain marker.
        if !fresh
            || !entry
                .file_type()
                .map_err(|source| ApplyError::Io {
                    path: entry.path(),
                    source,
                })?
                .is_dir()
        {
            ambiguous = true;
        }
    }
    if ambiguous {
        if writes_bytes && !segment.path().join("stream.json").is_file() {
            if fresh {
                return Err(ApplyError::Stale);
            }
            return Err(ApplyError::Io {
                path,
                source: io::Error::other("unmarked nonempty segment has no ingest admission proof"),
            });
        }
        return Ok(false);
    }
    publish_manifest_proof(
        &path,
        &serde_json::json!({
            "schema_version": 1, "requested_segment": requested_segment,
            "files": {}, "stream_advance_pending": true,
        }),
    )?;
    Ok(true)
}

fn publish_manifest_proof(path: &Path, value: &Value) -> Result<(), ApplyError> {
    let error = |source| ApplyError::Io {
        path: path.to_owned(),
        source,
    };
    let bytes =
        serde_json::to_vec_pretty(value).map_err(|source| error(io::Error::other(source)))?;
    match atomic_replace_detailed(path, &bytes, 0o600)
        .map_err(|source| error(io::Error::other(source)))?
    {
        DetailedAtomicOutcome::Published => Ok(()),
        outcome => Err(error(io::Error::other(format!(
            "ingest manifest publication was not confirmed: {outcome:?}"
        )))),
    }
}

/// Clear admission intent only after the stream owner has published its marker.
pub fn complete_stream_advance(segment: &SegmentDir) -> Result<(), ApplyError> {
    let path = segment.path().join("ingest.json");
    let _lock = hold_lock(&path, LockOptions::default()).map_err(ApplyError::Lock)?;
    let Some(mut value) = read_ingest_json(&path)? else {
        return Ok(());
    };
    if value.get(ADVANCE_PENDING).and_then(Value::as_bool) != Some(true) {
        return Ok(());
    }
    value[ADVANCE_PENDING] = Value::Bool(false);
    write_json(
        &path,
        &value,
        JsonWriteOptions {
            sort_keys: true,
            ..JsonWriteOptions::default()
        },
    )
    .map_err(ApplyError::Atomic)
}

/// Merge applied ingest facts into one durable, deterministic ingest manifest.
pub fn write_ingest_manifest(
    segment: &SegmentDir,
    requested_segment: &str,
    files: &[AppliedFile],
) -> Result<(), ApplyError> {
    let path = segment.path().join("ingest.json");
    let _lock = hold_lock(&path, LockOptions::default()).map_err(ApplyError::Lock)?;
    let prior: Option<Value> = read_ingest_json(&path)?;
    let mut merged: BTreeMap<String, Map<String, Value>> = prior
        .as_ref()
        .map(manifest_entries)
        .unwrap_or_default()
        .into_iter()
        .map(|(name, entry)| (name, manifest_fields(entry)))
        .collect();
    for file in files {
        if matches!(file.disposition, AppliedDisposition::Unwritten) {
            continue;
        }
        merged.insert(
            file.name.as_str().to_owned(),
            Map::from_iter([
                ("sha256".to_owned(), Value::String(file.sha256.clone())),
                ("size".to_owned(), Value::from(file.size)),
            ]),
        );
    }
    let mut value = serde_json::json!({
        "schema_version": 1,
        "requested_segment": requested_segment,
        "files": merged,
    });
    for field in [ADVANCE_PENDING, NOTIFIED_FILES] {
        if let Some(proof) = prior.as_ref().and_then(|value| value.get(field)) {
            value[field] = proof.clone();
        }
    }
    write_json(
        path,
        &value,
        JsonWriteOptions {
            sort_keys: true,
            ..JsonWriteOptions::default()
        },
    )
    .map_err(ApplyError::Atomic)
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use std::fs;

    use serde_json::{Value, json};
    use solstone_core_journal_io::durability::SET_ASIDE_MARKER;
    use solstone_core_segment::{ContentName, SegmentDir};

    use crate::{
        AppliedDisposition, AppliedFile, ApplyError, IngestFile, Resolution, apply_plan,
        resolve_ingest,
    };

    use super::write_ingest_manifest;

    /// Write one new file over `prior`, returning the segment and the outcome.
    fn write_over(
        root: &std::path::Path,
        prior: impl FnOnce(&std::path::Path),
    ) -> (std::path::PathBuf, Result<(), ApplyError>) {
        let segment = SegmentDir::resolve(root, "20260804", "120000_1", "device").unwrap();
        fs::create_dir_all(segment.path()).unwrap();
        prior(&segment.path().join("ingest.json"));
        let written = AppliedFile {
            name: ContentName::new("audio.flac").unwrap(),
            sha256: "new".to_owned(),
            size: 5,
            disposition: AppliedDisposition::Written,
        };
        let result = write_ingest_manifest(&segment, "120000_1", &[written]);
        (segment.path().to_owned(), result)
    }

    #[test]
    fn a_write_keeps_what_the_prior_record_can_show() {
        let older = json!({"sha256":"old","size":3,"added":{"by":"another version"}});
        let proofs = json!({
            "stream_advance_pending": true,
            "notified_files": {"older.flac":{"sha256":"old","size":3}},
        });
        let record = |schema: u64, files: Value| {
            let mut value = proofs.clone();
            value["schema_version"] = json!(schema);
            value["requested_segment"] = json!("old");
            value["files"] = files;
            value.to_string()
        };
        for (case, prior, keeps_older, keeps_proofs) in [
            ("absent", None, false, false),
            ("empty", Some(String::new()), false, false),
            ("not an object", Some("[1]".to_owned()), false, false),
            (
                "current",
                Some(record(1, json!({"older.flac": older}))),
                true,
                true,
            ),
            (
                "another schema",
                Some(record(2, json!({"older.flac": older}))),
                false,
                true,
            ),
            (
                "files is not an object",
                Some(record(1, json!([older]))),
                false,
                true,
            ),
            (
                "an entry is not an object",
                Some(record(1, json!({"older.flac": older, "odd.flac": 1}))),
                false,
                true,
            ),
        ] {
            let dir = tempfile::TempDir::new().unwrap();
            let (segment, result) = write_over(dir.path(), |path| {
                if let Some(prior) = &prior {
                    fs::write(path, prior).unwrap();
                }
            });
            result.unwrap();
            let mut expected = if keeps_proofs {
                proofs.clone()
            } else {
                json!({})
            };
            expected["schema_version"] = json!(1);
            expected["requested_segment"] = json!("120000_1");
            expected["files"] = json!({"audio.flac":{"sha256":"new","size":5}});
            if keeps_older {
                expected["files"]["older.flac"] = older.clone();
            }
            let bytes = fs::read(segment.join("ingest.json")).unwrap();
            let actual: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(actual, expected, "{case}");
        }
    }

    #[test]
    fn a_damaged_or_unreadable_prior_record_is_never_replaced() {
        const DAMAGED: &[u8] = b"{\"schema_version\":1,";
        for damaged in [true, false] {
            let dir = tempfile::TempDir::new().unwrap();
            let (segment, result) = write_over(dir.path(), |path| {
                if damaged {
                    fs::write(path, DAMAGED).unwrap();
                } else {
                    fs::create_dir(path).unwrap();
                }
            });
            assert!(matches!(result, Err(ApplyError::Read(_))), "{result:?}");
            assert!(!segment.join("ingest.json").is_file());
            let aside = fs::read_dir(&segment)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .find(|path| path.to_string_lossy().contains(SET_ASIDE_MARKER))
                .expect("the prior record is kept");
            assert!(!damaged || fs::read(aside).unwrap() == DAMAGED);
        }
    }

    #[test]
    fn a_later_file_and_a_repeat_after_offload_keep_every_entry() {
        let dir = tempfile::TempDir::new().unwrap();
        let file = |name: &str, bytes: &'static [u8]| IngestFile {
            name: ContentName::new(name).unwrap(),
            bytes,
        };
        let send = |files: &[IngestFile<'_>]| {
            let resolved = resolve_ingest(dir.path(), "20260804", "device", "120000_1", files);
            let Resolution::Apply(plan) = resolved.unwrap() else {
                panic!("expected apply plan");
            };
            let applied = apply_plan(&plan, files).unwrap();
            let bytes = fs::read(applied.segment.path().join("ingest.json")).unwrap();
            let value: Value = serde_json::from_slice(&bytes).unwrap();
            (applied, value["files"].clone())
        };
        let (_, first) = send(&[file("audio.flac", b"sound")]);
        let both = [file("audio.flac", b"sound"), file("notes.json", b"{}")];
        let (applied, second) = send(&both);
        assert_eq!(second["audio.flac"], first["audio.flac"]);
        assert_eq!(second.as_object().unwrap().len(), 2);

        // Offload takes the original once its transcript shows it was used.
        let segment = applied.segment.path();
        fs::write(
            segment.join("audio.jsonl"),
            json!({"_solstone_processing":{"schema":"solstone.processing.v1","state":"analyzed","handler":"transcribe","input_size":5}}).to_string()
                + "\nsecond\n",
        )
        .unwrap();
        fs::remove_file(segment.join("audio.flac")).unwrap();
        let (repeat, third) = send(&[file("audio.flac", b"sound")]);
        assert_eq!(repeat.files[0].disposition, AppliedDisposition::AlreadyHeld);
        assert_eq!(third, second);
        assert!(!segment.join("audio.flac").exists());
    }

    #[test]
    fn merge_preserves_other_entries_and_skips_unwritten_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path();
        let segment = SegmentDir::resolve(root, "20260804", "120000_1", "device").unwrap();
        fs::create_dir_all(segment.path()).unwrap();
        fs::write(
            segment.path().join("ingest.json"),
            r#"{"schema_version":1,"requested_segment":"old","files":{"older.json":{"sha256":"old","size":3}}}"#,
        )
        .unwrap();
        write_ingest_manifest(
            &segment,
            "120000_1",
            &[
                AppliedFile {
                    name: ContentName::new("audio.flac").unwrap(),
                    sha256: "new".to_owned(),
                    size: 5,
                    disposition: AppliedDisposition::Written,
                },
                AppliedFile {
                    name: ContentName::new("notes.json").unwrap(),
                    sha256: "ignored".to_owned(),
                    size: 7,
                    disposition: AppliedDisposition::Unwritten,
                },
            ],
        )
        .unwrap();
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(segment.path().join("ingest.json")).unwrap()).unwrap();
        assert_eq!(manifest["requested_segment"], "120000_1");
        assert_eq!(manifest["files"]["older.json"]["sha256"], "old");
        assert_eq!(manifest["files"]["audio.flac"]["size"], 5);
        assert!(manifest["files"].get("notes.json").is_none());
    }
}
