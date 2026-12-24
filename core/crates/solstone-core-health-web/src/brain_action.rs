// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! CLI-specific brain-health presentation for the journal-data Health API.

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_brain::{
    brain_status_reply, inspect_brain_state, local_setup_applies, present_brain_inspection,
    provider_model_text,
};

/// Build the historical `{snapshot, lines}` health-report brain payload.
///
/// A failed brain inspection is a degraded report field, not a failed report.
pub(crate) fn build_cli_brain_health(journal_root: &std::path::Path, now: Timestamp) -> Value {
    let Ok(config) = solstone_core_thinking::read_config(journal_root) else {
        return fallback();
    };
    let inspection = inspect_brain_state(journal_root, &config, now);
    let presentation = present_brain_inspection(&inspection, now);
    let projection = &inspection.projection;
    let action = resolve_cli_brain_action(
        &projection.aggregate_state,
        projection.reason_code.as_deref(),
        projection.active_lane.as_deref(),
        presentation.failing_component.as_deref(),
        presentation.progressing,
    );
    let snapshot = brain_status_reply(
        &config,
        &inspection,
        &presentation,
        action,
        components(inspection.record_of_choice()),
    );
    let lines = render_lines(&snapshot);
    json!({"snapshot":snapshot,"lines":lines})
}

/// Resolve the action for the native CLI surface, which differs from both Home
/// and Support portal action contracts.
pub(crate) fn resolve_cli_brain_action(
    state: &str,
    reason_code: Option<&str>,
    active_lane: Option<&str>,
    failing_component: Option<&str>,
    progressing: bool,
) -> Value {
    if matches!(state, "ready" | "checking") || (state == "blocked" && progressing) {
        return Value::Null;
    }
    if matches!(state, "blocked" | "unhealthy") {
        if local_setup_applies(active_lane, reason_code, failing_component) {
            return json!({"label":"open local setup","href":"/app/thinking/#local-setup"});
        }
        return json!({"label":"open thinking","href":"/app/thinking/#main"});
    }
    if state == "unknown" && reason_code == Some("configuration_invalid") {
        return json!({"label":"open thinking","href":"/app/thinking/#main"});
    }
    if state == "unknown" {
        return json!({"label":"check again","command":"solstone journal brain refresh"});
    }
    Value::Null
}

fn components(record: Option<&Value>) -> Value {
    let evidence = record
        .and_then(|value| value.get("evidence"))
        .and_then(Value::as_object);
    let mut result = Map::new();
    let name = "generate";
    let component = evidence.and_then(|value| value.get(name));
    let reason = component
        .and_then(|value| value.get("reason_code"))
        .and_then(Value::as_str);
    result.insert(
        name.to_owned(),
        json!({
            "status": component.and_then(|value| value.get("status")).cloned().unwrap_or(Value::Null),
            "reason_code": reason,
            "reason_text": reason.map(|value| value.replace('_', " ")).unwrap_or_else(|| {
                if component.and_then(|value| value.get("status")).and_then(Value::as_str) == Some("ok") { "ok".to_owned() } else { "unknown".to_owned() }
            }),
            "observed_at": component.and_then(|value| value.get("observed_at")).cloned().unwrap_or(Value::Null),
        }),
    );
    Value::Object(result)
}

fn render_lines(snapshot: &Value) -> Vec<String> {
    let headline = snapshot
        .get("headline")
        .and_then(Value::as_str)
        .unwrap_or("thinking status unavailable");
    let mut lines = vec!["Thinking Status".to_owned(), format!("  {headline}")];
    let identity = snapshot.get("identity").and_then(Value::as_object);
    let lane = identity
        .and_then(|value| value.get("lane"))
        .and_then(Value::as_str)
        .map(solstone_core_brain::lane_label);
    let provider = identity
        .and_then(|value| value.get("provider"))
        .and_then(Value::as_str);
    let model = identity
        .and_then(|value| value.get("model"))
        .and_then(Value::as_str);
    let reason = snapshot
        .get("reason_text")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let component = snapshot.get("failing_component").and_then(Value::as_str);
    let suffix = component
        .map(|value| format!(" ({value})"))
        .unwrap_or_default();
    let identity = provider
        .zip(model)
        .map(|(provider, model)| provider_model_text(provider, model));
    match (lane, identity) {
        (Some(lane), Some(identity))
            if snapshot.get("state").and_then(Value::as_str) == Some("ready") =>
        {
            let age = snapshot
                .get("evidence")
                .and_then(|value| value.get("age_text"))
                .and_then(Value::as_str);
            lines.push(match age {
                Some(age) => format!("  {lane} {identity}, checked {age} ago"),
                None => format!("  {lane} {identity}"),
            });
        }
        (Some(lane), Some(identity)) => {
            lines.push(format!("  {lane} {identity} — {reason}{suffix}"));
        }
        _ if lane.is_some() || provider.is_some() || model.is_some() => {
            lines.push(format!("  {reason}{suffix}"));
        }
        _ => {}
    }
    if let Some(action) = snapshot.get("action").and_then(Value::as_object) {
        let label = action
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let target = action
            .get("href")
            .or_else(|| action.get("command"))
            .and_then(Value::as_str);
        lines.push(match target {
            Some(target) => format!("  → {label}: {target}"),
            None => format!("  → {label}"),
        });
    }
    lines
}

fn fallback() -> Value {
    json!({
        "snapshot":{"state":"unknown","headline":"thinking status unavailable","reason_code":"brain_record_unavailable"},
        "lines":["Thinking Status","  thinking status unavailable"]
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;
    use tempfile::TempDir;

    use super::{build_cli_brain_health, render_lines, resolve_cli_brain_action};

    #[test]
    fn cli_actions_match_the_surface_contract() {
        assert_eq!(
            resolve_cli_brain_action("unknown", None, None, None, false),
            json!({"label":"check again","command":"solstone journal brain refresh"})
        );
        assert_eq!(
            resolve_cli_brain_action("unknown", Some("configuration_invalid"), None, None, false),
            json!({"label":"open thinking","href":"/app/thinking/#main"})
        );
        assert_eq!(
            resolve_cli_brain_action(
                "blocked",
                Some("gpu_unavailable"),
                Some("bundled"),
                None,
                false
            ),
            json!({"label":"open local setup","href":"/app/thinking/#local-setup"})
        );
        assert_eq!(
            resolve_cli_brain_action("blocked", None, None, None, true),
            json!(null)
        );
    }

    #[test]
    fn ready_and_checking_have_no_action() {
        assert_eq!(
            resolve_cli_brain_action("ready", None, None, None, false),
            json!(null)
        );
        assert_eq!(
            resolve_cli_brain_action("checking", None, None, None, false),
            json!(null)
        );
    }

    #[test]
    fn blocked_non_local_problem_opens_main_thinking() {
        assert_eq!(
            resolve_cli_brain_action(
                "blocked",
                Some("provider_unavailable"),
                Some("cloud"),
                None,
                false
            ),
            json!({"label":"open thinking","href":"/app/thinking/#main"})
        );
    }

    #[test]
    fn unhealthy_local_runtime_problem_opens_local_setup() {
        assert_eq!(
            resolve_cli_brain_action(
                "unhealthy",
                Some("local_server_unhealthy"),
                Some("bundled"),
                None,
                false
            ),
            json!({"label":"open local setup","href":"/app/thinking/#local-setup"})
        );
    }

    #[test]
    fn unhealthy_non_local_problem_opens_main_thinking() {
        assert_eq!(
            resolve_cli_brain_action(
                "unhealthy",
                Some("provider_unavailable"),
                Some("cloud"),
                None,
                false
            ),
            json!({"label":"open thinking","href":"/app/thinking/#main"})
        );
    }

    #[test]
    fn a_timed_out_check_opens_thinking_from_the_report() {
        let action = resolve_cli_brain_action(
            "unhealthy",
            Some("brain_refresh_timeout"),
            Some("bundled"),
            Some("generate"),
            false,
        );
        assert_eq!(action["href"], "/app/thinking/#main");
        assert!(action.get("command").is_none());
    }

    #[test]
    fn the_report_and_thinking_agree_on_the_served_model_and_its_evidence() {
        let config = json!({"providers": {
            "active": {"provider": "local", "model": "local/qwen3.5-4b"},
            "local": {
                "endpoint_url": "http://127.0.0.1:9099",
                "served_model_id": "team-a/model",
                "credential": "synthetic",
            },
        }});
        let journal = TempDir::new().unwrap();
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            config.to_string(),
        )
        .unwrap();
        let checked = "2026-04-10T12:00:00Z".parse().unwrap();
        let permit =
            solstone_core_brain::begin_refresh(journal.path(), checked, None, None, false, None)
                .unwrap()
                .expect("a check starts");
        let ok = json!({
            "status": "ok",
            "observed_at": "2026-04-10T12:00:00Z",
            "expires_at": "2026-04-10T14:00:00Z",
        });
        solstone_core_brain::finish_refresh(
            journal.path(),
            permit,
            json!({"configuration": ok, "lane_prerequisites": ok, "generate": ok}),
            checked,
            None,
        )
        .unwrap();

        let now = "2026-04-10T12:05:00Z".parse().unwrap();
        let report = &build_cli_brain_health(journal.path(), now)["snapshot"];
        let thinking = &solstone_core_thinking::brain::presentation_at(
            journal.path(),
            config.as_object().unwrap(),
            false,
            "en-US",
            now,
        )["brain"];
        for reply in [report, thinking] {
            assert_eq!(reply["identity"]["model"], "team-a/model", "{reply}");
            assert_eq!(
                reply["evidence"]["observed_at"], "2026-04-10T12:00:00Z",
                "{reply}"
            );
            assert_eq!(reply["evidence"]["age_seconds"], 300, "{reply}");
        }
        for field in [
            "state",
            "headline",
            "reason_code",
            "reason_text",
            "failing_component",
            "identity",
            "evidence",
            "progressing",
        ] {
            assert_eq!(report[field], thinking[field], "{field}");
        }
    }

    #[test]
    fn lane_prerequisites_probe_failure_is_a_local_runtime_issue_when_unhealthy() {
        assert_eq!(
            resolve_cli_brain_action(
                "unhealthy",
                Some("probe_internal_error"),
                Some("bundled"),
                Some("lane_prerequisites"),
                false
            ),
            json!({"label":"open local setup","href":"/app/thinking/#local-setup"})
        );
    }

    #[test]
    fn unknown_probe_failure_keeps_the_reference_retry_action() {
        assert_eq!(
            resolve_cli_brain_action(
                "unknown",
                Some("probe_internal_error"),
                Some("bundled"),
                Some("lane_prerequisites"),
                false
            ),
            json!({"label":"check again","command":"solstone journal brain refresh"})
        );
    }

    #[test]
    fn ready_identity_line_names_the_bundled_model_once() {
        let lines = render_lines(&json!({
            "state": "ready",
            "headline": "thinking is ready",
            "identity": {"lane": "bundled", "provider": "local", "model": "local/qwen3.5-4b"},
            "evidence": {"age_text": "5m"},
        }));
        assert_eq!(
            lines[2],
            "  local thinking local/qwen3.5-4b, checked 5m ago"
        );
    }

    #[test]
    fn brain_config_read_failure_returns_safe_snapshot_and_lines() {
        let temporary = TempDir::new_in("/var/tmp").unwrap();
        let config = temporary.path().join("config/journal.json");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(config, "{").unwrap();
        let value =
            build_cli_brain_health(temporary.path(), "2026-04-10T12:00:00Z".parse().unwrap());
        assert_eq!(value["snapshot"]["state"], "unknown");
        assert_eq!(value["snapshot"]["reason_code"], "brain_record_unavailable");
        assert_eq!(
            value["lines"],
            json!(["Thinking Status", "  thinking status unavailable"])
        );
    }

    #[test]
    fn the_report_and_thinking_agree_after_a_switch() {
        let own = json!({"providers": {
            "active": {"provider": "local", "model": "local/qwen3.5-4b"},
            "local": {
                "endpoint_url": "http://127.0.0.1:9099",
                "served_model_id": "team-a/model",
                "credential": "synthetic",
            },
        }});
        let local = json!({"providers": {
            "active": {"provider": "local", "model": "local/qwen3.5-4b"},
        }});
        for (next, lane) in [(json!({"providers": {}}), "none"), (local, "bundled")] {
            let journal = TempDir::new().unwrap();
            let settings = journal.path().join("config/journal.json");
            fs::create_dir_all(settings.parent().unwrap()).unwrap();
            fs::write(&settings, own.to_string()).unwrap();
            let checked = "2026-04-10T12:00:00Z".parse().unwrap();
            let permit = solstone_core_brain::begin_refresh(
                journal.path(),
                checked,
                None,
                None,
                false,
                None,
            )
            .unwrap()
            .expect("a check starts");
            let ok = json!({
                "status": "ok",
                "observed_at": "2026-04-10T12:00:00Z",
                "expires_at": "2026-04-10T14:00:00Z",
            });
            solstone_core_brain::finish_refresh(
                journal.path(),
                permit,
                json!({"configuration": ok, "lane_prerequisites": ok, "generate": ok}),
                checked,
                None,
            )
            .unwrap();
            fs::write(&settings, next.to_string()).unwrap();

            let now = "2026-04-10T12:05:00Z".parse().unwrap();
            let payload = build_cli_brain_health(journal.path(), now);
            let report = &payload["snapshot"];
            let thinking = &solstone_core_thinking::brain::presentation_at(
                journal.path(),
                next.as_object().unwrap(),
                false,
                "en-US",
                now,
            )["brain"];
            for field in [
                "state",
                "headline",
                "reason_code",
                "reason_text",
                "failing_component",
                "identity",
                "evidence",
                "progressing",
            ] {
                assert_eq!(report[field], thinking[field], "{lane} {field}");
            }
            assert_eq!(report["identity"]["lane"], lane, "{report}");
            for reply in [report, thinking] {
                assert_eq!(reply["evidence"]["observed_at"], json!(null), "{reply}");
                assert_eq!(
                    reply["components"]["generate"]["status"],
                    json!(null),
                    "{reply}"
                );
            }
            assert!(!payload["lines"].to_string().contains("team-a/model"));
        }
    }
}
