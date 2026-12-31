// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value};
use solstone_core_window_catalog::{ENGLISH, text};

/// The one owner-facing reason for a backlog day, shared by the health page
/// and the stats page so the same day never reads two ways.
pub fn backlog_day_reason_copy(day: &Map<String, Value>) -> String {
    backlog_day_reason_copy_in(day, ENGLISH)
}

pub fn backlog_day_reason_copy_in(day: &Map<String, Value>, locale: &str) -> String {
    text(locale, backlog_day_reason_id(day))
}

/// The talent behind a backlog day's reason sentence, when that sentence comes
/// from a failed unit's code. Chosen as the reason unit is chosen (the least
/// failed unit carrying the code), so the sentence and the run it points at
/// describe the same work. Repair, media and catch-up reasons name no talent.
pub fn backlog_day_reason_talent(day: &Map<String, Value>) -> Option<String> {
    let code = day
        .get("reason_code")
        .and_then(Value::as_str)
        .filter(|code| !code.is_empty())?;
    if day_reason_marker(day) != Some(code) {
        return None;
    }
    let field = |unit: &Map<String, Value>, key: &str| {
        unit.get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    day.get("why")
        .and_then(Value::as_array)?
        .iter()
        .filter_map(Value::as_object)
        .filter(|unit| {
            unit.get("why").and_then(Value::as_str) == Some("failed")
                && unit.get("reason_code").and_then(Value::as_str) == Some(code)
                && !field(unit, "name").is_empty()
        })
        .min_by_key(|unit| {
            ["mode", "name", "facet", "stream", "segment"].map(|key| field(unit, key))
        })
        .map(|unit| field(unit, "name"))
}

fn backlog_day_reason_id(day: &Map<String, Value>) -> &'static str {
    let marker = day_reason_marker(day);
    match marker {
        Some("confidential_access_ended") => {
            return "journal.window.system.health.backlog.day.confidential.processing.isn.t.active.for.this.journal.open.the.thinking";
        }
        Some("catchup_backoff") => {
            return "journal.window.system.health.backlog.day.waiting.to.retry.automatically.no.action.needed.yet";
        }
        Some("chatgpt_sign_in_required") => {
            return "journal.window.system.health.backlog.day.signed.out.of.chatgpt.sign.in.again.on.the.thinking.page";
        }
        Some("chatgpt_usage_limit") => {
            return "journal.window.system.health.backlog.day.a.chatgpt.usage.limit.was.reached.check.usage.and.app.limits.in.chatgpt";
        }
        // A usage limit isn't an outage: a retry meets the same limit until the
        // plan or key changes.
        Some("provider_quota_exceeded") => {
            return "journal.window.system.health.backlog.day.your.ai.provider.s.usage.limit.was.reached.check.your.plan.or.key";
        }
        Some("chatgpt_not_eligible") => {
            return "journal.window.system.health.backlog.day.this.chatgpt.account.can.t.be.used.for.thinking.pick.another.provider.o";
        }
        Some("context_preserved_overflow" | "context_fitted_overflow") => {
            return "journal.window.system.health.backlog.day.this.day.s.remaining.content.still.will.not.fit.the.on.device.model.aft";
        }
        Some("segment_repair_progressing") => {
            return "journal.window.system.health.backlog.day.repairing.itself.check.back.soon";
        }
        Some("segment_repair_degraded") => {
            return "journal.window.system.health.backlog.day.repair.is.having.trouble.keeping.up.may.need.a.hand";
        }
        Some("segment_repair_stuck") => {
            return "journal.window.system.health.backlog.day.repair.has.stalled.try.again";
        }
        Some("segment_repair_unknown") => {
            return "journal.window.system.health.backlog.day.repair.status.is.unclear.right.now";
        }
        _ => {}
    }
    if marker == Some("corrupt_raw") {
        return "journal.window.system.health.backlog.day.original.raw.media.is.missing.or.damaged.re.import.it";
    }
    match category(marker) {
        "setup" => {
            "journal.window.system.health.backlog.day.a.setting.s.missing.check.your.journal.s.setup"
        }
        "key" => {
            "journal.window.system.health.backlog.day.your.ai.provider.turned.down.your.key.check.it.on.the.thinking.page"
        }
        "thinking" => {
            "journal.window.system.health.backlog.day.the.ai.model.spent.its.whole.reply.thinking.try.another.model.on.the.th"
        }
        "provider" | "startup" => {
            "journal.window.system.health.backlog.day.the.ai.provider.was.unreachable.try.again"
        }
        "request" => {
            "journal.window.system.health.backlog.day.the.ai.provider.refused.a.request.retrying.won.t.help.this.is.a.defect"
        }
        _ => "journal.window.system.health.backlog.day.a.processing.step.keeps.failing.try.again",
    }
}

fn day_reason_marker(day: &Map<String, Value>) -> Option<&str> {
    // A day's own repair or media state can require a different action from
    // the coded failure of another unit on the same day.
    let reason = day.get("reason").and_then(Value::as_str);
    if reason == Some("corrupt_raw") {
        return reason;
    }
    let reason_code = day
        .get("reason_code")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    if reason == Some("confidential_access_ended")
        || reason_code == Some("confidential_access_ended")
    {
        return Some("confidential_access_ended");
    }
    match day.get("segment_repair_status").and_then(Value::as_str) {
        Some("stuck") => return Some("segment_repair_stuck"),
        Some("unknown") => return Some("segment_repair_unknown"),
        _ => {}
    }
    if reason == Some("catchup_backoff") {
        return reason;
    }
    reason_code.or(reason)
}

fn category(reason: Option<&str>) -> &'static str {
    match reason {
        Some("local_model_installing" | "local_model_loading" | "local_model_not_ready") => {
            "startup"
        }
        Some(
            "thinking_engine_not_chosen"
            | "provider_key_missing"
            | "ram_insufficient"
            | "gpu_unavailable"
            | "gpu_probe_failed"
            | "local_model_missing"
            | "model_missing"
            | "binary_missing"
            | "install_busy"
            | "unsupported_platform"
            | "host_unfit"
            | "unsupported_model"
            | "sha256_mismatch"
            | "archive_path_traversal"
            | "cuda_runtime_incomplete"
            | "model_not_found",
        ) => "setup",
        Some("local_artifact_proof_unavailable") => "runtime",
        // Trying again cannot fix a refused key; the owner has to replace it.
        Some("provider_key_invalid") => "key",
        // The model reached its ceiling mid-thought: a retry meets the same wall.
        Some("thinking_consumed_budget") => "thinking",
        Some("local_server_unhealthy" | "local_endpoint_unreachable" | "provider_unavailable") => {
            "provider"
        }
        Some("provider_request_rejected") => "request",
        Some(
            "local_endpoint_contract_failed"
            | "network_unreachable"
            | "provider_response_invalid"
            | "pipeline_unavailable"
            | "brain_refresh_timeout"
            | "local_queue_timeout"
            | "local_request_timeout"
            | "local_capacity_exhausted"
            | "context_window_exceeded"
            | "context_budget_exceeded"
            | "incomplete_json_length"
            | "incomplete_text_length"
            | "max_turns_exhausted"
            | "no_output"
            | "token_budget_exceeded"
            | "wall_clock_exceeded"
            | "unknown",
        ) => "generic",
        _ => "generic",
    }
}

#[cfg(test)]
mod tests {
    use super::{backlog_day_reason_id, backlog_day_reason_talent, category, day_reason_marker};
    use serde_json::json;

    #[test]
    fn a_usage_limit_is_not_told_as_an_unreachable_provider() {
        let day = |code: &str| json!({"reason": "failing_step", "reason_code": code});
        let quota = backlog_day_reason_id(day("provider_quota_exceeded").as_object().unwrap());
        let unavailable = backlog_day_reason_id(day("provider_unavailable").as_object().unwrap());
        assert_ne!(quota, unavailable);
        let rendered =
            solstone_core_window_catalog::text(solstone_core_window_catalog::ENGLISH, quota);
        assert!(!rendered.is_empty() && rendered != quota, "{rendered}");
    }

    #[test]
    fn day_state_instructions_precede_another_units_failure_code() {
        for code in [
            "provider_unavailable",
            "provider_request_rejected",
            "no_output",
        ] {
            for (reason, repair, expected) in [
                ("corrupt_raw", None, "corrupt_raw"),
                ("corrupt_raw", Some("stuck"), "corrupt_raw"),
                ("failing_step", Some("stuck"), "segment_repair_stuck"),
                ("failing_step", Some("unknown"), "segment_repair_unknown"),
                ("catchup_backoff", None, "catchup_backoff"),
            ] {
                let day =
                    json!({"reason": reason, "reason_code": code, "segment_repair_status": repair});
                assert_eq!(day_reason_marker(day.as_object().unwrap()), Some(expected));
            }
        }
        for repair in ["progressing", "degraded", "finished", ""] {
            let day = json!({"reason":"failing_step", "reason_code":"provider_request_rejected", "segment_repair_status":repair});
            assert_eq!(
                day_reason_marker(day.as_object().unwrap()),
                Some("provider_request_rejected")
            );
        }
        let day = json!({"reason":"failing_step", "reason_code":"provider_request_rejected"});
        assert_eq!(
            day_reason_marker(day.as_object().unwrap()),
            Some("provider_request_rejected")
        );
        let day = json!({"reason":"segment_repair_stuck", "reason_code":""});
        assert_eq!(
            day_reason_marker(day.as_object().unwrap()),
            Some("segment_repair_stuck")
        );
        assert_eq!(day_reason_marker(json!({}).as_object().unwrap()), None);
    }

    #[test]
    fn provider_taxonomy_keeps_startup_distinct_but_renderable() {
        assert_eq!(category(Some("local_model_loading")), "startup");
        assert_eq!(category(Some("provider_key_missing")), "setup");
        assert_eq!(category(Some("provider_unavailable")), "provider");
        assert_eq!(category(Some("provider_key_invalid")), "key");
        assert_eq!(category(Some("thinking_consumed_budget")), "thinking");
        assert_eq!(category(Some("provider_request_rejected")), "request");
        assert_eq!(
            category(Some("local_artifact_proof_unavailable")),
            "runtime"
        );
        assert_eq!(category(Some("unknown")), "generic");
    }

    fn talent(day: serde_json::Value) -> Option<String> {
        backlog_day_reason_talent(day.as_object().unwrap())
    }

    #[test]
    fn reason_talent_is_the_unit_behind_the_reason_sentence() {
        let failed = |mode: &str, name: &str, code: &str| json!({"mode": mode, "name": name, "why": "failed", "reason_code": code, "stuck": true});
        // A complete day stuck on its daily write-up carries no `reason`.
        assert_eq!(
            talent(
                json!({"reason": null, "state": "stuck", "reason_code": "incomplete_json_length",
                "why": [failed("daily", "morning_briefing", "incomplete_json_length")]})
            ),
            Some("morning_briefing".to_owned())
        );
        // Units sharing the code: the least one, not the first listed.
        assert_eq!(
            talent(
                json!({"reason": "failing_step", "reason_code": "provider_unavailable",
                "why": [failed("segment", "screen", "provider_unavailable"),
                        failed("activity", "story", "provider_unavailable")]})
            ),
            Some("story".to_owned())
        );
        // A unit failing with another code is not the one the sentence names.
        assert_eq!(
            talent(json!({"reason": "failing_step", "reason_code": "no_output",
                "why": [failed("activity", "story", "provider_unavailable"),
                        failed("daily", "morning_briefing", "no_output")]})),
            Some("morning_briefing".to_owned())
        );
    }

    #[test]
    fn reason_talent_is_absent_when_the_sentence_is_not_a_units_code() {
        let unit = json!({"mode": "daily", "name": "morning_briefing", "why": "failed",
            "reason_code": "provider_unavailable", "stuck": true});
        for day in [
            json!({"reason": "corrupt_raw", "reason_code": "provider_unavailable", "why": [unit.clone(),
                {"mode": "segment", "name": "audio", "why": "corrupt_raw", "stuck": true}]}),
            json!({"reason": "catchup_backoff", "reason_code": "provider_unavailable", "why": [unit.clone()]}),
            json!({"reason": "failing_step", "reason_code": "provider_unavailable",
                "segment_repair_status": "stuck", "why": [unit.clone()]}),
            json!({"reason": "failing_step", "reason_code": "provider_unavailable",
                "segment_repair_status": "unknown", "why": [unit.clone()]}),
            json!({"reason": "failing_step", "reason_code": "no_output", "why": [unit.clone()]}),
            json!({"reason": "failing_step", "reason_code": "provider_unavailable",
                "why": [{"mode": "daily", "name": "morning_briefing", "why": "pending",
                    "reason_code": "provider_unavailable"}]}),
            json!({"reason": "failing_step", "reason_code": "provider_unavailable", "why": []}),
            json!({"reason": "failing_step", "why": [unit.clone()]}),
        ] {
            assert_eq!(talent(day.clone()), None, "{day}");
        }
    }
}
