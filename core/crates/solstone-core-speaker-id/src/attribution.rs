// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Project a saved line decision without opening the journal or loading a voice.

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::owner_line_labels::LineFingerprint;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Attribution<'a> {
    Matched(&'a str),
    Maybe(&'a str),
    Unknown,
}

pub fn decision(row: &Map<String, Value>) -> Attribution<'_> {
    let text = |key| {
        row.get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
    };
    let speaker = text("speaker");
    let candidate = text("candidate");
    let method = text("method").unwrap_or_default();
    if method.starts_with("user_") {
        return match (speaker, candidate) {
            (Some(id), None) => Attribution::Matched(id),
            _ => Attribution::Unknown,
        };
    }
    if !matches!(method, "owner_centroid" | "acoustic" | "acoustic_cluster") {
        return Attribution::Unknown;
    }
    let policy = row.get("attribution_policy");
    if policy.is_some_and(|v| v.as_u64() != Some(2)) {
        return Attribution::Unknown;
    }
    match (text("confidence"), speaker, candidate) {
        (Some("high"), Some(id), None)
            if policy.is_some()
                && row.get("acoustic_margin_declined") != Some(&Value::Bool(true))
                && row.get("owner_margin_declined") != Some(&Value::Bool(true)) =>
        {
            Attribution::Matched(id)
        }
        (Some("medium"), None, Some(id)) | (Some("medium"), Some(id), None) => {
            Attribution::Maybe(id)
        }
        _ => Attribution::Unknown,
    }
}

pub fn matched_fields(row: &Map<String, Value>) -> Option<&str> {
    match decision(row) {
        Attribution::Matched(id) => Some(id),
        _ => None,
    }
}

pub fn candidate_fields(row: &Map<String, Value>) -> Option<&str> {
    match decision(row) {
        Attribution::Maybe(id) => Some(id),
        _ => None,
    }
}

pub fn matched_speaker(row: &Value) -> Option<&str> {
    matched_fields(row.as_object()?)
}

pub fn candidate_speaker(row: &Value) -> Option<&str> {
    candidate_fields(row.as_object()?)
}

/// Bind a displayed suggestion to the exact recording input and stored decision.
/// Presentation-only values added by clients do not enter the revision.
pub fn review_revision(
    row: &Map<String, Value>,
    source: &str,
    fingerprint: &LineFingerprint,
) -> String {
    let fields = [
        "sentence_id",
        "speaker",
        "candidate",
        "confidence",
        "method",
        "owner_margin_declined",
        "acoustic_margin_declined",
        "evidence_revision",
        "attribution_policy",
    ]
    .map(|key| row.get(key).filter(|v| !v.is_null()));
    let bytes = serde_json::to_vec(&(source, &fingerprint.start, &fingerprint.text_sha256, fields))
        .expect("JSON label fields serialize");
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tentative_identity_never_enters_the_matched_slot() {
        for label in [
            json!({"speaker":null,"candidate":"ada","method":"acoustic_cluster","confidence":"medium"}),
            json!({"speaker":"ada","method":"acoustic","confidence":"medium"}),
            json!({"candidate":"ada","method":"owner_centroid","confidence":"medium"}),
        ] {
            assert_eq!(candidate_speaker(&label), Some("ada"));
            assert_eq!(matched_speaker(&label), None);
        }
        for label in [
            json!({"speaker":"ada","method":"owner_centroid","confidence":"high"}),
            json!({"candidate":"ada","method":"acoustic","confidence":"medium","attribution_policy":99}),
            json!({"speaker":"ada","candidate":"bob","method":"acoustic","confidence":"high"}),
            json!({"speaker":"ada","method":"contextual","confidence":"high"}),
            json!({"speaker":"ada","method":"acoustic","confidence":"low"}),
            json!({"speaker":"ada","candidate":"bob","method":"user_labeled","confidence":"high"}),
            json!({"speaker":null,"method":"user_labeled","confidence":"high"}),
        ] {
            assert_eq!(decision(label.as_object().unwrap()), Attribution::Unknown);
        }
    }
}
