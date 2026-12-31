// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Entity-suggest hook: gathers detection summaries and source evidence to generate candidate observations.

use solstone_core_cli_copy::MessageDetail;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_format::content::ConsumedOriginal;

use crate::contract::{CommitPlan, GateDecision, ParsedOutput, PrePostState};
use crate::writers::WriteIntent;
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, apply_template_vars, stage_error,
};

pub const MAX_ACTIVE_ENTITIES: usize = 6;
pub const MAX_SUGGESTIONS_PER_ENTITY: usize = 10;
pub const MAX_ENTITIES_PER_FACET: usize = 20;
pub const MAX_SUMMARY_CHARS: usize = 1200;
pub const MAX_SOURCE_SEGMENTS: usize = 3;
pub const MAX_SEGMENT_CONTEXT_CHARS: usize = 800;
pub const MAX_ENTITY_CONTEXT_CHARS: usize = 3800;
pub const MAX_SUGGEST_CONTEXT_CHARS: usize = 24000;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SuggestState {
    pub context: Option<String>,
    pub served_ids: BTreeSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestionItem {
    pub content: String,
    pub reasoning: Option<String>,
    pub relation: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySuggestions {
    pub entity_id: String,
    pub suggestions: Vec<SuggestionItem>,
}

pub fn gate(
    talent: &PreparedTalent,
    _context: &ExecutionContext,
) -> Result<GateDecision, StageError> {
    if talent.config.get("day").and_then(Value::as_str).is_none() {
        return Ok(GateDecision::Skip("no_day".to_owned()));
    }
    if talent.config.get("facet").and_then(Value::as_str).is_none() {
        return Ok(GateDecision::Skip("no_facet".to_owned()));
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
                "entities:entity_suggest",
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
                "entities:entity_suggest",
                talent,
                solstone_core_cli_copy::render_for(
                    talent.stage_locale(),
                    "journal.cli.talent.hook.facet.missing",
                    &[],
                ),
            ))
        })?;

    let assembly = assemble_suggest_context_in(talent.stage_locale(), &context.journal, facet, day)
        .map_err(|e| {
            RuntimeOutcome::StageFailed(stage_error("build", "entities:entity_suggest", talent, e))
        })?;
    let memory_sources = serde_json::to_value(&assembly.memory_sources).map_err(|error| {
        RuntimeOutcome::StageFailed(stage_error(
            "build",
            "entities:entity_suggest",
            talent,
            error.to_string(),
        ))
    })?;
    talent
        .config
        .insert("_memory_sources".to_owned(), memory_sources);

    Ok(PrePostState::EntitySuggest(SuggestState {
        context: Some(assembly.context),
        served_ids: assembly.served_ids,
    }))
}

pub fn apply_prompt_override(
    talent: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::EntitySuggest(state) = state else {
        return Err(stage_error(
            "override",
            "entities:entity_suggest",
            talent,
            "expected entity suggest state",
        ));
    };
    if let Some(context) = &state.context {
        apply_template_vars(
            &mut talent.config,
            &Map::from_iter([("suggest_context".to_owned(), Value::String(context.clone()))]),
        );
    }
    Ok(())
}

pub fn parse(
    output: &str,
    talent: &PreparedTalent,
    _state: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    let data: Value = serde_json::from_str(output).map_err(|error| {
        stage_error(
            "parse",
            "entities:entity_suggest",
            talent,
            MessageDetail::message("journal.cli.talent.daily.parse.output", [("error", &error)]),
        )
    })?;
    let cleaned = clean_suggestions_output(&data, talent)?;
    Ok(ParsedOutput::Text(cleaned))
}

fn clean_suggestions_output(data: &Value, talent: &PreparedTalent) -> Result<String, StageError> {
    let facet = talent
        .config
        .get("facet")
        .and_then(Value::as_str)
        .unwrap_or("");
    let day = talent
        .config
        .get("day")
        .and_then(Value::as_str)
        .unwrap_or("");
    let Some(entities_arr) = data.get("entities").and_then(Value::as_array) else {
        return Err(stage_error(
            "parse",
            "entities:entity_suggest",
            talent,
            MessageDetail::message("journal.cli.talent.daily.parse.entities", []),
        ));
    };
    let mut cleaned_entities = Vec::new();
    for entity_val in entities_arr.iter().take(MAX_ENTITIES_PER_FACET) {
        let Some(entity_obj) = entity_val.as_object() else {
            continue;
        };
        let Some(entity_id) = entity_obj.get("entity_id").and_then(Value::as_str) else {
            continue;
        };
        let suggestions_arr = entity_obj.get("suggestions").and_then(Value::as_array);
        let mut cleaned_suggestions = Vec::new();
        if let Some(suggs) = suggestions_arr {
            for s in suggs.iter().take(MAX_SUGGESTIONS_PER_ENTITY) {
                if let Some(content) = s
                    .get("content")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                {
                    let mut item = Map::new();
                    item.insert("content".into(), Value::String(content.to_string()));
                    if let Some(rel) = s.get("relation").filter(|v| !v.is_null()) {
                        item.insert("relation".into(), rel.clone());
                    }
                    cleaned_suggestions.push(Value::Object(item));
                }
            }
        }
        cleaned_entities.push(serde_json::json!({
            "entity_id": entity_id,
            "suggestions": cleaned_suggestions
        }));
    }
    let result = serde_json::json!({
        "facet": facet,
        "day": day,
        "entities": cleaned_entities
    });
    Ok(serde_json::to_string_pretty(&result).unwrap_or_else(|_| result.to_string()))
}

pub fn commit(
    parsed: ParsedOutput,
    talent: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let ParsedOutput::Text(output) = parsed else {
        return Err(stage_error(
            "commit",
            "entities:entity_suggest",
            talent,
            MessageDetail::message("journal.cli.talent.daily.commit.text", []),
        ));
    };
    let PrePostState::EntitySuggest(_state) = state else {
        return Err(stage_error(
            "commit",
            "entities:entity_suggest",
            talent,
            MessageDetail::message("journal.cli.talent.daily.commit.suggest", []),
        ));
    };
    let facet = talent
        .config
        .get("facet")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            stage_error(
                "commit",
                "entities:entity_suggest",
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
                "entities:entity_suggest",
                talent,
                MessageDetail::message("journal.cli.talent.hook.day.missing", []),
            )
        })?;

    Ok(CommitPlan::Write(WriteIntent::EntitySuggest {
        output,
        facet: facet.to_owned(),
        day: day.to_owned(),
    }))
}

pub fn unavailable_before_generate(state: &PrePostState) -> Option<&'static str> {
    match state {
        PrePostState::EntitySuggest(suggest) if suggest.served_ids.is_empty() => {
            Some("no_candidates")
        }
        _ => None,
    }
}

pub fn unavailable_commit(
    reason: &str,
    talent: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    if reason != "no_candidates" {
        return Err(stage_error(
            "commit",
            "entities:entity_suggest",
            talent,
            format!("unexpected unavailable reason: {reason}"),
        ));
    }
    let empty_payload = serde_json::json!({ "entities": [] });
    let rendered = parse(&empty_payload.to_string(), talent, state)?;
    commit(rendered, talent, state)
}

struct SuggestContextAssembly {
    context: String,
    served_ids: BTreeSet<String>,
    memory_sources: Vec<ConsumedOriginal>,
}

fn assemble_suggest_context_in(
    locale: &str,
    journal: &Path,
    facet: &str,
    day: &str,
) -> Result<SuggestContextAssembly, String> {
    let detected = solstone_core_facets::read_detected_entities(journal, facet, day)
        .map_err(|e| e.to_string())?;
    let scoped = solstone_core_facets::list_scoped_facet_entities(journal, facet, true, true)
        .map_err(|e| e.to_string())?;

    let candidates = scoped
        .iter()
        .map(
            |entity| solstone_core_entity_matching::EntityNameCandidate {
                id: Some(entity.entity_id.clone()),
                name: entity
                    .identity
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                aka: entity
                    .identity
                    .get("aka")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
                emails: entity
                    .identity
                    .get("emails")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            },
        )
        .collect::<Vec<_>>();

    let meta = scoped
        .iter()
        .map(|entity| {
            solstone_core_entity_matching::PoliteCandidateMeta::typed(
                entity.identity.get("type").and_then(Value::as_str),
                entity.identity.get("is_principal").and_then(Value::as_bool) == Some(true),
            )
        })
        .collect::<Vec<_>>();
    let polite_guards =
        solstone_core_entity::load_journal_polite_guards(journal).map_err(|e| e.to_string())?;
    let matcher = solstone_core_entity_matching::NameMatcher::with_explicit_polite_guards(
        &candidates,
        &meta,
        polite_guards,
    );

    let linkable = super::Linkable::in_facet(journal, facet);
    let mut active =
        BTreeMap::<String, (solstone_core_facets::ScopedFacetEntity, Vec<Value>)>::new();
    for row in detected {
        let name = row.get("name").and_then(Value::as_str).unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let asked =
            solstone_core_entity_matching::NameOf::typed(row.get("type").and_then(Value::as_str));
        if let solstone_core_entity_matching::EntityNameMatchOutcome::Matched {
            candidate_index,
            ..
        } = matcher.find_detailed_for(name, 90.0, asked)
        {
            // The match is theirs, so the row is nobody else's either.
            let entity = &scoped[candidate_index];
            if entity.detached || !linkable.saved(&entity.entity_id, &entity.identity) {
                continue;
            }
            active
                .entry(entity.entity_id.clone())
                .or_insert_with(|| (entity.clone(), Vec::new()))
                .1
                .push(row);
        }
    }

    if active.is_empty() {
        return Ok(SuggestContextAssembly {
            context: "No active entities found in today's content.".to_owned(),
            served_ids: BTreeSet::new(),
            memory_sources: Vec::new(),
        });
    }

    let selected = active
        .into_values()
        .take(MAX_ACTIVE_ENTITIES)
        .collect::<Vec<_>>();

    let mut sections = Vec::with_capacity(selected.len());
    let mut served_ids = BTreeSet::new();
    let mut memory_sources = Vec::new();

    for (entity, rows) in &selected {
        let (packet, packet_sources) =
            render_suggest_entity_packet_in(locale, journal, facet, day, entity, rows)?;
        for source in packet_sources {
            if !memory_sources.contains(&source) {
                memory_sources.push(source);
            }
        }
        served_ids.insert(entity.entity_id.clone());
        sections.push(packet);
    }

    let header = [
        "# Entity Suggest Context".to_owned(),
        String::new(),
        format!("## Facet: {facet}"),
        format!("## Day: {day}"),
        format!("## Active Entities: {}", sections.len()),
        String::new(),
        "### Entities".to_owned(),
        String::new(),
    ];
    let mut context = header.join("\n");
    context.push_str(&sections.join("\n\n---\n\n"));

    let context_chars = context.chars().count();
    if context_chars > MAX_SUGGEST_CONTEXT_CHARS {
        return Err(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.hook.suggest.size",
            [
                ("count", &(context_chars)),
                ("maximum", &(MAX_SUGGEST_CONTEXT_CHARS)),
            ],
        ));
    }

    Ok(SuggestContextAssembly {
        context,
        served_ids,
        memory_sources,
    })
}

#[cfg(test)]
fn render_suggest_entity_packet(
    journal: &Path,
    _facet: &str,
    day: &str,
    entity: &solstone_core_facets::ScopedFacetEntity,
    detected_rows: &[Value],
) -> Result<(String, Vec<ConsumedOriginal>), String> {
    render_suggest_entity_packet_in(
        solstone_core_cli_copy::ENGLISH,
        journal,
        _facet,
        day,
        entity,
        detected_rows,
    )
}

fn render_suggest_entity_packet_in(
    locale: &str,
    journal: &Path,
    _facet: &str,
    day: &str,
    entity: &solstone_core_facets::ScopedFacetEntity,
    detected_rows: &[Value],
) -> Result<(String, Vec<ConsumedOriginal>), String> {
    let name = entity
        .identity
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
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

    // Detection summaries up to MAX_SUMMARY_CHARS (1200)
    let mut all_summaries = Vec::new();
    for row in detected_rows {
        if let Some(summary) = row
            .get("description")
            .or_else(|| row.get("summary"))
            .and_then(Value::as_str)
        {
            let trimmed = summary.trim();
            if !trimmed.is_empty() {
                all_summaries.push(trimmed);
            }
        }
    }

    let total_summary_chars: usize = all_summaries.iter().map(|s| s.chars().count()).sum();
    let mut rendered_summaries = Vec::new();
    let mut accumulated_chars = 0usize;

    for summary in &all_summaries {
        let count = summary.chars().count();
        if accumulated_chars + count <= MAX_SUMMARY_CHARS {
            rendered_summaries.push(*summary);
            accumulated_chars += count;
        } else {
            break;
        }
    }

    parts.push(String::new());
    parts.push("Detection summaries:".to_owned());
    if rendered_summaries.is_empty() {
        parts.push("  (none)".to_owned());
    } else {
        for summary in &rendered_summaries {
            parts.push(format!("- {summary}"));
        }
        if total_summary_chars > MAX_SUMMARY_CHARS {
            parts.push(format!(
                "  (showing {} of {} summaries)",
                rendered_summaries.len(),
                all_summaries.len()
            ));
        }
    }

    // Evidence from day segments
    parts.push(String::new());
    parts.push("Source evidence:".to_owned());

    let mut segment_labels = Vec::new();
    let mut seen_labels = BTreeSet::new();
    for row in detected_rows {
        if let Some(Value::Array(segments)) = row.get("segments") {
            for seg in segments {
                if let Some(label) = seg.as_str().filter(|l| !l.trim().is_empty()) {
                    let label = label.to_owned();
                    if seen_labels.insert(label.clone()) {
                        segment_labels.push(label);
                    }
                }
            }
        }
    }

    let mut source_excerpts = Vec::new();
    let mut memory_sources = Vec::new();
    for label in segment_labels {
        if source_excerpts.len() >= MAX_SOURCE_SEGMENTS {
            break;
        }
        if let Some((text, sources)) = load_segment_text_in(locale, journal, day, &label)? {
            for source in sources {
                if !memory_sources.contains(&source) {
                    memory_sources.push(source);
                }
            }
            source_excerpts.push((label, text));
        }
    }
    if source_excerpts.is_empty() {
        parts.push("  (no source excerpts available)".to_owned());
    } else {
        let prefixes = source_excerpts
            .iter()
            .map(|(label, _)| format!("- [source {label}]: "))
            .collect::<Vec<_>>();
        let fixed_chars = joined_chars(&parts)
            + prefixes.len()
            + prefixes
                .iter()
                .map(|prefix| prefix.chars().count())
                .sum::<usize>();
        if fixed_chars > MAX_ENTITY_CONTEXT_CHARS {
            return Err(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.talent.hook.entity.minimum",
                [
                    ("entity", &(entity.entity_id)),
                    ("count", &(fixed_chars)),
                    ("maximum", &(MAX_ENTITY_CONTEXT_CHARS)),
                ],
            ));
        }
        let mut remaining = MAX_ENTITY_CONTEXT_CHARS - fixed_chars;
        for (index, ((_, text), prefix)) in source_excerpts.iter().zip(prefixes).enumerate() {
            let sources_left = source_excerpts.len() - index;
            let fair_share = remaining / sources_left;
            let take = text
                .chars()
                .count()
                .min(MAX_SEGMENT_CONTEXT_CHARS)
                .min(fair_share);
            let truncated: String = text.chars().take(take).collect();
            parts.push(format!("{prefix}{truncated}"));
            remaining -= take;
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

    Ok((rendered, memory_sources))
}

fn joined_chars(parts: &[String]) -> usize {
    parts.iter().map(|part| part.chars().count()).sum::<usize>() + parts.len().saturating_sub(1)
}

fn load_segment_text_in(
    locale: &str,
    journal: &Path,
    day: &str,
    label: &str,
) -> Result<Option<(String, Vec<ConsumedOriginal>)>, String> {
    let parts = label.split('/').collect::<Vec<_>>();
    let (seg_day, stream, seg_key) = match parts.as_slice() {
        [seg_day, seg] => (*seg_day, solstone_core_journal_io::DEFAULT_STREAM, *seg),
        [seg_day, stream, seg] if !stream.is_empty() => (*seg_day, *stream, *seg),
        _ => return Ok(None),
    };
    if seg_day != day {
        return Ok(None);
    }
    let source_config = Map::from_iter([
        ("transcripts".to_owned(), Value::Bool(true)),
        ("percepts".to_owned(), Value::Bool(true)),
        ("talents".to_owned(), Value::Bool(false)),
    ]);
    let (source, counts, memory) = crate::transcript::load_segment_transcript(
        journal,
        day,
        seg_key,
        Some(stream),
        &source_config,
    );
    if memory.unread {
        return Err(crate::transcript::unreadable(Some(locale)));
    }
    if memory.incomplete {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.talent.prepare.memory.incomplete",
            &[],
        ));
    }
    if counts.total() == 0 {
        Ok(None)
    } else {
        Ok(Some((source, memory.sources)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggest_gate_proceeds_with_day_and_facet() {
        let talent = PreparedTalent::new(
            "entities:entity_suggest".into(),
            serde_json::json!({"day": "20260910", "facet": "work"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let context = ExecutionContext {
            journal: std::path::PathBuf::from("/tmp/nonexistent"),
        };
        assert_eq!(gate(&talent, &context).unwrap(), GateDecision::Proceed);
    }

    #[test]
    fn suggest_build_no_active_entities_returns_empty_context() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();
        let mut talent = PreparedTalent::new(
            "entities:entity_suggest".into(),
            serde_json::json!({"day": "20260910", "facet": "work"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let context = ExecutionContext {
            journal: temp.path().to_path_buf(),
        };
        let state = build(&mut talent, &context).unwrap();
        let PrePostState::EntitySuggest(state) = state else {
            panic!("expected EntitySuggest state");
        };
        assert!(state.served_ids.is_empty());
        assert!(state.context.unwrap().contains("No active entities"));
    }

    #[test]
    fn suggest_build_and_override_with_active_entity() {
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
        solstone_core_facets::save_detected_entity(
            temp.path(),
            "work",
            "20260910",
            "Person",
            "Ada",
            "Worked on the analytical engine notes",
        )
        .unwrap();

        let mut talent = PreparedTalent::new(
            "entities:entity_suggest".into(),
            serde_json::json!({
                "day": "20260910",
                "facet": "work",
                "prompt": "Context:\n$suggest_context\nEnd"
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = ExecutionContext {
            journal: temp.path().to_path_buf(),
        };
        let state = build(&mut talent, &context).unwrap();
        let PrePostState::EntitySuggest(ref sugg_state) = state else {
            panic!("expected EntitySuggest state");
        };
        assert!(sugg_state.served_ids.contains("ada"));

        apply_prompt_override(&mut talent, &state).unwrap();
        let prompt = talent.config.get("prompt").and_then(Value::as_str).unwrap();
        assert!(prompt.contains("Ada"));
        assert!(prompt.contains("Worked on the analytical engine notes"));
    }

    #[test]
    fn suggest_summary_char_truncation() {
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
        solstone_core_facets::save_detected_entity(
            temp.path(),
            "work",
            "20260910",
            "Person",
            "Ada",
            &format!("Detailed detection summary block which contains quite a lot of text repeating words to fill up characters: {}", "x".repeat(1500)),
        )
        .unwrap();

        let mut talent = PreparedTalent::new(
            "entities:entity_suggest".into(),
            serde_json::json!({
                "day": "20260910",
                "facet": "work",
                "prompt": "$suggest_context"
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
        assert!(prompt.contains("Detection summaries:"));
    }

    #[test]
    fn suggest_packet_shares_the_remaining_budget_across_full_source_evidence() {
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
        let day = "20260910";
        let labels = ["090000_300", "090500_300", "091000_300"];
        for (label, fill) in labels.iter().zip(['x', 'y', 'z']) {
            let segment = temp.path().join("chronicle").join(day).join(label);
            std::fs::create_dir_all(&segment).unwrap();
            std::fs::write(segment.join("imported.md"), fill.to_string().repeat(1_000)).unwrap();
        }
        let entity =
            solstone_core_facets::list_scoped_facet_entities(temp.path(), "work", true, true)
                .unwrap()
                .remove(0);
        let detected = vec![
            serde_json::json!({
                "description": "s".repeat(600),
                "segments": labels.map(|label| format!("{day}/{label}")),
            }),
            serde_json::json!({"description": "t".repeat(600)}),
        ];

        let (packet, _) =
            render_suggest_entity_packet(temp.path(), "work", day, &entity, &detected)
                .expect("full evidence is trimmed to the packet budget");

        assert!(packet.chars().count() <= MAX_ENTITY_CONTEXT_CHARS);
        for label in labels {
            assert!(packet.contains(&format!("[source {day}/{label}]")));
        }
        for fill in ['x', 'y', 'z'] {
            assert!(packet.contains(&fill.to_string().repeat(100)));
        }
    }

    #[test]
    fn suggest_output_capping_and_commit() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();

        let mut suggestions = Vec::new();
        for i in 0..15 {
            suggestions.push(serde_json::json!({"content": format!("Suggestion {i}")}));
        }
        let output = serde_json::json!({
            "entities": [
                {
                    "entity_id": "ada",
                    "suggestions": suggestions
                }
            ]
        })
        .to_string();

        let talent = PreparedTalent::new(
            "entities:entity_suggest".into(),
            serde_json::json!({
                "day": "20260910",
                "facet": "work"
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let state = PrePostState::EntitySuggest(SuggestState {
            context: None,
            served_ids: BTreeSet::from(["ada".into()]),
        });

        let parsed = parse(&output, &talent, &state).unwrap();
        let plan = commit(parsed, &talent, &state).unwrap();
        let context = ExecutionContext {
            journal: temp.path().to_path_buf(),
        };
        crate::writers::apply(plan, &context).unwrap();

        let path = temp
            .path()
            .join("facets/work/entities/20260910_observer_suggestions.json");
        assert!(path.exists());
        let content = std::fs::read_to_string(&path).unwrap();
        let parsed_json: Value = serde_json::from_str(&content).unwrap();
        let entities = parsed_json["entities"].as_array().unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0]["entity_id"], "ada");
        // Must be capped at MAX_SUGGESTIONS_PER_ENTITY = 10
        let suggs = entities[0]["suggestions"].as_array().unwrap();
        assert_eq!(suggs.len(), 10);
    }

    #[test]
    fn suggest_skips_generate_and_writes_empty_entities_when_no_candidates() {
        let temp = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(temp.path(), "work", "Work", "", "", "", None).unwrap();

        let talent = PreparedTalent::new(
            "entities:entity_suggest".into(),
            serde_json::json!({
                "day": "20240512",
                "facet": "work"
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let state = PrePostState::EntitySuggest(SuggestState {
            context: None,
            served_ids: BTreeSet::new(),
        });

        let reason = unavailable_before_generate(&state).expect("0 candidates skips generate");
        assert_eq!(reason, "no_candidates");
        let plan = unavailable_commit(reason, &talent, &state).unwrap();
        let context = ExecutionContext {
            journal: temp.path().to_path_buf(),
        };
        crate::writers::apply(plan, &context).unwrap();

        let path = temp
            .path()
            .join("facets/work/entities/20240512_observer_suggestions.json");
        let parsed_json: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(parsed_json["facet"], "work");
        assert_eq!(parsed_json["day"], "20240512");
        assert_eq!(parsed_json["entities"], serde_json::json!([]));
    }

    #[test]
    fn suggest_context_linked_blocked_colleague_does_not_shadow_live_principal_polite_match() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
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
        std::fs::create_dir_all(root.join("facets/work/entities")).unwrap();
        std::fs::write(
            root.join("facets/work/entities/20260910.jsonl"),
            serde_json::json!({
                "name": "김민수님",
                "type": "Person",
                "description": "reviewed the budget",
                "segments": ["mic/100000_0"]
            })
            .to_string()
                + "\n",
        )
        .unwrap();

        let assembled = assemble_suggest_context_in("en", root, "work", "20260910").unwrap();
        assert!(
            assembled.served_ids.contains("kim_owner"),
            "linked blocked colleague must not break polite matching for live principal in suggest: {:?}",
            assembled.served_ids
        );
    }

    /// Who is offered for note-taking on a day "Atlas" came up as `heard`, where
    /// the facet holds `saved`, each named Atlas.
    fn offered(saved: &[(&str, &str)], heard: &str) -> BTreeSet<String> {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        for (id, kind) in saved {
            let identity = serde_json::json!({"id": id, "name": "Atlas", "type": kind});
            solstone_core_entity::save_entity_identity(root, id, &identity, None).unwrap();
            let link = serde_json::Map::new();
            solstone_core_facets::save_facet_entity_link(root, "work", id, id, &link).unwrap();
        }
        solstone_core_facets::upsert_detection_segment(
            root,
            "work",
            "20260910",
            "20260910/mic/100000_300",
            &[solstone_core_facets::DetectedEntityInput {
                entity_type: heard.to_owned(),
                name: "Atlas".to_owned(),
                description: "Came up in the morning".to_owned(),
            }],
        )
        .unwrap();
        let assembled = assemble_suggest_context_in("en", root, "work", "20260910").unwrap();
        assert_eq!(
            assembled
                .context
                .matches("- Came up in the morning")
                .count(),
            assembled.served_ids.len()
        );
        assembled.served_ids
    }

    #[test]
    fn a_person_and_a_tool_of_one_name_are_each_offered_on_their_own_days() {
        let two = [("atlas", "Person"), ("atlas_2", "Tool")];
        let plain_id_on_the_tool = [("atlas", "Tool"), ("atlas_2", "Person")];
        // Nothing says which of two people it was.
        let three = [
            ("atlas", "Person"),
            ("atlas_2", "Tool"),
            ("atlas_3", "Person"),
        ];
        let mut wrong = Vec::new();
        for (saved, heard, expected) in [
            (&two[..1], "Person", Some("atlas")),
            (&two[..], "Person", Some("atlas")),
            (&two[..], "Tool", Some("atlas_2")),
            (&two[..], "Project", Some("atlas_2")),
            (&plain_id_on_the_tool[..], "Person", Some("atlas_2")),
            (&plain_id_on_the_tool[..], "Tool", Some("atlas")),
            (&plain_id_on_the_tool[..], "Project", Some("atlas")),
            (&three[..], "Tool", Some("atlas_2")),
            (&three[..], "Person", None),
        ] {
            let offered = offered(saved, heard);
            if offered != expected.into_iter().map(str::to_owned).collect() {
                wrong.push(format!(
                    "{heard} heard, {saved:?} saved: offered {offered:?}, not {expected:?}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Who the owner blocked, hid or took out of the facet is never sent, takes no
    /// place among those sent, and gives what was said of them to nobody else.
    #[test]
    fn suggest_never_sends_who_the_owner_hid_or_took_out() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        let mut detected = String::new();
        let mut link = |id: &str, blocked: bool, link: Value| {
            let name = format!("Zed {id}");
            let dir = root.join("entities").join(id);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("entity.json"),
                serde_json::json!({"id":id,"name":name,"type":"Person","blocked":blocked,
                    "description":format!("About {id}")})
                .to_string(),
            )
            .unwrap();
            solstone_core_facets::save_facet_entity_link(
                root,
                "work",
                id,
                id,
                link.as_object().unwrap(),
            )
            .unwrap();
            detected.push_str(
                &(serde_json::json!({"name":name,"type":"Person","description":format!("Saw {id}"),
                    "segments":["mic/100000_0"]})
                .to_string() + "\n"),
            );
        };
        for index in 0..MAX_ACTIVE_ENTITIES {
            link(&format!("blocked{index}"), true, serde_json::json!({}));
        }
        link("left", false, serde_json::json!({"detached": true}));
        link("named", false, serde_json::json!({}));
        link("open", false, serde_json::json!({}));
        let entities = root.join("facets").join("work").join("entities");
        std::fs::create_dir_all(&entities).unwrap();
        std::fs::write(entities.join("20260910.jsonl"), detected).unwrap();
        let hides = root.join("facets/work/hidden-names.json");
        std::fs::write(
            &hides,
            r#"{"names": [{"name": "Zed named", "hidden_at": "2026-01-01T00:00:00Z"}]}"#,
        )
        .unwrap();

        let sent = assemble_suggest_context_in("en", root, "work", "20260910").unwrap();
        assert_eq!(sent.served_ids, BTreeSet::from(["open".to_owned()]));
        assert!(sent.context.contains("Saw open"));
        for id in ["blocked", "left", "named"] {
            assert!(!sent.context.contains(id), "{id}: {}", sent.context);
        }
        // Nobody is sent while what the owner hid can't be read.
        std::fs::write(&hides, "{not json").unwrap();
        let sent = assemble_suggest_context_in("en", root, "work", "20260910").unwrap();
        assert!(sent.served_ids.is_empty());
    }
}
