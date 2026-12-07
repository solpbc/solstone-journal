// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-journal output-language instruction applied at shared Generate dispatch.

use std::borrow::Cow;

use serde_json::{Map, Value};
use solstone_core_generate::{GenerateRequest, HEALTH_BRAIN_GENERATE_CONTEXT};

/// Verbatim-only screen-describe categories whose prompts extract visible text
/// without owner-facing prose synthesis. `observe.describe.meeting` is excluded
/// from this list because its `screen_share.description` is generated prose.
const VERBATIM_DESCRIBE_CATEGORIES: &[&str] = &[
    "browsing",
    "calendar",
    "code",
    "gaming",
    "media",
    "messaging",
    "productivity",
    "reading",
    "social",
    "terminal",
];

/// Whether a Generate `context` produces owner-facing prose that should follow
/// the journal's configured language. Probes, pure enum/yes-no/name classifiers,
/// and pure verbatim text extractors stay unmutated.
pub(crate) fn is_prose_context(context: &str) -> bool {
    if let Some(category) = context.strip_prefix("observe.describe.") {
        return !VERBATIM_DESCRIBE_CATEGORIES.contains(&category);
    }
    !matches!(
        context,
        // Connection / capability probes
        "settings.cloud.validate_key"
            | HEALTH_BRAIN_GENERATE_CONTEXT
            | "settings.local.endpoint_image"
            | "settings.local.endpoint_schema"
            // Pure enum / integer / yes-no classifiers
            | "observe.extract.selection"
            | "import.strava.names"
            | "linked_presence"
            | "experiences_detect"
            | "entities:possible_names"
            // Pure verbatim document text extraction
            | "import.document.vision"
    )
}

pub(crate) fn instruction_block(tag: &str) -> String {
    let label = solstone_core_journal_config::format_language_label(tag);
    format!(
        "# output_language\nWrite all generated prose in {label}. Keep verbatim quotes, source excerpts, visible text transcriptions, and proper names in their original language and script. Keep JSON keys, field names, enum values, and machine-parsed syntax in English."
    )
}

#[cfg(test)]
pub(crate) fn apply<'a>(
    request: &'a GenerateRequest,
    config: &Map<String, Value>,
) -> Cow<'a, GenerateRequest> {
    apply_for(
        request,
        config,
        solstone_core_journal_config::packaged_locales(),
    )
}

/// Append `# output_language` to `request.system_instruction` when the request
/// carries prose context and `config["identity"]["language"]` resolves to a
/// non-English locale in `packaged`. Returns `Cow::Borrowed` otherwise so
/// English journals, pre-turn-on production builds, and non-prose calls stay
/// byte-identical.
pub(crate) fn apply_for<'a>(
    request: &'a GenerateRequest,
    config: &Map<String, Value>,
    packaged: &[&'static str],
) -> Cow<'a, GenerateRequest> {
    if crate::credential_binding::canned_probe(request) || !is_prose_context(&request.context) {
        return Cow::Borrowed(request);
    }
    let Some(lang) =
        solstone_core_journal_config::output_language_from_config_for(config, packaged)
    else {
        return Cow::Borrowed(request);
    };
    let block = instruction_block(lang);
    let mut updated = request.clone();
    updated.system_instruction = match updated.system_instruction.as_deref() {
        None | Some("") => Some(block),
        Some(existing) => Some(format!("{existing}\n\n{block}")),
    };
    Cow::Owned(updated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use solstone_core_generate::ContentPart;

    const ALL_TEN: &[&str] = &[
        "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
    ];

    fn req(context: &str, system: Option<&str>) -> GenerateRequest {
        GenerateRequest {
            id: Some("req-1".into()),
            context: context.into(),
            contents: vec![ContentPart::Text {
                text: "synthetic input".into(),
            }],
            system_instruction: system.map(str::to_owned),
            temperature: 0.0,
            max_output_tokens: 128,
            timeout_s: Some(10.0),
            json_output: false,
            json_schema: None,
            attempt_index: 0,
            exclusive_admission: false,
            overflow_text: None,
            transport_retries: Some(0),
        }
    }

    fn cfg(lang: Option<Value>) -> Map<String, Value> {
        match lang {
            Some(v) => json!({ "identity": { "language": v } })
                .as_object()
                .unwrap()
                .clone(),
            None => Map::new(),
        }
    }

    #[test]
    fn production_gate_is_borrowed_and_byte_identical() {
        let request = req("morning_briefing", Some("existing"));
        for tag in ["th", "hi", "es-419", "zh-Hans", "en-US"] {
            let applied = apply(&request, &cfg(Some(json!(tag))));
            assert!(matches!(applied, Cow::Borrowed(_)), "{tag}");
            assert_eq!(applied.as_ref(), &request);
        }
    }

    #[test]
    fn english_absent_empty_and_non_strings_stay_borrowed_including_empty_system() {
        let empty_system = req("morning_briefing", Some(""));
        for value in [
            None,
            Some(json!("")),
            Some(json!("   ")),
            Some(json!("en")),
            Some(json!("en-US")),
            Some(json!("en-GB")),
            Some(json!("zh-TW")),
            Some(json!("my")),
            Some(json!("my-MM")),
            Some(json!(null)),
            Some(json!(true)),
            Some(json!(42)),
        ] {
            let applied = apply_for(&empty_system, &cfg(value.clone()), ALL_TEN);
            assert!(matches!(applied, Cow::Borrowed(_)), "{value:?}");
            assert_eq!(applied.system_instruction.as_deref(), Some(""));
        }
    }

    #[test]
    fn appends_to_existing_system_and_avoids_leading_blank_lines_when_empty() {
        let th = cfg(Some(json!("th")));
        for empty in [None, Some("")] {
            let r = req("sense", empty);
            let applied = apply_for(&r, &th, ALL_TEN);
            let sys = applied.system_instruction.as_deref().unwrap();
            assert!(sys.starts_with("# output_language\n"), "{sys:?}");
            assert!(sys.contains("Thai (th)"));
            assert!(sys.contains("Keep verbatim quotes, source excerpts, visible text transcriptions, and proper names in their original language and script."));
            assert!(sys.contains(
                "Keep JSON keys, field names, enum values, and machine-parsed syntax in English."
            ));
        }
        let hi = cfg(Some(json!("hi")));
        let r_existing = req("weekly_reflection", Some("You summarize days."));
        let existing = apply_for(&r_existing, &hi, ALL_TEN);
        let sys = existing.system_instruction.as_deref().unwrap();
        assert!(sys.starts_with("You summarize days.\n\n# output_language\n"));
        assert!(sys.contains("Hindi (hi)"));
    }

    #[test]
    fn excludes_probes_classifiers_and_verbatim_extractors_and_includes_prose() {
        let th = cfg(Some(json!("th")));
        let mut canned = req("settings.cloud.validate_key", None);
        canned.contents = vec![ContentPart::Text {
            text: crate::credential_binding::CANNED_TEXT.into(),
        }];
        canned.max_output_tokens = 512;
        assert!(crate::credential_binding::canned_probe(&canned));
        let applied_canned = apply_for(&canned, &th, ALL_TEN);
        assert!(matches!(applied_canned, Cow::Borrowed(_)));
        assert!(crate::credential_binding::canned_probe(&applied_canned));

        // Negative twin: non-canned request carrying the validate_key context is
        // still excluded by `is_prose_context`, while `canned_probe` stays false.
        let non_canned_validate = req("settings.cloud.validate_key", None);
        assert!(!crate::credential_binding::canned_probe(
            &non_canned_validate
        ));
        assert!(matches!(
            apply_for(&non_canned_validate, &th, ALL_TEN),
            Cow::Borrowed(_)
        ));

        for excluded in [
            "settings.cloud.validate_key",
            HEALTH_BRAIN_GENERATE_CONTEXT,
            "settings.local.endpoint_image",
            "settings.local.endpoint_schema",
            "observe.extract.selection",
            "import.strava.names",
            "linked_presence",
            "experiences_detect",
            "entities:possible_names",
            "import.document.vision",
            "observe.describe.browsing",
            "observe.describe.calendar",
            "observe.describe.code",
            "observe.describe.gaming",
            "observe.describe.media",
            "observe.describe.messaging",
            "observe.describe.productivity",
            "observe.describe.reading",
            "observe.describe.social",
            "observe.describe.terminal",
        ] {
            let r = req(excluded, Some("keep"));
            let applied = apply_for(&r, &th, ALL_TEN);
            assert!(matches!(applied, Cow::Borrowed(_)), "{excluded}");
            assert_eq!(applied.system_instruction.as_deref(), Some("keep"));
        }

        for included in [
            "observe.describe.meeting",
            "observe.describe.frame",
            "observe.depict",
            "import.document.describe",
            "import.image.vision",
            "observe.detect.topics",
            "talent.passages",
            "experiences_detect_facet",
            "experience_compose",
            "sense",
            "screen",
            "conversation",
            "work",
            "pulse",
            "morning_briefing",
            "weekly_reflection",
            "documents",
            "story",
            "speaker_attribution",
            "participation",
            "linked_share",
            "linked_share_activity",
            "entities:detection",
            "entities:entities_review",
            "entities:entity_describe",
            "entities:entity_observer",
            "entities:entity_suggest",
            "my_custom_talent",
        ] {
            let r = req(included, None);
            let applied = apply_for(&r, &th, ALL_TEN);
            assert!(matches!(applied, Cow::Owned(_)), "{included}");
            assert!(
                applied
                    .system_instruction
                    .as_deref()
                    .is_some_and(|s| s.contains("Thai (th)")),
                "{included}"
            );
        }
    }

    #[test]
    fn bundled_describe_categories_are_exhaustively_accounted_for() {
        let mut names: Vec<&str> = solstone_core_describe_categories::CATEGORIES_META
            .iter()
            .map(|meta| meta.name)
            .collect();
        names.sort_unstable();
        for name in &names {
            let ctx = format!("observe.describe.{name}");
            if *name == "meeting" {
                assert!(
                    is_prose_context(&ctx),
                    "meeting carries screen_share.description prose"
                );
            } else {
                assert!(
                    VERBATIM_DESCRIBE_CATEGORIES.contains(name),
                    "new describe category `{name}` must be explicitly classified as verbatim or prose"
                );
                assert!(!is_prose_context(&ctx), "{ctx}");
            }
        }
        for verbatim in VERBATIM_DESCRIBE_CATEGORIES {
            assert!(
                names.contains(verbatim),
                "stale verbatim category `{verbatim}` not in CATEGORIES_META"
            );
        }
    }
}
