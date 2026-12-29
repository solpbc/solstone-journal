// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};

pub const DISPLAY_LOCALE_ENV: &str = "SOLSTONE_SETUP_SKILLS_DISPLAY_LOCALE";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SetupSkillFailure {
    skills_failure_v1: String,
    locale: String,
    display: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupSkillWarning {
    pub skills_warning_v1: String,
    pub fix_hint: String,
    pub locale: String,
    pub display_message: String,
    pub display_fix_hint: String,
}

pub fn encode(source: String, locale: String, display: String) -> String {
    serde_json::to_string(&SetupSkillFailure {
        skills_failure_v1: source,
        locale,
        display,
    })
    .expect("skill failure strings are serializable")
}

pub fn display(stdout: &str, stderr: &str, locale: &str) -> Option<String> {
    let row: SetupSkillFailure = serde_json::from_str(stdout).ok()?;
    let remainder = stderr.strip_prefix(&row.skills_failure_v1)?;
    (row.locale == locale && !row.skills_failure_v1.is_empty() && remainder.starts_with('\n'))
        .then_some(row.display)
}

pub fn encode_warning(warning: &SetupSkillWarning) -> String {
    serde_json::to_string(warning).expect("skill warning strings are serializable")
}

pub fn decode_warning(stdout: &str) -> Option<SetupSkillWarning> {
    let mut row: SetupSkillWarning = serde_json::from_str(stdout.trim()).ok()?;
    if row.skills_warning_v1.is_empty() || row.fix_hint.is_empty() {
        return None;
    }
    if row.display_message.is_empty() {
        row.display_message = row.skills_warning_v1.clone();
    }
    if row.display_fix_hint.is_empty() {
        row.display_fix_hint = row.fix_hint.clone();
    }
    Some(row)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warning_round_trip_and_empty_fallbacks() {
        let warning = SetupSkillWarning {
            skills_warning_v1: "kept existing skill entries at /tmp/j/.claude/skills/journal"
                .into(),
            fix_hint: "move /tmp/j/.claude/skills/journal aside".into(),
            locale: "fr".into(),
            display_message: "entrées conservées".into(),
            display_fix_hint: "déplacez l'entrée".into(),
        };
        let encoded = encode_warning(&warning);
        assert_eq!(decode_warning(&format!("{encoded}\n")), Some(warning));

        let blank_display = SetupSkillWarning {
            skills_warning_v1: "english message".into(),
            fix_hint: "english fix".into(),
            locale: "fr".into(),
            display_message: String::new(),
            display_fix_hint: String::new(),
        };
        let decoded = decode_warning(&encode_warning(&blank_display)).expect("valid warning");
        assert_eq!(decoded.display_message, "english message");
        assert_eq!(decoded.display_fix_hint, "english fix");

        assert!(decode_warning("not json").is_none());
        assert!(
            decode_warning(
                r#"{"skills_warning_v1":"","fix_hint":"f","locale":"en-US","display_message":"m","display_fix_hint":"f"}"#
            )
            .is_none()
        );
        assert!(
            decode_warning(
                r#"{"skills_warning_v1":"m","fix_hint":"f","locale":"en-US","display_message":"m","display_fix_hint":"f","extra":1}"#
            )
            .is_none()
        );
    }
}
