// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The progress the window shows while `journal setup --jsonl` runs.

use serde::Serialize;
use serde_json::Value;

/// One line of setup progress, reduced to what the window shows.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SetupProgress {
    StepStarted { step: String },
    StepFinished { step: String, outcome: String },
    StepFailed { step: String, message: String },
    Warning { step: String, message: String },
    Completed { ok: bool },
}

/// Read one line of setup output. Lines that are not setup events (the
/// doctor's own forwarded checks, blank lines) are not progress.
#[must_use]
pub fn parse_line(line: &str) -> Option<SetupProgress> {
    let value: Value = serde_json::from_str(line.trim()).ok()?;
    let text = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default();
    let step = text("step").to_owned();
    match text("event") {
        "step.started" => Some(SetupProgress::StepStarted { step }),
        "step.completed" => Some(SetupProgress::StepFinished {
            step,
            outcome: text("outcome").to_owned(),
        }),
        "step.failed" => Some(SetupProgress::StepFailed {
            step,
            message: error_message(value.get("error")),
        }),
        "step.warning" => Some(SetupProgress::Warning {
            step,
            message: text("text").to_owned(),
        }),
        "setup.completed" => Some(SetupProgress::Completed {
            ok: !matches!(text("status"), "failed"),
        }),
        _ => None,
    }
}

/// Extract an owner-facing localized failure sentence from a forwarded
/// `check.completed` doctor line when that check caused doctor to fail
/// (a non-advisory failed check, or any check with a non-null `execution_error`).
/// Excludes internal check identifiers and raw stderr.
#[must_use]
pub fn parse_doctor_failure_line(line: &str) -> Option<String> {
    let value: Value = serde_json::from_str(line.trim()).ok()?;
    if value.get("event").and_then(Value::as_str) != Some("check.completed") {
        return None;
    }
    let severity = value.get("severity").and_then(Value::as_str);
    let status = value.get("status").and_then(Value::as_str);
    let exec_error = execution_error_text(value.get("execution_error"));
    if exec_error.is_none() && (severity == Some("advisory") || status != Some("failed")) {
        return None;
    }
    let detail = value
        .get("detail")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .or_else(|| exec_error.filter(|text| !text.is_empty()))?;
    let fix = value
        .get("fix")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty());
    Some(match fix {
        Some(fix) => format!("{detail} ({fix})"),
        None => detail,
    })
}

fn execution_error_text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::Null => None,
        Value::Object(obj) => obj
            .get("message")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        Value::String(text) => {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        }
        _ => None,
    }
}

/// Folds a stream of `journal setup --jsonl` stdout lines, attaching any
/// forwarded blocking doctor check details to `step.failed` for the `doctor` step.
#[derive(Default)]
pub struct SetupStreamState {
    doctor_failures: Vec<String>,
    pub failure: Option<String>,
    pub models_failure: Option<String>,
}

impl SetupStreamState {
    #[must_use]
    pub fn push_line(&mut self, line: &str) -> Option<SetupProgress> {
        if let Some(check_detail) = parse_doctor_failure_line(line) {
            self.doctor_failures.push(check_detail);
        }
        let mut event = parse_line(line)?;
        if let SetupProgress::StepFailed { step, message } = &mut event {
            if step == "install_models" {
                self.models_failure = Some(message.clone());
            } else if step == "doctor" && !self.doctor_failures.is_empty() {
                *message = self.doctor_failures.join("; ");
                self.failure = Some(message.clone());
            } else {
                self.failure = Some(message.clone());
            }
        }
        Some(event)
    }
}

/// The owner-facing sentence a failed step carries, wherever its payload
/// keeps it.
fn error_message(error: Option<&Value>) -> String {
    let Some(error) = error else {
        return String::new();
    };
    for key in ["message", "detail", "reason"] {
        if let Some(text) = error
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            return text.to_owned();
        }
    }
    error
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_step_events_and_ignores_other_lines() {
        assert_eq!(
            parse_line(r#"{"event":"step.started","ts":"t","step":"journal"}"#),
            Some(SetupProgress::StepStarted {
                step: "journal".to_owned()
            })
        );
        assert_eq!(
            parse_line(
                r#"{"event":"step.failed","step":"service","error":{"code":"service_up_failed","message":"the service did not start"}}"#
            ),
            Some(SetupProgress::StepFailed {
                step: "service".to_owned(),
                message: "the service did not start".to_owned()
            })
        );
        assert_eq!(
            parse_line(r#"{"event":"check.completed","name":"x"}"#),
            None
        );
        assert_eq!(parse_line("not json"), None);
    }

    #[test]
    fn error_message_skips_blank_fields_and_falls_through() {
        assert_eq!(
            parse_line(
                r#"{"event":"step.failed","step":"doctor","error":{"code":"doctor_failed","message":"   \n","detail":"fallback detail"}}"#
            ),
            Some(SetupProgress::StepFailed {
                step: "doctor".to_owned(),
                message: "fallback detail".to_owned()
            })
        );
        assert_eq!(
            parse_line(
                r#"{"event":"step.failed","step":"service","error":{"code":"service_up_failed","message":"service did not start","details":"raw stderr"}}"#
            ),
            Some(SetupProgress::StepFailed {
                step: "service".to_owned(),
                message: "service did not start".to_owned()
            })
        );
    }

    #[test]
    fn parse_doctor_failure_line_extracts_blocking_localized_detail_without_check_id() {
        assert_eq!(
            parse_doctor_failure_line(
                r#"{"event":"check.completed","name":"vad_runtime_ready","severity":"blocker","status":"failed","detail":"speech helper timed out after 60s","fix":"restart the journal","execution_error":null}"#
            ),
            Some("speech helper timed out after 60s (restart the journal)".to_owned())
        );
        assert_eq!(
            parse_doctor_failure_line(
                r#"{"event":"check.completed","name":"disk_space","severity":"advisory","status":"warning","detail":"disk low","fix":"free space","execution_error":null}"#
            ),
            None
        );
        assert_eq!(
            parse_doctor_failure_line(
                r#"{"event":"check.completed","name":"optional_helper","severity":"advisory","status":"failed","detail":"optional helper unavailable","fix":"","execution_error":null}"#
            ),
            None
        );
        assert_eq!(
            parse_doctor_failure_line(
                r#"{"event":"check.completed","name":"default_stt_ready","severity":"advisory","status":"failed","detail":"localized check error","fix":"","execution_error":{"type":"timeout","message":"raw english error"}}"#
            ),
            Some("localized check error".to_owned())
        );
        assert_eq!(
            parse_doctor_failure_line(
                r#"{"event":"check.completed","name":"default_stt_ready","severity":"advisory","status":"failed","detail":"","fix":"","execution_error":{"type":"panic","message":"check execution failed"}}"#
            ),
            Some("check execution failed".to_owned())
        );
        assert_eq!(
            parse_doctor_failure_line(
                r#"{"event":"check.completed","name":"writable","severity":"blocker","status":"ok","detail":"writable","fix":"","execution_error":null}"#
            ),
            None
        );
        assert_eq!(
            parse_doctor_failure_line(
                r#"{"event":"check.completed","name":"broken","severity":"blocker","status":"failed","detail":"","fix":"","execution_error":{"type":"InternalPanic","message":""}}"#
            ),
            None
        );
        assert_eq!(
            parse_doctor_failure_line(
                r#"{"event":"check.completed","name":"broken","severity":"blocker","status":"failed","detail":"","fix":"","execution_error":{"raw_code":500}}"#
            ),
            None
        );
    }

    #[test]
    fn setup_stream_state_replaces_doctor_step_failure_with_forwarded_checks() {
        let mut state = SetupStreamState::default();
        assert_eq!(
            state.push_line(
                r#"{"event":"check.completed","name":"vad_runtime_ready","severity":"blocker","status":"failed","detail":"speech helper timed out","fix":"restart the journal","execution_error":null}"#
            ),
            None
        );
        assert_eq!(
            state.push_line(
                r#"{"event":"check.completed","name":"default_stt_ready","severity":"advisory","status":"failed","detail":"speech check failed","fix":"","execution_error":{"type":"panic","message":"panic"}}"#
            ),
            None
        );
        assert_eq!(
            state.push_line(
                r#"{"event":"step.failed","step":"doctor","error":{"code":"doctor_failed","message":"doctor completed with status failed"}}"#
            ),
            Some(SetupProgress::StepFailed {
                step: "doctor".to_owned(),
                message: "speech helper timed out (restart the journal); speech check failed"
                    .to_owned(),
            })
        );
        assert_eq!(
            state.failure.as_deref(),
            Some("speech helper timed out (restart the journal); speech check failed")
        );

        let mut fallback = SetupStreamState::default();
        assert_eq!(
            fallback.push_line(
                r#"{"event":"step.failed","step":"doctor","error":{"code":"doctor_failed","message":"doctor completed with status failed"}}"#
            ),
            Some(SetupProgress::StepFailed {
                step: "doctor".to_owned(),
                message: "doctor completed with status failed".to_owned(),
            })
        );
        assert_eq!(
            fallback.failure.as_deref(),
            Some("doctor completed with status failed")
        );

        let mut models = SetupStreamState::default();
        assert_eq!(
            models.push_line(
                r#"{"event":"step.failed","step":"install_models","error":{"code":"models","message":"models skipped"}}"#
            ),
            Some(SetupProgress::StepFailed {
                step: "install_models".to_owned(),
                message: "models skipped".to_owned(),
            })
        );
        assert_eq!(models.models_failure.as_deref(), Some("models skipped"));
        assert_eq!(models.failure, None);
    }
}
