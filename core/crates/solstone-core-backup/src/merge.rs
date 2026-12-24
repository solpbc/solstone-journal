// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value};

use crate::defaults::backup_defaults;

/// Keys whose `null` isn't "not set", each found once in the defaults. Backup
/// can't name a setup without a mode or run on null credentials, and a restore's
/// counts are "not known".
const KEPT_NULLS: [&str; 6] = [
    "mode",
    "credentials",
    "files_expected",
    "files_restored",
    "bytes_expected",
    "bytes_restored",
];

/// A backup setting that isn't what its writers store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamagedSetting {
    Section,
    Enabled,
    LastBackup,
    Mode,
    Credentials,
}

/// The first backup setting that can't be taken for the owner's choice or for a
/// recorded result. A caller that must not read damage as "off" or "never ran"
/// asks this before it trusts [`merge_backup_config`].
pub fn damaged_backup_setting(config: &Map<String, Value>) -> Option<DamagedSetting> {
    let section = config.get("backup")?;
    let Some(section) = section.as_object() else {
        return Some(DamagedSetting::Section);
    };
    let damaged = |value: Option<&Value>, fits: fn(&Value) -> bool| value.is_some_and(|v| !fits(v));
    if damaged(section.get("enabled"), Value::is_boolean) {
        Some(DamagedSetting::Enabled)
    } else if damaged(section.get("last_backup"), Value::is_object) {
        Some(DamagedSetting::LastBackup)
    } else if damaged(section.get("mode"), |mode| {
        matches!(mode.as_str(), Some("byo" | "operated"))
    }) {
        Some(DamagedSetting::Mode)
    } else if damaged(
        section
            .get("destination")
            .and_then(|d| d.get("credentials")),
        Value::is_object,
    ) {
        Some(DamagedSetting::Credentials)
    } else {
        None
    }
}

/// The backup settings with every default filled in. A `null` is "not set" and
/// takes its default. One with no default stays, because an absent key means
/// something else there.
pub fn merge_backup_config(config: &Map<String, Value>) -> Map<String, Value> {
    let raw = config.get("backup").and_then(Value::as_object);
    merge_defaults(&backup_defaults(), raw)
}

fn merge_defaults(
    defaults: &Map<String, Value>,
    raw: Option<&Map<String, Value>>,
) -> Map<String, Value> {
    let mut merged = defaults.clone();
    for (key, value) in raw.into_iter().flatten() {
        let value = match (defaults.get(key), value) {
            (Some(default), Value::Null) if !KEPT_NULLS.contains(&key.as_str()) => default.clone(),
            (Some(Value::Object(default)), Value::Object(value)) => {
                Value::Object(merge_defaults(default, Some(value)))
            }
            _ => value.clone(),
        };
        merged.insert(key.clone(), value);
    }
    merged
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn partial_legacy_backup_deep_merges_populated_nested_values() {
        let config = serde_json::from_value(json!({
            "backup": {
                "enabled": true,
                "destination": {"repository": "s3:bucket/repo"},
                "retention": {"daily": 99},
                "last_offload": {"status": "ok", "files_marked": 42}
            }
        }))
        .unwrap();

        let merged = merge_backup_config(&config);
        assert_eq!(
            merged.keys().collect::<Vec<_>>(),
            backup_defaults().keys().collect::<Vec<_>>()
        );
        assert_eq!(merged["enabled"], true);
        assert_eq!(merged["destination"]["repository"], "s3:bucket/repo");
        assert_eq!(merged["destination"]["backend"], Value::Null);
        assert_eq!(merged["retention"]["daily"], 99);
        assert_eq!(merged["retention"]["hourly"], 24);
        assert_eq!(merged["last_offload"]["status"], "ok");
        assert_eq!(merged["last_offload"]["files_marked"], 42);
        assert_eq!(merged["last_offload"]["bytes_marked"], 0);
    }

    #[test]
    fn scalar_and_array_replace_default_objects() {
        let config = serde_json::from_value(json!({
            "backup": {"retention": 7, "destination": []}
        }))
        .unwrap();

        let merged = merge_backup_config(&config);
        assert_eq!(merged["retention"], 7);
        assert_eq!(merged["destination"], json!([]));
    }

    #[test]
    fn unknown_backup_keys_survive_merge() {
        let config = serde_json::from_value(json!({
            "backup": {"future_backup_field": {"populated": true}}
        }))
        .unwrap();

        let merged = merge_backup_config(&config);
        assert_eq!(merged["future_backup_field"], json!({"populated": true}));
    }

    #[test]
    fn null_is_not_set_wherever_there_is_a_default() {
        let config = serde_json::from_value(json!({
            "backup": {
                "enabled": null,
                "destination": null,
                "retention": {"daily": null, "weekly": 9},
                "last_backup": {"status": "error", "last_success": null},
                "last_offload": {"last_marked_time": null},
                "pending_key_revocation": null
            }
        }))
        .unwrap();

        let merged = merge_backup_config(&config);
        let defaults = backup_defaults();
        assert_eq!(merged["enabled"], false);
        assert_eq!(merged["destination"], defaults["destination"]);
        assert_eq!(merged["retention"]["daily"], defaults["retention"]["daily"]);
        assert_eq!(merged["retention"]["weekly"], 9);
        // A null with no default is a fact of its own, not an absent key.
        for (section, key) in [
            ("last_backup", "last_success"),
            ("last_offload", "last_marked_time"),
        ] {
            assert_eq!(merged[section].get(key), Some(&Value::Null), "{key}");
        }
        assert_eq!(merged.get("pending_key_revocation"), Some(&Value::Null));
        let config = json!({"backup": {"mode": null, "destination": {"credentials": null}}});
        let merged = merge_backup_config(config.as_object().unwrap());
        assert_eq!(merged["mode"], Value::Null);
        assert_eq!(merged["destination"]["credentials"], Value::Null);
    }

    #[test]
    fn restore_counts_keep_unknown_apart_from_none() {
        let counts = [
            "files_expected",
            "files_restored",
            "bytes_expected",
            "bytes_restored",
        ];
        for count in [Value::Null, json!(0), json!(4)] {
            let mut restore = Map::from_iter([("segments_selected".to_owned(), Value::Null)]);
            for key in counts {
                restore.insert(key.to_owned(), count.clone());
            }
            let config = serde_json::from_value(json!({"backup": {"last_restore": restore}}));
            let merged = merge_backup_config(&config.unwrap());
            for key in counts {
                assert_eq!(merged["last_restore"][key], count, "{key}");
            }
            assert_eq!(merged["last_restore"]["segments_selected"], 0);
        }
        let config = serde_json::from_value(json!({"backup": {"last_restore": {"status": "ok"}}}));
        let merged = merge_backup_config(&config.unwrap());
        for key in counts {
            assert_eq!(merged["last_restore"][key], 0, "{key}");
        }
    }

    #[test]
    fn damage_is_named_and_a_setting_that_is_absent_is_not_damage() {
        use DamagedSetting::*;
        for (backup, damaged) in [
            (json!(null), Some(Section)),
            (json!([]), Some(Section)),
            (json!({"enabled": null}), Some(Enabled)),
            (json!({"enabled": "yes"}), Some(Enabled)),
            (json!({"last_backup": null}), Some(LastBackup)),
            (json!({"last_backup": "ok"}), Some(LastBackup)),
            (json!({"mode": null}), Some(Mode)),
            (json!({"mode": "other"}), Some(Mode)),
            (
                json!({"destination": {"credentials": null}}),
                Some(Credentials),
            ),
            (
                json!({"destination": {"credentials": []}}),
                Some(Credentials),
            ),
            (
                json!({"enabled": 1, "last_backup": 1, "mode": 1}),
                Some(Enabled),
            ),
            (json!({"last_backup": 1, "mode": 1}), Some(LastBackup)),
            (json!({}), None),
            (json!({"destination": null, "paused_at": "x"}), None),
            (
                json!({"enabled": true, "mode": "operated", "last_backup": {}}),
                None,
            ),
        ] {
            let config = Map::from_iter([("backup".to_owned(), backup.clone())]);
            assert_eq!(damaged_backup_setting(&config), damaged, "{backup}");
        }
        assert_eq!(damaged_backup_setting(&Map::new()), None);
    }

    #[test]
    fn fresh_and_legacy_empty_shapes_merge_independently() {
        let fresh = merge_backup_config(&Map::new());
        let legacy = merge_backup_config(&serde_json::from_value(json!({"backup": {}})).unwrap());
        assert_eq!(fresh, backup_defaults());
        assert_eq!(legacy, backup_defaults());
    }
}
