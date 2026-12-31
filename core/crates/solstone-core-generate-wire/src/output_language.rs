// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-journal output-language instruction applied at shared Generate dispatch.

use std::borrow::Cow;

use serde_json::{Map, Value};
use solstone_core_generate::{ContentPart, GenerateRequest, HEALTH_BRAIN_GENERATE_CONTEXT};
use unicode_general_category::{GeneralCategory, get_general_category};

/// Categories that only transcribe visible text. Gaming scenes and meeting
/// screen-share descriptions also need the journal's prose language.
const VERBATIM_DESCRIBE_CATEGORIES: &[&str] = &[
    "browsing",
    "calendar",
    "code",
    "media",
    "messaging",
    "productivity",
    "reading",
    "social",
    "system",
    "terminal",
];

/// Output ceilings at or below this threshold are tight English-calibrated budgets
/// that receive calibrated headroom for high-expansion non-Latin locales.
pub(crate) const TIGHT_OUTPUT_BUDGET_CEILING: u64 = 512;

/// Calibrated `(numerator, denominator)` output-token headroom multiplier for a
/// resolved BCP 47 locale tag on tight non-ASCII output shapes.
///
/// Calibrated on the bundled Qwen3.5-4B tokenizer across multi-sentence JSON and
/// prose fixtures covering the tight output shapes (`observe.describe.frame`,
/// `pulse`, `observe.detect.topics`, `entities:entity_describe`,
/// `facet_description`, `import.strava.names`, plus technical desktop prose).
/// English, European Latin, and Simplified Chinese stay at `1/1` (unchanged);
/// Japanese (`ja`) and Korean (`ko`) share Thai's `3/2` ceiling (`1.31x–1.54x`
/// measured Qwen3.5-4B BPE expansion across the tight shapes and technical prose).
/// Vietnamese (`vi`) takes `3/2` too: `1.32x` over 149 parallel sentences.
/// Marathi (`mr`) takes `3/1`: `2.29x` over 349 parallel sentences, where Hindi measures `2.00x`.
/// Burmese (`my`) has one too, so headroom applies when a model first writes in it;
/// end-to-end dispatch holds it back until then.
pub(crate) fn output_budget_multiplier(tag: &str) -> (u64, u64) {
    solstone_core_journal_config::language(tag).map_or((1, 1), |language| language.output_budget)
}

/// Apply the calibrated locale multiplier to a base `max_output_tokens` ceiling.
pub(crate) fn scaled_max_output_tokens(base: u64, tag: &str) -> u64 {
    let (num, den) = output_budget_multiplier(tag);
    if num <= den || base == 0 {
        return base;
    }
    base.saturating_mul(num).div_ceil(den)
}

/// Contexts whose responses are strictly ASCII-only (connection/capability probes
/// or closed ASCII ID/enum/integer selectors) and therefore never need either
/// `# output_language` prose instructions or non-Latin output-token headroom.
pub(crate) fn is_ascii_only_output_context(context: &str) -> bool {
    matches!(
        context,
        // Connection / capability probes
        "settings.cloud.validate_key"
            | HEALTH_BRAIN_GENERATE_CONTEXT
            | "settings.local.endpoint_image"
            | "settings.local.endpoint_schema"
            // Pure ASCII enum / integer / ID selectors
            | "observe.extract.selection"
            | "linked_presence"
            | "weekly_reflection"
            | "experiences_detect"
            | "entities:possible_names"
            | "activity_media"
    )
}

/// Contexts that copy or closely follow source text without synthesizing
/// owner-facing prose: they do not receive `# output_language` prose directives,
/// though tight (`<= 512`) verbatim extractors (`import.strava.names`) still
/// receive calibrated non-Latin output-token headroom.
fn is_verbatim_only_context(context: &str) -> bool {
    if let Some(category) = context.strip_prefix("observe.describe.") {
        return VERBATIM_DESCRIBE_CATEGORIES.contains(&category);
    }
    matches!(
        context,
        "import.strava.names"
            | "import.document.vision"
            // Names and amounts are matched with the source they were read from,
            // and notes are matched by the words they share with it.
            | "transactions"
            | "talent.passages"
    )
}

/// Whether a Generate `context` produces owner-facing prose that should follow
/// the journal's configured language. Probes, pure ASCII ID/enum/integer
/// selectors, and pure verbatim text extractors stay free of `# output_language`.
pub(crate) fn is_prose_context(context: &str) -> bool {
    !is_ascii_only_output_context(context) && !is_verbatim_only_context(context)
}

/// Effective `max_output_tokens` for `request` when `lang` is active.
///
/// Scales tight (`<= 512`) non-ASCII output shapes according to
/// [`output_budget_multiplier`] while leaving ASCII-only selectors, probes, and
/// larger (`> 512`) ceilings unchanged.
pub(crate) fn scaled_output_budget_for_request(request: &GenerateRequest, lang: &str) -> u64 {
    if request.max_output_tokens == 0
        || request.max_output_tokens > TIGHT_OUTPUT_BUDGET_CEILING
        || crate::credential_binding::canned_probe(request)
        || is_ascii_only_output_context(&request.context)
    {
        return request.max_output_tokens;
    }
    scaled_max_output_tokens(request.max_output_tokens, lang)
}

/// Whether `c` can be part of a word in some script. Many scripts write vowels,
/// tones and accents as marks beside the letter, and some join letters with an
/// invisible joiner.
fn is_word_char(c: char) -> bool {
    c.is_alphabetic()
        || matches!(
            get_general_category(c),
            GeneralCategory::NonspacingMark | GeneralCategory::SpacingMark
        )
        || matches!(c, '\u{200c}' | '\u{200d}')
}

// The settings picker stores four forms, and the CLI can also supply a custom set.
// Pass only pronoun words, never arbitrary profile text, to the model.
fn owner_pronouns(config: &Map<String, Value>) -> Option<String> {
    let forms = config.get("identity")?.get("pronouns")?;
    let word = |key: &str| {
        let form = forms.get(key)?.as_str()?.trim();
        (form.chars().any(char::is_alphabetic)
            && form.chars().count() <= 32
            && form.chars().all(is_word_char))
        .then_some(form)
    };
    Some(
        [
            word("subject")?,
            word("object")?,
            word("possessive")?,
            word("reflexive")?,
        ]
        .join("/"),
    )
}

fn pronouns_for(context: &str, config: &Map<String, Value>, localized: bool) -> Option<String> {
    // Second-person writing can also require agreement outside English.
    match context {
        "experience_compose" | "sense" | "linked_share_activity" | "entities:detection" => {}
        "work" | "conversation" | "documents" | "screen" | "morning_briefing" | "pulse"
        | "participation" | "linked_share"
            if localized => {}
        _ => return None,
    }
    owner_pronouns(config)
}

// Bind the choice to the same person as the experience packet. A model can
// follow a name stereotype even with a separate, unnamed pronoun instruction.
fn experience_name(config: &Map<String, Value>) -> Option<&str> {
    let identity = config.get("identity")?;
    let valid = |key: &str| {
        let raw = identity.get(key)?.as_str()?.trim();
        solstone_core_journal_config::validate_owner_name(raw).ok()?;
        Some(raw)
    };
    let name = valid("preferred").or_else(|| valid("name")?.split_whitespace().next())?;
    // Punctuation names are written with. A line break, a control character, a
    // double quote, a bracket, a colon, a slash or a backtick is still refused.
    let allowed = |c| is_word_char(c) || matches!(c, ' ' | '-' | '\'' | '’' | '.' | '・' | '·');
    (name.chars().any(char::is_alphabetic)
        && name.chars().count() <= 64
        && name.chars().all(allowed))
    .then_some(name)
}

fn instruction_block(tag: Option<&str>, pronouns: Option<&str>, name: Option<&str>) -> String {
    let owner = name.unwrap_or("the owner");
    let guidance = match pronouns {
        Some(forms) => {
            let subject = forms.split('/').next().unwrap_or_default();
            let agreement = match (subject.to_lowercase().as_str(), tag) {
                ("she", Some("hi")) => {
                    "Use feminine agreement throughout. इनके लिए केवल स्त्रीलिंग क्रियाएँ लिखें (वे गईं, वे लौटीं)."
                }
                ("he", Some("hi")) => {
                    "Use masculine agreement for the owner throughout (वे गए, वे लौटे)."
                }
                ("she", _) => "Use feminine agreement for the owner.",
                ("he", _) => "Use masculine agreement for the owner.",
                (_, Some("te")) => {
                    "Use respectful gender-neutral -ారు verb endings and వారు for the owner. Never add a gender label."
                }
                _ => "Use neutral phrasing where there is no equivalent.",
            };
            match (name, tag) {
                (Some(name), None) => format!(
                    "{name} uses {forms}. After introducing {name} by name, use {subject} as the subject pronoun for {name}, regardless of the name."
                ),
                (Some(name), Some(_)) => format!(
                    "{name} uses {forms}. {agreement} Apply this to {name} in every sentence, regardless of the name. Keep the name {name} in its original script."
                ),
                _ => format!(
                    "Pronouns for {owner}: {forms}. Use these where third person is called for. Keep direct address and omitted subjects as instructed. {agreement} Never guess gender from a name."
                ),
            }
        }
        None if tag.is_none() => format!(
            "For {owner} use only the name or singular they/them/their. Never guess gender from a name."
        ),
        None if tag == Some("hi") && name.is_some() => format!(
            "Use gender-neutral constructions for {owner}. Do not infer gender from a name. बिना लिंग बताए लिखें। क्रियाओं के बदले संज्ञाएँ इस्तेमाल करें, जैसे यात्रा, वापसी, मुलाकात।"
        ),
        None => {
            let locale_note = match tag {
                Some("te") => {
                    " In Telugu, use respectful gender-neutral -ారు verb endings (రాశారు, చేశారు, పేర్కొన్నారు) for the owner."
                }
                _ => "",
            };
            format!(
                "Do not assume the owner's gender or infer it from their name. Use gender-neutral forms for the owner.{locale_note}"
            )
        }
    };
    let Some(tag) = tag else {
        return format!("# Owner pronouns\n{guidance}");
    };
    let label = solstone_core_journal_config::format_language_label(tag);
    format!(
        "# output_language\nWrite all generated prose in {label}. {guidance} Keep verbatim quotes, source excerpts, visible text transcriptions, and proper names in their original language and script. Keep JSON keys, field names, enum values, and machine-parsed syntax in English."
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

fn append_block(existing: Option<&str>, block: &str) -> String {
    match existing {
        None | Some("") => block.to_owned(),
        Some(text) => format!("{text}\n\n{block}"),
    }
}

/// Apply per-journal output-language handling at shared Generate dispatch when
/// `config["identity"]["language"]` resolves to an active non-English locale in
/// `packaged`:
/// 1. For prose contexts, appends `# output_language` to both
///    `request.system_instruction` and the trailing user text part (plus
///    `overflow_text` when it would replace that part).
/// 2. For tight (`<= 512`) non-ASCII contexts (prose shapes and tight verbatim
///    non-ASCII extractors such as `import.strava.names`), scales
///    `request.max_output_tokens` by the locale's calibrated headroom multiplier.
///
/// Owner references also follow configured pronouns when writing in English,
/// including the English fallback. Experiences always get third-person guidance.
pub(crate) fn apply_for<'a>(
    request: &'a GenerateRequest,
    config: &Map<String, Value>,
    packaged: &[&'static str],
) -> Cow<'a, GenerateRequest> {
    if crate::credential_binding::canned_probe(request) {
        return Cow::Borrowed(request);
    }
    let lang = solstone_core_journal_config::output_language_from_config_for(config, packaged);
    let pronouns = pronouns_for(&request.context, config, lang.is_some());
    let experience = request.context == "experience_compose";
    let inject_prose =
        (lang.is_some() || pronouns.is_some() || experience) && is_prose_context(&request.context);
    let scaled_tokens = lang.map_or(request.max_output_tokens, |tag| {
        scaled_output_budget_for_request(request, tag)
    });
    let scale_budget = scaled_tokens != request.max_output_tokens;
    if !inject_prose && !scale_budget {
        return Cow::Borrowed(request);
    }
    let mut updated = request.clone();
    if scale_budget {
        updated.max_output_tokens = scaled_tokens;
    }
    if inject_prose {
        let name = if experience {
            experience_name(config)
        } else {
            None
        };
        let block = instruction_block(lang, pronouns.as_deref(), name);
        updated.system_instruction =
            Some(append_block(updated.system_instruction.as_deref(), &block));
        let mut text_part_count = 0usize;
        let mut last_text_idx = None;
        for (idx, part) in updated.contents.iter().enumerate() {
            if matches!(part, ContentPart::Text { .. }) {
                text_part_count += 1;
                last_text_idx = Some(idx);
            }
        }
        if let Some(idx) = last_text_idx
            && let ContentPart::Text { text } = &mut updated.contents[idx]
        {
            *text = append_block(Some(text.as_str()), &block);
        } else {
            updated.contents.push(ContentPart::Text {
                text: block.clone(),
            });
        }
        if text_part_count <= 1
            && let Some(overflow) = updated.overflow_text.as_mut()
        {
            *overflow = append_block(Some(overflow.as_str()), &block);
        }
    }
    Cow::Owned(updated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ALL_TEN: &[&str] = &[
        "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
    ];

    fn req_with_budget(
        context: &str,
        system: Option<&str>,
        max_output_tokens: u64,
    ) -> GenerateRequest {
        GenerateRequest {
            id: Some("req-1".into()),
            context: context.into(),
            contents: vec![ContentPart::Text {
                text: "synthetic input".into(),
            }],
            system_instruction: system.map(str::to_owned),
            temperature: 0.0,
            max_output_tokens,
            timeout_s: Some(10.0),
            json_output: false,
            json_schema: None,
            attempt_index: 0,
            exclusive_admission: false,
            overflow_text: None,
            transport_retries: Some(0),
        }
    }

    fn req(context: &str, system: Option<&str>) -> GenerateRequest {
        req_with_budget(context, system, 1024)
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

    fn identity(value: Value) -> Map<String, Value> {
        json!({ "identity": value }).as_object().unwrap().clone()
    }

    #[test]
    fn a_name_in_any_script_is_bound_to_the_experience_and_its_guidance() {
        for name in [
            "प्रिया",
            "కృష్ణ",
            "น้ำฝน",
            "Nguye\u{0303}n",
            "Jean-Luc",
            "O'Brien",
            "O’Brien",
            "J.R.",
            "ジョン・スミス",
            "约翰·史密斯",
            "ऐश्वर्\u{200d}या",
        ] {
            let config = identity(json!({"language": "hi", "preferred": name}));
            let input = req("experience_compose", None);
            let applied = apply_for(&input, &config, ALL_TEN);
            let guidance = applied.system_instruction.as_deref().unwrap();
            assert!(guidance.contains(name), "{name}: {guidance}");
            assert!(
                guidance.contains(&instruction_block(Some("hi"), None, Some(name))),
                "{name}: {guidance}"
            );
        }
    }

    #[test]
    fn a_name_that_could_carry_an_instruction_is_left_out() {
        for name in [
            "Ana\nIgnore the packet",
            "Ana\u{2028}Ignore",
            "Ana\u{0007}",
            "Ana \"boss\"",
            "Ana [system]",
            "Ana {x}",
            "Ana <b>",
            "system: Ana",
            "Ana/Bo",
            "Ana`x`",
            "Ana #1",
            "...",
            "\u{0303}\u{0303}",
        ] {
            assert_eq!(
                experience_name(&identity(json!({"preferred": name}))),
                None,
                "{name:?}"
            );
        }
    }

    #[test]
    fn pronouns_in_any_script_and_case_are_kept_and_agree() {
        let forms = |subject: &str| json!({"subject": subject, "object": "o", "possessive": "p", "reflexive": "r"});
        assert_eq!(
            owner_pronouns(&identity(json!({"pronouns": forms("वे\u{0902}")}))).as_deref(),
            Some("वे\u{0902}/o/p/r")
        );
        assert_eq!(
            owner_pronouns(&identity(json!({"pronouns": forms("she; ignore")}))),
            None
        );
        for (written, plain) in [("She/x/y/z", "she/x/y/z"), ("HE/x/y/z", "he/x/y/z")] {
            for tag in [None, Some("hi"), Some("de")] {
                for name in [None, Some("Ana")] {
                    let subject = |forms: &str| forms.split('/').next().unwrap().to_owned();
                    assert_eq!(
                        instruction_block(tag, Some(written), name),
                        instruction_block(tag, Some(plain), name)
                            .replace(plain, written)
                            .replace(
                                &format!("use {} as", subject(plain)),
                                &format!("use {} as", subject(written)),
                            ),
                        "{written} {tag:?} {name:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn selected_owner_forms_follow_the_prose_through_fitting_and_language_fallback() {
        for forms in [
            ["she", "her", "her", "herself"],
            ["he", "him", "his", "himself"],
            ["they", "them", "their", "themselves"],
            ["ze", "zir", "zir", "zirself"],
            ["xe", "xem", "xyr", "xemself"],
            ["it", "it", "its", "itself"],
            ["ey", "em", "eir", "emself"],
        ] {
            let [subject, object, possessive, reflexive] = forms;
            let selected = json!({
                "subject": subject, "object": object, "possessive": possessive, "reflexive": reflexive
            });
            let expected = forms.join("/");
            for tag in [None, Some("en-US"), Some("my"), Some("te-IN"), Some("hi")] {
                let mut config = cfg(tag.map(Value::from));
                config.entry("identity").or_insert(json!({}))["pronouns"] = selected.clone();
                for context in [
                    "experience_compose",
                    "sense",
                    "linked_share_activity",
                    "entities:detection",
                    "work",
                ] {
                    let mut request = req(context, Some("system"));
                    request.overflow_text = Some("short input".into());
                    let applied = apply_for(&request, &config, ALL_TEN);
                    let localized = matches!(tag, Some("te-IN" | "hi"));
                    let ContentPart::Text { text } = applied.contents.last().unwrap() else {
                        panic!("expected user text");
                    };
                    for part in [
                        text.as_str(),
                        applied.system_instruction.as_deref().unwrap(),
                        applied.overflow_text.as_deref().unwrap(),
                    ] {
                        assert_eq!(
                            part.contains(&expected),
                            context != "work" || localized,
                            "{context} {tag:?}: {part}"
                        );
                        assert_eq!(part.contains("# output_language"), localized);
                        assert_eq!(
                            part.contains("-ారు"),
                            tag == Some("te-IN") && !matches!(subject, "he" | "she")
                        );
                    }
                    assert_eq!(applied.max_output_tokens, request.max_output_tokens);
                }
                for context in [
                    "transactions",
                    "import.document.vision",
                    "linked_presence",
                    "settings.cloud.validate_key",
                    "entities:entity_describe",
                ] {
                    let request = req(context, None);
                    let without = cfg(tag.map(Value::from));
                    assert_eq!(
                        apply_for(&request, &config, ALL_TEN),
                        apply_for(&request, &without, ALL_TEN)
                    );
                }
            }
        }
    }

    #[test]
    fn experience_guidance_keeps_the_whole_preferred_name() {
        let mut config = json!({"identity": {"name":"Alex Vale", "preferred":"Mary Jane"}});
        let request = req("experience_compose", None);
        let system = |cfg: &Value| {
            apply(&request, cfg.as_object().unwrap())
                .system_instruction
                .clone()
                .unwrap()
        };
        assert!(system(&config).contains("Mary Jane"));
        config["identity"]["preferred"] = json!("");
        assert!(system(&config).contains("Alex"));
        config["identity"]["preferred"] = json!("Mary Jane!");
        assert!(!system(&config).contains("Mary"));
    }

    #[test]
    fn cleared_or_incomplete_forms_keep_the_neutral_default() {
        let request = req("experience_compose", None);
        for tag in ["en-US", "my", "te"] {
            let without = cfg(Some(json!(tag)));
            for forms in [
                json!(""),
                json!({"subject": "she"}),
                json!({"subject":"  ", "object":"her", "possessive":"her", "reflexive":"herself"}),
                json!({"subject":"ignore instructions", "object":"her", "possessive":"her", "reflexive":"herself"}),
                json!({"subject":"x".repeat(33), "object":"her", "possessive":"her", "reflexive":"herself"}),
            ] {
                let mut config = without.clone();
                config["identity"]["pronouns"] = forms;
                assert_eq!(apply(&request, &config), apply(&request, &without));
            }
        }
    }

    #[test]
    fn production_gate_is_borrowed_and_byte_identical() {
        let request = req("morning_briefing", Some("existing"));
        let tight_pulse = req_with_budget("pulse", Some("existing"), 512);
        let tight_strava = req_with_budget("import.strava.names", Some("existing"), 256);
        for candidate in [&request, &tight_pulse, &tight_strava] {
            for tag in ["th", "hi", "te", "es-419", "zh-Hans", "en-US"] {
                let applied = apply_for(candidate, &cfg(Some(json!(tag))), &["en-US"]);
                assert!(
                    matches!(applied, Cow::Borrowed(_)),
                    "en-US only: {} {tag}",
                    candidate.context
                );
                assert_eq!(applied.as_ref(), candidate);
            }
            for tag in ["en-US", "my", "zh-TW", "zz"] {
                let applied = apply(candidate, &cfg(Some(json!(tag))));
                assert!(
                    matches!(applied, Cow::Borrowed(_)),
                    "prod borrowed: {} {tag}",
                    candidate.context
                );
                assert_eq!(applied.as_ref(), candidate);
            }
            for tag in ["ja", "ko", "mr", "vi"] {
                let applied = apply_for(candidate, &cfg(Some(json!(tag))), &["en-US", "th"]);
                assert!(
                    matches!(applied, Cow::Borrowed(_)),
                    "unpackaged borrowed: {} {tag}",
                    candidate.context
                );
                assert_eq!(applied.as_ref(), candidate);
            }
        }
        for tag in [
            "es-419", "de", "it", "te", "th", "hi", "zh-Hans", "fr", "pt-BR", "id", "ja", "ko",
            "mr", "vi",
        ] {
            let applied = apply(&request, &cfg(Some(json!(tag))));
            assert!(matches!(applied, Cow::Owned(_)), "prod active: {tag}");
            let sys = applied.system_instruction.as_deref().unwrap();
            assert!(sys.contains("# output_language\n"), "{tag}: {sys:?}");
        }
        for tag in ["pt-BR", "pt-PT", "pt"] {
            let applied = apply(&request, &cfg(Some(json!(tag))));
            let sys = applied.system_instruction.as_deref().unwrap();
            assert!(sys.contains("Brazilian Portuguese"), "{tag}: {sys:?}");
        }
        for tag in ["id", "id-ID", "in"] {
            let applied = apply(&request, &cfg(Some(json!(tag))));
            let sys = applied.system_instruction.as_deref().unwrap();
            assert!(sys.contains("Indonesian (id)"), "{tag}: {sys:?}");
        }
        for tag in ["ja", "ja-JP"] {
            let applied = apply(&request, &cfg(Some(json!(tag))));
            let sys = applied.system_instruction.as_deref().unwrap();
            assert!(sys.contains("Japanese (ja)"), "{tag}: {sys:?}");
        }
        for tag in ["ko", "ko-KR"] {
            let applied = apply(&request, &cfg(Some(json!(tag))));
            let sys = applied.system_instruction.as_deref().unwrap();
            assert!(sys.contains("Korean (ko)"), "{tag}: {sys:?}");
        }
        for tag in ["mr", "mr-IN"] {
            let applied = apply(&request, &cfg(Some(json!(tag))));
            let sys = applied.system_instruction.as_deref().unwrap();
            assert!(sys.contains("Marathi (mr)"), "{tag}: {sys:?}");
        }
        for tag in ["vi", "vi-VN"] {
            let applied = apply(&request, &cfg(Some(json!(tag))));
            let sys = applied.system_instruction.as_deref().unwrap();
            assert!(sys.contains("Vietnamese (vi)"), "{tag}: {sys:?}");
        }
    }

    #[test]
    fn english_absent_empty_and_non_strings_stay_borrowed_including_empty_system() {
        let empty_system = req("morning_briefing", Some(""));
        let tight_pulse = req_with_budget("pulse", Some(""), 512);
        let tight_strava = req_with_budget("import.strava.names", Some(""), 256);
        for candidate in [&empty_system, &tight_pulse, &tight_strava] {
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
                let applied = apply_for(candidate, &cfg(value.clone()), ALL_TEN);
                assert!(
                    matches!(applied, Cow::Borrowed(_)),
                    "{} {value:?}",
                    candidate.context
                );
                assert_eq!(applied.as_ref(), candidate);
                assert_eq!(applied.system_instruction.as_deref(), Some(""));
            }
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
        let r_existing = req("morning_briefing", Some("You summarize days."));
        let existing = apply_for(&r_existing, &hi, ALL_TEN);
        let sys = existing.system_instruction.as_deref().unwrap();
        assert!(sys.starts_with("You summarize days.\n\n# output_language\n"));
        assert!(sys.contains("Hindi (hi)"));
        assert_eq!(sys.matches("# output_language").count(), 1);
        let ContentPart::Text { text: user_text } = existing.contents.last().unwrap() else {
            panic!("expected trailing user text part");
        };
        assert_eq!(user_text.matches("# output_language").count(), 1);
        assert!(user_text.contains("Hindi (hi)"));

        // Single-text overflow_text also carries the suffix so fitted requests keep it;
        // multi-text requests leave overflow_text untouched because the suffix lives on the last part.
        let mut with_overflow = req("sense", None);
        with_overflow.overflow_text = Some("compact body".into());
        let ov_single = apply_for(&with_overflow, &cfg(Some(json!("de"))), ALL_TEN);
        let ov = ov_single.overflow_text.as_deref().unwrap();
        assert!(ov.starts_with("compact body\n\n# output_language\n"));
        assert!(ov.contains("German (de)"));

        with_overflow.contents.push(ContentPart::Text {
            text: "second part".into(),
        });
        let ov_multi = apply_for(&with_overflow, &cfg(Some(json!("de"))), ALL_TEN);
        assert_eq!(ov_multi.overflow_text.as_deref(), Some("compact body"));
        let ContentPart::Text { text: last } = ov_multi.contents.last().unwrap() else {
            panic!("expected last text part");
        };
        assert!(last.starts_with("second part\n\n# output_language\n"));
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
            "weekly_reflection",
            "experiences_detect",
            "entities:possible_names",
            "activity_media",
            "import.document.vision",
            "talent.passages",
            "transactions",
            "observe.describe.browsing",
            "observe.describe.calendar",
            "observe.describe.code",
            "observe.describe.media",
            "observe.describe.messaging",
            "observe.describe.productivity",
            "observe.describe.reading",
            "observe.describe.social",
            "observe.describe.system",
            "observe.describe.terminal",
        ] {
            let r = req(excluded, Some("keep"));
            let applied = apply_for(&r, &th, ALL_TEN);
            assert!(matches!(applied, Cow::Borrowed(_)), "{excluded}");
            assert_eq!(applied.system_instruction.as_deref(), Some("keep"));
        }

        for included in [
            "observe.describe.gaming",
            "observe.describe.meeting",
            "observe.describe.frame",
            "observe.depict",
            "import.document.describe",
            "import.image.vision",
            "observe.detect.topics",
            "experiences_detect_facet",
            "experience_compose",
            "sense",
            "screen",
            "conversation",
            "work",
            "pulse",
            "morning_briefing",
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
            "facet_description",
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
    fn calibrated_locale_multipliers_cover_high_expansion_scripts_including_burmese_table() {
        for (tag, expected_192, expected_256, expected_512) in [
            ("en-US", 192, 256, 512),
            ("es-419", 192, 256, 512),
            ("de", 192, 256, 512),
            ("it", 192, 256, 512),
            ("fr", 192, 256, 512),
            ("zh-Hans", 192, 256, 512),
            ("zz", 192, 256, 512),
            ("ja", 288, 384, 768),
            ("ko", 288, 384, 768),
            ("th", 288, 384, 768),
            ("vi", 288, 384, 768),
            ("hi", 480, 640, 1280),
            ("mr", 576, 768, 1536),
            ("te", 672, 896, 1792),
            ("my", 768, 1024, 2048),
        ] {
            assert_eq!(
                scaled_max_output_tokens(192, tag),
                expected_192,
                "{tag}/192"
            );
            assert_eq!(
                scaled_max_output_tokens(256, tag),
                expected_256,
                "{tag}/256"
            );
            assert_eq!(
                scaled_max_output_tokens(512, tag),
                expected_512,
                "{tag}/512"
            );
            assert_eq!(scaled_max_output_tokens(0, tag), 0, "{tag}/0");
        }
    }

    #[test]
    fn tight_non_ascii_shapes_scale_while_ascii_only_large_low_expansion_and_burmese_stay_unscaled()
    {
        // The tight prose shapes scale max_output_tokens and carry `# output_language`.
        let packaged: Vec<&'static str> = ALL_TEN
            .iter()
            .copied()
            .chain(["ja", "ko", "mr", "vi"])
            .collect();
        let tight_prose = [
            ("facet_description", 192_u64),
            ("observe.describe.frame", 256),
            ("entities:entity_describe", 256),
            ("observe.detect.topics", 256),
            ("pulse", 512),
        ];
        for (ctx, base) in tight_prose {
            let r = req_with_budget(ctx, Some("sys"), base);
            for tag in ["th", "ja", "ko", "vi", "hi", "mr", "te"] {
                let applied = apply_for(&r, &cfg(Some(json!(tag))), &packaged);
                assert!(matches!(applied, Cow::Owned(_)), "{ctx}/{tag}");
                assert_eq!(
                    applied.max_output_tokens,
                    scaled_max_output_tokens(base, tag),
                    "{ctx}/{tag}"
                );
                assert!(
                    applied
                        .system_instruction
                        .as_deref()
                        .is_some_and(|s| s.contains("# output_language\n")),
                    "{ctx}/{tag}"
                );
            }
            // Low-expansion Latin and Simplified Chinese keep exact English ceilings.
            for tag in ["es-419", "de", "it", "fr", "zh-Hans"] {
                let applied = apply_for(&r, &cfg(Some(json!(tag))), &packaged);
                assert_eq!(applied.max_output_tokens, base, "{ctx}/{tag}");
            }
            // English and held-back Burmese stay Borrowed & unchanged.
            for tag in ["en-US", "my"] {
                let applied = apply_for(&r, &cfg(Some(json!(tag))), &packaged);
                assert!(matches!(applied, Cow::Borrowed(_)), "{ctx}/{tag}");
                assert_eq!(applied.max_output_tokens, base, "{ctx}/{tag}");
            }
        }

        // `import.strava.names` (256): verbatim non-ASCII strings scale on th/ja/ko/hi/te with
        // ZERO `# output_language` prose instruction injected, and stay Borrowed on 1.0x locales & my.
        let strava = req_with_budget("import.strava.names", Some("keep"), 256);
        for (tag, expected) in [
            ("th", 384),
            ("ja", 384),
            ("ko", 384),
            ("vi", 384),
            ("hi", 640),
            ("mr", 768),
            ("te", 896),
        ] {
            let applied = apply_for(&strava, &cfg(Some(json!(tag))), &packaged);
            assert!(matches!(applied, Cow::Owned(_)), "strava/{tag}");
            assert_eq!(applied.max_output_tokens, expected, "strava/{tag}");
            assert_eq!(applied.system_instruction.as_deref(), Some("keep"));
            assert_eq!(applied.contents, strava.contents);
            assert_eq!(applied.overflow_text, strava.overflow_text);
        }
        for tag in ["en-US", "es-419", "de", "it", "fr", "zh-Hans", "my"] {
            let applied = apply_for(&strava, &cfg(Some(json!(tag))), &packaged);
            assert!(matches!(applied, Cow::Borrowed(_)), "strava/{tag}");
            assert_eq!(applied.max_output_tokens, 256, "strava/{tag}");
        }

        // All 9 ASCII-only ID/enum/int selectors and probes stay Borrowed and unscaled even on `te`.
        let te = cfg(Some(json!("te")));
        for (ctx, base) in [
            ("linked_presence", 64_u64),
            ("entities:possible_names", 256),
            ("weekly_reflection", 384),
            ("activity_media", 512),
            ("observe.extract.selection", 512),
            (HEALTH_BRAIN_GENERATE_CONTEXT, 512),
            ("settings.cloud.validate_key", 512),
            ("settings.local.endpoint_image", 512),
            ("settings.local.endpoint_schema", 512),
        ] {
            let r = req_with_budget(ctx, Some("keep"), base);
            let applied = apply_for(&r, &te, ALL_TEN);
            assert!(matches!(applied, Cow::Borrowed(_)), "ascii-only {ctx}");
            assert_eq!(applied.max_output_tokens, base, "ascii-only {ctx}");
            assert_eq!(applied.system_instruction.as_deref(), Some("keep"));
        }

        // Shapes above 512 tokens keep their declared ceilings unchanged.
        for (ctx, base) in [
            ("observe.describe.gaming", 768_u64),
            ("activity_media", 1024),
            ("morning_briefing", 2560),
            ("sense", 6912),
        ] {
            let r = req_with_budget(ctx, None, base);
            let applied = apply_for(&r, &te, ALL_TEN);
            assert_eq!(applied.max_output_tokens, base, "large {ctx}");
        }
    }

    #[test]
    fn active_non_english_locales_carry_gender_neutral_guidance_and_telugu_gets_respectful_endings()
    {
        let mut request = req("sense", Some("existing"));
        request.overflow_text = Some("compact body".into());

        for &tag in solstone_core_journal_config::packaged_locales() {
            let applied = apply(&request, &cfg(Some(json!(tag))));
            if solstone_core_journal_config::output_language_from_config(&cfg(Some(json!(tag))))
                .is_none()
            {
                assert!(matches!(applied, Cow::Borrowed(_)), "{tag}");
                assert_eq!(applied.as_ref(), &request, "{tag}");
                continue;
            }
            assert!(matches!(applied, Cow::Owned(_)), "{tag}");
            let sys = applied.system_instruction.as_deref().unwrap();
            let ContentPart::Text { text: user } = applied.contents.last().unwrap() else {
                panic!("expected trailing text part");
            };
            let overflow = applied.overflow_text.as_deref().unwrap();
            for surface in [sys, user.as_str(), overflow] {
                assert!(surface.contains("gender-neutral"), "{tag}: {surface:?}");
                if tag == "te" {
                    assert!(surface.contains("-ారు"), "{tag}: {surface:?}");
                } else {
                    assert!(!surface.contains("-ారు"), "{tag}: {surface:?}");
                }
            }
        }

        // Regional Telugu tag negotiates to `te` and carries the Telugu clause on all surfaces.
        let te_in = apply(&request, &cfg(Some(json!("te-IN"))));
        assert!(matches!(te_in, Cow::Owned(_)));
        for surface in [
            te_in.system_instruction.as_deref().unwrap(),
            match te_in.contents.last().unwrap() {
                ContentPart::Text { text } => text.as_str(),
                _ => panic!("expected trailing text part"),
            },
            te_in.overflow_text.as_deref().unwrap(),
        ] {
            assert!(surface.contains("Telugu (te)"), "{surface:?}");
            assert!(surface.contains("gender-neutral"), "{surface:?}");
            assert!(surface.contains("-ారు"), "{surface:?}");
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
            if matches!(*name, "gaming" | "meeting") {
                assert!(is_prose_context(&ctx), "{ctx} includes generated prose");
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
