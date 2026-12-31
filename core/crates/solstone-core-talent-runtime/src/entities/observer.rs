// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Entity-observer hook: reconciles candidate suggestions against existing observations.

use solstone_core_cli_copy::MessageDetail;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Map, Value, json};

use crate::contract::{CommitPlan, GateDecision, ParsedOutput, PrePostState};
use crate::writers::WriteIntent;
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, apply_template_vars, stage_error,
};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ObserverState {
    pub context: Option<String>,
    pub served_ids: BTreeSet<String>,
    pub shown_observation_ids: BTreeMap<String, BTreeSet<u64>>,
    pub observation_before: Map<String, Value>,
    pub resolution: Option<String>,
}

type Counts = BTreeMap<&'static str, usize>;

pub const MAX_ACTIVE_ENTITIES: usize = 6;
pub const MAX_ENTITY_CONTEXT_CHARS: usize = 3800;
pub const MAX_OBSERVER_CONTEXT_CHARS: usize = 24000;

fn empty_counts() -> Counts {
    BTreeMap::from([
        ("add", 0),
        ("replace", 0),
        ("skip", 0),
        ("refused", 0),
        ("relation_unresolved", 0),
        ("unselected", 0),
    ])
}

fn write_outcome(
    journal: &Path,
    facet: &str,
    day: &str,
    counts: &Counts,
    served_ids: &BTreeSet<String>,
    error: Option<&str>,
    output: &str,
) -> Result<(), String> {
    let path = journal
        .join("facets")
        .join(facet)
        .join("entities")
        .join(format!("{day}_observer_outcome.json"));
    let mut payload = Map::from_iter(
        counts
            .iter()
            .map(|(name, count)| ((*name).to_owned(), Value::from(*count))),
    );
    payload.insert(
        "served_ids".to_owned(),
        serde_json::to_value(served_ids).map_err(|e| e.to_string())?,
    );
    payload.insert(
        "error".to_owned(),
        error.map_or(Value::Null, |error| Value::String(error.to_owned())),
    );
    payload.insert(
        "ts".to_owned(),
        Value::from(jiff::Timestamp::now().as_millisecond()),
    );
    crate::partial_input::copy_marker(output, &mut payload);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|write_error| write_error.to_string())?;
    }
    fs::write(path, format!("{}\n", Value::Object(payload)))
        .map_err(|write_error| write_error.to_string())
}

fn target_id(value: Option<&Value>) -> Option<u64> {
    value
        .and_then(Value::as_u64)
        .filter(|_| !value.is_some_and(Value::is_boolean))
}

fn target_quote(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| text.chars().take(300).collect())
}

fn relation_kind(value: Option<&Value>) -> Option<&'static str> {
    let kind = value.and_then(Value::as_str)?;
    match kind {
        "works-with" => Some("works-with"),
        "works-at" => Some("works-at"),
        "reports-to" => Some("reports-to"),
        "family-of" => Some("family-of"),
        "knows" => Some("knows"),
        "uses" => Some("uses"),
        "created" => Some("created"),
        "other" => Some("other"),
        _ => None,
    }
}

fn resolve_relation_target(
    candidates: &[solstone_core_entity_matching::EntityNameCandidate],
    matcher: &solstone_core_entity_matching::NameMatcher,
    target_name: &str,
    asked: solstone_core_entity_matching::NameOf,
    current_entity_id: &str,
) -> Option<String> {
    let solstone_core_entity_matching::EntityNameMatchOutcome::Matched {
        candidate_index, ..
    } = matcher.find_detailed_for(target_name, 90.0, asked)
    else {
        return None;
    };
    let candidate = &candidates[candidate_index];
    let id = candidate.id.as_deref()?;
    if id == current_entity_id {
        return None;
    }
    Some(id.to_owned())
}

fn clean_relation(
    value: Option<&Value>,
    _op: &str,
    context: &OperationContext<'_>,
) -> Result<(Option<Value>, Option<&'static str>), String> {
    let Some(value) = value else {
        return Ok((None, None));
    };
    if value.is_null() {
        return Ok((None, None));
    }
    let Some(relation) = value.as_object() else {
        return Ok((None, Some("refused")));
    };
    let Some(kind) = relation_kind(relation.get("kind")) else {
        return Ok((None, Some("refused")));
    };
    let Some(target_name) = relation
        .get("target_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
    else {
        return Ok((None, Some("refused")));
    };
    let note = relation
        .get("note")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| text.chars().take(300).collect::<String>());
    if kind == "other" && note.is_none() {
        return Ok((None, Some("refused")));
    }
    let asked = crate::relation_target_name_of(kind);
    let target_entity_id = resolve_relation_target(
        context.candidates,
        context.matcher,
        target_name,
        asked,
        context.entity_id,
    );
    let status = target_entity_id.is_none().then_some("relation_unresolved");
    Ok((
        Some(
            json!({"kind":kind,"target_entity_id":target_entity_id,"target_name":target_name,"note":note}),
        ),
        status,
    ))
}

struct OperationContext<'a> {
    entity_id: &'a str,
    candidates: &'a [solstone_core_entity_matching::EntityNameCandidate],
    matcher: &'a solstone_core_entity_matching::NameMatcher,
    shown_ids: &'a BTreeSet<u64>,
}

fn clean_operation(
    item: &Value,
    seen_ids: &mut Vec<u64>,
    context: &OperationContext<'_>,
) -> Result<(Option<Value>, Option<&'static str>), String> {
    let Some(item) = item.as_object() else {
        return Ok((None, Some("refused")));
    };
    let Some(op) = item.get("op").and_then(Value::as_str) else {
        return Ok((None, Some("refused")));
    };
    if op == "skip" {
        return Ok((Some(json!({"op": "skip"})), None));
    }
    if op == "add" {
        let Some(content) = item
            .get("content")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
        else {
            return Ok((None, Some("refused")));
        };
        let (relation, status) = clean_relation(item.get("relation"), op, context)?;
        if status == Some("refused") {
            return Ok((None, status));
        }
        let mut clean = Map::from_iter([
            ("op".to_owned(), Value::String("add".to_owned())),
            ("content".to_owned(), Value::String(content.to_owned())),
        ]);
        if let Some(relation) = relation {
            clean.insert("relation".to_owned(), relation);
        }
        return Ok((Some(Value::Object(clean)), status));
    }
    if op != "replace" {
        return Ok((None, Some("refused")));
    }
    let Some(id) = target_id(item.get("target_id")) else {
        return Ok((None, Some("refused")));
    };
    if seen_ids.contains(&id) {
        return Ok((None, Some("refused")));
    }
    if !context.shown_ids.contains(&id) {
        return Ok((None, Some("refused")));
    }
    let quote_value = item.get("target_quote");
    let Some(quote) = target_quote(quote_value) else {
        return Ok((None, Some("refused")));
    };
    let Some(content) = item
        .get("content")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
    else {
        return Ok((None, Some("refused")));
    };
    seen_ids.push(id);
    let (relation, status) = clean_relation(item.get("relation"), op, context)?;
    if status == Some("refused") {
        return Ok((None, status));
    }
    let mut clean = Map::from_iter([
        ("op".to_owned(), Value::String("replace".to_owned())),
        ("target_id".to_owned(), Value::from(id)),
        ("target_quote".to_owned(), Value::String(quote)),
        ("content".to_owned(), Value::String(content.to_owned())),
    ]);
    if let Some(relation) = relation {
        clean.insert("relation".to_owned(), relation);
    }
    Ok((Some(Value::Object(clean)), status))
}

fn merge_counts(counts: &mut Counts, source: &solstone_core_facets::ObservationOperationCounts) {
    *counts.entry("add").or_default() += source.add;
    *counts.entry("replace").or_default() += source.replace;
    // The model's own "skip" decisions and the store's backstop for an "add" it
    // already holds (content, day and relation all matching a live row) both mean
    // the same thing to this outcome: no change was made. Roll both into one
    // bucket rather than let the backstop case vanish from the day's counts.
    *counts.entry("skip").or_default() += source.skip + source.keep;
    *counts.entry("refused").or_default() += source.refused;
}

pub fn gate(
    talent: &PreparedTalent,
    context: &ExecutionContext,
) -> Result<GateDecision, StageError> {
    let day = talent
        .config
        .get("day")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            stage_error(
                "gate",
                "entities:entity_observer",
                talent,
                solstone_core_cli_copy::render_for(
                    talent.stage_locale(),
                    "journal.cli.talent.hook.day.missing",
                    &[],
                ),
            )
        })?;
    let facet = talent
        .config
        .get("facet")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            stage_error(
                "gate",
                "entities:entity_observer",
                talent,
                solstone_core_cli_copy::render_for(
                    talent.stage_locale(),
                    "journal.cli.talent.hook.facet.missing",
                    &[],
                ),
            )
        })?;

    let sugg_path = context
        .journal
        .join("facets")
        .join(facet)
        .join("entities")
        .join(format!("{day}_observer_suggestions.json"));

    if !sugg_path.exists() {
        return Ok(GateDecision::Proceed);
    }

    let Ok(content) = fs::read_to_string(&sugg_path) else {
        return Ok(GateDecision::Proceed);
    };
    let Ok(parsed) = serde_json::from_str::<Value>(&content) else {
        return Ok(GateDecision::Proceed);
    };
    let Some(entities) = parsed.get("entities").and_then(Value::as_array) else {
        return Ok(GateDecision::Proceed);
    };

    let has_suggestions = entities.iter().any(|e| {
        e.get("suggestions")
            .and_then(Value::as_array)
            .is_some_and(|s| !s.is_empty())
    });

    if !has_suggestions {
        return Ok(GateDecision::Skip("no_candidates".to_owned()));
    }

    Ok(GateDecision::Proceed)
}

pub fn build(
    talent: &mut PreparedTalent,
    context: &ExecutionContext,
) -> Result<PrePostState, RuntimeOutcome> {
    let day = talent
        .config
        .get("day")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "entities:entity_observer",
                talent,
                solstone_core_cli_copy::render_for(
                    talent.stage_locale(),
                    "journal.cli.talent.hook.day.missing",
                    &[],
                ),
            ))
        })?;
    let facet = talent
        .config
        .get("facet")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "entities:entity_observer",
                talent,
                solstone_core_cli_copy::render_for(
                    talent.stage_locale(),
                    "journal.cli.talent.hook.facet.missing",
                    &[],
                ),
            ))
        })?;

    let sugg_rel = format!("facets/{facet}/entities/{day}_observer_suggestions.json");
    let sugg_path = context.journal.join(&sugg_rel);

    if !sugg_path.exists() {
        return Err(RuntimeOutcome::StageFailed(stage_error(
            "build",
            "entities:entity_observer",
            talent,
            solstone_core_cli_copy::display_for(
                talent.stage_locale(),
                "journal.cli.talent.hook.suggestions.missing",
                [("path", &(sugg_rel))],
            ),
        )));
    }

    let sugg_content = fs::read_to_string(&sugg_path).map_err(|e| {
        RuntimeOutcome::StageFailed(stage_error(
            "build",
            "entities:entity_observer",
            talent,
            solstone_core_cli_copy::display_for(
                talent.stage_locale(),
                "journal.cli.talent.config.read",
                [("path", &sugg_rel), ("error", &e)],
            ),
        ))
    })?;

    let sugg_val: Value = serde_json::from_str(&sugg_content).map_err(|e| {
        RuntimeOutcome::StageFailed(stage_error(
            "build",
            "entities:entity_observer",
            talent,
            solstone_core_cli_copy::display_for(
                talent.stage_locale(),
                "journal.cli.talent.hook.suggestions.json",
                [("path", &(sugg_rel)), ("error", &(e))],
            ),
        ))
    })?;

    let entities = sugg_val
        .get("entities")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "entities:entity_observer",
                talent,
                solstone_core_cli_copy::render_for(
                    talent.stage_locale(),
                    "journal.cli.talent.hook.suggestions.array",
                    &[],
                ),
            ))
        })?;

    let mut candidate_map: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for e in entities {
        let Some(entity_id) = e.get("entity_id").and_then(Value::as_str) else {
            continue;
        };
        let Some(suggestions) = e.get("suggestions").and_then(Value::as_array) else {
            continue;
        };
        if !suggestions.is_empty() {
            candidate_map.insert(entity_id.to_owned(), suggestions.clone());
        }
    }

    if candidate_map.is_empty() {
        return Err(RuntimeOutcome::Skipped {
            stage: "build".to_owned(),
            talent: talent.name.clone(),
            reason: "no_candidates".to_owned(),
        });
    }

    // Only entities attached to the facet and not hidden can take notes, so
    // only they are offered. A detached or hidden one would be refused when
    // its notes are saved, and it would hold a place another entity could use.
    let scoped =
        solstone_core_facets::list_scoped_facet_entities(&context.journal, facet, false, false)
            .map_err(|e| {
                RuntimeOutcome::StageFailed(stage_error(
                    "build",
                    "entities:entity_observer",
                    talent,
                    e.to_string(),
                ))
            })?;

    let selected = candidate_map
        .into_iter()
        .filter(|(entity_id, _)| scoped.iter().any(|e| &e.entity_id == entity_id))
        .take(MAX_ACTIVE_ENTITIES)
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err(RuntimeOutcome::Skipped {
            stage: "build".to_owned(),
            talent: talent.name.clone(),
            reason: "no_candidates".to_owned(),
        });
    }

    let mut sections = Vec::with_capacity(selected.len());
    let mut served_ids = BTreeSet::new();
    let mut shown_observation_ids = BTreeMap::new();
    let mut observation_before = Map::new();

    for (entity_id, suggestions) in &selected {
        // The entity's own link, preferring the folder named by its id.
        let Some(scoped_entity) = scoped
            .iter()
            .filter(|e| &e.entity_id == entity_id)
            .min_by_key(|e| &e.relationship_dir != entity_id)
        else {
            continue;
        };

        let before = solstone_core_facets::read_facet_entity_observations(
            &context.journal,
            facet,
            &scoped_entity.relationship_dir,
        )
        .map_err(|e| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "entities:entity_observer",
                talent,
                e.to_string(),
            ))
        })?;

        let (packet, shown_ids) = render_reconcile_packet_in(
            talent.stage_locale(),
            &context.journal,
            facet,
            scoped_entity,
            suggestions,
            before.as_deref(),
        )
        .map_err(|e| {
            RuntimeOutcome::StageFailed(stage_error("build", "entities:entity_observer", talent, e))
        })?;

        observation_before.insert(
            scoped_entity.entity_id.clone(),
            before.map(Value::String).unwrap_or(Value::Null),
        );
        served_ids.insert(scoped_entity.entity_id.clone());
        shown_observation_ids.insert(scoped_entity.entity_id.clone(), shown_ids);
        sections.push(packet);
    }

    let header = [
        "# Entity Observer Context".to_owned(),
        String::new(),
        format!("## Facet: {facet}"),
        format!("## Day: {day}"),
        format!("## Active Entities: {}", sections.len()),
        String::new(),
        "### Entities".to_owned(),
        String::new(),
    ];
    let mut context_str = header.join("\n");
    context_str.push_str(&sections.join("\n\n---\n\n"));

    let context_chars = context_str.chars().count();
    if context_chars > MAX_OBSERVER_CONTEXT_CHARS {
        return Err(RuntimeOutcome::StageFailed(stage_error(
            "build",
            "entities:entity_observer",
            talent,
            solstone_core_cli_copy::display_for(
                talent.stage_locale(),
                "journal.cli.talent.hook.facts.size",
                [
                    ("count", &(context_chars)),
                    ("maximum", &(MAX_OBSERVER_CONTEXT_CHARS)),
                ],
            ),
        )));
    }

    Ok(PrePostState::EntityObserver(ObserverState {
        context: Some(context_str),
        served_ids,
        shown_observation_ids,
        observation_before,
        resolution: None,
    }))
}

#[cfg(test)]
fn render_reconcile_packet(
    _journal: &Path,
    _facet: &str,
    entity: &solstone_core_facets::ScopedFacetEntity,
    suggestions: &[Value],
    before_raw: Option<&str>,
) -> Result<(String, BTreeSet<u64>), String> {
    render_reconcile_packet_in(
        solstone_core_cli_copy::ENGLISH,
        _journal,
        _facet,
        entity,
        suggestions,
        before_raw,
    )
}

fn render_reconcile_packet_in(
    locale: &str,
    _journal: &Path,
    _facet: &str,
    entity: &solstone_core_facets::ScopedFacetEntity,
    suggestions: &[Value],
    before_raw: Option<&str>,
) -> Result<(String, BTreeSet<u64>), String> {
    let name = entity
        .identity
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(&entity.entity_id);
    let entity_type = entity
        .identity
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let description = entity
        .identity
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("");
    let aka = entity
        .identity
        .get("aka")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();

    let mut parts = vec![
        format!("#### Entity: {name}"),
        format!("entity_id: {}", entity.entity_id),
        format!("type: {entity_type}"),
    ];
    if !description.is_empty() {
        parts.push(format!("description: {description}"));
    }
    if !aka.is_empty() {
        parts.push(format!("aliases: {aka}"));
    }

    parts.push(String::new());
    parts.push("Suggested today:".to_owned());
    for (idx, sugg) in suggestions.iter().take(3).enumerate() {
        let num = idx + 1;
        let content = sugg.get("content").and_then(Value::as_str).unwrap_or("");
        let truncated: String = content.chars().take(600).collect();
        parts.push(format!("S{num}: {truncated}"));
    }

    let mut rows = Vec::new();
    if let Some(raw) = before_raw {
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
                continue;
            };
            let is_live =
                val.get("retired").is_none() || val.get("retired").is_some_and(Value::is_null);
            if !is_live {
                continue;
            }
            if let Some(id) = val.get("id").and_then(Value::as_u64) {
                let content = val
                    .get("content")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let observed_at = val.get("observed_at").and_then(Value::as_i64).unwrap_or(0);
                let source_day = val
                    .get("source_day")
                    .and_then(Value::as_str)
                    .map(|s| s.to_owned());
                let has_history = val
                    .get("history")
                    .and_then(Value::as_array)
                    .is_some_and(|h| !h.is_empty());
                rows.push((id, content, observed_at, source_day, has_history));
            }
        }
    }

    rows.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| b.0.cmp(&a.0)));

    let total_live = rows.len();
    let mut shown_ids = BTreeSet::new();
    let mut rendered_obs = Vec::new();

    for (id, content, observed_at, source_day, has_history) in &rows {
        let date_str = if let Some(day) = source_day {
            solstone_core_time::parse_day(day)
                .map(|d| d.strftime("%Y-%m-%d").to_string())
                .unwrap_or_else(|| day.clone())
        } else if *observed_at > 1_000_000_000_000 {
            jiff::Timestamp::from_millisecond(*observed_at)
                .ok()
                .map(|ts| ts.strftime("%Y-%m-%d").to_string())
                .unwrap_or_else(|| "unknown".to_string())
        } else if *observed_at > 1_000_000_000 {
            jiff::Timestamp::new(*observed_at, 0)
                .ok()
                .map(|ts| ts.strftime("%Y-%m-%d").to_string())
                .unwrap_or_else(|| "unknown".to_string())
        } else {
            "unknown".to_string()
        };
        let revised_str = if *has_history { " [revised]" } else { "" };
        let line = format!("#{id} ({date_str}): {content}{revised_str}");
        let candidate_count = rendered_obs.len() + 1;
        let mut candidate = parts.clone();
        candidate.push(String::new());
        candidate.push(format!(
            "Current observations (showing {candidate_count} of {total_live}):"
        ));
        candidate.extend(rendered_obs.iter().map(|row| format!("- {row}")));
        candidate.push(format!("- {line}"));
        if joined_chars(&candidate) <= MAX_ENTITY_CONTEXT_CHARS {
            shown_ids.insert(*id);
            rendered_obs.push(line);
        } else {
            break;
        }
    }

    parts.push(String::new());
    if total_live == 0 {
        parts.push("Current observations: no observations yet".to_owned());
    } else if rendered_obs.is_empty() {
        parts.push(format!("Current observations: showing 0 of {total_live}"));
    } else {
        parts.push(format!(
            "Current observations (showing {} of {total_live}):",
            rendered_obs.len()
        ));
        for line in rendered_obs {
            parts.push(format!("- {line}"));
        }
    }

    let rendered = parts.join("\n");
    let count = rendered.chars().count();
    if count > MAX_ENTITY_CONTEXT_CHARS {
        return Err(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.entity.size",
            [
                ("entity", &(entity.entity_id)),
                ("count", &(count)),
                ("maximum", &(MAX_ENTITY_CONTEXT_CHARS)),
            ],
        ));
    }

    Ok((rendered, shown_ids))
}

fn joined_chars(parts: &[String]) -> usize {
    parts.iter().map(|part| part.chars().count()).sum::<usize>() + parts.len().saturating_sub(1)
}

pub fn apply_prompt_override(
    talent: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::EntityObserver(state) = state else {
        return Err(stage_error(
            "override",
            "entities:entity_observer",
            talent,
            "expected entity facts state",
        ));
    };
    if let Some(context) = &state.context {
        apply_template_vars(
            &mut talent.config,
            &Map::from_iter([(
                "observer_context".to_owned(),
                Value::String(context.clone()),
            )]),
        );
    }
    Ok(())
}

pub fn parse(
    output: &str,
    talent: &PreparedTalent,
    _state: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    let _data: Value = serde_json::from_str(output).map_err(|error| {
        stage_error(
            "parse",
            "entities:entity_observer",
            talent,
            MessageDetail::message("journal.cli.talent.daily.parse.output", [("error", &error)]),
        )
    })?;
    Ok(ParsedOutput::Text(output.to_owned()))
}

pub fn commit(
    parsed: ParsedOutput,
    talent: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let ParsedOutput::Text(output) = parsed else {
        return Err(stage_error(
            "commit",
            "entities:entity_observer",
            talent,
            MessageDetail::message("journal.cli.talent.daily.commit.text", []),
        ));
    };
    let PrePostState::EntityObserver(state) = state else {
        return Err(stage_error(
            "commit",
            "entities:entity_observer",
            talent,
            MessageDetail::message("journal.cli.talent.daily.commit.observer", []),
        ));
    };
    let facet = talent
        .config
        .get("facet")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            stage_error(
                "commit",
                "entities:entity_observer",
                talent,
                MessageDetail::message("journal.cli.talent.hook.facet.missing", []),
            )
        })?;
    let day = talent
        .config
        .get("day")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            stage_error(
                "commit",
                "entities:entity_observer",
                talent,
                MessageDetail::message("journal.cli.talent.hook.day.missing", []),
            )
        })?;
    Ok(CommitPlan::Write(WriteIntent::EntityObserver {
        output,
        facet: facet.to_owned(),
        day: day.to_owned(),
        served_ids: state.served_ids.clone(),
        shown_observation_ids: state.shown_observation_ids.clone(),
    }))
}

pub fn prepare_publication(
    journal: &Path,
    output: &str,
    facet: &str,
    day: &str,
    served_ids: &BTreeSet<String>,
    shown_observation_ids: &BTreeMap<String, BTreeSet<u64>>,
    _prepared: &PreparedTalent,
) -> Result<(Vec<solstone_core_facets::PreparedObservationBatch>, Value), MessageDetail> {
    let mut counts = empty_counts();
    let data: Value = serde_json::from_str(output).map_err(|e| {
        MessageDetail::message(
            "journal.cli.talent.daily.observer.validation",
            [("error", &e)],
        )
    })?;
    let entries = data
        .get("entities")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            MessageDetail::message("journal.cli.talent.daily.validation.observer", [])
        })?;

    let (attached_ids, candidates, matcher) = attached_entities(journal, facet)?;
    let combined = grouped_decisions(
        entries,
        served_ids,
        |id| attached_ids.iter().any(|a| a == id),
        &mut counts,
    );
    let mut batches = Vec::new();
    let mut inputs = Vec::new();

    let frozen_observation_before = _prepared
        .config
        .get("_daily_observation_before")
        .and_then(Value::as_object);

    for (entity_id, operations) in combined {
        let clean = clean_decisions(
            &entity_id,
            operations,
            shown_observation_ids,
            &candidates,
            &matcher,
            &mut counts,
        )?;
        let relationship_dir =
            match solstone_core_facets::resolve_observation_entity_dir(journal, facet, &entity_id)
                .map_err(|e| e.to_string())?
            {
                solstone_core_facets::ObservationEntityResolution::Resolved { entity_dir } => {
                    entity_dir
                }
                solstone_core_facets::ObservationEntityResolution::NoSuchEntity => {
                    return Err(MessageDetail::message(
                        "journal.cli.talent.daily.observer.entity.gone",
                        [],
                    ));
                }
            };
        let expected = match frozen_observation_before.and_then(|map| map.get(&entity_id)) {
            Some(Value::String(s)) => Some(s.clone()),
            Some(Value::Null) => None,
            _ => solstone_core_facets::read_facet_entity_observations(
                journal,
                facet,
                &relationship_dir,
            )
            .map_err(|e| e.to_string())?,
        };

        inputs.push((entity_id, clean, expected));
    }

    for (entity_id, clean, expected) in inputs {
        let batch = solstone_core_facets::prepare_observation_batch(
            journal,
            facet,
            &entity_id,
            &clean,
            Some(day),
        )
        .map_err(|e| match e {
            solstone_core_facets::ObservationWriteError::Conflict { message } => {
                MessageDetail::message(
                    "journal.cli.talent.daily.observer.conflict",
                    [("error", &message)],
                )
            }
            other => other.to_string().into(),
        })?;

        if batch.before.as_deref() != expected.as_deref() {
            return Err(MessageDetail::message(
                "journal.cli.talent.daily.observer.changed",
                [],
            ));
        }
        merge_counts(&mut counts, &batch.counts);
        batches.push(batch);
    }

    Ok((
        batches,
        observer_outcome(
            counts,
            served_ids,
            output,
            jiff::Timestamp::now().as_millisecond(),
        )?,
    ))
}

fn grouped_decisions(
    entries: &[Value],
    served_ids: &BTreeSet<String>,
    attached: impl Fn(&str) -> bool,
    counts: &mut Counts,
) -> BTreeMap<String, Vec<Value>> {
    let mut combined: BTreeMap<String, Vec<Value>> = BTreeMap::new();

    for entry in entries {
        let Some(entry_obj) = entry.as_object() else {
            continue;
        };
        let ops = entry_obj
            .get("decisions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(id) = entry_obj.get("entity_id").and_then(Value::as_str) else {
            *counts.entry("unselected").or_default() += ops.len();
            continue;
        };
        if !served_ids.contains(id) {
            *counts.entry("unselected").or_default() += ops.len();
            continue;
        }
        // An entity detached or hidden since it was offered takes no notes.
        // Its notes are passed over, as in `apply_result`, so the rest of the
        // day's notes are still saved; a saved response replays the same way.
        if !attached(id) {
            *counts.entry("unselected").or_default() += ops.len();
            continue;
        }
        combined.entry(id.into()).or_default().extend(ops);
    }

    combined
}

fn clean_decisions(
    entity_id: &str,
    operations: Vec<Value>,
    shown_observation_ids: &BTreeMap<String, BTreeSet<u64>>,
    candidates: &[solstone_core_entity_matching::EntityNameCandidate],
    matcher: &solstone_core_entity_matching::NameMatcher,
    counts: &mut Counts,
) -> Result<Vec<Value>, String> {
    let mut clean = Vec::new();
    let mut seen = Vec::new();
    let empty_set = BTreeSet::new();
    let entity_shown = shown_observation_ids.get(entity_id).unwrap_or(&empty_set);
    let context = OperationContext {
        entity_id,
        candidates,
        matcher,
        shown_ids: entity_shown,
    };

    for raw in operations {
        let (operation, status) = clean_operation(&raw, &mut seen, &context)?;
        if let Some(status) = status {
            *counts.entry(status).or_default() += 1;
        }
        if let Some(operation) = operation {
            clean.push(operation);
        }
    }

    Ok(clean)
}

fn observer_outcome(
    counts: Counts,
    served_ids: &BTreeSet<String>,
    output: &str,
    ts: i64,
) -> Result<Value, String> {
    let mut outcome = Map::new();
    for (key, count) in counts {
        outcome.insert(key.into(), Value::from(count));
    }
    outcome.insert(
        "served_ids".into(),
        serde_json::to_value(served_ids).map_err(|e| e.to_string())?,
    );
    outcome.insert("error".into(), Value::Null);
    outcome.insert("ts".into(), Value::from(ts));

    crate::partial_input::copy_marker(output, &mut outcome);
    Ok(Value::Object(outcome))
}

/// Replay the decisions on frozen rows only. Require every served target
/// in order, including committed batches, and reproduce the final report.
/// If an entity was already detached at preparation, its omission cannot
/// be distinguished from a truncated plan, so leave that record alone.
/// The first `committed` batches are proven by their receipts instead: the
/// rules that built them may have changed since, and they are never redone.
pub(crate) fn retained_plan_matches(
    journal: &Path,
    day: &str,
    state: &ObserverState,
    output: &str,
    actions: &[crate::writers::PreparedDailyAction],
    committed: usize,
) -> Option<()> {
    use crate::writers::PreparedDailyAction as Action;
    let (Action::Output { after, .. }, batches) = actions.split_last()? else {
        return None;
    };
    let data: Value = serde_json::from_str(output).ok()?;
    let mut counts = empty_counts();
    let combined = grouped_decisions(
        data.get("entities")?.as_array()?,
        &state.served_ids,
        |_| true,
        &mut counts,
    );
    if combined.len() != batches.len() {
        return None;
    }
    let zone = solstone_core_journal_config::owner_zone(journal);
    for (index, ((id, operations), action)) in combined.into_iter().zip(batches).enumerate() {
        let Action::Observation { batch } = action else {
            return None;
        };
        if batch.entity_id != id {
            return None;
        }
        let (candidates, matcher) = if operations.iter().any(|op| !op["relation"].is_null()) {
            let (_, candidates, matcher) = attached_entities(journal, &batch.facet).ok()?;
            (candidates, matcher)
        } else {
            (
                Vec::new(),
                solstone_core_entity_matching::NameMatcher::new(&[]),
            )
        };
        let clean = clean_decisions(
            &id,
            operations,
            &state.shown_observation_ids,
            &candidates,
            &matcher,
            &mut counts,
        )
        .ok()?;
        if index >= committed {
            retained_batch_matches(batch, &clean, day, &zone)?;
        }
        merge_counts(&mut counts, &batch.counts);
    }
    let saved: Value = serde_json::from_slice(after).ok()?;
    let ts = saved.get("ts")?.as_i64()?;
    let expected = observer_outcome(counts, &state.served_ids, output, ts).ok()?;
    (format!("{expected}\n").as_bytes() == after).then_some(())
}

fn retained_batch_matches(
    batch: &solstone_core_facets::PreparedObservationBatch,
    clean: &[Value],
    day: &str,
    zone: &jiff::tz::TimeZone,
) -> Option<()> {
    use solstone_core_entity::{
        apply_ops_to_parsed, parse_observation_content, serialize_observation_rows,
    };
    let before = parse_observation_content(batch.before.as_deref().unwrap_or_default()).ok()?;
    let (mut expected, counts, _) = apply_ops_to_parsed(&before, clean, Some(day), zone).ok()?;
    if counts != batch.counts {
        return None;
    }
    let planned = parse_observation_content(&batch.after).ok()?.full_rows;
    // Observation time is assigned during preparation. Where an operation gave
    // one, running it against the snapshot again cannot reproduce it.
    for (index, (row, saved)) in expected.iter_mut().zip(&planned).enumerate() {
        let was = before.full_rows.get(index);
        if was.is_none_or(|was| was.observed_at != row.observed_at) {
            row.observed_at = saved.observed_at;
        }
    }
    (serialize_observation_rows(&expected) == batch.after).then_some(())
}

type AttachedEntities = (
    Vec<String>,
    Vec<solstone_core_entity_matching::EntityNameCandidate>,
    solstone_core_entity_matching::NameMatcher,
);

fn attached_entities(journal: &Path, facet: &str) -> Result<AttachedEntities, String> {
    let scoped = solstone_core_facets::list_scoped_facet_entities(journal, facet, true, true)
        .map_err(|e| e.to_string())?;
    // Name matching still sees every linked entity, so the name of a hidden one
    // is never taken for someone else's. Only an attached, visible one counts as
    // attached for taking notes.
    let attached_ids = scoped
        .iter()
        .filter(|e| !e.detached && !e.blocked)
        .map(|e| e.entity_id.clone())
        .collect();
    let polite_meta: Vec<_> = scoped
        .iter()
        .map(|e| {
            solstone_core_entity_matching::PoliteCandidateMeta::typed(
                e.identity.get("type").and_then(Value::as_str),
                e.identity.get("is_principal").and_then(Value::as_bool) == Some(true),
            )
        })
        .collect();
    let linkable = crate::entities::Linkable::in_facet(journal, facet);
    let hidden: Vec<usize> = scoped
        .iter()
        .enumerate()
        .filter(|(_, e)| !linkable.saved(&e.entity_id, &e.identity))
        .map(|(index, _)| index)
        .collect();
    let mut candidates: Vec<_> = scoped
        .into_iter()
        .map(|e| solstone_core_entity_matching::EntityNameCandidate {
            id: Some(e.entity_id),
            name: e
                .identity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            aka: e
                .identity
                .get("aka")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            emails: e
                .identity
                .get("emails")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
        })
        .collect();
    let guards =
        solstone_core_entity::load_journal_polite_guards(journal).map_err(|e| e.to_string())?;
    let matcher = solstone_core_entity_matching::NameMatcher::with_explicit_polite_guards(
        &candidates,
        &polite_meta,
        guards,
    );
    // A relation can't name someone hidden: the match is theirs, with no id to
    // link to.
    for index in hidden {
        candidates[index].id = None;
    }
    Ok((attached_ids, candidates, matcher))
}

pub fn apply_result(
    journal: &Path,
    output: &str,
    facet: &str,
    day: &str,
    served_ids: &BTreeSet<String>,
    shown_observation_ids: &BTreeMap<String, BTreeSet<u64>>,
) -> Result<(), String> {
    apply_result_cancellable(
        journal,
        output,
        facet,
        day,
        served_ids,
        shown_observation_ids,
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn apply_result_cancellable(
    journal: &Path,
    output: &str,
    facet: &str,
    day: &str,
    served_ids: &BTreeSet<String>,
    shown_observation_ids: &BTreeMap<String, BTreeSet<u64>>,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<(), String> {
    let _trust = solstone_core_facets::hold_facet_trust_lock(journal).map_err(|e| e.to_string())?;
    crate::writers::check_cancellation(cancellation)?;

    let mut counts = empty_counts();
    let mut error = None;
    let result = (|| -> Result<(), String> {
        let Value::Object(data) = serde_json::from_str(output)
            .map_err(|_| super::outcome_error("journal.cli.talent.outcome.observer.parse", []))?
        else {
            return Err(super::outcome_error(
                "journal.cli.talent.outcome.object",
                [],
            ));
        };
        let Some(entries) = data.get("entities").and_then(Value::as_array) else {
            return Err(super::outcome_error(
                "journal.cli.talent.outcome.observer.entities",
                [],
            ));
        };
        let (attached_ids, candidates, matcher) = attached_entities(journal, facet)?;

        let mut served_entries = Vec::new();
        for entry in entries {
            let Some(entry_obj) = entry.as_object() else {
                continue;
            };
            let operations = entry_obj.get("decisions").and_then(Value::as_array);
            let op_len = operations.map_or(0, |ops| ops.len());

            let Some(entity_id) = entry_obj.get("entity_id").and_then(Value::as_str) else {
                *counts.entry("unselected").or_default() += op_len;
                continue;
            };
            if !attached_ids.iter().any(|id| id == entity_id) {
                *counts.entry("unselected").or_default() += op_len;
                continue;
            }
            if !served_ids.contains(entity_id) {
                *counts.entry("unselected").or_default() += op_len;
                continue;
            }
            served_entries.push(entry.clone());
        }

        for entry in &served_entries {
            let Some(entry) = entry.as_object() else {
                continue;
            };
            let operations = entry.get("decisions").and_then(Value::as_array);
            let Some(operations) = operations else {
                continue;
            };
            let Some(entity_id) = entry.get("entity_id").and_then(Value::as_str) else {
                continue;
            };
            let mut clean = Vec::new();
            let mut seen = Vec::new();
            let empty_set = BTreeSet::new();
            let entity_shown = shown_observation_ids.get(entity_id).unwrap_or(&empty_set);
            let operation_context = OperationContext {
                entity_id,
                candidates: &candidates,
                matcher: &matcher,
                shown_ids: entity_shown,
            };
            for operation in operations {
                let (operation, status) =
                    clean_operation(operation, &mut seen, &operation_context)?;
                if let Some(status) = status {
                    *counts.entry(status).or_default() += 1;
                }
                if let Some(operation) = operation {
                    clean.push(operation);
                }
            }
            if clean.is_empty() {
                continue;
            }
            crate::writers::check_cancellation(cancellation)?;
            match solstone_core_facets::record_observation_ops_strict(
                journal,
                facet,
                entity_id,
                &clean,
                Some(day),
            ) {
                Ok(op_counts) => merge_counts(&mut counts, &op_counts),
                // A merged or deleted entity takes no notes; that is not an
                // error in the day's work.
                Err(solstone_core_entity::ObservationWriteError::Retired { .. }) => {
                    *counts.entry("skip").or_default() += clean.len();
                }
                Err(write_error) => {
                    error = Some(super::outcome_error(
                        "journal.cli.talent.outcome.observation.write",
                        [("error", &write_error)],
                    ));
                    *counts.entry("refused").or_default() += clean.len();
                }
            }
        }
        Ok(())
    })();
    if let Err(detail) = result {
        error = Some(detail);
    }
    crate::writers::check_cancellation(cancellation)?;
    write_outcome(
        journal,
        facet,
        day,
        &counts,
        served_ids,
        error.as_deref(),
        output,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observer_missing_suggestions_artifact_returns_stage_failed() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();
        let mut talent = PreparedTalent::new(
            "entities:entity_observer".into(),
            serde_json::json!({"day": "20260910", "facet": "work"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let context = ExecutionContext {
            journal: temp.path().to_path_buf(),
        };
        let err = build(&mut talent, &context).unwrap_err();
        match err {
            RuntimeOutcome::StageFailed(e) => {
                assert!(e.detail.contains("missing suggestions artifact: facets/work/entities/20260910_observer_suggestions.json"));
            }
            other => panic!("expected StageFailed, got {other:?}"),
        }
    }

    #[test]
    fn observer_empty_suggestions_artifact_returns_skipped_no_candidates() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();
        let entities_dir = temp.path().join("facets/work/entities");
        std::fs::create_dir_all(&entities_dir).unwrap();
        std::fs::write(
            entities_dir.join("20260910_observer_suggestions.json"),
            serde_json::json!({
                "facet": "work",
                "day": "20260910",
                "entities": []
            })
            .to_string(),
        )
        .unwrap();

        let mut talent = PreparedTalent::new(
            "entities:entity_observer".into(),
            serde_json::json!({"day": "20260910", "facet": "work"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let context = ExecutionContext {
            journal: temp.path().to_path_buf(),
        };
        let res = build(&mut talent, &context);
        match res {
            Err(RuntimeOutcome::Skipped { reason, .. }) => {
                assert_eq!(reason, "no_candidates");
            }
            other => panic!("expected Skipped with no_candidates, got {other:?}"),
        }
    }

    #[test]
    fn observer_build_formats_context_newest_first_with_suggestions() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity(
            temp.path(),
            "work",
            "Person",
            "Ada",
            "Mathematician",
        )
        .unwrap();
        solstone_core_facets::add_observation(
            temp.path(),
            "work",
            "ada",
            "First observation",
            Some("20260908"),
            None,
        )
        .unwrap();
        solstone_core_facets::add_observation(
            temp.path(),
            "work",
            "ada",
            "Second observation",
            Some("20260909"),
            None,
        )
        .unwrap();

        let entities_dir = temp.path().join("facets/work/entities");
        std::fs::create_dir_all(&entities_dir).unwrap();
        std::fs::write(
            entities_dir.join("20260910_observer_suggestions.json"),
            serde_json::json!({
                "facet": "work",
                "day": "20260910",
                "entities": [
                    {
                        "entity_id": "ada",
                        "suggestions": [
                            {"content": "New suggestion about analytical engine"}
                        ]
                    }
                ]
            })
            .to_string(),
        )
        .unwrap();

        let mut talent = PreparedTalent::new(
            "entities:entity_observer".into(),
            serde_json::json!({
                "day": "20260910",
                "facet": "work",
                "prompt": "Prompt:\n$observer_context\nEnd"
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = ExecutionContext {
            journal: temp.path().to_path_buf(),
        };
        let state = build(&mut talent, &context).unwrap();
        apply_prompt_override(&mut talent, &state).unwrap();

        let prompt = talent.config.get("prompt").and_then(Value::as_str).unwrap();
        assert!(prompt.contains("Ada"));
        assert!(prompt.contains("S1: New suggestion about analytical engine"));
        assert!(prompt.contains("#2 (2026-09-09): Second observation"));
        assert!(prompt.contains("#1 (2026-09-08): First observation"));
    }

    #[test]
    fn reconcile_packet_counts_bullet_and_header_overhead_inside_the_budget() {
        let entity = solstone_core_facets::ScopedFacetEntity {
            entity_id: "ada".to_owned(),
            entity_dir: "ada".to_owned(),
            relationship_dir: "ada".to_owned(),
            relationship: serde_json::json!({"entity_id":"ada"}),
            identity: serde_json::json!({"id":"ada","name":"Ada","type":"Person"}),
            detached: false,
            blocked: false,
        };
        let suggestions = vec![
            serde_json::json!({"content": "a".repeat(600)}),
            serde_json::json!({"content": "b".repeat(600)}),
            serde_json::json!({"content": "c".repeat(600)}),
        ];
        let before = (1..=200)
            .map(|id| {
                serde_json::json!({
                    "id": id,
                    "content": "x",
                    "observed_at": id,
                    "source_day": "20260910",
                })
                .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n");

        let (packet, shown) = render_reconcile_packet(
            std::path::Path::new("."),
            "work",
            &entity,
            &suggestions,
            Some(&before),
        )
        .expect("the observation window is filled to the exact packet budget");

        assert!(packet.chars().count() <= MAX_ENTITY_CONTEXT_CHARS);
        assert!(!shown.is_empty());
        assert!(shown.len() < 200);
    }

    #[test]
    fn observer_six_cap_order_and_unselected_count() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();
        // Create 8 entities e1..e8
        let mut entity_entries = Vec::new();
        let mut created_ids = Vec::new();
        for i in 1..=8 {
            let name = format!("entity {:02}", i);
            let res = solstone_core_facets::attach_or_reactivate_entity(
                temp.path(),
                "work",
                "Person",
                &name,
                "Role",
            )
            .unwrap();
            let id = res.relationship["entity_id"].as_str().unwrap().to_string();
            entity_entries.push(serde_json::json!({
                "entity_id": id,
                "suggestions": [{"content": format!("Suggestion for {id}")}]
            }));
            created_ids.push(id);
        }

        let entities_dir = temp.path().join("facets/work/entities");
        std::fs::create_dir_all(&entities_dir).unwrap();
        std::fs::write(
            entities_dir.join("20260910_observer_suggestions.json"),
            serde_json::json!({
                "facet": "work",
                "day": "20260910",
                "entities": entity_entries
            })
            .to_string(),
        )
        .unwrap();

        let mut talent = PreparedTalent::new(
            "entities:entity_observer".into(),
            serde_json::json!({
                "day": "20260910",
                "facet": "work",
                "prompt": "$observer_context"
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = ExecutionContext {
            journal: temp.path().to_path_buf(),
        };
        let state = build(&mut talent, &context).unwrap();
        let PrePostState::EntityObserver(ref obs_state) = state else {
            panic!("expected EntityObserver state");
        };
        // Exactly 6 entities served
        assert_eq!(obs_state.served_ids.len(), 6);
        assert!(obs_state.served_ids.contains(&created_ids[0]));
        assert!(obs_state.served_ids.contains(&created_ids[5]));
        assert!(!obs_state.served_ids.contains(&created_ids[6]));
        assert!(!obs_state.served_ids.contains(&created_ids[7]));

        // When model responds for entity 0 AND entity 6, entity 6 is counted unselected
        let output = serde_json::json!({
            "entities": [
                {
                    "entity_id": created_ids[0],
                    "decisions": [{"op": "add", "content": "Fact 1"}]
                },
                {
                    "entity_id": created_ids[6],
                    "decisions": [{"op": "add", "content": "Fact 7"}]
                }
            ]
        })
        .to_string();

        let (batches, outcome) = prepare_publication(
            temp.path(),
            &output,
            "work",
            "20260910",
            &obs_state.served_ids,
            &obs_state.shown_observation_ids,
            &talent,
        )
        .unwrap();

        assert_eq!(batches.len(), 1);
        assert_eq!(outcome["add"], 1);
        assert_eq!(outcome["unselected"], 1);
    }

    /// A batch prepared before a replaced note was saved with its new time,
    /// and still to be written, matches as one prepared today does.
    #[test]
    fn a_waiting_batch_matches_with_a_replaced_notes_old_time_or_its_new_one() {
        use solstone_core_entity::{parse_observation_content, serialize_observation_rows};
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let (ada, _) = two_people_in_work(journal);
        let zone = jiff::tz::TimeZone::UTC;
        for time in [Some(json!(1000)), Some(json!("2026-09-01")), None] {
            let mut note = json!({"id": 1, "content": "Prefers tea"});
            if let Some(time) = &time {
                note["observed_at"] = time.clone();
            }
            solstone_core_facets::write_facet_entity_observations(
                journal,
                "work",
                &ada,
                &format!("{note}\n"),
            )
            .unwrap();
            let clean = [json!({
                "op": "replace", "target_id": 1, "target_quote": "Prefers tea",
                "content": "Prefers green tea",
            })];
            let batch = solstone_core_facets::prepare_observation_batch(
                journal,
                "work",
                &ada,
                &clean,
                Some("20260910"),
            )
            .unwrap();
            let mut old = batch.clone();
            let mut line: Map<String, Value> = serde_json::from_str(batch.after.trim()).unwrap();
            match &time {
                Some(time) => line.insert("observed_at".into(), time.clone()),
                None => line.remove("observed_at"),
            };
            old.after = format!("{}\n", Value::Object(line));
            assert_ne!(old.after, batch.after, "{time:?}");
            for batch in [&batch, &old] {
                let rows = parse_observation_content(&batch.after).unwrap().full_rows;
                assert_eq!(serialize_observation_rows(&rows), batch.after, "{time:?}");
                assert!(
                    retained_batch_matches(batch, &clean, "20260910", &zone).is_some(),
                    "{time:?}: {}",
                    batch.after
                );
                let mut other = batch.clone();
                other.after = other.after.replace("green", "black");
                assert!(retained_batch_matches(&other, &clean, "20260910", &zone).is_none());
            }
        }
    }

    /// Late on the 10th in Denver is already the 11th in UTC.
    #[test]
    fn a_note_with_no_day_belongs_to_the_owners_day_when_a_batch_is_prepared() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let (ada, _) = two_people_in_work(journal);
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"timezone":"America/Denver"}}"#,
        )
        .unwrap();
        let at: jiff::Timestamp = "2026-09-11T04:00:00Z".parse().unwrap();
        let note = json!({
            "id": 1, "content": "Prefers tea", "observed_at": at.as_millisecond(),
        });
        solstone_core_facets::write_facet_entity_observations(
            journal,
            "work",
            &ada,
            &format!("{note}\n"),
        )
        .unwrap();
        let clean = [json!({
            "op": "replace", "target_id": 1, "target_quote": "Prefers tea",
            "content": "Prefers green tea",
        })];
        let batch = solstone_core_facets::prepare_observation_batch(
            journal,
            "work",
            &ada,
            &clean,
            Some("20260910"),
        )
        .unwrap();
        assert_eq!((batch.counts.replace, batch.counts.add), (1, 0));
        let zone = solstone_core_journal_config::owner_zone(journal);
        assert!(retained_batch_matches(&batch, &clean, "20260910", &zone).is_some());
    }

    #[test]
    fn observer_refuses_target_id_not_in_shown_ids() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity(
            temp.path(),
            "work",
            "Person",
            "Ada",
            "Role",
        )
        .unwrap();
        solstone_core_facets::add_observation(
            temp.path(),
            "work",
            "ada",
            "Existing live fact",
            Some("20260908"),
            None,
        )
        .unwrap();

        let mut served_ids = BTreeSet::new();
        served_ids.insert("ada".to_string());
        let mut shown_observation_ids = BTreeMap::new();
        // Suppose shown_observation_ids has id 1, but model attempts to target id 99 (not shown)
        shown_observation_ids.insert("ada".to_string(), BTreeSet::from([1]));

        let output = serde_json::json!({
            "entities": [
                {
                    "entity_id": "ada",
                    "decisions": [
                        {
                            "op": "replace",
                            "target_id": 99,
                            "target_quote": "Existing live fact",
                            "content": "Replaced fact"
                        }
                    ]
                }
            ]
        })
        .to_string();

        let talent = PreparedTalent::new(
            "entities:entity_observer".into(),
            serde_json::json!({
                "day": "20260910",
                "facet": "work"
            })
            .as_object()
            .unwrap()
            .clone(),
        );

        let (batches, outcome) = prepare_publication(
            temp.path(),
            &output,
            "work",
            "20260910",
            &served_ids,
            &shown_observation_ids,
            &talent,
        )
        .unwrap();

        assert_eq!(batches.len(), 1);
        assert_eq!(outcome["refused"], 1);
        assert_eq!(outcome["replace"], 0);
    }

    #[test]
    fn notes_for_a_deleted_entity_are_skipped_without_an_error() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity(
            temp.path(),
            "work",
            "Person",
            "Ada",
            "Role",
        )
        .unwrap();
        solstone_core_entity::record_deleted_entity(temp.path(), "ada", "ada").unwrap();
        solstone_core_facets::delete_journal_entity(temp.path(), "ada").unwrap();
        let served_ids = BTreeSet::from(["ada".to_string()]);
        let output = serde_json::json!({
            "entities": [{"entity_id": "ada", "decisions": [{"op": "add", "content": "A new fact"}]}]
        })
        .to_string();
        apply_result(
            temp.path(),
            &output,
            "work",
            "20260910",
            &served_ids,
            &BTreeMap::new(),
        )
        .unwrap();
        let outcome: Value = serde_json::from_str(
            &std::fs::read_to_string(
                temp.path()
                    .join("facets/work/entities/20260910_observer_outcome.json"),
            )
            .unwrap(),
        )
        .unwrap();
        // A deleted entity is no longer attached, so its notes are passed over
        // before any write, and that is not an error.
        assert!(outcome["error"].is_null(), "{outcome}");
        assert_eq!(outcome["refused"], 0);
        assert_eq!(outcome["unselected"], 1);
        assert!(!temp.path().join("facets/work/entities/ada").exists());
    }

    fn two_people_in_work(journal: &Path) -> (String, String) {
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        let ids = ["Ada", "Bea"].map(|name| {
            solstone_core_facets::attach_or_reactivate_entity(
                journal, "work", "Person", name, "Role",
            )
            .unwrap()
            .relationship["entity_id"]
                .as_str()
                .unwrap()
                .to_owned()
        });
        let [ada, bea] = ids;
        (ada, bea)
    }

    fn notes_for(ids: &[&str]) -> String {
        let entities = ids
            .iter()
            .map(|id| serde_json::json!({"entity_id": id, "decisions": [{"op": "add", "content": format!("A fact about {id}")}]}))
            .collect::<Vec<_>>();
        serde_json::json!({ "entities": entities }).to_string()
    }

    fn daily_publication(
        journal: &Path,
        served: &[&str],
    ) -> Result<(Vec<solstone_core_facets::PreparedObservationBatch>, Value), String> {
        let served_ids = served.iter().map(|id| (*id).to_owned()).collect();
        let talent = PreparedTalent::new(
            "entities:entity_observer".into(),
            serde_json::json!({"day": "20260910", "facet": "work"})
                .as_object()
                .unwrap()
                .clone(),
        );
        prepare_publication(
            journal,
            &notes_for(served),
            "work",
            "20260910",
            &served_ids,
            &BTreeMap::new(),
            &talent,
        )
        .map_err(|detail| detail.to_string())
    }

    #[test]
    fn a_daily_save_passes_over_an_entity_detached_since_it_was_offered() {
        let temp = tempfile::tempdir().unwrap();
        let (ada, bea) = two_people_in_work(temp.path());
        solstone_core_facets::detach_facet_entity(temp.path(), "work", &bea).unwrap();

        let (batches, outcome) = daily_publication(temp.path(), &[&ada, &bea]).unwrap();

        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].entity_id, ada);
        assert_eq!(outcome["unselected"], 1);
        assert_eq!(outcome["refused"], 0);
    }

    #[test]
    fn a_daily_save_passes_over_an_entity_hidden_since_it_was_offered() {
        let temp = tempfile::tempdir().unwrap();
        let (ada, bea) = two_people_in_work(temp.path());
        solstone_core_facets::block_journal_entity(temp.path(), &bea).unwrap();

        let (batches, outcome) = daily_publication(temp.path(), &[&ada, &bea]).unwrap();

        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].entity_id, ada);
        assert_eq!(outcome["unselected"], 1);
    }

    #[test]
    fn observer_offers_only_attached_visible_entities() {
        let temp = tempfile::tempdir().unwrap();
        let (ada, bea) = two_people_in_work(temp.path());
        let cy = solstone_core_facets::attach_or_reactivate_entity(
            temp.path(),
            "work",
            "Person",
            "Cy",
            "Role",
        )
        .unwrap()
        .relationship["entity_id"]
            .as_str()
            .unwrap()
            .to_owned();
        solstone_core_facets::detach_facet_entity(temp.path(), "work", &bea).unwrap();
        solstone_core_facets::block_journal_entity(temp.path(), &cy).unwrap();
        let suggested = [&ada, &bea, &cy].map(|id| {
            serde_json::json!({
                "entity_id": id,
                "suggestions": [{"content": format!("Suggestion for {id}")}]
            })
        });
        let entities_dir = temp.path().join("facets/work/entities");
        std::fs::create_dir_all(&entities_dir).unwrap();
        std::fs::write(
            entities_dir.join("20260910_observer_suggestions.json"),
            serde_json::json!({"facet": "work", "day": "20260910", "entities": suggested})
                .to_string(),
        )
        .unwrap();
        let mut talent = PreparedTalent::new(
            "entities:entity_observer".into(),
            serde_json::json!({"day": "20260910", "facet": "work", "prompt": "$observer_context"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let context = ExecutionContext {
            journal: temp.path().to_path_buf(),
        };

        let state = build(&mut talent, &context).unwrap();
        let PrePostState::EntityObserver(ref obs_state) = state else {
            panic!("expected EntityObserver state");
        };

        assert_eq!(obs_state.served_ids, BTreeSet::from([ada]));
    }

    #[test]
    fn observer_ignores_legacy_operations_key() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity(
            temp.path(),
            "work",
            "Person",
            "Ada",
            "Role",
        )
        .unwrap();

        let mut served_ids = BTreeSet::new();
        served_ids.insert("ada".to_string());
        let shown_observation_ids = BTreeMap::new();

        let output = serde_json::json!({
            "entities": [
                {
                    "entity_id": "ada",
                    "operations": [
                        {
                            "op": "add",
                            "content": "Fact with operations key"
                        }
                    ]
                }
            ]
        })
        .to_string();

        let talent = PreparedTalent::new(
            "entities:entity_observer".into(),
            serde_json::json!({
                "day": "20260910",
                "facet": "work"
            })
            .as_object()
            .unwrap()
            .clone(),
        );

        let (batches, outcome) = prepare_publication(
            temp.path(),
            &output,
            "work",
            "20260910",
            &served_ids,
            &shown_observation_ids,
            &talent,
        )
        .unwrap();

        assert_eq!(batches.len(), 1);
        assert_eq!(outcome["add"], 0);
        assert_eq!(outcome["refused"], 0);
    }

    #[test]
    fn observer_blocks_polite_match_for_non_person_relations_and_cross_facet_title_conflicts() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root, "home", "Home", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity(
            root, "work", "Person", "Ada", "Engineer",
        )
        .unwrap();
        solstone_core_facets::attach_or_reactivate_entity(
            root,
            "work",
            "Person",
            "鈴木さん",
            "Colleague",
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root,
            "yamada_bucho",
            &serde_json::json!({"id":"yamada_bucho","name":"山田","aka":["山田部長"],"type":"Person"}),
            None,
        )
        .unwrap();
        solstone_core_facets::save_facet_entity_link(
            root,
            "work",
            "yamada_bucho",
            "yamada_bucho",
            &serde_json::Map::new(),
        )
        .unwrap();
        // Conflicting colleague lives only in `home`, not in `work`.
        solstone_core_entity::save_entity_identity(
            root,
            "yamada_kacho",
            &serde_json::json!({"id":"yamada_kacho","name":"山田課長","type":"Person"}),
            None,
        )
        .unwrap();
        solstone_core_facets::save_facet_entity_link(
            root,
            "home",
            "yamada_kacho",
            "yamada_kacho",
            &serde_json::Map::new(),
        )
        .unwrap();

        let (_, candidates, matcher) = attached_entities(root, "work").unwrap();
        let shown = BTreeSet::new();
        let ctx = OperationContext {
            entity_id: "ada",
            candidates: &candidates,
            matcher: &matcher,
            shown_ids: &shown,
        };

        // Non-Person relation kinds (`works-at`, `uses`, `created`) must NOT match
        // saved Person("鈴木さん") via Layer A polite stripping.
        for kind in ["works-at", "uses", "created"] {
            let rel = serde_json::json!({"kind": kind, "target_name": "鈴木", "note": "org"});
            let (cleaned, status) = clean_relation(Some(&rel), "add", &ctx).unwrap();
            assert_eq!(status, Some("relation_unresolved"), "kind={kind}");
            assert_eq!(
                cleaned.unwrap()["target_entity_id"],
                Value::Null,
                "kind={kind} must not resolve onto Person(鈴木さん)"
            );
        }
        // Person relation (`knows`) still matches Person("鈴木さん") cleanly.
        let knows = serde_json::json!({"kind": "knows", "target_name": "鈴木", "note": "teammate"});
        let (cleaned, status) = clean_relation(Some(&knows), "add", &ctx).unwrap();
        assert_eq!(status, None);
        assert!(
            cleaned.unwrap()["target_entity_id"].as_str().is_some(),
            "knows should resolve onto saved Person(鈴木さん)"
        );

        // Cross-facet conflicting title (山田部長 in work + 山田課長 in home) must
        // refuse polite resolution of "山田さん" even on `knows`.
        let conflict =
            serde_json::json!({"kind": "knows", "target_name": "山田さん", "note": "ambiguous"});
        let (cleaned, status) = clean_relation(Some(&conflict), "add", &ctx).unwrap();
        assert_eq!(status, Some("relation_unresolved"));
        assert_eq!(cleaned.unwrap()["target_entity_id"], Value::Null);

        // Linked *blocked* colleague (`김민수 과장`) beside live linked principal
        // (`김민수`) must NOT pollute `other_person_guard_bases`, so `김민수님`
        // still resolves onto `kim_owner`.
        solstone_core_entity::save_entity_identity(
            root,
            "kim_owner",
            &serde_json::json!({"id":"kim_owner","name":"김민수","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        solstone_core_facets::save_facet_entity_link(
            root,
            "work",
            "kim_owner",
            "kim_owner",
            &serde_json::Map::new(),
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root,
            "kim_blocked_mgr",
            &serde_json::json!({"id":"kim_blocked_mgr","name":"김민수 과장","type":"Person","blocked":true}),
            None,
        )
        .unwrap();
        solstone_core_facets::save_facet_entity_link(
            root,
            "work",
            "kim_blocked_mgr",
            "kim_blocked_mgr",
            &serde_json::Map::new(),
        )
        .unwrap();
        let (_, candidates2, matcher2) = attached_entities(root, "work").unwrap();
        let ctx2 = OperationContext {
            entity_id: "ada",
            candidates: &candidates2,
            matcher: &matcher2,
            shown_ids: &shown,
        };
        let owner_rel =
            serde_json::json!({"kind": "knows", "target_name": "김민수님", "note": "owner"});
        let (cleaned, status) = clean_relation(Some(&owner_rel), "add", &ctx2).unwrap();
        assert_eq!(status, None);
        assert_eq!(
            cleaned.unwrap()["target_entity_id"],
            serde_json::json!("kim_owner"),
            "linked blocked colleague must not break polite matching for live principal"
        );
    }

    /// Everyone suggested today has since been taken out of the facet or hidden, so
    /// there is nobody to ask about and the model is not started.
    #[test]
    fn suggestions_only_about_people_no_longer_here_ask_nothing() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        for (id, identity, link) in [
            (
                "gone",
                serde_json::json!({}),
                serde_json::json!({"detached": true}),
            ),
            (
                "hidden",
                serde_json::json!({"blocked": true}),
                serde_json::json!({}),
            ),
        ] {
            link_person(root, id, identity, link);
        }
        let suggested = |ids: &[&str]| {
            std::fs::write(
                root.join("facets/work/entities/20260910_observer_suggestions.json"),
                serde_json::json!({"facet": "work", "day": "20260910", "entities": ids.iter()
                    .map(|id| serde_json::json!({"entity_id": id, "suggestions": [{"content": "Likes tea"}]}))
                    .collect::<Vec<_>>()})
                .to_string(),
            )
            .unwrap();
        };
        let built = || {
            let mut talent = PreparedTalent::new(
                "entities:entity_observer".into(),
                serde_json::json!({"day": "20260910", "facet": "work", "prompt": "$observer_context"})
                    .as_object()
                    .unwrap()
                    .clone(),
            );
            let context = ExecutionContext {
                journal: root.to_path_buf(),
            };
            build(&mut talent, &context).map(|_| ())
        };
        suggested(&["gone", "hidden"]);
        match built() {
            Err(RuntimeOutcome::Skipped { reason, .. }) => assert_eq!(reason, "no_candidates"),
            other => panic!("nobody is left to ask about: {other:?}"),
        }
        link_person(root, "here", serde_json::json!({}), serde_json::json!({}));
        suggested(&["gone", "hidden", "here"]);
        built().unwrap();
    }

    /// Link the person `Zed <id>` to `work`.
    fn link_person(root: &Path, id: &str, identity: Value, link: Value) {
        let mut value =
            serde_json::json!({"id": id, "name": format!("Zed {id}"), "type": "Person"});
        value
            .as_object_mut()
            .unwrap()
            .extend(identity.as_object().unwrap().clone());
        solstone_core_entity::save_entity_identity(root, id, &value, None).unwrap();
        solstone_core_facets::save_facet_entity_link(
            root,
            "work",
            id,
            id,
            link.as_object().unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn a_relation_never_links_someone_the_owner_hid_or_a_namesake_in_their_place() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        link_person(root, "ada", serde_json::json!({}), serde_json::json!({}));
        link_person(root, "open", serde_json::json!({}), serde_json::json!({}));
        link_person(
            root,
            "left",
            serde_json::json!({}),
            serde_json::json!({"detached": true}),
        );
        link_person(
            root,
            "blocked",
            serde_json::json!({"blocked": true}),
            serde_json::json!({}),
        );
        link_person(root, "named", serde_json::json!({}), serde_json::json!({}));
        let hides = root.join("facets/work/hidden-names.json");
        std::fs::write(
            &hides,
            r#"{"names": [{"name": "Zed named", "hidden_at": "2026-01-01T00:00:00Z"}]}"#,
        )
        .unwrap();
        let linked = |name: &str| {
            let (_, candidates, matcher) = attached_entities(root, "work").unwrap();
            let shown = BTreeSet::new();
            let context = OperationContext {
                entity_id: "ada",
                candidates: &candidates,
                matcher: &matcher,
                shown_ids: &shown,
            };
            let relation = serde_json::json!({"kind": "knows", "target_name": name, "note": "met"});
            let (cleaned, _) = clean_relation(Some(&relation), "add", &context).unwrap();
            cleaned.unwrap()["target_entity_id"].clone()
        };
        assert_eq!(linked("Zed open"), "open");
        // Taken out of this facet is not hidden: the relation still says who.
        assert_eq!(linked("Zed left"), "left");
        assert_eq!(linked("Zed blocked"), Value::Null);
        assert_eq!(linked("Zed named"), Value::Null);
        // Nobody is linked while what the owner hid can't be read.
        std::fs::write(&hides, "{not json").unwrap();
        assert_eq!(linked("Zed open"), Value::Null);
    }
}
