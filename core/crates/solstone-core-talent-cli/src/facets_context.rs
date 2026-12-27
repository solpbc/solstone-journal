// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `$facets` context: facet declarations plus capped, ranked entity
//! attachments (and a principal role line). Activity lines remain out of
//! scope relative to Python's `facet_summary()` / `facet_summaries()`.

use std::cmp::Reverse;
use std::path::Path;

use serde_json::Value;
use solstone_core_facets::{
    ScopedFacetEntity, clues_roster, is_placeholder_name_or_slug,
    list_scoped_facet_entities_tolerant, observation_summary, observe_declared_facet_inventory,
    observe_facet_declaration,
};
use solstone_core_journal_config::{read_journal_config, validate_owner_name};

const MAX_ENTITIES_PER_FACET: usize = clues_roster::MAX_CLUES_PER_FACET;
const MAX_ENTITY_LINE_CHARS: usize = 240;
const MAX_DISPLAY_ALIASES: usize = 8;

/// The facet names a talent is allowed to choose from, in the same sense the
/// `$facets` prompt context uses: a facet directory with a readable declaration
/// that is not muted. A journal keeps at least one (`ensure_default_facet` at
/// supervisor boot, and the store refuses to mute or delete the last one), so an
/// empty list here means a damaged inventory, not a new journal.
pub(crate) fn enabled_facet_names(
    locale: &str,
    journal_root: &Path,
) -> Result<Vec<String>, String> {
    let inventory = observe_declared_facet_inventory(journal_root)
        .map_err(|error| crate::preview::facet_detail(locale, &error))?;
    Ok(inventory.enabled)
}

/// Replace the `__RUNTIME_FACETS__` placeholder in a talent schema with the owner's
/// real facet names.
pub(crate) fn substitute_runtime_facets(
    locale: &str,
    schema: &mut Value,
    journal_root: &Path,
) -> Result<(), String> {
    let names = enabled_facet_names(locale, journal_root)?;
    substitute_runtime_facets_with(schema, &names);
    Ok(())
}

/// ⚠ With no enabled facets the enum is removed rather than emptied: an empty enum
/// permits no value, which a schema that requires a facet cannot satisfy. Whatever
/// the model names then is dropped by the declared-facet filter at write time.
pub(crate) fn substitute_runtime_facets_with(schema: &mut Value, names: &[String]) {
    match schema {
        Value::Object(object) => {
            let (placeholder, has_null) =
                object
                    .get("enum")
                    .and_then(Value::as_array)
                    .map_or((false, false), |values| {
                        (
                            values
                                .iter()
                                .any(|value| value.as_str() == Some(RUNTIME_FACETS_PLACEHOLDER)),
                            values.iter().any(Value::is_null),
                        )
                    });
            if placeholder {
                if names.is_empty() {
                    if has_null {
                        object.insert("enum".to_owned(), Value::Array(vec![Value::Null]));
                    } else {
                        object.remove("enum");
                    }
                } else {
                    let mut choices: Vec<Value> = names
                        .iter()
                        .map(|name| Value::String(name.clone()))
                        .collect();
                    if has_null {
                        choices.push(Value::Null);
                    }
                    object.insert("enum".to_owned(), Value::Array(choices));
                }
            }
            for value in object.values_mut() {
                substitute_runtime_facets_with(value, names);
            }
        }
        Value::Array(values) => {
            for value in values {
                substitute_runtime_facets_with(value, names);
            }
        }
        _ => {}
    }
}

/// The token the shipped talent schemas carry in their `facet` enums.
pub(crate) const RUNTIME_FACETS_PLACEHOLDER: &str = "__RUNTIME_FACETS__";

#[cfg(test)]
pub(crate) fn resolve_facets(
    journal_root: &Path,
    focused_facet: Option<&str>,
) -> Result<String, String> {
    resolve_facets_pair_in(solstone_core_cli_copy::ENGLISH, journal_root, focused_facet)
        .map(|(facets, _)| facets)
}

#[cfg(test)]
pub(crate) fn resolve_facets_names(
    journal_root: &Path,
    focused_facet: Option<&str>,
) -> Result<String, String> {
    resolve_facets_pair_in(solstone_core_cli_copy::ENGLISH, journal_root, focused_facet)
        .map(|(_, facets_names)| facets_names)
}

/// Resolve both `$facets` (full focused entity descriptions) and `$facets_names`
/// (focused entity types, names, and aliases without descriptions) from a single
/// facet load. Unfocused summaries are already names-only, so both variables
/// carry the same output when `focused_facet` is `None`.
pub(crate) fn resolve_facets_pair_in(
    locale: &str,
    journal_root: &Path,
    focused_facet: Option<&str>,
) -> Result<(String, String), String> {
    match focused_facet {
        Some(facet) => focused_summary_pair(locale, journal_root, facet),
        None => {
            let all = all_summaries(locale, journal_root)?;
            Ok((all.clone(), all))
        }
    }
}

fn focused_summary_pair(
    locale: &str,
    journal_root: &Path,
    facet: &str,
) -> Result<(String, String), String> {
    let declaration = observe_facet_declaration(journal_root, facet)
        .map_err(|error| crate::preview::facet_detail(locale, &error))?
        .ok_or_else(|| {
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.talent.compose.facet.missing",
                [("facet", &(facet))],
            )
        })?;
    let header = format!(
        "## Facet Focus\n# {}\n_Reference context only — not part of the activity. Never quote, paraphrase, or report this section as work performed._\n",
        declaration.title
    );
    let (role, ranked, omitted) = load_ranked_focused_entities(journal_root, facet);
    let full = append_entities_section(
        &header,
        &render_ranked_entities(role.as_deref(), &ranked, omitted, true, ""),
    );
    let names = append_entities_section(
        &header,
        &render_ranked_entities(role.as_deref(), &ranked, omitted, false, ""),
    );
    Ok((full, names))
}

fn append_entities_section(header: &str, entities: &str) -> String {
    let mut output = header.to_owned();
    if !entities.is_empty() {
        if !output.ends_with('\n') {
            output.push('\n');
        }
        if !output.ends_with("\n\n") {
            output.push('\n');
        }
        output.push_str(entities);
    }
    output
}

fn all_summaries(locale: &str, journal_root: &Path) -> Result<String, String> {
    let roster = clues_roster::compute_facet_clues_roster(journal_root)
        .map_err(|error| crate::preview::facet_detail(locale, &error))?;

    if roster.facets.is_empty() {
        return Ok(String::new());
    }

    let mut output = String::from(
        "## Available Facets\n_Reference definitions for choosing facets only — not part of the segment. Never quote, paraphrase, or report these descriptions as observed activity._\n",
    );
    for facet in roster.facets {
        output.push_str(&format!("\n- **{}** (`{}`)\n", facet.title, facet.facet));
        if !facet.description.is_empty() {
            output.push_str(&format!("  {}\n", facet.description));
        }
        for entry in &facet.listed {
            output.push_str(&format!("  - {}\n", entry.name));
        }
        if !facet.waiting.is_empty() {
            output.push_str(&format!(
                "  - _and {} more entities_\n",
                facet.waiting.len()
            ));
        }
    }
    Ok(output.trim().to_owned())
}

fn load_ranked_focused_entities(
    journal_root: &Path,
    facet_dir: &str,
) -> (Option<String>, Vec<ScopedFacetEntity>, usize) {
    let live = list_scoped_facet_entities_tolerant(journal_root, facet_dir, false, false)
        .unwrap_or_default();
    let mut principals = Vec::new();
    let mut others = Vec::new();
    for entity in live {
        if is_principal_identity(&entity.identity) {
            principals.push(entity);
        } else if !is_placeholder_name_or_slug(&entity.entity_id)
            && !is_placeholder_name_or_slug(&identity_field(&entity.identity, "name"))
        {
            others.push(entity);
        }
    }
    let mut role = None;
    principals.retain(|entity| {
        if role.is_none()
            && let Some(line) = principal_role_line(journal_root, entity, "")
        {
            role = Some(line);
            return false;
        }
        true
    });
    // A focused render keeps a principal that formed no role line, so the owner
    // is still described there.
    others.extend(principals);
    let mut ranked = others
        .into_iter()
        .map(|entity| {
            let (count, observed_at) = observation_signal(journal_root, facet_dir, &entity);
            let name = identity_field(&entity.identity, "name").to_lowercase();
            (
                Reverse(count),
                Reverse(observed_at.unwrap_or(0)),
                name,
                entity,
            )
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|left, right| (left.0, left.1, &left.2).cmp(&(right.0, right.1, &right.2)));
    let omitted = ranked.len().saturating_sub(MAX_ENTITIES_PER_FACET);
    ranked.truncate(MAX_ENTITIES_PER_FACET);
    let entities = ranked.into_iter().map(|(_, _, _, entity)| entity).collect();
    (role, entities, omitted)
}

fn render_ranked_entities(
    role: Option<&str>,
    ranked: &[ScopedFacetEntity],
    omitted: usize,
    include_descriptions: bool,
    indent: &str,
) -> String {
    if role.is_none() && ranked.is_empty() {
        return String::new();
    }
    let mut output = String::new();
    if let Some(role) = role {
        output.push_str(role);
        output.push('\n');
    }
    if !ranked.is_empty() {
        if !output.is_empty() {
            output.push('\n');
        }
        output.push_str("## Entities\n\n");
        for entity in ranked {
            output.push_str(&format_entity_line(entity, include_descriptions, indent));
            output.push('\n');
        }
        if omitted > 0 {
            output.push_str(&format!("{indent}- _and {omitted} more entities_\n"));
        }
    }
    output
}

fn is_principal_identity(identity: &Value) -> bool {
    identity.get("is_principal").is_some_and(value_is_truthy)
}

fn value_is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64().is_some_and(|value| value != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    }
}

fn owner_display_name(journal_root: &Path) -> Option<String> {
    let read = read_journal_config(journal_root).ok()?;
    let identity = read.config.as_ref()?.get("identity")?.as_object()?;
    usable_identity_label(identity.get("preferred"))
        .or_else(|| usable_identity_label(identity.get("name")))
}

fn usable_identity_label(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .and_then(|raw| validate_owner_name(raw).ok())
}

fn principal_role_line(
    journal_root: &Path,
    principal: &ScopedFacetEntity,
    indent: &str,
) -> Option<String> {
    let display = owner_display_name(journal_root)?;
    let description = principal
        .relationship
        .get("description")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(format!("{indent}**{display}'s Role**: {description}"))
}

fn observation_signal(
    journal_root: &Path,
    facet_dir: &str,
    entity: &ScopedFacetEntity,
) -> (usize, Option<i64>) {
    observation_summary(journal_root, facet_dir, &entity.relationship_dir)
        .map(|summary| (summary.count as usize, summary.latest_observed_at))
        .unwrap_or((0, None))
}

fn identity_field(identity: &Value, key: &str) -> String {
    identity
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn display_name(identity: &Value) -> String {
    let name = identity_field(identity, "name");
    let aka = identity
        .get("aka")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .take(MAX_DISPLAY_ALIASES)
        .collect::<Vec<_>>();
    if aka.is_empty() {
        name
    } else {
        format!("{name} ({})", aka.join(", "))
    }
}

fn format_entity_line(
    entity: &ScopedFacetEntity,
    include_descriptions: bool,
    indent: &str,
) -> String {
    let type_name = identity_field(&entity.identity, "type");
    let prefix = format!("- **{type_name}**: {}", display_name(&entity.identity));
    if !include_descriptions {
        return format!("{indent}{prefix}");
    }
    let description = entity
        .relationship
        .get("description")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if description.is_empty() {
        format!("{indent}{prefix}")
    } else {
        format!("{indent}{}", truncate_to_line_budget(&prefix, description))
    }
}

fn truncate_to_line_budget(prefix: &str, description: &str) -> String {
    let separator = " - ";
    let used = prefix.chars().count() + separator.chars().count();
    let budget = MAX_ENTITY_LINE_CHARS.saturating_sub(used);
    if description.is_empty() || budget == 0 {
        return prefix.to_owned();
    }
    if description.chars().count() <= budget {
        return format!("{prefix}{separator}{description}");
    }
    if budget <= 1 {
        return prefix.to_owned();
    }
    let max_body = budget - 1;
    let cut_byte = description
        .char_indices()
        .nth(max_body)
        .map_or(description.len(), |(idx, _)| idx);
    let head = &description[..cut_byte];
    let next_ch = description[cut_byte..].chars().next();
    let base = if next_ch.is_some_and(char::is_whitespace) {
        head
    } else if let Some((ws_idx, _)) = head.char_indices().rev().find(|(_, c)| c.is_whitespace())
        && !head[..ws_idx].is_empty()
        && head[..ws_idx].chars().count() >= max_body / 2
    {
        &head[..ws_idx]
    } else {
        head
    };
    let trimmed = base.trim_end_matches(|c: char| {
        c.is_whitespace() || matches!(c, ',' | ';' | ':' | '-' | '–' | '—')
    });
    if trimmed.is_empty() {
        prefix.to_owned()
    } else {
        format!("{prefix}{separator}{trimmed}…")
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    use super::*;
    use serde_json::json;

    fn declaration(root: &Path, facet: &str, content: &str) {
        let directory = root.join("facets").join(facet);
        fs::create_dir_all(&directory).expect("facet directory");
        fs::write(directory.join("facet.json"), content).expect("declaration");
    }

    fn journal_identity(root: &Path, entity_dir: &str, content: &str) {
        let directory = root.join("entities").join(entity_dir);
        fs::create_dir_all(&directory).expect("entity directory");
        fs::write(directory.join("entity.json"), content).expect("identity");
    }

    fn facet_link(root: &Path, facet: &str, relationship_dir: &str, content: &str) {
        let directory = root
            .join("facets")
            .join(facet)
            .join("entities")
            .join(relationship_dir);
        fs::create_dir_all(&directory).expect("relationship directory");
        fs::write(directory.join("entity.json"), content).expect("link");
    }

    fn observations(root: &Path, facet: &str, relationship_dir: &str, content: &str) {
        let directory = root
            .join("facets")
            .join(facet)
            .join("entities")
            .join(relationship_dir);
        fs::create_dir_all(&directory).expect("relationship directory");
        fs::write(directory.join("observations.jsonl"), content).expect("observations");
    }

    fn attach(
        root: &Path,
        facet: &str,
        journal_dir: &str,
        relationship_dir: &str,
        identity: &str,
        relationship: &str,
    ) {
        journal_identity(root, journal_dir, identity);
        facet_link(root, facet, relationship_dir, relationship);
    }

    fn observation_lines(count: usize, observed_at: i64) -> String {
        (0..count)
            .map(|index| {
                format!(
                    r#"{{"id":{},"content":"x_{index}","observed_at":{observed_at}}}"#,
                    index + 1
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn focused_entity_lines(rendered: &str) -> Vec<&str> {
        rendered
            .lines()
            .filter(|line| {
                let trimmed = line.trim_start();
                trimmed.starts_with("- **") && trimmed.contains("**:")
            })
            .collect()
    }

    fn ac2_low_count_names() -> [&'static str; 5] {
        ["aaa", "bbb", "ccc", "ddd", "eee"]
    }

    fn ac2_high_count_names() -> Vec<String> {
        (0..MAX_ENTITIES_PER_FACET)
            .map(|index| format!("u{index:02}"))
            .collect()
    }

    fn write_ac2_entities(root: &Path, facet: &str) {
        for (offset, name) in ac2_low_count_names().into_iter().enumerate() {
            let count = offset + 1;
            let journal_dir = format!("journal_{name}");
            let relationship_dir = format!("link_{name}");
            attach(
                root,
                facet,
                &journal_dir,
                &relationship_dir,
                &format!(r#"{{"id":"{name}","name":"{name}","type":"Person"}}"#),
                &format!(r#"{{"entity_id":"{name}","description":"low-{name}"}}"#),
            );
            observations(
                root,
                facet,
                &relationship_dir,
                &observation_lines(count, 1_000),
            );
        }
        for (offset, name) in ac2_high_count_names().into_iter().enumerate() {
            let count = offset + 6;
            let journal_dir = format!("journal_{name}");
            let relationship_dir = format!("link_{name}");
            attach(
                root,
                facet,
                &journal_dir,
                &relationship_dir,
                &format!(r#"{{"id":"{name}","name":"{name}","type":"Person"}}"#),
                &format!(r#"{{"entity_id":"{name}","description":"high-{name}"}}"#),
            );
            observations(
                root,
                facet,
                &relationship_dir,
                &observation_lines(count, 1_000),
            );
        }
    }

    #[test]
    fn named_and_all_branches_render_declarations() {
        let root = tempfile::tempdir().expect("root");
        declaration(
            root.path(),
            "work",
            r##"{"title":"Work","description":"Projects","color":"#123"}"##,
        );
        declaration(root.path(), "muted", r#"{"title":"Muted","muted":true}"#);
        let named = resolve_facets(root.path(), Some("work")).expect("named");
        assert!(named.contains("## Facet Focus\n# Work"));
        assert!(named.contains("Reference context only"));
        assert!(!named.contains("![Color](#123)"));
        assert!(!named.contains("**Description:** Projects"));
        let all = resolve_facets(root.path(), None).expect("all");
        assert!(all.contains("Reference definitions for choosing facets only"));
        assert!(all.contains("**Work** (`work`)"));
        assert!(all.contains("Projects"));
        assert!(!all.contains("Muted"));

        // Nothing enabled renders no list rather than inviting invented names.
        let empty = tempfile::tempdir().expect("empty root");
        assert_eq!(resolve_facets(empty.path(), None).expect("empty"), "");
    }

    #[test]
    fn malformed_sibling_is_skipped_and_unreadable_fails_loud() {
        let root = tempfile::tempdir().expect("root");
        assert_eq!(
            resolve_facets(root.path(), Some("missing")),
            Err("facet 'missing' not found".to_owned())
        );
        declaration(root.path(), "bad", "{");
        assert_eq!(resolve_facets(root.path(), None).expect("only bad"), "");

        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        let mixed = resolve_facets(root.path(), None).expect("mixed");
        assert!(mixed.contains("**Work** (`work`)"));
        assert!(!mixed.contains("bad"));

        // Unreadable / broken inventory fails loudly with Err
        #[cfg(unix)]
        {
            let blocked = root.path().join("facets");
            fs::remove_dir_all(&blocked).expect("remove directory");
            symlink("facets", &blocked).expect("self-referential facets path");
            assert!(resolve_facets(root.path(), None).is_err());
        }
    }

    /// The placeholder must become the owner's real facets.
    #[test]
    fn runtime_facets_placeholder_becomes_the_owners_facets() {
        let mut schema = json!({
            "properties": {
                "facets": {
                    "maxItems": 16,
                    "items": {
                        "properties": {
                            "facet": {"type": "string", "enum": ["__RUNTIME_FACETS__"]},
                            "level": {"type": "string", "enum": ["high", "low"]}
                        }
                    }
                }
            }
        });
        super::substitute_runtime_facets_with(
            &mut schema,
            &["awareness".to_owned(), "ceo".to_owned()],
        );
        assert_eq!(
            schema["properties"]["facets"]["items"]["properties"]["facet"]["enum"],
            json!(["awareness", "ceo"])
        );
        assert_eq!(schema["properties"]["facets"]["maxItems"], json!(16));
        // 🔒 An unrelated enum must be left exactly as it was.
        assert_eq!(
            schema["properties"]["facets"]["items"]["properties"]["level"]["enum"],
            json!(["high", "low"])
        );
    }

    /// 🔴 The shipped Sense schema must route every segment to a facet. When it allowed
    /// `facets: []`, a small local model returned it for most segments and the owner's
    /// activity lists emptied (2026-09-20, one owner's journal: 0 of 1,259 empty before,
    /// 626 of 741 after).
    #[test]
    fn shipped_sense_schema_requires_a_facet_from_the_owners_list() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../payload/solstone/talent/sense.schema.json");
        let mut schema: Value =
            serde_json::from_str(&fs::read_to_string(path).expect("shipped sense schema"))
                .expect("shipped sense schema");
        super::substitute_runtime_facets_with(&mut schema, &["personal".to_owned()]);
        let facets = &schema["properties"]["facets"];
        let validator = jsonschema::options()
            .with_draft(jsonschema::Draft::Draft7)
            .build(facets)
            .expect("facets schema compiles");
        assert!(!validator.is_valid(&json!([])));
        assert!(validator.is_valid(&json!([
            {"facet": "personal", "activity": "Met with the board.", "level": "high"}
        ])));
        assert!(!validator.is_valid(&json!([
            {"facet": "board", "activity": "Met with the board.", "level": "high"}
        ])));
    }

    #[test]
    fn shipped_sense_schema_composed_with_topics_and_quotes_validates_draft_2020_12() {
        let talent_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../payload/solstone/talent")
            .canonicalize()
            .expect("shipped talent directory");
        let mut schema =
            crate::schema::load_talent_schema("sense", &talent_dir, "sense.schema.json")
                .expect("shipped sense schema");
        super::substitute_runtime_facets_with(&mut schema, &["personal".to_owned()]);

        let required = schema["required"]
            .as_array()
            .expect("required array")
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>();
        assert!(
            required.contains(&"topics"),
            "required should contain topics"
        );
        assert!(
            required.contains(&"quotes"),
            "required should contain quotes"
        );

        assert!(schema["properties"]["topics"].get("minItems").is_none());
        assert_eq!(schema["properties"]["topics"]["maxItems"], json!(12));
        assert_eq!(schema["properties"]["topics"]["x-truncate"], json!(true));
        assert!(schema["properties"]["quotes"].get("minItems").is_none());
        assert!(schema["properties"]["quotes"].get("maxItems").is_none());

        assert_eq!(
            schema["properties"]["facets"]["items"]["properties"]["facet"]["enum"],
            json!(["personal"])
        );

        let validator = jsonschema::options()
            .with_draft(jsonschema::Draft::Draft202012)
            .build(&schema)
            .expect("valid sense schema");

        let valid = json!({
            "density": "idle",
            "content_type": "idle",
            "activity_summary": "Held a quiet synthetic cleanroom interval.",
            "entities": [],
            "places": [],
            "facets": [{"facet": "personal", "activity": "Quiet interval", "level": "low"}],
            "speculative_facet": null,
            "meeting_detected": false,
            "speakers": [],
            "recommend": {"screen_record": false, "speaker_attribution": false},
            "topics": ["quiet time"],
            "quotes": [{"speaker": "User", "text": "silence"}]
        });
        assert!(
            validator.is_valid(&valid),
            "valid sample should pass schema validation"
        );

        let mut missing_topics = valid.clone();
        missing_topics.as_object_mut().unwrap().remove("topics");
        assert!(
            !validator.is_valid(&missing_topics),
            "removing topics must fail validation"
        );

        let mut missing_quotes = valid.clone();
        missing_quotes.as_object_mut().unwrap().remove("quotes");
        assert!(
            !validator.is_valid(&missing_quotes),
            "removing quotes must fail validation"
        );

        let mut missing_density = valid.clone();
        missing_density.as_object_mut().unwrap().remove("density");
        assert!(
            !validator.is_valid(&missing_density),
            "removing density must fail validation"
        );
    }

    /// ⚠ With no enabled facets the enum is REMOVED, not emptied — an empty enum
    /// permits nothing, and the Sense schema requires a facet.
    #[test]
    fn no_enabled_facets_drops_the_facet_enum_entirely() {
        let mut schema = json!({"facet": {"type": "string", "enum": ["__RUNTIME_FACETS__"]}});
        super::substitute_runtime_facets_with(&mut schema, &[]);
        assert!(schema["facet"].get("enum").is_none());
        assert_eq!(schema["facet"]["type"], json!("string"));
    }

    /// 🔒 Negative twin: a schema without the placeholder is untouched.
    #[test]
    fn a_schema_without_the_placeholder_is_unchanged() {
        let original = json!({
            "properties": {
                "kind": {"type": "string", "enum": ["meeting", "call"]},
                "note": {"type": "string"}
            }
        });
        let mut schema = original.clone();
        super::substitute_runtime_facets_with(&mut schema, &["awareness".to_owned()]);
        assert_eq!(schema, original);
    }

    #[test]
    fn all_summaries_skips_bad_declarations_without_hiding_good_facets() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "bad", "{");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        let all = resolve_facets(root.path(), None).expect("all");
        assert!(all.contains("**Work** (`work`)"));
        assert!(!all.contains("bad"));
    }

    // AC1 — focused cap and omitted-count.
    #[test]
    fn ac1_focused_caps_25_entities_and_omits_five() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        let long_description = "D".repeat(MAX_ENTITY_LINE_CHARS + 10);
        for index in 1..=25 {
            let name = format!("entity{index:02}");
            attach(
                root.path(),
                "work",
                &format!("journal_{name}"),
                &format!("link_{name}"),
                &format!(r#"{{"id":"{name}","name":"{name}","type":"Person"}}"#),
                &format!(r#"{{"entity_id":"{name}","description":"{long_description}"}}"#),
            );
        }
        let rendered = resolve_facets(root.path(), Some("work")).expect("focused");
        let lines = focused_entity_lines(&rendered);
        assert!(
            !lines.is_empty(),
            "expected entity lines, got declaration-only render: {rendered}"
        );
        assert!(
            lines.len() <= MAX_ENTITIES_PER_FACET,
            "kept {} entity lines",
            lines.len()
        );
        assert!(
            rendered.contains(&format!(
                "_and {} more entities_",
                25 - MAX_ENTITIES_PER_FACET
            )),
            "missing omitted-count: {rendered}"
        );
        for line in &lines {
            assert!(
                line.chars().count() <= MAX_ENTITY_LINE_CHARS,
                "line exceeded {} chars: {}",
                MAX_ENTITY_LINE_CHARS,
                line.chars().count()
            );
        }
    }

    // AC2 draft — observations live under relationship dirs, not journal dirs.
    #[test]
    fn ac2_ranking_uses_relationship_dir_observations() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        write_ac2_entities(root.path(), "work");
        let rendered = resolve_facets(root.path(), Some("work")).expect("focused");
        let lines = focused_entity_lines(&rendered);
        assert!(
            !lines.is_empty(),
            "expected entity lines, got declaration-only render: {rendered}"
        );
        assert!(
            lines.len() <= MAX_ENTITIES_PER_FACET,
            "kept {} entity lines",
            lines.len()
        );
        for name in ac2_low_count_names() {
            assert!(
                !rendered.contains(name),
                "low-count name {name} should be omitted: {rendered}"
            );
        }
        let kept_descriptions: Vec<_> = lines
            .iter()
            .filter_map(|line| line.rsplit_once(" - ").map(|(_, desc)| desc))
            .collect();
        assert!(
            kept_descriptions.len() >= 2 && kept_descriptions[0] != kept_descriptions[1],
            "expected two kept descriptions to differ: {kept_descriptions:?}"
        );
    }

    // AC6 draft — corrupt sibling relationship must not fail compose.
    #[test]
    fn ac6_corrupt_sibling_relationship_is_skipped() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        attach(
            root.path(),
            "work",
            "journal_readable",
            "link_readable",
            r#"{"id":"readable","name":"Readable","type":"Person"}"#,
            r#"{"entity_id":"readable","description":"ok"}"#,
        );
        attach(
            root.path(),
            "work",
            "journal_broken",
            "link_broken",
            r#"{"id":"broken","name":"Broken","type":"Person"}"#,
            "{",
        );
        let rendered = resolve_facets(root.path(), Some("work")).expect("focused");
        assert!(
            rendered.contains("## Facet Focus\n# Work"),
            "declaration missing: {rendered}"
        );
        assert!(
            rendered.contains("Readable"),
            "readable sibling missing: {rendered}"
        );
    }

    // AC3 — recency, then case-insensitive name.
    #[test]
    fn ac3_ranks_by_recency_then_lowercased_name() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        for (name, observed_at) in [
            ("newest", 300),
            ("middle", 200),
            ("oldest", 100),
            ("A", 50),
            ("b", 50),
        ] {
            attach(
                root.path(),
                "work",
                &format!("journal_{name}"),
                &format!("link_{name}"),
                &format!(r#"{{"id":"{name}","name":"{name}","type":"Person"}}"#),
                &format!(r#"{{"entity_id":"{name}","description":"{name}"}}"#),
            );
            observations(
                root.path(),
                "work",
                &format!("link_{name}"),
                &observation_lines(2, observed_at),
            );
        }
        let rendered = resolve_facets(root.path(), Some("work")).expect("focused");
        let names = focused_entity_lines(&rendered)
            .into_iter()
            .filter_map(|line| {
                line.split_once("**: ")
                    .map(|(_, rest)| rest.split(" - ").next().unwrap_or(rest))
            })
            .collect::<Vec<_>>();
        assert_eq!(names, ["newest", "middle", "oldest", "A", "b"]);
    }

    // AC4 — under the cap, no omitted-count line.
    #[test]
    fn ac4_under_cap_lists_every_name_without_omitted_count() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        for name in ["Ada", "Bea", "Cyd"] {
            attach(
                root.path(),
                "work",
                &format!("journal_{name}"),
                &format!("link_{name}"),
                &format!(r#"{{"id":"{name}","name":"{name}","type":"Person"}}"#),
                &format!(r#"{{"entity_id":"{name}","description":"{name}"}}"#),
            );
        }
        let rendered = resolve_facets(root.path(), Some("work")).expect("focused");
        assert!(rendered.contains("Ada"));
        assert!(rendered.contains("Bea"));
        assert!(rendered.contains("Cyd"));
        assert!(!rendered.contains("more entities_"));
    }

    // AC5 — detached and blocked attachments are excluded.
    #[test]
    fn ac5_excludes_detached_and_blocked_entities() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        attach(
            root.path(),
            "work",
            "journal_live",
            "link_live",
            r#"{"id":"live","name":"Live","type":"Person"}"#,
            r#"{"entity_id":"live","description":"ok"}"#,
        );
        attach(
            root.path(),
            "work",
            "journal_detached",
            "link_detached",
            r#"{"id":"detached","name":"Detached","type":"Person"}"#,
            r#"{"entity_id":"detached","detached":true,"description":"gone"}"#,
        );
        attach(
            root.path(),
            "work",
            "journal_blocked",
            "link_blocked",
            r#"{"id":"blocked","name":"Blocked","type":"Person","blocked":true}"#,
            r#"{"entity_id":"blocked","description":"no"}"#,
        );
        let rendered = resolve_facets(root.path(), Some("work")).expect("focused");
        assert!(rendered.contains("Live"));
        assert!(!rendered.contains("Detached"));
        assert!(!rendered.contains("Blocked"));
    }

    // AC7 — missing facet.json still errors with the facet name.
    #[test]
    fn ac7_missing_declaration_still_errors_with_facet_name() {
        let root = tempfile::tempdir().expect("root");
        fs::create_dir_all(root.path().join("facets").join("ghost")).expect("facet directory");
        let error = resolve_facets(root.path(), Some("ghost")).expect_err("missing declaration");
        assert!(error.contains("ghost"), "{error}");
    }

    // AC8 — principal role line uses preferred name and is excluded from the list.
    #[test]
    fn ac8_principal_role_line_excludes_principal_from_entity_list() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        fs::create_dir_all(root.path().join("config")).expect("config");
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"preferred":"Soleil","name":"Owner"}}"#,
        )
        .expect("config");
        attach(
            root.path(),
            "work",
            "journal_sam",
            "link_sam",
            r#"{"id":"sam","name":"Sam","type":"Person","is_principal":true}"#,
            r#"{"entity_id":"sam","description":"founder"}"#,
        );
        attach(
            root.path(),
            "work",
            "journal_ada",
            "link_ada",
            r#"{"id":"ada","name":"Ada","type":"Person"}"#,
            r#"{"entity_id":"ada","description":"colleague"}"#,
        );
        attach(
            root.path(),
            "work",
            "journal_moe",
            "link_moe",
            r#"{"id":"moe","name":"Moe","type":"Person"}"#,
            r#"{"entity_id":"moe","description":"partner"}"#,
        );
        let rendered = resolve_facets(root.path(), Some("work")).expect("focused");
        assert!(rendered.contains("Soleil"));
        assert!(rendered.contains("founder"));
        let list = focused_entity_lines(&rendered).join("\n");
        assert!(list.contains("Ada"), "{list}");
        assert!(list.contains("Moe"), "{list}");
        assert!(!list.contains("Sam"), "{list}");
        assert!(!list.contains("Soleil"), "{list}");
    }

    #[test]
    fn principal_without_role_line_stays_in_the_entity_list() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        attach(
            root.path(),
            "work",
            "journal_sam",
            "link_sam",
            r#"{"id":"sam","name":"Sam","type":"Person","is_principal":true}"#,
            r#"{"entity_id":"sam","description":"founder"}"#,
        );
        attach(
            root.path(),
            "work",
            "journal_ada",
            "link_ada",
            r#"{"id":"ada","name":"Ada","type":"Person"}"#,
            r#"{"entity_id":"ada","description":"colleague"}"#,
        );
        let rendered = resolve_facets(root.path(), Some("work")).expect("focused");
        let list = focused_entity_lines(&rendered).join("\n");
        assert!(
            !rendered.contains("'s Role"),
            "role line should not form without a usable preferred/name: {rendered}"
        );
        assert!(list.contains("Sam"), "principal vanished: {list}");
        assert!(list.contains("Ada"), "{list}");
    }

    // AC9 — all-facets path is names-only and uses the same cap.
    #[test]
    fn ac9_all_facets_is_names_only_and_caps() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        declaration(root.path(), "home", r#"{"title":"Home"}"#);
        write_ac2_entities(root.path(), "work");
        attach(
            root.path(),
            "home",
            "journal_kit",
            "link_kit",
            r#"{"id":"kit","name":"Kit","type":"Person"}"#,
            r#"{"entity_id":"kit","description":"should-not-appear"}"#,
        );
        let rendered = resolve_facets(root.path(), None).expect("all");
        let work_block = rendered
            .split_once("- **Work**")
            .map(|(_, rest)| rest)
            .expect("work block");
        let name_lines = work_block
            .lines()
            .filter(|line| {
                let trimmed = line.trim_start();
                trimmed.starts_with("- ") && !trimmed.starts_with("- **Work**")
            })
            .collect::<Vec<_>>();
        let names = name_lines
            .iter()
            .filter(|line| !line.contains("more entities_"))
            .collect::<Vec<_>>();
        assert!(
            names.len() <= MAX_ENTITIES_PER_FACET,
            "kept {} names: {names:?}",
            names.len()
        );
        assert!(
            work_block.contains(&format!(
                "_and {} more entities_",
                25 - MAX_ENTITIES_PER_FACET
            )),
            "{work_block}"
        );
        for name in ac2_low_count_names() {
            assert!(
                !work_block.contains(name),
                "low-count {name} in {work_block}"
            );
        }
        assert!(!work_block.contains("high-"));
        assert!(!work_block.contains("low-"));
        assert!(!work_block.contains("should-not-appear"));
        assert!(rendered.contains("Kit"));
    }

    #[test]
    fn all_facets_leaves_the_principal_out_of_the_roster() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        fs::create_dir_all(root.path().join("config")).expect("config");
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"preferred":"Soleil"}}"#,
        )
        .expect("config");
        attach(
            root.path(),
            "work",
            "journal_sam",
            "link_sam",
            r#"{"id":"sam","name":"Sam","type":"Person","is_principal":true}"#,
            r#"{"entity_id":"sam","description":"ROLE_DESC_MARKER"}"#,
        );
        attach(
            root.path(),
            "work",
            "journal_ada",
            "link_ada",
            r#"{"id":"ada","name":"Ada","type":"Person"}"#,
            r#"{"entity_id":"ada","description":"colleague"}"#,
        );
        let rendered = resolve_facets(root.path(), None).expect("all");
        assert!(
            !rendered.contains("ROLE_DESC_MARKER"),
            "principal role description leaked into names-only output: {rendered}"
        );
        assert!(rendered.contains("Ada"), "{rendered}");
        assert!(
            !rendered.contains("Sam"),
            "the owner should not take a names-only roster slot: {rendered}"
        );
    }

    // AC10 — line ceiling keeps the token estimate under budget.
    #[test]
    fn ac10_line_ceiling_keeps_token_estimate_under_budget() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        let description = "D".repeat(2_000);
        let description_chars = description.chars().count();
        for index in 1..=21 {
            let name = format!("E{index:02}");
            let aka = format!("A{index:02}");
            let prefix = format!("- **Person**: {name} ({aka})");
            assert!(
                prefix.chars().count() < MAX_ENTITY_LINE_CHARS,
                "prefix {} was not under the line ceiling",
                prefix.chars().count()
            );
            assert!(
                prefix.chars().count() + " - ".chars().count() + description_chars >= 2_000,
                "uncapped line was shorter than 2000 chars"
            );
            attach(
                root.path(),
                "work",
                &format!("journal_{name}"),
                &format!("link_{name}"),
                &format!(r#"{{"id":"{name}","name":"{name}","type":"Person","aka":["{aka}"]}}"#),
                &format!(r#"{{"entity_id":"{name}","description":"{description}"}}"#),
            );
        }
        let production = resolve_facets(root.path(), Some("work")).expect("focused");
        let suffix = "x".repeat(3_396);
        let production_chars = production.chars().count() + suffix.chars().count();
        assert!(
            production_chars.div_ceil(3) < 12_032,
            "capped estimate {} was not under budget",
            production_chars.div_ceil(3)
        );
        let lines = focused_entity_lines(&production);
        assert!(
            !lines.is_empty(),
            "expected entity lines, got declaration-only render: {production}"
        );
        for line in &lines {
            assert!(
                line.chars().count() <= MAX_ENTITY_LINE_CHARS,
                "line exceeded {} chars: {}",
                MAX_ENTITY_LINE_CHARS,
                line.chars().count()
            );
        }
        let uncapped = production
            .lines()
            .map(|line| {
                if line.trim_start().starts_with("- **") && line.contains("**:") {
                    match line.split_once(" - ") {
                        Some((prefix, _desc)) => format!("{prefix} - {description}"),
                        None => format!("{line} - {description}"),
                    }
                } else {
                    line.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let uncapped_chars = uncapped.chars().count() + suffix.chars().count();
        assert!(
            uncapped_chars.div_ceil(3) >= 12_032,
            "uncapped estimate {} should exceed budget; production had {} entity lines",
            uncapped_chars.div_ceil(3),
            lines.len()
        );
    }

    fn all_facets_block<'a>(rendered: &'a str, title: &str) -> &'a str {
        let marker = format!("- **{title}**");
        let (_, rest) = rendered.split_once(&marker).expect("facet block");
        rest.split("\n\n- **").next().unwrap_or(rest)
    }

    #[test]
    fn all_facets_keeps_cross_facet_entity_only_in_its_majority_facet() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        declaration(root.path(), "past", r#"{"title":"Past"}"#);

        // Dominant in work (3 vs 1): shown only in work.
        for (facet, count) in [("work", 3), ("past", 1)] {
            attach(
                root.path(),
                facet,
                "journal_alice",
                "link_alice",
                r#"{"id":"alice","name":"Alice","type":"Person"}"#,
                r#"{"entity_id":"alice","description":"colleague"}"#,
            );
            observations(
                root.path(),
                facet,
                "link_alice",
                &observation_lines(count, 1_000),
            );
        }

        // Exact 50/50 tie (2 vs 2): omitted from both.
        for facet in ["work", "past"] {
            attach(
                root.path(),
                facet,
                "journal_toolbox",
                "link_toolbox",
                r#"{"id":"toolbox","name":"ToolBox","type":"Tool"}"#,
                r#"{"entity_id":"toolbox","description":"shared tool"}"#,
            );
            observations(
                root.path(),
                facet,
                "link_toolbox",
                &observation_lines(2, 1_000),
            );
        }

        // Shared with zero notes in both facets: omitted from both.
        for facet in ["work", "past"] {
            attach(
                root.path(),
                facet,
                "journal_laptop",
                "link_laptop",
                r#"{"id":"laptop","name":"Laptop","type":"Tool"}"#,
                r#"{"entity_id":"laptop","description":"machine"}"#,
            );
        }

        // Single-facet with zero notes: kept in past.
        attach(
            root.path(),
            "past",
            "journal_dana",
            "link_dana",
            r#"{"id":"dana","name":"Dana","type":"Person"}"#,
            r#"{"entity_id":"dana","description":"former teammate"}"#,
        );

        let all = resolve_facets(root.path(), None).expect("all");
        let work_block = all_facets_block(&all, "Work");
        let past_block = all_facets_block(&all, "Past");

        assert!(work_block.contains("  - Alice"), "{work_block}");
        assert!(!work_block.contains("ToolBox"), "{work_block}");
        assert!(!work_block.contains("Laptop"), "{work_block}");

        assert!(past_block.contains("  - Dana"), "{past_block}");
        assert!(!past_block.contains("Alice"), "{past_block}");
        assert!(!past_block.contains("ToolBox"), "{past_block}");
        assert!(!past_block.contains("Laptop"), "{past_block}");

        // Focused single-facet render keeps every attached entity in that facet.
        let focused = resolve_facets(root.path(), Some("past")).expect("focused");
        for name in ["Alice", "ToolBox", "Laptop", "Dana"] {
            assert!(
                focused.contains(name),
                "focused render dropped {name}: {focused}"
            );
        }
    }

    #[test]
    fn all_facets_omits_spread_entities_and_ignores_muted_facets() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        declaration(root.path(), "side", r#"{"title":"Side"}"#);
        declaration(root.path(), "past", r#"{"title":"Past"}"#);
        declaration(
            root.path(),
            "archive",
            r#"{"title":"Archive","muted":true}"#,
        );

        // Spread across three active facets (4, 3, 2; max 4/9 < 50%): omitted from all.
        for (facet, count) in [("work", 4), ("side", 3), ("past", 2)] {
            attach(
                root.path(),
                facet,
                "journal_agent",
                "link_agent",
                r#"{"id":"agent","name":"CodeAgent","type":"Tool"}"#,
                r#"{"entity_id":"agent","description":"coding agent"}"#,
            );
            observations(
                root.path(),
                facet,
                "link_agent",
                &observation_lines(count, 1_000),
            );
        }

        // Concentrated in work (5, 1, 1; 5/7 > 50%): shown only in work.
        for (facet, count) in [("work", 5), ("side", 1), ("past", 1)] {
            attach(
                root.path(),
                facet,
                "journal_acme",
                "link_acme",
                r#"{"id":"acme","name":"Acme","type":"Company"}"#,
                r#"{"entity_id":"acme","description":"client"}"#,
            );
            observations(
                root.path(),
                facet,
                "link_acme",
                &observation_lines(count, 1_000),
            );
        }

        // Active work (1 note) + muted archive (10 notes): muted facet does not dilute work.
        for (facet, count) in [("work", 1), ("archive", 10)] {
            attach(
                root.path(),
                facet,
                "journal_nora",
                "link_nora",
                r#"{"id":"nora","name":"Nora","type":"Person"}"#,
                r#"{"entity_id":"nora","description":"advisor"}"#,
            );
            observations(
                root.path(),
                facet,
                "link_nora",
                &observation_lines(count, 1_000),
            );
        }

        let all = resolve_facets(root.path(), None).expect("all");
        let work_block = all_facets_block(&all, "Work");
        let side_block = all_facets_block(&all, "Side");
        let past_block = all_facets_block(&all, "Past");

        assert!(!all.contains("CodeAgent"), "{all}");
        assert!(work_block.contains("  - Acme"), "{work_block}");
        assert!(work_block.contains("  - Nora"), "{work_block}");
        assert!(!side_block.contains("Acme"), "{side_block}");
        assert!(!past_block.contains("Acme"), "{past_block}");
    }

    #[test]
    fn all_facets_filtered_shared_entities_free_top_20_slots_and_omitted_count() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        declaration(root.path(), "past", r#"{"title":"Past"}"#);

        // 20 shared tools that have higher counts in work (10) than past (5):
        // previously they took all 20 slots in past and pushed past's own contact out.
        for index in 0..MAX_ENTITIES_PER_FACET {
            let id = format!("shared{index:02}");
            let name = format!("Shared{index:02}");
            for (facet, count) in [("work", 10), ("past", 5)] {
                attach(
                    root.path(),
                    facet,
                    &format!("journal_{id}"),
                    &format!("link_{id}"),
                    &format!(r#"{{"id":"{id}","name":"{name}","type":"Tool"}}"#),
                    &format!(r#"{{"entity_id":"{id}","description":"shared"}}"#),
                );
                observations(
                    root.path(),
                    facet,
                    &format!("link_{id}"),
                    &observation_lines(count, 1_000),
                );
            }
        }

        // One contact that belongs only to past, with fewer notes (1) than the shared tools.
        attach(
            root.path(),
            "past",
            "journal_legacy",
            "link_legacy",
            r#"{"id":"legacy","name":"LegacyContact","type":"Person"}"#,
            r#"{"entity_id":"legacy","description":"former boss"}"#,
        );
        observations(
            root.path(),
            "past",
            "link_legacy",
            &observation_lines(1, 1_000),
        );

        let all = resolve_facets(root.path(), None).expect("all");
        let work_block = all_facets_block(&all, "Work");
        let past_block = all_facets_block(&all, "Past");

        assert!(work_block.contains("  - Shared00"), "{work_block}");
        assert!(!past_block.contains("Shared00"), "{past_block}");
        assert!(past_block.contains("  - LegacyContact"), "{past_block}");
        assert!(
            !past_block.contains("more entities"),
            "filtered shared entities should not inflate omitted count: {past_block}"
        );
    }

    #[test]
    fn usable_identity_label_rejects_placeholders_paths_and_control_chars() {
        assert_eq!(
            usable_identity_label(Some(&Value::String("  Ada  ".to_owned()))),
            Some("Ada".to_owned())
        );
        for rejected in [
            "",
            "   ",
            "~/secret",
            "a/b",
            "Ada\nBad",
            "Owner",
            "User",
            "Speaker 1",
        ] {
            assert_eq!(
                usable_identity_label(Some(&Value::String(rejected.to_owned()))),
                None,
                "{rejected:?}"
            );
        }
    }

    #[test]
    fn focused_summary_excludes_placeholder_entities_and_truncates_on_word_boundaries() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        attach(
            root.path(),
            "work",
            "speaker_2",
            "link_speaker_2",
            r#"{"id":"speaker_2","name":"Speaker 2","type":"Person"}"#,
            r#"{"entity_id":"speaker_2","description":"Unidentified voice from a call."}"#,
        );
        observations(
            root.path(),
            "work",
            "link_speaker_2",
            &observation_lines(99, 5_000),
        );
        let long_desc = "Co-leads infrastructure reviews, coordinates weekly release readiness checks, manages on-call handoffs, maintains deployment playbooks, mentors new contributors, and reviews production incident timelines every Friday afternoon across teams.";
        attach(
            root.path(),
            "work",
            "ada",
            "link_ada",
            r#"{"id":"ada","name":"Ada","type":"Person"}"#,
            &format!(r#"{{"entity_id":"ada","description":"{long_desc}"}}"#),
        );
        observations(
            root.path(),
            "work",
            "link_ada",
            &observation_lines(5, 4_000),
        );

        let focused = resolve_facets(root.path(), Some("work")).expect("focused");
        assert!(!focused.contains("Speaker 2"), "{focused}");
        let ada_line = focused
            .lines()
            .find(|line| line.contains("**Person**: Ada"))
            .expect("Ada line");
        assert!(ada_line.chars().count() <= MAX_ENTITY_LINE_CHARS);
        assert!(ada_line.ends_with('…'), "{ada_line}");
        assert!(
            !ada_line.ends_with("afternoo…") && !ada_line.ends_with("contributo…"),
            "must not slice mid-word: {ada_line}"
        );
    }

    #[test]
    fn truncate_to_line_budget_handles_exact_fit_small_budgets_urls_and_punctuation() {
        // Exact fit and short description: verbatim, no ellipsis.
        let short_prefix = "- **Person**: Ada";
        assert_eq!(
            truncate_to_line_budget(short_prefix, "Engineer"),
            "- **Person**: Ada - Engineer"
        );
        let exact_budget = MAX_ENTITY_LINE_CHARS - short_prefix.chars().count() - 3;
        let exact_desc = "a".repeat(exact_budget);
        assert_eq!(
            truncate_to_line_budget(short_prefix, &exact_desc),
            format!("{short_prefix} - {exact_desc}")
        );

        // budget == 0 (both empty and non-empty), budget == 1, and prefix > MAX_ENTITY_LINE_CHARS.
        let zero_prefix = "p".repeat(MAX_ENTITY_LINE_CHARS - 3);
        assert_eq!(truncate_to_line_budget(&zero_prefix, ""), zero_prefix);
        assert_eq!(truncate_to_line_budget(&zero_prefix, "hello"), zero_prefix);
        let one_prefix = "p".repeat(MAX_ENTITY_LINE_CHARS - 4);
        assert_eq!(truncate_to_line_budget(&one_prefix, "hello"), one_prefix);
        let over_prefix = "p".repeat(MAX_ENTITY_LINE_CHARS + 10);
        assert_eq!(truncate_to_line_budget(&over_prefix, "hello"), over_prefix);

        // Word ending right at budget - 1 (next char is whitespace) keeps full word + ellipsis.
        // budget = 10 -> max_body = 9 -> "alpha one" (9 chars) followed by ' '.
        let p10 = "p".repeat(MAX_ENTITY_LINE_CHARS - 13);
        assert_eq!(
            truncate_to_line_budget(&p10, "alpha one two"),
            format!("{p10} - alpha one…")
        );

        // Trailing punctuation before cut is stripped cleanly.
        assert_eq!(
            truncate_to_line_budget(&p10, "alpha, extra words"),
            format!("{p10} - alpha…")
        );

        // Single unbroken space-free token fills max_body chars + ellipsis without collapsing.
        let token = "https://example.invalid/very/long/path";
        let out_token = truncate_to_line_budget(&p10, token);
        assert_eq!(out_token.chars().count(), MAX_ENTITY_LINE_CHARS);
        assert_eq!(out_token, format!("{p10} - https://e…"));
    }

    #[test]
    fn focused_summary_names_omits_descriptions_keeps_types_and_aliases_and_excludes_placeholders()
    {
        let root = tempfile::tempdir().expect("root");
        fs::create_dir_all(root.path().join("config")).expect("config dir");
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"name":"Soleil Rivera","preferred":"Soleil"}}"#,
        )
        .expect("journal config");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        attach(
            root.path(),
            "work",
            "soleil",
            "link_soleil",
            r#"{"id":"soleil","name":"Soleil Rivera","type":"Person","is_principal":true}"#,
            r#"{"entity_id":"soleil","description":"Principal architect"}"#,
        );
        attach(
            root.path(),
            "work",
            "speaker_2",
            "link_speaker_2",
            r#"{"id":"speaker_2","name":"Speaker 2","type":"Person"}"#,
            r#"{"entity_id":"speaker_2","description":"Unidentified voice"}"#,
        );
        observations(
            root.path(),
            "work",
            "link_speaker_2",
            &observation_lines(99, 9_000),
        );
        attach(
            root.path(),
            "work",
            "ada",
            "link_ada",
            r#"{"id":"ada","name":"Ada","type":"Person","aka":["A.","Ada L."]}"#,
            r#"{"entity_id":"ada","description":"Stale historical biography from last year."}"#,
        );
        observations(
            root.path(),
            "work",
            "link_ada",
            &observation_lines(50, 8_000),
        );
        for index in 0..20 {
            let id = format!("member_{index:02}");
            let name = format!("Member{index:02}");
            attach(
                root.path(),
                "work",
                &id,
                &format!("link_{id}"),
                &format!(r#"{{"id":"{id}","name":"{name}","type":"Person"}}"#),
                &format!(r#"{{"entity_id":"{id}","description":"Bio {index}"}}"#),
            );
            observations(
                root.path(),
                "work",
                &format!("link_{id}"),
                &observation_lines(20 - index, 5_000),
            );
        }

        let names = resolve_facets_names(root.path(), Some("work")).expect("focused names");
        assert!(names.contains("## Facet Focus\n# Work\n"), "{names}");
        assert!(
            names.contains("**Soleil's Role**: Principal architect"),
            "{names}"
        );
        assert!(names.contains("## Entities\n\n"), "{names}");
        assert!(
            names.contains("- **Person**: Ada (A., Ada L.)\n"),
            "expected type + name + aliases without description: {names}"
        );
        assert!(
            !names.contains("Stale historical biography"),
            "focused names must omit descriptions: {names}"
        );
        assert!(!names.contains("Speaker 2"), "{names}");
        assert!(names.contains("- _and 1 more entities_"), "{names}");

        // Unfocused parity with `$facets` and missing-facet error parity.
        assert_eq!(
            resolve_facets_names(root.path(), None).expect("unfocused names"),
            resolve_facets(root.path(), None).expect("unfocused full")
        );
        assert_eq!(
            resolve_facets_names(root.path(), Some("missing")),
            resolve_facets(root.path(), Some("missing"))
        );
    }

    #[test]
    fn display_name_caps_aliases_at_max_display_aliases_and_skips_blank_entries() {
        let root = tempfile::tempdir().expect("root");
        declaration(root.path(), "work", r#"{"title":"Work"}"#);
        attach(
            root.path(),
            "work",
            "exact8",
            "link_exact8",
            r#"{"id":"exact8","name":"Exact","type":"Project","aka":["E1","E2","E3","E4","E5","E6","E7","E8"]}"#,
            r#"{"entity_id":"exact8","description":"Exact eight"}"#,
        );
        attach(
            root.path(),
            "work",
            "many",
            "link_many",
            r#"{"id":"many","name":"Many","type":"Project","aka":["","   "," A1 ","A2","A3","A4","A5","A6","A7","A8","A9","A10"]}"#,
            r#"{"entity_id":"many","description":"Over cap"}"#,
        );

        let full = resolve_facets(root.path(), Some("work")).expect("full");
        let names = resolve_facets_names(root.path(), Some("work")).expect("names");
        for rendered in [&full, &names] {
            assert!(
                rendered.contains("- **Project**: Exact (E1, E2, E3, E4, E5, E6, E7, E8)"),
                "{rendered}"
            );
            assert!(
                rendered.contains("- **Project**: Many (A1, A2, A3, A4, A5, A6, A7, A8)"),
                "{rendered}"
            );
            assert!(
                !rendered.contains("A9") && !rendered.contains("A10"),
                "{rendered}"
            );
        }
        assert!(full.contains("Over cap"), "{full}");
        assert!(!names.contains("Over cap"), "{names}");
    }
}
