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
    let declined = row.get("acoustic_margin_declined") == Some(&Value::Bool(true))
        || row.get("owner_margin_declined") == Some(&Value::Bool(true));
    let confidence = text("confidence");
    // A line saved before the versioned policy keeps the name it showed then,
    // whatever its confidence, until maintenance judges it again. Its medium
    // lines are suggestions, as under the current policy.
    if policy.is_none()
        && confidence != Some("medium")
        && candidate.is_none()
        && !declined
        && let Some(id) = speaker
    {
        return Attribution::Matched(id);
    }
    match (confidence, speaker, candidate) {
        (Some("high"), Some(id), None) if policy.is_some() && !declined => Attribution::Matched(id),
        (Some("medium"), None, Some(id)) | (Some("medium"), Some(id), None) => {
            Attribution::Maybe(id)
        }
        _ => Attribution::Unknown,
    }
}

/// An automatic line saved before the versioned policy. It still reads as it
/// did, but it is not evidence for learning a voice.
pub fn saved_before_policy(row: &Map<String, Value>) -> bool {
    !row.contains_key("attribution_policy")
        && row
            .get("method")
            .and_then(Value::as_str)
            .is_some_and(|m| matches!(m, "owner_centroid" | "acoustic" | "acoustic_cluster"))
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
            json!({"candidate":"ada","method":"acoustic","confidence":"medium","attribution_policy":99}),
            json!({"speaker":"ada","candidate":"bob","method":"acoustic","confidence":"high"}),
            json!({"speaker":"ada","method":"contextual","confidence":"high"}),
            json!({"speaker":"ada","method":"acoustic","confidence":"low","attribution_policy":2}),
            json!({"speaker":"ada","candidate":"bob","method":"user_labeled","confidence":"high"}),
            json!({"speaker":null,"method":"user_labeled","confidence":"high"}),
        ] {
            assert_eq!(decision(label.as_object().unwrap()), Attribution::Unknown);
        }
    }

    #[test]
    fn a_line_saved_before_the_policy_keeps_the_name_it_showed() {
        let read = |label: Value| decision(label.as_object().unwrap()).shown();
        for method in ["owner_centroid", "acoustic", "acoustic_cluster"] {
            for confidence in [json!("high"), json!("low"), Value::Null] {
                let mut label = json!({"speaker":"ada","method":method});
                if !confidence.is_null() {
                    label["confidence"] = confidence.clone();
                }
                assert_eq!(read(label.clone()), "matched ada", "{label}");
                assert!(saved_before_policy(label.as_object().unwrap()));
                for flag in ["owner_margin_declined", "acoustic_margin_declined"] {
                    let mut declined = label.clone();
                    declined[flag] = json!(true);
                    assert_eq!(read(declined), "unknown", "{label} {flag}");
                }
                let mut false_flag = label.clone();
                false_flag["acoustic_margin_declined"] = json!(false);
                assert_eq!(read(false_flag), "matched ada");
            }
            assert_eq!(
                read(json!({"speaker":"ada","method":method,"confidence":"medium"})),
                "maybe ada"
            );
            assert_eq!(
                read(json!({"candidate":"ada","method":method,"confidence":"medium"})),
                "maybe ada"
            );
            assert_eq!(
                read(
                    json!({"speaker":"ada","candidate":"bob","method":method,"confidence":"high"})
                ),
                "unknown"
            );
        }
        for label in [
            json!({"speaker":"ada","method":"contextual","confidence":"high"}),
            json!({"speaker":"ada","method":"structural_single_speaker","confidence":"high"}),
            json!({"speaker":"ada","confidence":"high"}),
            json!({"speaker":"","method":"acoustic","confidence":"high"}),
            json!({"speaker":null,"method":"acoustic","confidence":"high"}),
        ] {
            assert_eq!(read(label.clone()), "unknown", "{label}");
        }
    }

    #[test]
    fn a_line_with_a_policy_keeps_the_current_rules() {
        let read = |label: Value| decision(label.as_object().unwrap()).shown();
        let current = |confidence: &str| json!({"speaker":"ada","method":"acoustic","confidence":confidence,"attribution_policy":2});
        assert_eq!(read(current("high")), "matched ada");
        assert_eq!(read(current("medium")), "maybe ada");
        assert_eq!(read(current("low")), "unknown");
        let mut declined = current("high");
        declined["owner_margin_declined"] = json!(true);
        assert_eq!(read(declined), "unknown");
        assert!(!saved_before_policy(current("high").as_object().unwrap()));
        for policy in [json!(99), json!(1), Value::Null, json!("2")] {
            let mut label = current("high");
            label["attribution_policy"] = policy.clone();
            assert_eq!(read(label.clone()), "unknown", "{label}");
            assert!(!saved_before_policy(label.as_object().unwrap()));
        }
        assert!(!saved_before_policy(
            json!({"speaker":"ada","method":"user_assigned","confidence":"high"})
                .as_object()
                .unwrap()
        ));
    }

    impl Attribution<'_> {
        fn shown(self) -> String {
            match self {
                Attribution::Matched(id) => format!("matched {id}"),
                Attribution::Maybe(id) => format!("maybe {id}"),
                Attribution::Unknown => "unknown".to_owned(),
            }
        }
    }
}
