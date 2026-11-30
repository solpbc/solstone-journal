// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only inspection of the historical backfill span consolidation stamp.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// Relative path under the journal root for the historical backfill span stamp.
pub const STATE_FILE: &str = "awareness/backfill_span_state.json";

/// Stamp field recording what historical backfill span consolidation could not read or write.
pub const FAILED_KEY: &str = "failed";

/// Platform-native path to `awareness/backfill_span_state.json` under `journal`.
pub fn state_path(journal: &Path) -> PathBuf {
    journal.join("awareness").join("backfill_span_state.json")
}

/// Read any persisted failure from `awareness/backfill_span_state.json`.
///
/// - Absent file → `Ok(None)`
/// - Clean stamp (absent, null, or blank `failed`) → `Ok(None)`
/// - Persisted non-empty `failed` string → `Ok(Some(message))`
/// - Unreadable or malformed stamp file → `Err(detail)`
pub fn read_failure(journal: &Path) -> Result<Option<String>, String> {
    let path = state_path(journal);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let parsed: Value =
        serde_json::from_slice(&bytes).map_err(|error| format!("{}: {error}", path.display()))?;
    let Some(object) = parsed.as_object() else {
        return Err(format!("{}: expected a JSON object", path.display()));
    };
    match object.get(FAILED_KEY) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(message)) => {
            let trimmed = message.trim();
            Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
        }
        Some(_) => Err(format!(
            "{}: `{FAILED_KEY}` must be a string",
            path.display()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_failure_covers_absent_clean_failed_and_malformed_states() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        assert_eq!(read_failure(journal), Ok(None));

        let path = journal.join(STATE_FILE);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();

        std::fs::write(&path, r#"{"day_count":2,"total_bytes":10}"#).unwrap();
        assert_eq!(read_failure(journal), Ok(None));

        std::fs::write(&path, r#"{"day_count":2,"failed":null}"#).unwrap();
        assert_eq!(read_failure(journal), Ok(None));

        std::fs::write(&path, r#"{"day_count":2,"failed":"   "}"#).unwrap();
        assert_eq!(read_failure(journal), Ok(None));

        std::fs::write(
            &path,
            r#"{"day_count":2,"failed":"work entities 20210510: invalid JSON"}"#,
        )
        .unwrap();
        assert_eq!(
            read_failure(journal),
            Ok(Some("work entities 20210510: invalid JSON".to_owned()))
        );

        std::fs::write(&path, "{").unwrap();
        assert!(read_failure(journal).is_err());

        std::fs::write(&path, "[]").unwrap();
        assert!(read_failure(journal).is_err());

        std::fs::write(&path, r#"{"failed":42}"#).unwrap();
        assert!(read_failure(journal).is_err());
    }
}
