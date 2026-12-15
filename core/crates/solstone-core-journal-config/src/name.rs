// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value};
use solstone_core_journal::python_strip;

/// Reason an owner name is unusable for setup, profile, or identity consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerNameError {
    Empty,
    ControlChars,
    PathShaped,
    Placeholder,
}

/// Return whether a trimmed value looks like a filesystem path.
///
/// True when the trimmed value contains `/` or `\`, or starts with `~`.
/// A path-shaped owner name is emitted verbatim as a display label,
/// so write paths refuse it and read paths treat it as missing.
pub fn is_path_shaped_name(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed.contains('/') || trimmed.contains('\\') || trimmed.starts_with('~')
}

/// Return whether a value is a generic placeholder label rather than a human name.
pub fn is_placeholder_owner_name(value: &str) -> bool {
    let stripped = python_strip(value);
    if stripped.is_empty() {
        return false;
    }
    let normalized = stripped
        .split_ascii_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    if matches!(
        normalized.as_str(),
        "user"
            | "owner"
            | "unknown"
            | "unknown speaker"
            | "me"
            | "self"
            | "none"
            | "n/a"
            | "test"
            | "default"
            | "admin"
            | "guest"
            | "anonymous"
            | "person"
            | "speaker"
            | "participant"
            | "colleague"
    ) {
        return true;
    }
    if let Some(rest) = normalized.strip_prefix("speaker ") {
        return (!rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
            || (rest.len() == 1 && rest.chars().all(|c| c.is_ascii_lowercase()));
    }
    if let Some(rest) = normalized.strip_prefix("participant ") {
        return !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit());
    }
    if let Some(rest) = normalized.strip_prefix("colleague ") {
        return rest.len() == 1 && rest.chars().all(|c| c.is_ascii_lowercase());
    }
    false
}

/// Validate and trim an owner display name for setup, profile, and downstream consumers.
pub fn validate_owner_name(raw: &str) -> Result<String, OwnerNameError> {
    let stripped = python_strip(raw);
    if stripped.is_empty() {
        return Err(OwnerNameError::Empty);
    }
    if stripped.chars().any(char::is_control) {
        return Err(OwnerNameError::ControlChars);
    }
    if is_placeholder_owner_name(stripped) {
        return Err(OwnerNameError::Placeholder);
    }
    if is_path_shaped_name(stripped) {
        return Err(OwnerNameError::PathShaped);
    }
    Ok(stripped.to_owned())
}

/// Resolve the usable owner name from a journal configuration map.
///
/// Once confirmed (`setup.name_confirmed == true`), prefers `identity.preferred`
/// over `identity.name`. Before confirmation (OS-guessed defaults), prefers
/// `identity.name` (usually the human full name) over `identity.preferred`
/// (usually the OS login), falling back to the valid sibling if one is empty
/// or invalid.
pub fn suggested_owner_name_from_config(config: &Map<String, Value>) -> Option<String> {
    let identity = config.get("identity").and_then(Value::as_object)?;
    let confirmed = config
        .get("setup")
        .and_then(Value::as_object)
        .and_then(|setup| setup.get("name_confirmed"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let keys = if confirmed {
        ["preferred", "name"]
    } else {
        ["name", "preferred"]
    };
    for key in keys {
        if let Some(raw) = identity.get(key).and_then(Value::as_str)
            && let Ok(valid) = validate_owner_name(raw)
        {
            return Some(valid);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::{
        OwnerNameError, is_path_shaped_name, is_placeholder_owner_name,
        suggested_owner_name_from_config, validate_owner_name,
    };

    fn config_map(value: Value) -> Map<String, Value> {
        value.as_object().cloned().expect("config object")
    }

    #[test]
    fn path_shaped_names_match_the_trim_slash_and_tilde_rule() {
        for value in ["~/x", "  ~/x", "a/b", "a\\b", "~"] {
            assert!(is_path_shaped_name(value), "{value:?}");
        }
        for value in ["Ada", "sol", "foo~bar", "", "   "] {
            assert!(!is_path_shaped_name(value), "{value:?}");
        }
    }

    #[test]
    fn validate_owner_name_trims_valid_unicode_and_rejects_every_invalid_class() {
        assert_eq!(
            validate_owner_name("  Ada Lovelace \n"),
            Ok("Ada Lovelace".to_owned())
        );
        assert_eq!(validate_owner_name("  José 光  "), Ok("José 光".to_owned()));
        assert_eq!(validate_owner_name("foo~bar"), Ok("foo~bar".to_owned()));

        for empty in ["", "   ", "\t\n"] {
            assert_eq!(
                validate_owner_name(empty),
                Err(OwnerNameError::Empty),
                "{empty:?}"
            );
        }
        for ctrl in ["Ada\0Lovelace", "Ada\nLovelace", "Ada\x07"] {
            assert_eq!(
                validate_owner_name(ctrl),
                Err(OwnerNameError::ControlChars),
                "{ctrl:?}"
            );
        }
        for path in ["~/ada", "a/b", "a\\b", "~"] {
            assert_eq!(
                validate_owner_name(path),
                Err(OwnerNameError::PathShaped),
                "{path:?}"
            );
        }
        for placeholder in [
            "user",
            "Owner",
            "UNKNOWN",
            "Unknown   Speaker",
            "me",
            "self",
            "none",
            "N/A",
            "Test",
            "default",
            "ADMIN",
            "guest",
            "anonymous",
            "person",
            "speaker",
            "Speaker 1",
            "Speaker 42",
            "Speaker A",
            "participant",
            "Participant 2",
            "colleague",
            "Colleague B",
        ] {
            assert!(is_placeholder_owner_name(placeholder), "{placeholder:?}");
            assert_eq!(
                validate_owner_name(placeholder),
                Err(OwnerNameError::Placeholder),
                "{placeholder:?}"
            );
        }
        assert!(is_placeholder_owner_name("n/a"));
        assert!(!is_placeholder_owner_name("Ada"));
        assert!(!is_placeholder_owner_name("Speaker Notes"));
        assert!(!is_placeholder_owner_name("Owner's Friend"));
    }

    #[test]
    fn suggested_owner_name_prefers_full_name_before_confirm_and_preferred_after() {
        let unconfirmed = config_map(json!({
            "identity": { "name": "Jane Doe", "preferred": "jdoe" }
        }));
        assert_eq!(
            suggested_owner_name_from_config(&unconfirmed).as_deref(),
            Some("Jane Doe")
        );

        let fallback_to_preferred = config_map(json!({
            "identity": { "name": "Admin", "preferred": "jane" }
        }));
        assert_eq!(
            suggested_owner_name_from_config(&fallback_to_preferred).as_deref(),
            Some("jane")
        );

        let confirmed = config_map(json!({
            "setup": { "name_confirmed": true },
            "identity": { "name": "Jane Doe", "preferred": "Jane" }
        }));
        assert_eq!(
            suggested_owner_name_from_config(&confirmed).as_deref(),
            Some("Jane")
        );

        let confirmed_but_cleared = config_map(json!({
            "setup": { "name_confirmed": true },
            "identity": { "name": "", "preferred": "Owner" }
        }));
        assert_eq!(
            suggested_owner_name_from_config(&confirmed_but_cleared),
            None
        );

        let missing_identity = config_map(json!({}));
        assert_eq!(suggested_owner_name_from_config(&missing_identity), None);
    }
}
