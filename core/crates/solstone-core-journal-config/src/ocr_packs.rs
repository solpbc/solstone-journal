// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Portable per-journal regional OCR pack preferences (`config/journal.json` -> `ocr.packs`).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Top-level section key under `config/journal.json`.
pub const OCR_SECTION_KEY: &str = "ocr";
/// Sub-key inside `config/journal.json` -> `ocr`.
pub const OCR_PACKS_KEY: &str = "packs";
/// Automatic-download preference key inside `ocr.packs` (defaults to `true`).
pub const OCR_PACKS_AUTO_DOWNLOAD_KEY: &str = "auto_download";
/// Explicit per-pack opt-out list inside `ocr.packs` (defaults to empty).
pub const OCR_PACKS_DISABLED_PACKS_KEY: &str = "disabled_packs";

/// Portable per-journal OCR pack policy stored under `config/journal.json` -> `ocr.packs`.
///
/// Travels with the journal across backups, restores, and host moves while live machine state
/// (disk checks, network metering, verified cache blobs, generations, partials) stays host-local.
/// Absence of `ocr.packs` reads identically to [`JournalOcrPackPolicy::default`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalOcrPackPolicy {
    pub auto_download: bool,
    pub disabled_packs: BTreeSet<String>,
}

impl Default for JournalOcrPackPolicy {
    fn default() -> Self {
        Self {
            auto_download: true,
            disabled_packs: BTreeSet::new(),
        }
    }
}

impl JournalOcrPackPolicy {
    /// True when policy equals the legacy absence default (`auto_download: true`, zero opt-outs).
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.auto_download && self.disabled_packs.is_empty()
    }

    /// Whether this journal has explicitly opted out of automatic downloads/use for `pack_id`.
    #[must_use]
    pub fn is_disabled(&self, pack_id: &str) -> bool {
        let normalized = pack_id.trim();
        !normalized.is_empty() && self.disabled_packs.contains(normalized)
    }

    /// Record an explicit per-pack opt-out for a valid pack slug.
    ///
    /// Returns `true` when newly added, or `false` if invalid or already present.
    pub fn disable_pack(&mut self, pack_id: &str) -> bool {
        let normalized = pack_id.trim();
        if !is_valid_pack_id_slug(normalized) {
            return false;
        }
        self.disabled_packs.insert(normalized.to_owned())
    }

    /// Clear an explicit per-pack opt-out (invoked ONLY by an explicit owner install action,
    /// never by switching `identity.language`).
    pub fn enable_pack(&mut self, pack_id: &str) -> bool {
        let normalized = pack_id.trim();
        if normalized.is_empty() {
            return false;
        }
        self.disabled_packs.remove(normalized)
    }

    /// Deterministic sorted list of opted-out pack IDs for JSON projection.
    #[must_use]
    pub fn disabled_list(&self) -> Vec<String> {
        self.disabled_packs.iter().cloned().collect()
    }
}

/// Syntax check for a portable OCR pack ID slug (lowercase ASCII alphanumerics, `-`, `_`).
///
/// Known-pack validation happens at the `solstone-core-ocr-packs` / Settings boundary so
/// future-release `disabled_packs` entries survive round-trips through older binaries without
/// duplicating a hardcoded pack allowlist inside `solstone-core-journal-config`.
#[must_use]
pub fn is_valid_pack_id_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
        })
}

/// Read portable [`JournalOcrPackPolicy`] leniently from `config/journal.json`, defaulting
/// cleanly on absent keys while preserving valid future-release `disabled_packs` slugs.
#[must_use]
pub fn read_journal_ocr_pack_policy(config: &Map<String, Value>) -> JournalOcrPackPolicy {
    let Some(packs) = config
        .get(OCR_SECTION_KEY)
        .and_then(Value::as_object)
        .and_then(|ocr| ocr.get(OCR_PACKS_KEY))
        .and_then(Value::as_object)
    else {
        return JournalOcrPackPolicy::default();
    };
    let auto_download = packs
        .get(OCR_PACKS_AUTO_DOWNLOAD_KEY)
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let mut disabled_packs = BTreeSet::new();
    if let Some(items) = packs
        .get(OCR_PACKS_DISABLED_PACKS_KEY)
        .and_then(Value::as_array)
    {
        for item in items {
            if let Some(slug) = item
                .as_str()
                .map(str::trim)
                .filter(|slug| is_valid_pack_id_slug(slug))
            {
                disabled_packs.insert(slug.to_owned());
            }
        }
    }
    JournalOcrPackPolicy {
        auto_download,
        disabled_packs,
    }
}

/// Strictly validate and parse portable `ocr.packs` from `config/journal.json`.
///
/// Fails closed if `ocr` or `ocr.packs` is non-object, `auto_download` is non-boolean,
/// or `disabled_packs` is non-array or contains non-string / invalid-slug entries.
pub fn read_journal_ocr_pack_policy_strict(
    config: &Map<String, Value>,
) -> Result<JournalOcrPackPolicy, String> {
    let Some(ocr_val) = config.get(OCR_SECTION_KEY) else {
        return Ok(JournalOcrPackPolicy::default());
    };
    if ocr_val.is_null() {
        return Ok(JournalOcrPackPolicy::default());
    }
    let Some(ocr) = ocr_val.as_object() else {
        return Err("config.ocr must be a JSON object".into());
    };
    let Some(packs_val) = ocr.get(OCR_PACKS_KEY) else {
        return Ok(JournalOcrPackPolicy::default());
    };
    if packs_val.is_null() {
        return Ok(JournalOcrPackPolicy::default());
    }
    let Some(packs) = packs_val.as_object() else {
        return Err("config.ocr.packs must be a JSON object".into());
    };
    let auto_download = match packs.get(OCR_PACKS_AUTO_DOWNLOAD_KEY) {
        None => true,
        Some(Value::Bool(flag)) => *flag,
        Some(_) => return Err("config.ocr.packs.auto_download must be a boolean".into()),
    };
    let mut disabled_packs = BTreeSet::new();
    if let Some(disabled_val) = packs.get(OCR_PACKS_DISABLED_PACKS_KEY) {
        let Some(items) = disabled_val.as_array() else {
            return Err("config.ocr.packs.disabled_packs must be an array".into());
        };
        for item in items {
            let Some(raw) = item.as_str() else {
                return Err("config.ocr.packs.disabled_packs entries must be strings".into());
            };
            let slug = raw.trim();
            if !is_valid_pack_id_slug(slug) {
                return Err(format!(
                    "config.ocr.packs.disabled_packs contains invalid pack id {raw:?}"
                ));
            }
            disabled_packs.insert(slug.to_owned());
        }
    }
    Ok(JournalOcrPackPolicy {
        auto_download,
        disabled_packs,
    })
}

/// Apply [`JournalOcrPackPolicy`] into a root `config/journal.json` object while preserving
/// unknown sibling keys inside both `ocr` and `ocr.packs`, as well as any future-release
/// `disabled_packs` entries already present in `policy`.
///
/// Removes `ocr.packs` cleanly when the policy returns to defaults and no unknown sibling keys
/// remain inside `ocr.packs`, and removes `ocr` cleanly when empty. Returns `true` if `config`
/// changed.
pub fn apply_journal_ocr_pack_policy(
    config: &mut Map<String, Value>,
    policy: &JournalOcrPackPolicy,
) -> bool {
    let existing_ocr_before = config.get(OCR_SECTION_KEY).cloned();
    let mut ocr_obj = match config.get(OCR_SECTION_KEY) {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    };

    let mut unknown_pack_siblings = Map::new();
    if let Some(existing_packs) = ocr_obj.get(OCR_PACKS_KEY).and_then(Value::as_object) {
        for (key, value) in existing_packs {
            if key != OCR_PACKS_AUTO_DOWNLOAD_KEY && key != OCR_PACKS_DISABLED_PACKS_KEY {
                unknown_pack_siblings.insert(key.clone(), value.clone());
            }
        }
    }

    if policy.is_default() && unknown_pack_siblings.is_empty() {
        ocr_obj.remove(OCR_PACKS_KEY);
    } else {
        let mut next_packs = unknown_pack_siblings;
        // Defaults live in code, never in saved config: persist only owner deltas.
        if !policy.auto_download {
            next_packs.insert(OCR_PACKS_AUTO_DOWNLOAD_KEY.to_owned(), Value::Bool(false));
        }
        if !policy.disabled_packs.is_empty() {
            next_packs.insert(
                OCR_PACKS_DISABLED_PACKS_KEY.to_owned(),
                Value::Array(
                    policy
                        .disabled_packs
                        .iter()
                        .cloned()
                        .map(Value::String)
                        .collect(),
                ),
            );
        }
        ocr_obj.insert(OCR_PACKS_KEY.to_owned(), Value::Object(next_packs));
    }

    if ocr_obj.is_empty() {
        config.remove(OCR_SECTION_KEY);
    } else {
        config.insert(OCR_SECTION_KEY.to_owned(), Value::Object(ocr_obj));
    }

    config.get(OCR_SECTION_KEY) != existing_ocr_before.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn absent_ocr_section_reads_as_default_and_prunes_on_return_to_default() {
        let mut config = Map::new();
        let default = read_journal_ocr_pack_policy_strict(&config).unwrap();
        assert!(default.is_default());
        assert!(default.auto_download);
        assert!(default.disabled_packs.is_empty());

        // Writing default leaves config untouched (no empty ocr object).
        assert!(!apply_journal_ocr_pack_policy(&mut config, &default));
        assert!(!config.contains_key(OCR_SECTION_KEY));

        // Recording an opt-out writes only the owner delta (omits default auto_download: true).
        let mut opted_out = default.clone();
        assert!(opted_out.disable_pack("te"));
        assert!(apply_journal_ocr_pack_policy(&mut config, &opted_out));
        assert!(config["ocr"]["packs"].get("auto_download").is_none());
        assert_eq!(config["ocr"]["packs"]["disabled_packs"], json!(["te"]));
        assert_eq!(
            read_journal_ocr_pack_policy_strict(&config).unwrap(),
            opted_out
        );

        // Turning auto_download off with empty disabled_packs omits disabled_packs.
        let mut manual_only = default.clone();
        manual_only.auto_download = false;
        assert!(apply_journal_ocr_pack_policy(&mut config, &manual_only));
        assert_eq!(config["ocr"]["packs"]["auto_download"], json!(false));
        assert!(config["ocr"]["packs"].get("disabled_packs").is_none());
        assert_eq!(
            read_journal_ocr_pack_policy_strict(&config).unwrap(),
            manual_only
        );

        opted_out.enable_pack("te");
        assert!(opted_out.is_default());
        assert!(apply_journal_ocr_pack_policy(&mut config, &opted_out));
        assert!(!config.contains_key(OCR_SECTION_KEY));
    }

    #[test]
    fn preserves_unknown_siblings_future_pack_ids_and_survives_language_switches() {
        let mut config = json!({
            "identity": { "language": "te" },
            "ocr": {
                "future_ocr_sibling": "keep-me",
                "packs": {
                    "auto_download": false,
                    "disabled_packs": ["te", "future-myanmar-v2"],
                    "future_pack_field": 42
                }
            }
        })
        .as_object()
        .unwrap()
        .clone();

        let mut policy = read_journal_ocr_pack_policy_strict(&config).unwrap();
        assert!(!policy.auto_download);
        assert!(policy.is_disabled("te"));
        assert!(policy.is_disabled("future-myanmar-v2"));

        // Switching identity.language leaves ocr.packs completely untouched.
        config
            .get_mut("identity")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("language".into(), json!("hi"));
        let after_lang = read_journal_ocr_pack_policy_strict(&config).unwrap();
        assert_eq!(after_lang, policy);

        // Enabling "te" and turning auto_download back on keeps unknown siblings and future-myanmar-v2.
        policy.auto_download = true;
        assert!(policy.enable_pack("te"));
        assert!(apply_journal_ocr_pack_policy(&mut config, &policy));
        assert_eq!(config["ocr"]["future_ocr_sibling"], json!("keep-me"));
        assert_eq!(config["ocr"]["packs"]["future_pack_field"], json!(42));
        assert_eq!(
            config["ocr"]["packs"]["disabled_packs"],
            json!(["future-myanmar-v2"])
        );

        // Even after clearing future-myanmar-v2, unknown future_pack_field keeps ocr.packs,
        // and removing future_pack_field leaves future_ocr_sibling intact while pruning packs.
        policy.enable_pack("future-myanmar-v2");
        assert!(apply_journal_ocr_pack_policy(&mut config, &policy));
        assert!(config["ocr"].get("packs").is_some());

        config["ocr"]["packs"]
            .as_object_mut()
            .unwrap()
            .remove("future_pack_field");
        assert!(apply_journal_ocr_pack_policy(&mut config, &policy));
        assert!(config["ocr"].get("packs").is_none());
        assert_eq!(config["ocr"]["future_ocr_sibling"], json!("keep-me"));
    }

    #[test]
    fn strict_reader_rejects_malformed_shapes_and_invalid_slugs() {
        for bad in [
            json!({ "ocr": "bad" }),
            json!({ "ocr": { "packs": 123 } }),
            json!({ "ocr": { "packs": { "auto_download": "yes" } } }),
            json!({ "ocr": { "packs": { "disabled_packs": "te" } } }),
            json!({ "ocr": { "packs": { "disabled_packs": [123] } } }),
            json!({ "ocr": { "packs": { "disabled_packs": ["../escape"] } } }),
            json!({ "ocr": { "packs": { "disabled_packs": ["UPPER"] } } }),
        ] {
            assert!(
                read_journal_ocr_pack_policy_strict(bad.as_object().unwrap()).is_err(),
                "expected malformed config to fail: {bad}"
            );
        }
    }
}
