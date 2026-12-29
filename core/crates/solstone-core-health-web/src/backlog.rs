// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value, json};
use solstone_core_convey_http::window_catalog::text;

pub fn load(root: &std::path::Path) -> (Option<String>, Option<Map<String, Value>>) {
    let Ok(Value::Object(obj)) = solstone_core_system_health::read_health_observation(root) else {
        return (None, None);
    };
    let generated_at = obj
        .get("generated_at")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let backlog = obj.get("backlog").and_then(Value::as_object).cloned();
    (generated_at, backlog)
}

pub fn count(value: Option<&Value>) -> f64 {
    let Some(value) = value else {
        return 0.0;
    };
    let value = match value {
        Value::Bool(value) => Some(f64::from(*value)),
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    };
    value
        .filter(|n: &f64| n.is_finite() && *n > 0.0)
        .unwrap_or(0.0)
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(number) => number.as_f64().is_some_and(|number| number != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(values) => !values.is_empty(),
        Value::Object(values) => !values.is_empty(),
    }
}

pub fn is_degraded(backlog: Option<&Map<String, Value>>) -> bool {
    backlog.is_some_and(|backlog| backlog.get("degraded") == Some(&Value::Bool(true)))
}

pub fn stuck_rows(backlog: Option<&Map<String, Value>>, locale: &str) -> Vec<Value> {
    let Some(backlog) = backlog else {
        return Vec::new();
    };
    if is_degraded(Some(backlog)) {
        return Vec::new();
    }
    let errors = backlog.get("errors").and_then(Value::as_array);
    backlog
        .get("days")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .filter_map(|day| {
            let error = day.get("error").filter(|value| truthy(value)).or_else(|| {
                errors
                    .and_then(|errors| errors.iter().find(|item| item.get("day") == day.get("day")))
            });
            if day.get("state").and_then(Value::as_str) != Some("stuck") && error.is_none() {
                return None;
            }
            let depth = count(day.get("segments")) + count(day.get("units"));
            let mut row = Map::new();
            row.insert(
                "day".to_owned(),
                day.get("day").cloned().unwrap_or(Value::Null),
            );
            row.insert(
                "reason".to_owned(),
                Value::String(solstone_core_system_health::backlog_day_reason_copy_in(
                    day, locale,
                )),
            );
            row.insert(
                "depth".to_owned(),
                if depth > 0.0 {
                    if depth.fract() == 0.0 {
                        json!(depth as i64)
                    } else {
                        json!(depth)
                    }
                } else {
                    Value::Null
                },
            );
            if let Some(talent) = solstone_core_system_health::backlog_day_reason_talent(day) {
                row.insert("talent".to_owned(), Value::String(talent));
            }
            for key in ["reason_code", "provider", "model"] {
                if day.get(key).is_some_and(truthy) {
                    row.insert(key.to_owned(), day[key].clone());
                }
            }
            Some(Value::Object(row))
        })
        .collect()
}

pub fn copy(locale: &str) -> Value {
    json!({
        "bucket_heading": text(locale, "journal.window.health.backlog.bucket.heading"),
        "bucket_description": text(locale, "journal.window.health.backlog.bucket.description"),
        "day_badge": text(locale, "journal.window.health.backlog.day.badge"),
        "action_process_now": text(locale, "journal.window.health.backlog.action.process.now"),
        "action_redo_scratch": text(locale, "journal.window.health.backlog.action.redo.scratch"),
        "confirm_redo_scratch": text(locale, "journal.window.health.backlog.confirm.redo.scratch"),
        "queued_feedback": text(locale, "journal.window.health.backlog.queued.feedback"),
        "unfinished_template_one": text(locale, solstone_core_system_health::UNFINISHED_TEMPLATE_ONE_ID),
        "unfinished_template_many_one_day": text(locale, solstone_core_system_health::UNFINISHED_TEMPLATE_MANY_ONE_DAY_ID),
        "unfinished_template_many_days": text(locale, solstone_core_system_health::UNFINISHED_TEMPLATE_MANY_DAYS_ID),
    })
}

#[cfg(test)]
mod tests {
    use super::{count, stuck_rows};
    use serde_json::json;
    use solstone_core_convey_http::window_catalog::ENGLISH;

    #[test]
    fn a_stuck_day_names_the_talent_behind_its_reason() {
        let backlog = json!({"days": [
            {"day": "20261201", "state": "stuck", "reason": null, "reason_code": "incomplete_json_length",
             "why": [{"mode": "daily", "name": "morning_briefing", "why": "failed",
                      "reason_code": "incomplete_json_length", "stuck": true}]},
            {"day": "20261130", "state": "stuck", "reason": "corrupt_raw",
             "why": [{"mode": "segment", "name": "audio", "why": "corrupt_raw", "stuck": true}]}
        ]});
        let rows = stuck_rows(backlog.as_object(), ENGLISH);
        assert_eq!(rows[0]["talent"], "morning_briefing");
        assert!(rows[1].get("talent").is_none());
    }

    #[test]
    fn retry_and_repair_states_keep_their_distinct_recovery_guidance() {
        for (code, expected) in [
            (
                "catchup_backoff",
                "waiting to retry automatically. no action needed yet",
            ),
            (
                "segment_repair_progressing",
                "repairing itself. check back soon",
            ),
            (
                "segment_repair_degraded",
                "repair is having trouble keeping up. may need a hand",
            ),
            ("segment_repair_stuck", "repair has stalled. try again"),
            (
                "segment_repair_unknown",
                "repair status is unclear right now",
            ),
        ] {
            let backlog = json!({"days":[{"day":"20260904","state":"stuck","reason_code":code}]});
            let rows = stuck_rows(backlog.as_object(), ENGLISH);
            assert_eq!(rows[0]["reason"], expected, "{code}");
            assert_eq!(rows[0]["reason_code"], code);
        }
    }

    #[test]
    fn count_matches_python_coercions() {
        assert_eq!(count(None), 0.0);
        assert_eq!(count(Some(&json!("nope"))), 0.0);
        assert_eq!(count(Some(&json!(f64::INFINITY))), 0.0);
        assert_eq!(count(Some(&json!(-2))), 0.0);
        assert_eq!(count(Some(&json!(true))), 1.0);
        assert_eq!(count(Some(&json!(false))), 0.0);
        assert_eq!(count(Some(&json!(2.5))), 2.5);
        assert_eq!(count(Some(&json!("3"))), 3.0);
    }

    #[test]
    fn rows_map_startup_and_provider_to_the_same_copy() {
        let rows = stuck_rows(json!({"days":[{"day":"20240101","state":"stuck","reason_code":"local_model_loading","segments":1},{"day":"20240102","state":"stuck","reason_code":"provider_unavailable","units":2},{"day":"20240103","state":"stuck","reason_code":"provider_request_rejected"}]}).as_object(), ENGLISH);
        assert_eq!(
            rows[0]["reason"],
            "the AI provider was unreachable. try again"
        );
        assert_eq!(
            rows[1]["reason"],
            "the AI provider was unreachable. try again"
        );
        assert_eq!(
            rows[2]["reason"],
            "the AI provider refused a request. retrying won't help; this is a defect to report."
        );
        let generic = stuck_rows(
            json!({"days":[{"day":"20240104","state":"stuck","reason_code":"local_artifact_proof_unavailable"},{"day":"20240105","state":"stuck","reason_code":"not_in_taxonomy"}]}).as_object(),
            ENGLISH,
        );
        assert_eq!(
            generic[0]["reason"],
            "a processing step keeps failing. try again"
        );
        assert_eq!(
            generic[1]["reason"],
            "a processing step keeps failing. try again"
        );
    }

    #[test]
    fn falsey_day_errors_fall_through_to_backlog_errors() {
        for error in [json!(false), json!("")] {
            let without_fallback = json!({"days":[{"day":"20240101","error":error.clone()}]});
            assert!(stuck_rows(without_fallback.as_object(), ENGLISH).is_empty());

            let with_fallback =
                json!({"days":[{"day":"20240101","error":error}],"errors":[{"day":"20240101"}]});
            assert_eq!(stuck_rows(with_fallback.as_object(), ENGLISH).len(), 1);
        }
    }

    #[test]
    fn context_overflow_stuck_rows_render_specific_retry_sentence() {
        let expected = "this day's remaining content still will not fit the on-device model after trimming. it will keep retrying";
        let generic = "a processing step keeps failing. try again";
        for code in ["context_preserved_overflow", "context_fitted_overflow"] {
            let backlog = json!({"days":[{"day":"20260904","state":"stuck","reason_code":code}]});
            let rows = stuck_rows(backlog.as_object(), ENGLISH);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0]["reason"], expected, "{code}");
            assert_ne!(rows[0]["reason"], generic, "{code}");
            assert_eq!(rows[0]["reason_code"], code);
        }
    }

    #[test]
    fn pending_catchup_backoff_days_are_not_included_in_stuck_rows() {
        use jiff::Timestamp;
        use solstone_core_system_health::{
            FilesystemHealthLogSource, FilesystemSegmentSource, HealthObservation,
            read_backlog_view,
        };

        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        let now = Timestamp::new(1_800_000_000, 0).unwrap();
        let generated = solstone_core_time::utc_rfc3339(now);

        let (talent, apps) = solstone_core_system::daily_coverage::package_roots().unwrap();
        let configs =
            solstone_core_system::daily_coverage::daily_configs(root, &talent, &apps).unwrap();
        let overrides = configs
            .into_iter()
            .map(|config| {
                let key = match config.key.split_once(':') {
                    Some((app, name)) => format!("talent.{app}.{name}"),
                    None => format!("talent.system.{}", config.key),
                };
                (key, json!({"disabled": config.key != "morning_briefing"}))
            })
            .collect::<serde_json::Map<String, serde_json::Value>>();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&json!({
                "identity": {"timezone": "UTC"},
                "talent_overrides": overrides,
            }))
            .unwrap(),
        )
        .unwrap();

        for day in ["20270112", "20270113"] {
            let marker = root
                .join("chronicle")
                .join(day)
                .join("health/stream.updated");
            std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
            std::fs::write(&marker, "stream\n").unwrap();
        }
        // Day 20270112: automatic-retry backoff with no owner-actionable failure.
        // Day 20270113: automatic-retry backoff with owner-actionable provider_key_invalid.
        std::fs::write(
            root.join("chronicle/20270113/health/001.jsonl"),
            r#"{"event":"talent.fail","ts":2000,"mode":"activity","name":"activity","facet":"work","activity":"a","reason_code":"provider_key_invalid"}"#,
        )
        .unwrap();
        std::fs::create_dir_all(root.join("health")).unwrap();
        std::fs::write(
            root.join("health/catchup-state.json"),
            serde_json::to_vec(&json!({
                "version": 1,
                "entries": {
                    "20270112:daily-catchup": {
                        "entered_backoff_at": 1,
                        "attempts": 3,
                        "consecutive_non_completion": 3,
                        "last_outcome": "error",
                        "reason_code": "daily_catchup_failed",
                        "next_retry_at": 2
                    },
                    "20270113:daily-catchup": {
                        "entered_backoff_at": 1,
                        "attempts": 3,
                        "consecutive_non_completion": 3,
                        "last_outcome": "error",
                        "reason_code": "daily_catchup_failed",
                        "next_retry_at": 2
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let view = read_backlog_view(
            &FilesystemHealthLogSource::new(root),
            &FilesystemSegmentSource,
            root,
            30,
            now,
        )
        .unwrap();
        assert_eq!(view.pending_days, 1);
        assert_eq!(view.stuck_days, 1);
        let observation = serde_json::to_value(HealthObservation::new(&generated, &view)).unwrap();
        let rows = stuck_rows(observation["backlog"].as_object(), ENGLISH);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["day"], "20270113");
        assert_eq!(rows[0]["reason_code"], "provider_key_invalid");
    }
}
