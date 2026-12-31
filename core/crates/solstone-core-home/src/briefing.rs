// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure briefing projections.

use jiff::civil::Date;
use serde_json::Value;

/// Daily artifacts belong to their analysis day; their briefing presents the
/// following local calendar day. This relation is independent of execution time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BriefingDates {
    pub analysis: Date,
    pub presentation: Date,
}

impl BriefingDates {
    pub fn for_analysis(analysis: Date) -> Option<Self> {
        Some(Self {
            analysis,
            presentation: analysis.tomorrow().ok()?,
        })
    }

    pub fn for_presentation(presentation: Date) -> Option<Self> {
        Some(Self {
            analysis: presentation.yesterday().ok()?,
            presentation,
        })
    }
}

pub fn render_sections(briefing: &Value) -> Value {
    let mut sections = serde_json::Map::new();
    let yesterday = briefing
        .get("yesterday")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(value_text)
                .map(|text| text.trim().to_owned())
                .filter(|text| !text.is_empty())
                .map(|text| format!("- {text}"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    if !yesterday.is_empty() {
        sections.insert("yesterday".to_owned(), yesterday.into());
    }
    Value::Object(sections)
}

fn value_text(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn render_sections_omits_retired_sections_even_when_present() {
        let briefing = json!({
            "yesterday": ["shipped"],
            "needs_attention": [{"text": "reply to sam"}],
            "your_day": [{"start": "09:00", "end": "09:30", "text": "standup"}],
            "forward_look": ["plan the week"],
            "reading": [{"facet": "work", "summary": "important items"}]
        });
        let sections = render_sections(&briefing);
        assert_eq!(sections, json!({"yesterday": "- shipped"}));
    }
}
