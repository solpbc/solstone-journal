// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};

use crate::facets_context::resolve_facets_pair_in;
use crate::schema::load_talent_schema_in;
use crate::templates::compose_prompt_body_in;
use solstone_core_talent_config::{TalentConfig, validate_access_tier_in, validate_cwd_in};

const DEFAULT_LOAD: [(&str, bool); 3] = [
    ("transcripts", false),
    ("percepts", false),
    ("talents", false),
];

pub fn compose_talent(
    config: &TalentConfig,
    journal_root: &Path,
    templates_dir: &Path,
    focused_facet: Option<&str>,
) -> Result<Map<String, Value>, String> {
    compose_talent_in(
        solstone_core_cli_copy::ENGLISH,
        config,
        journal_root,
        templates_dir,
        focused_facet,
    )
}

pub fn compose_talent_in(
    locale: &str,
    config: &TalentConfig,
    journal_root: &Path,
    templates_dir: &Path,
    focused_facet: Option<&str>,
) -> Result<Map<String, Value>, String> {
    let normalized = config.clone();
    validate_access_tier_in(locale, &normalized)?;
    validate_cwd_in(locale, &normalized)?;

    let mut composed = normalized.metadata;
    if let Some(schema) = composed.get("schema").cloned() {
        let schema_path = schema.as_str().ok_or_else(|| {
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.talent.compose.schema.must.be.a.string.got",
                [
                    ("talent", &(config.key)),
                    ("type_name", &(value_type(&schema))),
                    ("value", &(python_repr(&schema))),
                ],
            )
        })?;
        let path = composed
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.compose.prompt.path.is.missing",
                    [("talent", &(config.key))],
                )
            })?;
        let talent_dir = Path::new(path).parent().ok_or_else(|| {
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.talent.compose.prompt.path.has.no.parent",
                [("talent", &(config.key))],
            )
        })?;
        let mut parsed = load_talent_schema_in(locale, &config.key, talent_dir, schema_path)?;
        crate::facets_context::substitute_runtime_facets(locale, &mut parsed, journal_root)?;
        composed.insert("json_schema".to_owned(), parsed);
        composed.remove("schema");
    }
    let sources = composed.remove("load").unwrap_or_else(default_load);
    composed.insert("sources".to_owned(), sources);

    let instruction = compose_talent_instruction_in(
        locale,
        config,
        journal_root,
        templates_dir,
        focused_facet,
        &BTreeMap::new(),
    )?;
    composed.insert("user_instruction".to_owned(), Value::String(instruction));
    composed.insert("name".to_owned(), Value::String(config.key.clone()));
    Ok(composed)
}

/// Render one talent body with the request-time context the runtime has in hand.
///
/// Definition-only callers pass an empty context. Day, segment, and activity
/// callers pass the same values Python supplied when it reloaded the prompt
/// after merging a request.
pub fn compose_talent_instruction(
    config: &TalentConfig,
    journal_root: &Path,
    templates_dir: &Path,
    focused_facet: Option<&str>,
    context: &BTreeMap<String, String>,
) -> Result<String, String> {
    compose_talent_instruction_in(
        solstone_core_cli_copy::ENGLISH,
        config,
        journal_root,
        templates_dir,
        focused_facet,
        context,
    )
}

pub fn compose_talent_instruction_in(
    locale: &str,
    config: &TalentConfig,
    journal_root: &Path,
    templates_dir: &Path,
    focused_facet: Option<&str>,
    context: &BTreeMap<String, String>,
) -> Result<String, String> {
    compose_prompt_body_with_facets_in(
        locale,
        &config.body,
        journal_root,
        templates_dir,
        focused_facet,
        context,
    )
}

pub fn compose_prompt_body_with_facets_in(
    locale: &str,
    body: &str,
    journal_root: &Path,
    templates_dir: &Path,
    focused_facet: Option<&str>,
    context: &BTreeMap<String, String>,
) -> Result<String, String> {
    let (facets, facets_names) = resolve_facets_pair_in(locale, journal_root, focused_facet)?;
    let mut context = context.clone();
    context.insert("facets".to_owned(), facets);
    context.insert("facets_names".to_owned(), facets_names);
    compose_prompt_body_in(locale, body, journal_root, templates_dir, &context)
}

pub fn compose_talent_schema_in(
    locale: &str,
    talent_key: &str,
    talent_dir: &Path,
    schema_path: &str,
    journal_root: &Path,
) -> Result<Value, String> {
    let mut parsed = load_talent_schema_in(locale, talent_key, talent_dir, schema_path)?;
    crate::facets_context::substitute_runtime_facets(locale, &mut parsed, journal_root)?;
    Ok(parsed)
}

fn default_load() -> Value {
    Value::Object(
        DEFAULT_LOAD
            .into_iter()
            .map(|(key, value)| (key.to_owned(), Value::Bool(value)))
            .collect(),
    )
}

fn value_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

fn python_repr(value: &Value) -> String {
    match value {
        Value::String(value) => format!("'{value}'"),
        Value::Bool(value) => {
            if *value {
                "True".to_owned()
            } else {
                "False".to_owned()
            }
        }
        Value::Null => "None".to_owned(),
        _ => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;
    use solstone_core_talent_config::discover;

    fn setup() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("root");
        fs::create_dir_all(root.path().join("talent")).expect("talent");
        fs::create_dir_all(root.path().join("apps")).expect("apps");
        fs::create_dir_all(root.path().join("config")).expect("config");
        fs::create_dir_all(root.path().join("think/templates")).expect("templates");
        fs::create_dir_all(root.path().join("facets/work")).expect("facet");
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"name":"Sol","preferred":"Soleil"}}"#,
        )
        .expect("config");
        fs::write(
            root.path().join("facets/work/facet.json"),
            r##"{"title":"Work","description":"Focus","color":"#111"}"##,
        )
        .expect("facet declaration");
        fs::write(
            root.path().join("think/templates/greeting.md"),
            "Hello $Name",
        )
        .expect("template");
        fs::write(
            root.path().join("talent/demo.md"),
            concat!(
                "{\n",
                "\"type\": \"generate\",\n",
                "\"schema\": \"demo.schema.json\",\n",
                "\"load\": {\"transcripts\": true}\n",
                "}\n",
                "$greeting\n$facets\n"
            ),
        )
        .expect("talent");
        fs::write(
            root.path().join("talent/demo.schema.json"),
            r#"{"type":"object","properties":{"ok":{"type":"boolean"}}}"#,
        )
        .expect("schema");
        root
    }

    /// 🔴 The wiring, not just the helper: a composed schema must never still carry
    /// `__RUNTIME_FACETS__`.
    ///
    /// On an owner's journal every V2 `sense` run emitted
    /// `{"facet": "__RUNTIME_FACETS__"}` because the schema handed to the model
    /// permitted nothing else. That bogus facet reached `facets.json`, activity
    /// records, and finally `participation`, which failed 56 times with
    /// `facet '__RUNTIME_FACETS__' not found` after 46,245 clean runs on V1.
    #[test]
    fn compose_talent_substitutes_the_runtime_facets_placeholder() {
        let root = setup();
        fs::write(
            root.path().join("talent/demo.schema.json"),
            r#"{"type":"object","properties":{"facet":{"type":"string","enum":["__RUNTIME_FACETS__"]}}}"#,
        )
        .expect("schema");
        let config = discover(&root.path().join("talent"), &root.path().join("apps"))
            .expect("discover")
            .pop()
            .expect("config");
        let composed = compose_talent(
            &config,
            root.path(),
            &root.path().join("think/templates"),
            Some("work"),
        )
        .expect("compose");
        let schema = composed.get("json_schema").expect("json_schema");
        assert_eq!(
            schema["properties"]["facet"]["enum"],
            serde_json::json!(["work"]),
            "the placeholder must be replaced by the owner's real facets"
        );
        assert!(
            !serde_json::to_string(schema)
                .expect("serialize")
                .contains("__RUNTIME_FACETS__"),
            "no composed schema may still carry the placeholder"
        );
    }

    #[test]
    fn compose_talent_applies_runtime_defaults_and_renames_schema_and_load() {
        let root = setup();
        let config = discover(&root.path().join("talent"), &root.path().join("apps"))
            .expect("discover")
            .pop()
            .expect("config");
        let composed = compose_talent(
            &config,
            root.path(),
            &root.path().join("think/templates"),
            Some("work"),
        )
        .expect("compose");
        assert_eq!(composed["name"], "demo");
        assert_eq!(composed["sources"], json!({"transcripts": true}));
        assert!(composed.get("load").is_none());
        assert!(composed.get("schema").is_none());
        assert_eq!(composed["json_schema"]["type"], "object");
        assert!(
            composed["user_instruction"]
                .as_str()
                .expect("instruction")
                .contains("Hello Sol")
        );
        assert!(
            composed["user_instruction"]
                .as_str()
                .expect("instruction")
                .contains("## Facet Focus")
        );
    }

    #[test]
    fn compose_talent_uses_default_sources_and_leaves_schema_keys_absent() {
        let root = setup();
        let config = TalentConfig {
            key: "plain".to_owned(),
            file: "talent/plain.md".to_owned(),
            metadata: Map::from_iter([(
                "path".to_owned(),
                json!(root.path().join("talent/plain.md")),
            )]),
            body: "plain".to_owned(),
        };
        let composed = compose_talent(
            &config,
            root.path(),
            &root.path().join("think/templates"),
            None,
        )
        .expect("compose");
        assert_eq!(
            composed["sources"],
            json!({"transcripts": false, "percepts": false, "talents": false})
        );
        assert!(composed.get("schema").is_none());
        assert!(composed.get("json_schema").is_none());
    }

    #[test]
    fn compose_prompt_body_substitutes_facets_and_facets_names_including_nested_templates() {
        let root = setup();
        fs::create_dir_all(root.path().join("entities/ada")).expect("entity dir");
        fs::write(
            root.path().join("entities/ada/entity.json"),
            r#"{"id":"ada","name":"Ada","type":"Person","aka":["A."]}"#,
        )
        .expect("entity");
        fs::create_dir_all(root.path().join("facets/work/entities/ada")).expect("link dir");
        fs::write(
            root.path().join("facets/work/entities/ada/entity.json"),
            r#"{"entity_id":"ada","description":"Long bio that must not leak into facets_names."}"#,
        )
        .expect("link");
        fs::write(
            root.path().join("think/templates/nested_full.md"),
            "NESTED_FULL:\n$facets\n",
        )
        .expect("nested template");

        // Body uses $facets_names, braced ${facets_names}, capitalized $Facets_names,
        // and a nested template referencing $facets — all must expand from one load.
        let rendered = compose_prompt_body_with_facets_in(
            solstone_core_cli_copy::ENGLISH,
            "NAMES:\n$facets_names\nBRACED:\n${facets_names}\nCAP:\n$Facets_names\n$nested_full",
            root.path(),
            &root.path().join("think/templates"),
            Some("work"),
            &BTreeMap::new(),
        )
        .expect("composed");
        assert!(
            !rendered.contains("$facets")
                && !rendered.contains("${facets")
                && !rendered.contains("$Facets"),
            "{rendered}"
        );
        let (names_part, nested_part) = rendered
            .split_once("NESTED_FULL:\n")
            .expect("nested section");
        let (plain_part, rest) = names_part.split_once("BRACED:\n").expect("braced section");
        let (braced_part, cap_part) = rest.split_once("CAP:\n").expect("capitalized section");
        for (label, section, expected_entity, forbidden_bio) in [
            (
                "plain",
                plain_part,
                "- **Person**: Ada (A.)",
                "Long bio that must not leak",
            ),
            (
                "braced",
                braced_part,
                "- **Person**: Ada (A.)",
                "Long bio that must not leak",
            ),
            (
                "cap",
                cap_part,
                "- **person**: ada (a.)",
                "long bio that must not leak",
            ),
        ] {
            assert!(section.contains(expected_entity), "{label}: {section}");
            assert!(!section.contains(forbidden_bio), "{label}: {section}");
        }
        assert!(
            nested_part.contains("Long bio that must not leak"),
            "{nested_part}"
        );

        // Unfocused (`None`) expands cleanly.
        let unfocused = compose_prompt_body_with_facets_in(
            solstone_core_cli_copy::ENGLISH,
            "$facets_names",
            root.path(),
            &root.path().join("think/templates"),
            None,
            &BTreeMap::new(),
        )
        .expect("unfocused");
        assert!(
            unfocused.contains("## Available Facets") && !unfocused.contains("$facets_names"),
            "{unfocused}"
        );

        // Missing focused facet propagates the same localized error on a $facets_names-only body.
        let err_names = compose_prompt_body_with_facets_in(
            solstone_core_cli_copy::ENGLISH,
            "$facets_names",
            root.path(),
            &root.path().join("think/templates"),
            Some("missing"),
            &BTreeMap::new(),
        )
        .expect_err("missing facet");
        let err_full = compose_prompt_body_with_facets_in(
            solstone_core_cli_copy::ENGLISH,
            "$facets",
            root.path(),
            &root.path().join("think/templates"),
            Some("missing"),
            &BTreeMap::new(),
        )
        .expect_err("missing facet");
        assert_eq!(err_names, err_full);
    }
}
