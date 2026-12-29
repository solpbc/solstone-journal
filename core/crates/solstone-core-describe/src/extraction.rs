// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Category derivation and request construction for describe phase three.

use std::collections::BTreeMap;

use base64::Engine;
use serde_json::Value;
use solstone_core_generate::{ContentPart, GenerateRequest};

use crate::bounding::{bound_ceiling_markdown, bound_extraction_markdown};
use crate::categories::{CATEGORIES_META, CategoryMeta, OutputKind};
use crate::decode::resize_for_vlm_png;
use crate::phone::PhoneScreen;
use crate::request::append_redaction;
use crate::selection::{CategoryOverride, Importance, resolved_importance};

/// The categories a selected frame is read in detail for: its primary, plus a
/// visible, distinct secondary. A category the owner set to ignore is never read,
/// whether it is the primary of the always-kept first frame or a secondary.
pub fn categories_for_analysis(
    analysis: &Value,
    overrides: &BTreeMap<String, CategoryOverride>,
) -> Vec<&'static CategoryMeta> {
    let primary = analysis.get("primary").and_then(Value::as_str);
    let secondary = analysis.get("secondary").and_then(Value::as_str);
    let read = |name: &str| {
        category(name).filter(|_| resolved_importance(Some(name), overrides) != Importance::Ignore)
    };
    let mut categories = Vec::new();
    if let Some(category) = primary.and_then(read) {
        categories.push(category);
    }
    if secondary != Some("none")
        && secondary != primary
        && let Some(category) = secondary.and_then(read)
    {
        categories.push(category);
    }
    categories
}

fn extraction_text(category: &str, phone: Option<PhoneScreen>) -> String {
    match phone {
        Some(device) => device.extraction_text(category),
        // A foreground chat can otherwise be mistaken for the work app.
        None if category == "productivity" => {
            "Read only the presentation, spreadsheet, document editor, task board or dashboard in this screenshot. It may be in the background. Start with its title.".to_owned()
        }
        None => format!("Analyze this {category} screenshot."),
    }
}

pub fn request(
    frame_id: u64,
    category: &CategoryMeta,
    png: &[u8],
    attempt: u64,
    redact_rules: &[String],
    phone: Option<PhoneScreen>,
) -> Option<GenerateRequest> {
    let resized = resize_for_vlm_png(png, None)?;
    let mut instruction = category.instruction.clone();
    if let Some(phone) = phone.filter(|_| category.name == "meeting") {
        instruction.push_str("\n\n");
        instruction.push_str(&phone.meeting_note());
    }
    append_redaction(&mut instruction, redact_rules);
    let json_output = category.output == OutputKind::Json;
    Some(GenerateRequest {
        id: Some(format!(
            "extract:{frame_id}:{}:attempt:{attempt}",
            category.name
        )),
        context: category.context.clone(),
        contents: vec![
            ContentPart::Text {
                text: extraction_text(category.name, phone),
            },
            ContentPart::Image {
                mime_type: "image/png".to_owned(),
                data: base64::engine::general_purpose::STANDARD.encode(resized),
            },
        ],
        system_instruction: Some(instruction),
        // Python BatchRequest defaults to 0.3 and extraction does not override it.
        temperature: 0.3,
        max_output_tokens: category.max_output_tokens,
        timeout_s: None,
        json_output,
        json_schema: category
            .schema
            .map(|schema| serde_json::from_str(schema).expect("category schema is valid JSON")),
        attempt_index: attempt,
        exclusive_admission: false,
        overflow_text: None,
        transport_retries: None,
    })
}

pub fn parse_response(
    category: &CategoryMeta,
    text: &str,
    finish_reason: &str,
) -> Result<Value, String> {
    parse_extraction(category, text, finish_reason).map(|(value, _)| value)
}

pub(crate) fn parse_extraction(
    category: &CategoryMeta,
    text: &str,
    finish_reason: &str,
) -> Result<(Value, bool), String> {
    if category.output == OutputKind::Json {
        return serde_json::from_str(text)
            .map(|v| (v, false))
            .map_err(|error| {
                solstone_core_cli_copy::display_for(
                    solstone_core_cli_copy::ENGLISH,
                    "journal.cli.describe.stored.error.invalid.category",
                    [("category", &(category.name)), ("error", &(error))],
                )
            });
    }
    // An answer that ran to its ceiling is kept bounded and marked: on one
    // screen that is a loop, and refusing it only buys the same loop again.
    if matches!(finish_reason, "length" | "max_tokens") {
        return bound_ceiling_markdown(text)
            .map(|text| (Value::String(text), true))
            .ok_or_else(|| {
                solstone_core_cli_copy::display_for(
                    solstone_core_cli_copy::ENGLISH,
                    "journal.cli.describe.stored.error.empty",
                    [("category", &(category.name))],
                )
            });
    }
    // A "", "stop", or "unknown" finish reason is clean, but the body itself
    // must still be non-empty (checked below). Any other reason is refused.
    if !matches!(finish_reason, "" | "stop" | "unknown") {
        return Err(solstone_core_cli_copy::display_for(
            solstone_core_cli_copy::ENGLISH,
            "journal.cli.describe.stored.error.truncated",
            [("category", &(category.name))],
        ));
    }
    if text.trim().is_empty() {
        return Err(solstone_core_cli_copy::display_for(
            solstone_core_cli_copy::ENGLISH,
            "journal.cli.describe.stored.error.empty",
            [("category", &(category.name))],
        ));
    }
    let (text, bounded) = bound_extraction_markdown(text);
    Ok((Value::String(text), bounded))
}

fn category(name: &str) -> Option<&'static CategoryMeta> {
    find_category(&CATEGORIES_META, name)
}

fn find_category<'a>(categories: &'a [CategoryMeta], name: &str) -> Option<&'a CategoryMeta> {
    categories
        .iter()
        .find(|category| category.name == name && category.extractable)
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::collections::BTreeMap;

    use super::{categories_for_analysis, find_category, parse_response};
    use crate::categories::{CATEGORIES_META, CategoryMeta, OutputKind};
    use crate::selection::{CategoryOverride, Importance};
    use serde_json::json;

    fn names(
        analysis: serde_json::Value,
        overrides: &BTreeMap<String, CategoryOverride>,
    ) -> Vec<&'static str> {
        categories_for_analysis(&analysis, overrides)
            .iter()
            .map(|category| category.name)
            .collect()
    }

    #[test]
    fn only_desktop_productivity_needs_the_background_hint() {
        let phone = super::PhoneScreen::from_segment_meta(&json!({"platform":"ios"})).unwrap();
        assert!(super::extraction_text("productivity", None).contains("background"));
        assert_eq!(
            super::extraction_text("productivity", Some(phone)),
            phone.extraction_text("productivity")
        );
        assert_eq!(
            super::extraction_text("reading", None),
            "Analyze this reading screenshot."
        );
    }

    #[test]
    fn secondary_is_read_regardless_of_legacy_overlap() {
        let none = BTreeMap::new();
        assert_eq!(
            names(
                json!({"primary":"code","secondary":"messaging","overlap":true}),
                &none
            ),
            vec!["code", "messaging"]
        );
        assert_eq!(
            names(
                json!({"primary":"code","secondary":"messaging","overlap":false}),
                &none
            ),
            vec!["code", "messaging"]
        );
        assert_eq!(
            names(json!({"primary":"code","secondary":"none"}), &none),
            vec!["code"]
        );
        assert_eq!(
            names(
                json!({"primary":"code","secondary":"not-a-real-category"}),
                &none
            ),
            vec!["code"]
        );
        assert!(
            names(
                json!({"primary":"unknown","secondary":"also-unknown"}),
                &none
            )
            .is_empty()
        );
    }

    #[test]
    fn an_ignored_category_is_never_read_and_a_repeated_secondary_is_read_once() {
        let none = BTreeMap::new();
        // gaming's built-in importance is ignore: not read as primary or secondary.
        assert!(names(json!({"primary":"gaming","secondary":"none"}), &none).is_empty());
        assert_eq!(
            names(json!({"primary":"code","secondary":"gaming"}), &none),
            vec!["code"]
        );
        assert_eq!(
            names(json!({"primary":"gaming","secondary":"messaging"}), &none),
            vec!["messaging"]
        );
        assert_eq!(
            names(json!({"primary":"terminal","secondary":"terminal"}), &none),
            vec!["terminal"]
        );

        let owner = BTreeMap::from([
            (
                "messaging".to_owned(),
                CategoryOverride {
                    importance: Some(Importance::Ignore),
                    extraction: None,
                },
            ),
            (
                "gaming".to_owned(),
                CategoryOverride {
                    importance: Some(Importance::Low),
                    extraction: None,
                },
            ),
        ]);
        assert_eq!(
            names(
                json!({"primary":"browsing","secondary":"messaging"}),
                &owner
            ),
            vec!["browsing"]
        );
        assert_eq!(
            names(json!({"primary":"gaming","secondary":"none"}), &owner),
            vec!["gaming"]
        );
    }

    #[test]
    fn category_lookup_requires_an_extractable_prompt() {
        let categories = [CategoryMeta {
            name: "empty",
            description: String::new(),
            output: OutputKind::Markdown,
            max_output_tokens: 4096,
            label: "Empty".to_owned(),
            group: "Screen Analysis".to_owned(),
            importance: None,
            context: "observe.describe.empty".to_owned(),
            extraction: None,
            extractable: false,
            instruction: String::new(),
            schema: None,
        }];
        assert!(find_category(&categories, "empty").is_none());
    }

    #[test]
    fn parse_response_rejects_empty_whitespace_and_truncated_markdown() {
        let category = CATEGORIES_META
            .iter()
            .find(|category| category.name == "code")
            .expect("code category");
        assert_eq!(category.output, OutputKind::Markdown);
        let cases = [
            ("", "", false),
            ("", "stop", false),
            ("", "unknown", false),
            ("   \n", "stop", false),
            ("# kept", "", true),
            ("# kept", "stop", true),
            ("# kept", "unknown", true),
            ("# kept\nmore", "length", true),
            ("   \n", "length", false),
            ("# kept\nmore", "content_filter", false),
        ];
        for (text, finish, ok) in cases {
            assert_eq!(
                parse_response(category, text, finish).is_ok(),
                ok,
                "text={text:?} finish={finish:?}"
            );
        }
    }

    fn terminal() -> &'static CategoryMeta {
        CATEGORIES_META
            .iter()
            .find(|category| category.name == "terminal")
            .expect("terminal category")
    }

    const MARKER: &str = "\n\n[solstone: extraction output bounded before journaling - degenerate length sanitized/truncated]";

    #[test]
    fn a_terminal_answer_that_loops_to_its_ceiling_is_kept_once_and_marked() {
        let looped = "Compiling solstone-core v2.0.104";
        let mut text =
            String::from("# zsh ~/src\n\nShown before the loop:\n\n```\n$ make\nfirst line\n");
        for _ in 0..200 {
            text.push_str(looped);
            text.push('\n');
        }
        text.push_str("Compiling solst");
        let (value, bounded) = super::parse_extraction(terminal(), &text, "length").unwrap();
        let stored = value.as_str().unwrap();
        assert!(bounded);
        assert_eq!(stored.matches(looped).count(), 1, "{stored}");
        assert!(!stored.contains("Compiling solst\n") && !stored.ends_with("Compiling solst"));
        assert!(stored.contains("first line"));
        assert_eq!(
            stored
                .lines()
                .filter(|l| l.trim_start().starts_with("```"))
                .count()
                % 2,
            0
        );
        assert!(stored.ends_with(MARKER), "{stored}");
        assert_eq!(stored.matches(MARKER).count(), 1);
    }

    #[test]
    fn a_ceiling_stop_keeps_whole_lines_and_short_repeats_and_refuses_what_has_none() {
        let keep = |text: &str| {
            super::parse_extraction(terminal(), text, "length").map(|(value, _)| {
                value
                    .as_str()
                    .unwrap()
                    .strip_suffix(MARKER)
                    .unwrap()
                    .to_owned()
            })
        };
        // The stop landed after a whole line: nothing is dropped.
        assert_eq!(keep("# kept\nline\n").unwrap(), "# kept\nline");
        // Two identical lines are a screen, not a loop.
        assert_eq!(keep("# t\nok\nok\ncut").unwrap(), "# t\nok\nok");
        // No line break, or only overlong lines: nothing is left to keep.
        assert!(keep("the the the the").is_err());
        assert!(keep(&format!("{}\n{}", "x".repeat(2049), "cut")).is_err());
        // A clean answer is never collapsed.
        let (value, bounded) = super::parse_extraction(terminal(), "a\na\na\nb", "stop").unwrap();
        assert_eq!(value.as_str().unwrap(), "a\na\na\nb");
        assert!(!bounded);
    }

    #[test]
    fn json_categories_define_schemas_in_metadata() {
        for category in CATEGORIES_META.iter() {
            if category.output == OutputKind::Json {
                assert!(
                    category.schema.is_some(),
                    "JSON category {} must declare a schema",
                    category.name
                );
            }
        }
    }
}
