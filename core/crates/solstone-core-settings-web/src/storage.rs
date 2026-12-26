// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::PathBuf;

use axum::{
    body::Bytes,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Map, Value, json};
use solstone_core_convey_http::window_catalog::{figure, strings, text};
use solstone_core_retention::policy::{policy_from_journal_config, policy_would_release};

use crate::http::{invalid_config_value, json_response, settings_operation_failed_with_detail};
use crate::request_body::{JsonBody, json_body};
use solstone_core_system::schedule;

fn human_gb(bytes: u64) -> String {
    let mut value = bytes as f64;
    for unit in ["B", "KB", "MB", "GB", "TB"] {
        if value < 1000.0 {
            return if unit == "B" {
                format!("{} B", bytes)
            } else {
                format!("{value:.1} {unit}")
            };
        }
        value /= 1000.0;
    }
    format!("{value:.1} PB")
}

pub async fn get(locale: &'static str, journal_root: PathBuf) -> Response {
    match tokio::task::spawn_blocking(move || {
        let summary = solstone_core_retention::compute_storage_summary(&journal_root)
            .map_err(|error| error.to_string())?;
        let config = read_config(&journal_root)?;
        let mut payload = config_payload(&journal_root, &config);
        payload["summary"] = json!({
            "raw_media_bytes": summary.raw_media_bytes,
            "raw_media_human": figure(locale, &human_gb(summary.raw_media_bytes)),
            "derived_bytes": summary.derived_bytes,
            "derived_human": figure(locale, &human_gb(summary.derived_bytes)),
            "total_segments": summary.total_segments,
            "segments_with_raw": summary.segments_with_raw,
            "segments_purged": summary.segments_purged,
            "segments_missing_unrecorded": summary.segments_missing_unrecorded,
            "segments_damaged_zero_byte": summary.segments_damaged_zero_byte,
        });
        payload["warnings"] = json!(storage_warnings(
            locale,
            &summary,
            config.get("retention").and_then(Value::as_object),
            &config,
            disk_percent(&journal_root)
        ));
        Ok::<_, String>(payload)
    })
    .await
    {
        Ok(Ok(payload)) => json_response(payload),
        Ok(Err(detail)) => read_failed(
            "storage_measurement_failed",
            text(locale, "journal.window.settings.storage.storage.measure"),
            detail,
        ),
        Err(error) => read_failed(
            "storage_measurement_failed",
            text(locale, "journal.window.settings.storage.storage.measure"),
            error.to_string(),
        ),
    }
}

/// How many entries of the deletion record the history view reads.
const REMOVAL_HISTORY_LIMIT: usize = 200;

/// The history as the page shows it: its entries as they are kept, and for
/// originals what was released, as the trash says it.
fn history_view(history: &solstone_core_removals::History) -> Value {
    let mut view = json!(history);
    for (entry, shown) in history
        .entries
        .iter()
        .zip(view["entries"].as_array_mut().into_iter().flatten())
    {
        if let solstone_core_removals::Unit::Originals { files, .. } = &entry.unit {
            shown["unit"]["modalities"] =
                json!(solstone_core_retention::original_trash::modalities(files));
        }
    }
    view
}

/// The newest entries of the journal's deletion record, newest first, and how
/// many it holds. Read only: nothing here changes the record.
pub async fn removals(locale: &'static str, journal_root: PathBuf) -> Response {
    match tokio::task::spawn_blocking(move || {
        solstone_core_removals::history(&journal_root, REMOVAL_HISTORY_LIMIT)
            .map(|history| history_view(&history))
            .map_err(|error| error.to_string())
    })
    .await
    {
        Ok(Ok(history)) => json_response(history),
        Ok(Err(detail)) => read_failed(
            "removal_history_unreadable",
            text(locale, "journal.window.settings.storage.history.read"),
            detail,
        ),
        Err(error) => read_failed(
            "removal_history_unreadable",
            text(locale, "journal.window.settings.storage.history.read"),
            error.to_string(),
        ),
    }
}

pub async fn get_config(locale: &'static str, journal_root: PathBuf) -> Response {
    match read_config(&journal_root) {
        Ok(config) => {
            let keep_empty_audio = policy_from_journal_config(&config)
                .empty_audio_rule
                .period
                .is_none();
            let mut payload = config_payload(&journal_root, &config);
            // Storage policy is still readable if only the separate schedule file is damaged.
            payload["maintenance_time"] = match schedule::maintenance_time(&journal_root) {
                Ok(time) => json!(time),
                Err(error) => {
                    log::warn!("could not read daily maintenance time: {error}");
                    Value::Null
                }
            };
            if let Some(retention) = payload.get_mut("retention").and_then(Value::as_object_mut) {
                retention.insert("keep_empty_audio".to_owned(), json!(keep_empty_audio));
            }
            json_response(payload)
        }
        Err(detail) => read_failed(
            "storage_config_failed",
            text(locale, "journal.window.settings.storage.storage.config"),
            detail,
        ),
    }
}

pub async fn set_maintenance_time(
    locale: &'static str,
    journal_root: PathBuf,
    body: Bytes,
) -> Response {
    let JsonBody::Value(request) = json_body(body) else {
        return crate::http::missing_request_body(locale);
    };
    let Some(time) = request
        .get("maintenance_time")
        .and_then(Value::as_str)
        .filter(|time| schedule::valid_maintenance_time(time))
    else {
        return invalid_config_value(
            locale,
            text(locale, "journal.window.settings.maintenance.time.invalid"),
        );
    };
    let time = time.to_owned();
    match tokio::task::spawn_blocking(move || {
        schedule::set_maintenance_time(&journal_root, &time).map(|()| time)
    })
    .await
    {
        Ok(Ok(time)) => json_response(json!({"maintenance_time": time})),
        Ok(Err(error)) => settings_operation_failed_with_detail(locale, error.to_string()),
        Err(error) => settings_operation_failed_with_detail(locale, error.to_string()),
    }
}

fn read_config(journal_root: &std::path::Path) -> Result<Map<String, Value>, String> {
    solstone_core_journal_config::read_journal_config(journal_root)
        .map(|loaded| loaded.config.unwrap_or_default())
        .map_err(|error| error.to_string())
}

pub(crate) fn read_failed(code: &str, message: impl Into<String>, detail: String) -> Response {
    solstone_core_convey_http::envelope::error_envelope(
        code,
        message,
        detail,
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .into_response()
}

fn config_payload(journal_root: &std::path::Path, config: &Map<String, Value>) -> Value {
    let retention = config.get("retention").and_then(Value::as_object);
    let raw_media = retention
        .and_then(|values| values.get("raw_media"))
        .cloned()
        .unwrap_or(json!("keep"));
    let raw_media_days = retention
        .and_then(|values| values.get("raw_media_days"))
        .cloned()
        .unwrap_or(Value::Null);
    let per_stream = retention.and_then(|values| values.get("per_stream")).and_then(Value::as_object).cloned().unwrap_or_default().into_iter().map(|(name, policy)| {
        let policy = policy.as_object();
        (name, json!({"raw_media": policy.and_then(|values| values.get("raw_media")).cloned().unwrap_or(json!("keep")), "raw_media_days": policy.and_then(|values| values.get("raw_media_days")).cloned().unwrap_or(Value::Null)}))
    }).collect::<Map<_, _>>();
    let logs = retention
        .and_then(|values| values.get("journal_logs"))
        .and_then(Value::as_object);
    json!({
        "retention": {"raw_media": raw_media, "raw_media_days": raw_media_days, "per_stream": per_stream, "journal_logs": {"enabled": logs.and_then(|values| values.get("enabled")).cloned().unwrap_or(json!(true)), "days": logs.and_then(|values| values.get("days")).cloned().unwrap_or(json!(30))}},
        "streams": streams(journal_root),
    })
}

fn streams(journal_root: &std::path::Path) -> Vec<Value> {
    solstone_core_segment::list_stream_records_tolerant(journal_root)
        .ok()
        .map(|listing| listing.records)
        .unwrap_or_default()
        .into_iter()
        .map(|(_, state)| json!({"name": state.get("name").and_then(Value::as_str).unwrap_or("")}))
        .collect()
}

fn storage_warnings(
    locale: &str,
    summary: &solstone_core_retention::StorageSummary,
    retention: Option<&Map<String, Value>>,
    config: &Map<String, Value>,
    disk_percent: Option<f64>,
) -> Vec<Value> {
    let retention = retention.cloned().unwrap_or_default();
    let keep_mode = !policy_would_release(&policy_from_journal_config(config));
    let nudge = text(
        locale,
        "journal.window.settings.storage.warning.no.automatic.removal",
    );
    let mut warnings = Vec::new();
    let disk_threshold = retention
        .get("storage_warning_disk_percent")
        .and_then(Value::as_f64)
        .or_else(|| {
            retention
                .get("storage_warning_disk_percent")
                .is_none()
                .then_some(80.0)
        });
    if let (Some(threshold), Some(current)) = (disk_threshold, disk_percent)
        && current >= threshold
    {
        let mut message = strings(
            locale,
            "journal.window.settings.storage.warning.disk",
            [
                ("current", &current.to_string()),
                ("threshold", &threshold.to_string()),
            ],
        );
        if keep_mode {
            message.push(' ');
            message.push_str(&nudge);
        }
        warnings.push(json!({"level": "warning", "type": "disk_percent", "message": message, "current": current, "threshold": threshold}));
    }
    if let Some(threshold) = retention
        .get("storage_warning_raw_media_gb")
        .and_then(Value::as_f64)
    {
        let current = round(summary.raw_media_bytes as f64 / 1000_f64.powi(3), 2);
        if current >= threshold {
            let mut message = strings(
                locale,
                "journal.window.settings.storage.warning.media.gb",
                [
                    ("current", &current.to_string()),
                    ("threshold", &threshold.to_string()),
                ],
            );
            if keep_mode {
                message.push(' ');
                message.push_str(&nudge);
            }
            warnings.push(json!({"level": "warning", "type": "raw_media_gb", "message": message, "current": current, "threshold": threshold}));
        }
    }
    warnings
}

#[cfg(unix)]
fn disk_percent(journal_root: &std::path::Path) -> Option<f64> {
    let stats = nix::sys::statvfs::statvfs(journal_root).ok()?;
    let total = stats.blocks() as f64;
    (total > 0.0).then(|| round((total - stats.blocks_free() as f64) / total * 100.0, 1))
}

#[cfg(windows)]
fn disk_percent(journal_root: &std::path::Path) -> Option<f64> {
    let space = solstone_core_journal_io::windows_disk_space(journal_root).ok()?;
    let total = space.total_bytes as f64;
    (total > 0.0).then(|| round((total - space.available_bytes as f64) / total * 100.0, 1))
}

#[cfg(not(any(unix, windows)))]
fn disk_percent(_journal_root: &std::path::Path) -> Option<f64> {
    None
}

fn round(value: f64, places: i32) -> f64 {
    let scale = 10_f64.powi(places);
    (value * scale).round() / scale
}

#[cfg(test)]
mod tests {
    use solstone_core_convey_http::window_catalog::ENGLISH;
    use std::fs;

    use serde_json::{Map, Value, json};
    use tempfile::TempDir;

    use super::{storage_warnings, streams};

    async fn body(response: axum::response::Response) -> Value {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn configuration_does_not_depend_on_accounting_and_matches_full_projection() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        fs::create_dir(root.join("config")).unwrap();
        fs::write(root.join("config/journal.json"), r#"{"retention":{"raw_media":"days","raw_media_days":14,"per_stream":{"phone":{"raw_media":"days"}},"journal_logs":{"enabled":false,"days":9}}}"#).unwrap();
        let before = fs::read(root.join("config/journal.json")).unwrap();
        let mut config = body(super::get_config(ENGLISH, root.to_owned()).await).await;
        let full = body(super::get(ENGLISH, root.to_owned()).await).await;
        assert_eq!(config["retention"]["keep_empty_audio"], false);
        assert!(full["retention"].get("keep_empty_audio").is_none());
        config["retention"]
            .as_object_mut()
            .unwrap()
            .remove("keep_empty_audio");
        assert_eq!(config["retention"], full["retention"]);
        assert_eq!(config["streams"], full["streams"]);
        assert!(config.get("summary").is_none());
        assert_eq!(
            config["retention"]["per_stream"]["phone"]["raw_media_days"],
            Value::Null
        );
        fs::write(root.join("chronicle"), "cannot scan").unwrap();
        assert_eq!(
            super::get_config(ENGLISH, root.to_owned()).await.status(),
            200
        );
        let failed = super::get(ENGLISH, root.to_owned()).await;
        assert_eq!(failed.status(), 500);
        assert_eq!(
            body(failed).await["reason_code"],
            "storage_measurement_failed"
        );
        assert_eq!(fs::read(root.join("config/journal.json")).unwrap(), before);
    }

    #[tokio::test]
    async fn get_config_projects_keep_empty_audio_correctly() {
        // 1. legacy true + stored processed -> true
        {
            let temporary = TempDir::new().unwrap();
            let root = temporary.path();
            fs::create_dir(root.join("config")).unwrap();
            let conf = json!({
                "retention": {"raw_media": "keep", "empty_audio": "processed"},
                "transcribe": {"preserve_all": true}
            });
            fs::write(
                root.join("config/journal.json"),
                serde_json::to_string(&conf).unwrap(),
            )
            .unwrap();
            let response = body(super::get_config(ENGLISH, root.to_owned()).await).await;
            assert_eq!(response["retention"]["keep_empty_audio"], true);
        }
        // 2. no legacy + stored processed -> false
        {
            let temporary = TempDir::new().unwrap();
            let root = temporary.path();
            fs::create_dir(root.join("config")).unwrap();
            let conf = json!({
                "retention": {"raw_media": "keep", "empty_audio": "processed"}
            });
            fs::write(
                root.join("config/journal.json"),
                serde_json::to_string(&conf).unwrap(),
            )
            .unwrap();
            let response = body(super::get_config(ENGLISH, root.to_owned()).await).await;
            assert_eq!(response["retention"]["keep_empty_audio"], false);
        }
        // 3. no legacy + stored keep -> true
        {
            let temporary = TempDir::new().unwrap();
            let root = temporary.path();
            fs::create_dir(root.join("config")).unwrap();
            let conf = json!({
                "retention": {"raw_media": "keep", "empty_audio": "keep"}
            });
            fs::write(
                root.join("config/journal.json"),
                serde_json::to_string(&conf).unwrap(),
            )
            .unwrap();
            let response = body(super::get_config(ENGLISH, root.to_owned()).await).await;
            assert_eq!(response["retention"]["keep_empty_audio"], true);
        }
        // 4. no retention at all -> false
        {
            let temporary = TempDir::new().unwrap();
            let root = temporary.path();
            fs::create_dir(root.join("config")).unwrap();
            let conf = json!({
                "setup": {"completed_at": 1_700_000_000_000_i64}
            });
            fs::write(
                root.join("config/journal.json"),
                serde_json::to_string(&conf).unwrap(),
            )
            .unwrap();
            let response = body(super::get_config(ENGLISH, root.to_owned()).await).await;
            assert_eq!(response["retention"]["keep_empty_audio"], false);
        }
    }

    #[tokio::test]
    async fn absent_config_uses_defaults_but_corrupt_config_is_an_error() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        fs::create_dir(root.join("config")).unwrap();
        let config = body(super::get_config(ENGLISH, root.to_owned()).await).await;
        assert_eq!(config["retention"]["raw_media"], "keep");
        assert_eq!(config["retention"]["journal_logs"]["days"], 30);
        fs::write(root.join("config/journal.json"), "{").unwrap();
        assert_eq!(
            super::get_config(ENGLISH, root.to_owned()).await.status(),
            500
        );
        assert_eq!(
            fs::read_to_string(root.join("config/journal.json")).unwrap(),
            "{"
        );
    }

    #[test]
    fn storage_warnings_cover_current_disk_and_media_without_replaying_offload_history() {
        let summary = solstone_core_retention::StorageSummary {
            raw_media_bytes: 1000_u64.pow(3),
            ..Default::default()
        };
        let config: Map<String, Value> = serde_json::from_value(json!({
            "retention": {"raw_media": "keep", "storage_warning_disk_percent": 80, "storage_warning_raw_media_gb": 1},
            "backup": {"offload": {"enabled": true}, "last_offload": {"status": "stalled", "reason": "locked"}},
        }))
        .expect("config object");
        let warnings = storage_warnings(
            ENGLISH,
            &summary,
            config.get("retention").and_then(Value::as_object),
            &config,
            Some(87.3),
        );
        assert_eq!(warnings.len(), 2);
        assert_eq!(warnings[0]["type"], "disk_percent");
        assert_eq!(warnings[1]["type"], "raw_media_gb");
        assert_eq!(warnings[1]["current"], 1.0);
        assert_eq!(warnings[1]["threshold"], 1.0);
        assert!(warnings[1]["message"].as_str().unwrap().contains("1 GB"));
        let history_only = storage_warnings(
            ENGLISH,
            &summary,
            config.get("retention").and_then(Value::as_object),
            &config,
            Some(10.0),
        );
        assert_eq!(history_only.len(), 1);
        assert_eq!(history_only[0]["type"], "raw_media_gb");
        let below_threshold = solstone_core_retention::StorageSummary::default();
        assert!(
            storage_warnings(
                ENGLISH,
                &below_threshold,
                config.get("retention").and_then(Value::as_object),
                &config,
                Some(10.0),
            )
            .is_empty()
        );
    }

    #[test]
    fn streams_skip_malformed_records() {
        let temporary = TempDir::new().expect("temporary journal");
        let directory = temporary.path().join("streams");
        fs::create_dir_all(&directory).expect("streams directory");
        fs::write(directory.join("good.json"), r#"{"name":"good"}"#).expect("valid stream");
        fs::write(directory.join("broken.json"), "not JSON").expect("invalid stream");
        assert_eq!(streams(temporary.path()), vec![json!({"name": "good"})]);
    }

    #[test]
    fn storage_warnings_nudge_depends_on_would_release() {
        let summary = solstone_core_retention::StorageSummary {
            raw_media_bytes: 2 * 1000_u64.pow(3),
            ..Default::default()
        };
        let nudge = "your journal is set to always retain original media";

        // 1. raw_media: "keep", empty_audio absent -> releases empty audio -> would_release is true -> NO nudge
        let config1: Map<String, Value> = serde_json::from_value(json!({
            "retention": {"raw_media": "keep", "storage_warning_raw_media_gb": 1}
        }))
        .unwrap();
        let w1 = storage_warnings(
            ENGLISH,
            &summary,
            config1.get("retention").and_then(Value::as_object),
            &config1,
            None,
        );
        assert!(!w1[0]["message"].as_str().unwrap().contains(nudge));

        // 2. raw_media: "keep", empty_audio: "keep" -> would_release is false -> NUDGE present
        let config2: Map<String, Value> = serde_json::from_value(json!({
            "retention": {"raw_media": "keep", "empty_audio": "keep", "storage_warning_raw_media_gb": 1}
        }))
        .unwrap();
        let w2 = storage_warnings(
            ENGLISH,
            &summary,
            config2.get("retention").and_then(Value::as_object),
            &config2,
            None,
        );
        assert!(w2[0]["message"].as_str().unwrap().contains(nudge));

        // 3. raw_media: "keep", transcribe.preserve_all: true -> would_release is false -> NUDGE present
        let config3: Map<String, Value> = serde_json::from_value(json!({
            "retention": {"raw_media": "keep", "storage_warning_raw_media_gb": 1},
            "transcribe": {"preserve_all": true}
        }))
        .unwrap();
        let w3 = storage_warnings(
            ENGLISH,
            &summary,
            config3.get("retention").and_then(Value::as_object),
            &config3,
            None,
        );
        assert!(w3[0]["message"].as_str().unwrap().contains(nudge));

        // 4. raw_media: "days" -> would_release is true -> NO nudge
        let config4: Map<String, Value> = serde_json::from_value(json!({
            "retention": {"raw_media": "days", "raw_media_days": 7, "storage_warning_raw_media_gb": 1}
        }))
        .unwrap();
        let w4 = storage_warnings(
            ENGLISH,
            &summary,
            config4.get("retention").and_then(Value::as_object),
            &config4,
            None,
        );
        assert!(!w4[0]["message"].as_str().unwrap().contains(nudge));
    }

    #[tokio::test]
    async fn omitted_per_stream_raw_media_days_projects_null_and_round_trip_stays_kept() {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        fs::create_dir(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            json!({
                "retention": {
                    "raw_media": "days",
                    "raw_media_days": 30,
                    "per_stream": {
                        "phone": { "raw_media": "days" },
                        "kept": { "raw_media": "keep" },
                        "processed": { "raw_media": "processed" },
                        "empty": {},
                        "explicit_null": { "raw_media": "days", "raw_media_days": null },
                        "explicit_zero": { "raw_media": "days", "raw_media_days": 0 },
                        "explicit_days": { "raw_media": "days", "raw_media_days": 14 }
                    }
                }
            })
            .to_string(),
        )
        .unwrap();

        let config = body(super::get_config(ENGLISH, root.to_owned()).await).await;
        let full = body(super::get(ENGLISH, root.to_owned()).await).await;
        for payload in [&config, &full] {
            let streams = &payload["retention"]["per_stream"];
            assert_eq!(streams["phone"]["raw_media_days"], Value::Null);
            assert_eq!(streams["kept"]["raw_media_days"], Value::Null);
            assert_eq!(streams["processed"]["raw_media_days"], Value::Null);
            assert_eq!(streams["empty"]["raw_media"], "keep");
            assert_eq!(streams["empty"]["raw_media_days"], Value::Null);
            assert_eq!(streams["explicit_null"]["raw_media_days"], Value::Null);
            assert_eq!(streams["explicit_zero"]["raw_media_days"], 0);
            assert_eq!(streams["explicit_days"]["raw_media_days"], 14);
        }

        // Round-tripping the projected per_stream (without explicit_zero, which PUT rejects)
        // while updating another stream or setting global retention to keep must NOT arm phone.
        let mut round_trip = config["retention"]["per_stream"]
            .as_object()
            .unwrap()
            .clone();
        round_trip.remove("explicit_zero");
        round_trip.insert("other".to_owned(), json!({"raw_media": "keep"}));
        let put_body = serde_json::to_vec(&json!({
            "raw_media": "keep",
            "raw_media_days": null,
            "per_stream": round_trip,
        }))
        .unwrap();
        let response = crate::retention::update(
            ENGLISH,
            root.to_owned(),
            solstone_core_journal_io::LockOptions::default(),
            axum::body::Bytes::from(put_body),
        )
        .await;
        assert_eq!(response.status(), 200);

        let saved: Map<String, Value> =
            serde_json::from_slice(&fs::read(root.join("config/journal.json")).unwrap()).unwrap();
        let effective = super::policy_from_journal_config(&saved);
        assert_eq!(effective.rule_for("phone").period, None);
        assert_eq!(effective.rule_for("empty").period, None);
        assert_eq!(
            effective.rule_for("explicit_days").period,
            Some(solstone_core_retention::policy::Days(14))
        );

        // Malformed global raw_media_days must not leak into per_stream entries and block writes.
        fs::write(
            root.join("config/journal.json"),
            json!({
                "retention": {
                    "raw_media": "days",
                    "raw_media_days": "ninety",
                    "per_stream": { "tmux": { "raw_media": "processed" } }
                }
            })
            .to_string(),
        )
        .unwrap();
        let malformed = body(super::get_config(ENGLISH, root.to_owned()).await).await;
        assert_eq!(
            malformed["retention"]["per_stream"]["tmux"]["raw_media_days"],
            Value::Null
        );
        let recover_body = serde_json::to_vec(&json!({
            "raw_media": "keep",
            "raw_media_days": null,
            "per_stream": malformed["retention"]["per_stream"],
        }))
        .unwrap();
        let recover = crate::retention::update(
            ENGLISH,
            root.to_owned(),
            solstone_core_journal_io::LockOptions::default(),
            axum::body::Bytes::from(recover_body),
        )
        .await;
        assert_eq!(recover.status(), 200);
    }
}
