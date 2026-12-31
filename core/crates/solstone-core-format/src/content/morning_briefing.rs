// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::Value;
use solstone_core_window_catalog::{ENGLISH, text};

use super::{JsonObject, ProducedChunks, clean_value, recorded_chunk_for_locale};

#[allow(dead_code)]
pub(super) fn render(records: &[JsonObject]) -> ProducedChunks {
    render_for_locale(records, ENGLISH)
}

pub(super) fn render_for_locale(records: &[JsonObject], locale: &str) -> ProducedChunks {
    let chunks = records
        .first()
        .and_then(|briefing| {
            let content = render_briefing(briefing, locale);
            (!content.is_empty()).then(|| recorded_chunk_for_locale(content, 0, briefing, locale))
        })
        .into_iter()
        .collect();

    ProducedChunks {
        chunks,
        agent_override: Some("morning_briefing".to_string()),
        header: None,
        error: None,
        warnings: Vec::new(),
    }
}

fn render_briefing(briefing: &JsonObject, locale: &str) -> String {
    let heading = text(locale, "journal.window.briefing.section.yesterday");
    let body = string_items(briefing.get("yesterday"));
    let body = if body.is_empty() {
        text(locale, "journal.window.briefing.section.empty")
    } else {
        body
    };
    format!("## {heading}\n\n{body}").trim().to_string()
}

fn string_items(value: Option<&Value>) -> String {
    let Some(Value::Array(items)) = value else {
        return String::new();
    };
    items
        .iter()
        .map(|item| clean_value(Some(item)))
        .filter(|text| !text.is_empty())
        .map(|text| format!("- {text}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::parse_json_object;

    fn render_one(text: &str) -> ProducedChunks {
        render(&parse_json_object(text))
    }

    #[test]
    fn renders_yesterday_section_and_omits_retired_fields_and_preamble() {
        let produced = render_one(
            r#"{"metadata":{"coverage_preamble":"Built from test sources. No gaps."},"yesterday":["Shipped the formatter."],"needs_attention":[{"text":"Review the report.","source_id":"sol://20260327/default/090000_300"}]}"#,
        );
        assert_eq!(produced.agent_override.as_deref(), Some("morning_briefing"));
        assert_eq!(produced.chunks.len(), 1);
        let rendered = &produced.chunks[0].content;
        assert_eq!(rendered, "## Yesterday\n\n- Shipped the formatter.");
        assert!(!rendered.contains("Built from test sources"));
        assert!(!rendered.contains("Needs Attention"));
        assert!(!rendered.contains("Review the report."));
    }

    #[test]
    fn stored_retired_sections_are_not_rendered() {
        let produced = render_one(
            r#"{"your_day":[{"start":"09:00","end":"09:30","text":"Meet Sarah."}],"yesterday":["Shipped the formatter."],"needs_attention":[{"text":"Act on this."}],"forward_look":["Prepare for Monday."],"reading":[{"facet":"work","summary":"Newsletter."}]}"#,
        );
        let rendered = &produced.chunks[0].content;
        assert!(rendered.contains("- Shipped the formatter."));
        assert_eq!(rendered.matches("## ").count(), 1);
        for stored in [
            "Meet Sarah.",
            "09:00",
            "Prepare for Monday.",
            "Act on this.",
            "Newsletter.",
        ] {
            assert!(!rendered.contains(stored), "{stored} must not render");
        }
    }

    #[test]
    fn empty_object_renders_yesterday_with_absent_text() {
        let produced = render_one("{}");
        assert_eq!(produced.agent_override.as_deref(), Some("morning_briefing"));
        assert_eq!(produced.chunks.len(), 1);
        assert_eq!(
            produced.chunks[0].content,
            "## Yesterday\n\nNothing to report."
        );
    }

    #[test]
    fn missing_or_non_object_record_keeps_agent_and_zero_chunks() {
        let produced = render(&[]);
        assert_eq!(produced.agent_override.as_deref(), Some("morning_briefing"));
        assert!(produced.chunks.is_empty());

        let produced = render_one("null");
        assert_eq!(produced.agent_override.as_deref(), Some("morning_briefing"));
        assert!(produced.chunks.is_empty());
    }
}
